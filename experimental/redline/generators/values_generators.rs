// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/values_generators.cc

use std::marker::PhantomData;
use crate::experimental::redline::copies::lib::functional;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, assign, await_, binary, block, bool_, call, call_method, chain, class_decl, class_method_expression,
    declare, expr_stmt, for_of, function, function_decl, id, index, let_, make, member, native, num, object, prop,
    prop_expression, return_, spread, str_, this_, throw, try_, update, with_default, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, Variable, js_type};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, ClassData, ClassDeclaration, ClassExpression, Expression, FunctionExpression, Identifier,
    MemberExpression, MethodDefinition, MethodKind, NewExpression, Node, NumericLiteral, ObjectExpression, Property,
    ReturnStatement, Statement, UpdateOp, VariableDeclaration, VariableDeclarator, VariableKind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement};
use crate::lib::algorithm::find_ptr_wrap_iter_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{add_string, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorStringViewBool, vector};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn t(ctx: Ptr<GenContext>) -> Ptr<Tree> { ctx.tree() }

pub unsafe fn push(out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, s: Ptr<Statement>) {
    out.push_back_copy(s);
}

/// The name of the variable that the last Declare() registered.
pub unsafe fn last_declared(ctx: Ptr<GenContext>) -> string_view { ctx.visible.front_mut().name }

/// Sets GenContext::cannot_throw while it lives. The value declarations of
/// this file use it, so that their operands cannot throw in any context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CannotThrowScope {
    pub ctx: Ptr<GenContext>,
    pub saved: bool,
}

impl CannotThrowScope {
    #[inline]
    pub unsafe fn new(ctx: Ptr<GenContext>) -> Self {
        let this = Self { ctx, saved: ctx.cannot_throw };
        this.ctx.m().cannot_throw = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.ctx.m().cannot_throw = self.saved; }
}

impl rt::Destroy for CannotThrowScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CannotThrowScope) { CannotThrowScope::destroy(&*this) }
}

// --- shared helpers --------------------------------------------------------

pub static SIZE_SMALL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_size_small_max() {
    SIZE_SMALL_MAX.p().construct(
        string_view::of(c"codegen.size.small_max"),
        16.0,
        0.0,
        (1i32 << 20) as f64,
        string_view::of(c"largest value of the small range of a random size"),
    );
}

pub static SIZE_MEDIUM_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_size_medium_max() {
    SIZE_MEDIUM_MAX.p().construct(
        string_view::of(c"codegen.size.medium_max"),
        256.0,
        0.0,
        (1i32 << 20) as f64,
        string_view::of(c"largest value of the medium range of a random size"),
    );
}

pub static SIZE_LARGE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_size_large_max() {
    SIZE_LARGE_MAX.p().construct(
        string_view::of(c"codegen.size.large_max"),
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        string_view::of(c"largest value of the large range of a random size"),
    );
}

pub static SIZE_INTERESTING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_size_interesting_chance() {
    SIZE_INTERESTING_CHANCE.p().construct(
        string_view::of(c"codegen.size.interesting_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a random size is an interesting integer of the environment"),
    );
}

/// A size in [0, maximum], after Fuzzilli's randomSize(upTo:)
/// (ProgramBuilder.swift:346): an interesting integer, or a uniform value in
/// one of four ranges.
pub unsafe fn random_size(r: Ptr<Random>, env: Ptr<Environment>, maximum: isize) -> isize {
    if maximum <= SIZE_LARGE_MAX.p().as_int() as isize {
        return r.range(0, maximum);
    }
    if r.chance(SIZE_INTERESTING_CHANCE.p().call()) {
        rt::scoped!(vector<isize, allocator<isize>>, sizes = vector::<isize, allocator<isize>>::new());
        let range = env.numbers();
        for d in rt::values(range.begin().__i, range.end().__i) {
            if d >= 0.0 && d <= maximum as f64 && d == rt::math::floor(d) {
                sizes.push_back_move(rt::f64_to_isize(d));
            }
        }
        if !sizes.empty() {
            return *r.pick_mut(sizes.p());
        }
    }
    match r.index(4) {
        0 => r.range(0, SIZE_SMALL_MAX.p().as_int() as isize),
        1 => r.range(0, SIZE_MEDIUM_MAX.p().as_int() as isize),
        2 => r.range(0, SIZE_LARGE_MAX.p().as_int() as isize),
        _ => r.range(0, maximum),
    }
}

/// A typed array constructor and the size of its elements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayKind {
    pub name: Ptr<i8>,
    pub element_size: i32,
    pub bigint: bool,
}

pub static TYPED_ARRAY_KINDS: rt::Const<[TypedArrayKind; 12]> = rt::Const::new([
    TypedArrayKind { name: Ptr::new(c"Int8Array".as_ptr()), element_size: 1, bigint: false },
    TypedArrayKind { name: Ptr::new(c"Uint8Array".as_ptr()), element_size: 1, bigint: false },
    TypedArrayKind { name: Ptr::new(c"Uint8ClampedArray".as_ptr()), element_size: 1, bigint: false },
    TypedArrayKind { name: Ptr::new(c"Int16Array".as_ptr()), element_size: 2, bigint: false },
    TypedArrayKind { name: Ptr::new(c"Uint16Array".as_ptr()), element_size: 2, bigint: false },
    TypedArrayKind { name: Ptr::new(c"Float16Array".as_ptr()), element_size: 2, bigint: false },
    TypedArrayKind { name: Ptr::new(c"Int32Array".as_ptr()), element_size: 4, bigint: false },
    TypedArrayKind { name: Ptr::new(c"Uint32Array".as_ptr()), element_size: 4, bigint: false },
    TypedArrayKind { name: Ptr::new(c"Float32Array".as_ptr()), element_size: 4, bigint: false },
    TypedArrayKind { name: Ptr::new(c"Float64Array".as_ptr()), element_size: 8, bigint: false },
    TypedArrayKind { name: Ptr::new(c"BigInt64Array".as_ptr()), element_size: 8, bigint: true },
    TypedArrayKind { name: Ptr::new(c"BigUint64Array".as_ptr()), element_size: 8, bigint: true },
]);

pub const NUM_TYPED_ARRAY_KINDS: usize = rt::len(TYPED_ARRAY_KINDS.p());

pub unsafe fn random_typed_array_kind(ctx: Ptr<GenContext>) -> Ptr<TypedArrayKind> {
    let has_float16 = !ctx.env.global(string_view::of(c"Float16Array")).is_null();
    loop {
        let kind = TYPED_ARRAY_KINDS.p().cast::<TypedArrayKind>().add(ctx.rng().index(NUM_TYPED_ARRAY_KINDS));
        if has_float16 || !eq(string_view::from_value(kind.name), string_view::of(c"Float16Array")) {
            return kind;
        }
    }
}

/// A visible variable whose type is one of `types`, or nullptr. Unlike
/// CodeGen::Variable(), it never falls back to variables of unknown type.
pub unsafe fn variable_of_types(ctx: Ptr<GenContext>, types: initializer_list<u8>) -> Ptr<Identifier> {
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if eq(v.name, string_view::of(c"arguments")) {
            continue;
        }
        for type_ in rt::values(types.begin(), types.end()) {
            if v.type_ == type_ {
                names.push_back_copy(v.name);
                break;
            }
        }
    }
    if names.empty() {
        return Ptr::null();
    }
    id(t(ctx), *ctx.rng().pick_mut(names.p()))
}

/// A primitive value: a visible variable of a primitive type, or a literal.
/// It is never a symbol or an object, so a conversion to a string or a
/// number cannot run user code.
pub unsafe fn primitive_value(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let type_ = ctx.rng().pick_initializer_list(initializer_list::of(&[
        js_type::NUMBER,
        js_type::NUMBER,
        js_type::STRING,
        js_type::STRING,
        js_type::BOOLEAN,
        js_type::NULLISH,
    ]));
    if ctx.rng().coin() {
        let id = variable_of_types(ctx, initializer_list::of(&[type_]));
        if !id.is_null() {
            return id.cast();
        }
    }
    cg.literal(type_)
}

/// `Symbol.<name>`.
pub unsafe fn well_known_symbol(t: Ptr<Tree>, name: string_view) -> Ptr<Expression> {
    member(t, id(t, string_view::of(c"Symbol")).cast(), name).cast()
}

/// True if `key` is `Symbol.<name>`.
pub unsafe fn is_well_known_symbol(key: Ptr<Expression>, name: string_view) -> bool {
    let member: Ptr<MemberExpression> =
        if key.is_null() { Ptr::null() } else { key.as_::<MemberExpression, { MemberExpression::KIND as u8 }>() };
    if member.is_null() || member.computed || member.object.is_null() || member.property.is_null() {
        return false;
    }
    let object = member.object.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    let property = member.property.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    !object.is_null() && !property.is_null() && eq(object.name, string_view::of(c"Symbol")) && eq(property.name, name)
}

/// The member `[key](...) {...}` of an object literal.
pub unsafe fn computed_method(t: Ptr<Tree>, key: Ptr<Expression>, fn_: Ptr<FunctionExpression>) -> Ptr<Property> {
    let p = prop_expression(t, key, fn_.cast(), /* computed= */ true);
    p.m().method = true;
    p
}

/// True if the object literal has a computed method keyed `Symbol.<name>`.
pub unsafe fn has_symbol_method(object: Ptr<ObjectExpression>, name: string_view) -> bool {
    let begin = object.properties.begin();
    let end = object.properties.end();
    while !eq_wrap_iter(begin, end) {
        let node = *begin.deref();
        let p = node.as_::<Property, { Property::KIND as u8 }>();
        if !p.is_null() && p.computed && is_well_known_symbol(p.key, name) {
            return true;
        }
        begin.inc();
    }
    false
}

/// True if the class has an instance method keyed `Symbol.<name>`.
pub unsafe fn has_symbol_method_class_data(cls: Ptr<ClassData>, name: string_view) -> bool {
    if cls.body.is_null() {
        return false;
    }
    let begin = cls.body.members.begin_mut();
    let end = cls.body.members.end_mut();
    while !eq_wrap_iter(begin, end) {
        let node = *begin.deref();
        let m = node.as_::<MethodDefinition, { MethodDefinition::KIND as u8 }>();
        if !m.is_null() && m.computed && !m.is_static && is_well_known_symbol(m.key, name) {
            return true;
        }
        begin.inc();
    }
    false
}

/// The initializer of a visible variable: the `init` of `let/const/var name =
/// init`, if no code assigns to the variable. The variables of the current
/// generation session have no binding yet: their declarations are in
/// ctx.out. Returns nullptr if the initializer is not known.
pub unsafe fn initializer_of(ctx: Ptr<GenContext>, v: Ptr<Variable>) -> Ptr<Expression> {
    if !v.binding.is_null() {
        if v.binding.assigned || v.binding.declaration.is_null() {
            return Ptr::null();
        }
        let declarator = v.binding.declaration.as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>();
        if !declarator.is_null() && declarator.target == v.binding.identifier.cast() {
            return declarator.init;
        }
        return Ptr::null();
    }
    if ctx.out.is_null() {
        return Ptr::null();
    }
    let begin = ctx.out.begin_mut();
    let end = ctx.out.end_mut();
    while !eq_wrap_iter(begin, end) {
        'next: {
            let s = *begin.deref();
            let declaration = s.as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>();
            if declaration.is_null() {
                break 'next;
            }
            let begin_2 = declaration.declarations.begin();
            let end_2 = declaration.declarations.end();
            while !eq_wrap_iter(begin_2, end_2) {
                let d = *begin_2.deref();
                let id: Ptr<Identifier> = if d.target.is_null() {
                    Ptr::null()
                } else {
                    d.target.as_mut::<Identifier, { Identifier::KIND as u8 }>()
                };
                if !id.is_null() && eq(id.name, v.name) {
                    return d.init;
                }
                begin_2.inc();
            }
        }
        begin.inc();
    }
    Ptr::null()
}

/// The class that a visible variable names, or nullptr.
pub unsafe fn class_of(ctx: Ptr<GenContext>, name: string_view) -> Ptr<ClassData> {
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if !eq(v.name, name) {
            continue;
        }
        if !v.binding.is_null() && !v.binding.declaration.is_null() {
            let cls = v.binding.declaration.as_mut::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>();
            if !cls.is_null() {
                return if cls.is_null() { Ptr::null() } else { cls.cast::<u8>().add(size_of::<Statement>()).cast() };
            }
        }
        let init = initializer_of(ctx, v);
        if !init.is_null() {
            let cls = init.as_::<ClassExpression, { ClassExpression::KIND as u8 }>();
            if !cls.is_null() {
                return if cls.is_null() { Ptr::null() } else { cls.cast::<u8>().add(size_of::<Expression>()).cast() };
            }
        }
        if v.binding.is_null() && !ctx.out.is_null() {
            let begin = ctx.out.begin_mut();
            let end = ctx.out.end_mut();
            while !eq_wrap_iter(begin, end) {
                let s = *begin.deref();
                let cls = s.as_::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>();
                if !cls.is_null()
                    && !rt::base_after!(cls, Statement, ClassData).name.is_null()
                    && eq(rt::base_after!(cls, Statement, ClassData).name.name, name)
                {
                    return if cls.is_null() {
                        Ptr::null()
                    } else {
                        cls.cast::<u8>().add(size_of::<Statement>()).cast()
                    };
                }
                begin.inc();
            }
        }
        return Ptr::null();
    }
    Ptr::null()
}

/// The disposal that a value supports, judged from its initializer.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Disposal {
    None,
    Sync,
    Async,
}

pub unsafe fn disposal_of(ctx: Ptr<GenContext>, init: Ptr<Expression>) -> Disposal {
    if init.is_null() {
        return Disposal::None;
    }
    let object = init.as_::<ObjectExpression, { ObjectExpression::KIND as u8 }>();
    if !object.is_null() {
        if has_symbol_method(object, string_view::of(c"dispose")) {
            return Disposal::Sync;
        }
        return if has_symbol_method(object, string_view::of(c"asyncDispose")) {
            Disposal::Async
        } else {
            Disposal::None
        };
    }
    let n = init.as_::<NewExpression, { NewExpression::KIND as u8 }>();
    if n.is_null() || n.callee.is_null() {
        return Disposal::None;
    }
    let mut cls: Ptr<ClassData> = Ptr::null();
    let callee = n.callee.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    if !callee.is_null() {
        if eq(callee.name, string_view::of(c"DisposableStack")) {
            return Disposal::Sync;
        }
        if eq(callee.name, string_view::of(c"AsyncDisposableStack")) {
            return Disposal::Async;
        }
        cls = class_of(ctx, callee.name);
    } else {
        let expression = n.callee.as_mut::<ClassExpression, { ClassExpression::KIND as u8 }>();
        if !expression.is_null() {
            cls = if expression.is_null() {
                Ptr::null()
            } else {
                expression.cast::<u8>().add(size_of::<Expression>()).cast()
            };
        }
    }
    if cls.is_null() {
        return Disposal::None;
    }
    if has_symbol_method_class_data(cls, string_view::of(c"dispose")) {
        return Disposal::Sync;
    }
    if has_symbol_method_class_data(cls, string_view::of(c"asyncDispose")) { Disposal::Async } else { Disposal::None }
}

/// The visible variables that hold disposable values. With `async_ok`, the
/// values that have only [Symbol.asyncDispose] count too (`await using`).
pub unsafe fn visible_disposables(
    ret: Ptr<vector<string_view, allocator<string_view>>>,
    ctx: Ptr<GenContext>,
    async_ok: bool,
) {
    *ret.m() = vector::new();
    let _names = rt::guard(ret);
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        let d = disposal_of(ctx, initializer_of(ctx, v));
        if matches!(d, Disposal::Sync) || (async_ok && matches!(d, Disposal::Async)) {
            ret.push_back_copy(v.name);
        }
    }
    core::mem::forget(_names);
}

/// True for `new ArrayBuffer(n, {maxByteLength: m})` and for the same with a
/// SharedArrayBuffer. Sets *shared for the latter.
pub unsafe fn is_resizable_buffer_init(init: Ptr<Expression>, shared: Ptr<bool>) -> bool {
    let n: Ptr<NewExpression> =
        if init.is_null() { Ptr::null() } else { init.as_::<NewExpression, { NewExpression::KIND as u8 }>() };
    if n.is_null() || n.callee.is_null() || n.arguments.size() < 2 || (*n.arguments.index(1)).is_null() {
        return false;
    }
    let callee = n.callee.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    let options = (*n.arguments.index(1)).as_mut::<ObjectExpression, { ObjectExpression::KIND as u8 }>();
    if callee.is_null()
        || options.is_null()
        || (!eq(callee.name, string_view::of(c"ArrayBuffer"))
            && !eq(callee.name, string_view::of(c"SharedArrayBuffer")))
    {
        return false;
    }
    let begin = options.properties.begin();
    let end = options.properties.end();
    while !eq_wrap_iter(begin, end) {
        let node = *begin.deref();
        let p = node.as_::<Property, { Property::KIND as u8 }>();
        let key: Ptr<Identifier> = if p.is_null() || p.computed || p.key.is_null() {
            Ptr::null()
        } else {
            p.key.as_mut::<Identifier, { Identifier::KIND as u8 }>()
        };
        if !key.is_null() && eq(key.name, string_view::of(c"maxByteLength")) {
            *shared.m() = eq(callee.name, string_view::of(c"SharedArrayBuffer"));
            return true;
        }
        begin.inc();
    }
    false
}

/// A visible resizable ArrayBuffer or growable SharedArrayBuffer, or an empty
/// name. Sets *shared for a SharedArrayBuffer.
pub unsafe fn visible_resizable_buffer(ctx: Ptr<GenContext>, shared: Ptr<bool>) -> string_view {
    rt::scoped!(VectorStringViewBool, buffers = VectorStringViewBool::new());
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        let mut is_shared = false;
        if is_resizable_buffer_init(initializer_of(ctx, v), is_shared.p()) {
            buffers.emplace_back_with_2_args::<Ptr<string_view>, Ptr<bool>, _, _>(v.name, is_shared);
        }
    }
    if buffers.empty() {
        return string_view::new();
    }
    let picked = ctx.rng().pick_mut(buffers.p());
    *shared.m() = picked.second;
    picked.first
}

// --- BuiltinInstanceDecl ----------------------------------------------------

pub static BUILTIN_INSTANCE_DECL_CONTENTS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_instance_decl_contents_chance() {
    BUILTIN_INSTANCE_DECL_CONTENTS_CHANCE.p().construct(
        string_view::of(c"generators.BuiltinInstanceDecl.contents_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a Map, Set, WeakMap, WeakSet or Date gets constructor arguments"),
    );
}

pub static BUILTIN_INSTANCE_DECL_MAX_ENTRIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_instance_decl_max_entries() {
    BUILTIN_INSTANCE_DECL_MAX_ENTRIES.p().construct(
        string_view::of(c"generators.BuiltinInstanceDecl.max_entries"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most entries of the iterable passed to new Map or new Set"),
    );
}

pub static BUILTIN_INSTANCE_DECL_MAX_ARRAY_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_instance_decl_max_array_length() {
    BUILTIN_INSTANCE_DECL_MAX_ARRAY_LENGTH.p().construct(
        string_view::of(c"generators.BuiltinInstanceDecl.max_array_length"),
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        string_view::of(c"largest n of new Array(n)"),
    );
}

pub static BUILTIN_INSTANCE_DECL_CAUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_instance_decl_cause_chance() {
    BUILTIN_INSTANCE_DECL_CAUSE_CHANCE.p().construct(
        string_view::of(c"generators.BuiltinInstanceDecl.cause_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a new error gets an options bag with a cause"),
    );
}

/// A key that WeakMap and WeakSet accept: an object.
pub unsafe fn weak_key(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    if ctx.rng().coin() {
        let id = variable_of_types(ctx, initializer_list::of(&[js_type::OBJECT, js_type::ARRAY, js_type::FUNCTION]));
        if !id.is_null() {
            return id.cast();
        }
    }
    if ctx.rng().coin() { cg.object_literal(1) } else { cg.array_literal(1) }
}

/// The entries of `new Map(...)`, `new WeakMap(...)`, `new Set(...)` or
/// `new WeakSet(...)`.
pub unsafe fn collection_entries(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    is_map: bool,
    is_weak: bool,
) -> Ptr<Expression> {
    let t = self::t(ctx);
    let n: i32 =
        1i32.wrapping_add(ctx.rng().small_count(BUILTIN_INSTANCE_DECL_MAX_ENTRIES.p().as_int().wrapping_sub(1), 0.5));
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        entries = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    for _ in 0..n {
        let key: Ptr<Expression> = if is_weak { weak_key(ctx, cg) } else { cg.value(js_type::UNKNOWN, 1) };
        let mut t_3 = rt::room!([Ptr<Expression>; 2]);
        rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        entries.push_back_move(if is_map {
            t_3 = [key, cg.value(js_type::UNKNOWN, 1)];
            *t_2.p().m() = vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(t_3.p().raw()));
            array(t, t_2.live()).cast()
        } else {
            key
        });
    }
    array(t, Ptr::to(&mut rt::scoped(vector::new_move(entries.p())).0)).cast()
}

/// A new error object. The constructors of all error types accept any
/// message, and AggregateError gets an array of errors.
pub unsafe fn new_error(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    let kind = string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
        c"Error".p(),
        c"TypeError".p(),
        c"RangeError".p(),
        c"SyntaxError".p(),
        c"ReferenceError".p(),
        c"EvalError".p(),
        c"URIError".p(),
        c"AggregateError".p(),
    ])));
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    if eq(kind, string_view::of(c"AggregateError")) {
        args.push_back_move(
            array(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        cg.value(js_type::UNKNOWN, 1)
                    ])))
                    .0,
                ),
            )
            .cast(),
        );
    }
    args.push_back_move(primitive_value(ctx, cg));
    if r.chance(BUILTIN_INSTANCE_DECL_CAUSE_CHANCE.p().call()) {
        args.push_back_move(
            object(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                        t,
                        string_view::of(c"cause"),
                        cg.value(js_type::UNKNOWN, 1),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast(),
        );
    }
    make(t, id(t, kind).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast()
}

/// A builtin instance made by a constructor that cannot throw, after
/// Fuzzilli's BuiltinObjectInstanceGenerator (CodeGenerators.swift:394). It
/// also makes resolved promises and errors, and sometimes gives a
/// collection initial contents.
pub unsafe fn gen_builtin_instance_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = ctx.rng();
    let t = self::t(ctx);
    let contents = r.chance(BUILTIN_INSTANCE_DECL_CONTENTS_CHANCE.p().call());
    let mut type_ = js_type::UNKNOWN;
    let value: Ptr<Expression>;
    match r.index(8) {
        0 => {
            let length = random_size(r, ctx.env, BUILTIN_INSTANCE_DECL_MAX_ARRAY_LENGTH.p().as_int() as isize);
            value = make(
                t,
                id(t, string_view::of(c"Array")).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        num(t, length as f64).cast()
                    ])))
                    .0,
                ),
            )
            .cast();
        }
        1 | 2 | 3 | 4 => {
            let is_map = r.coin();
            let is_weak = r.coin();
            let name = string_view::from_value(if is_map {
                if is_weak { c"WeakMap".p() } else { c"Map".p() }
            } else if is_weak {
                c"WeakSet".p()
            } else {
                c"Set".p()
            });
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            if contents {
                args.push_back_move(collection_entries(ctx, cg, is_map, is_weak));
            }
            value = make(t, id(t, name).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast();
        }
        5 => {
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            if contents {
                args.push_back_move(if r.coin() { cg.number() } else { cg.string() });
            }
            value =
                make(t, id(t, string_view::of(c"Date")).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0))
                    .cast();
        }
        6 => {
            value = call_method(
                t,
                id(t, string_view::of(c"Promise")).cast(),
                string_view::of(c"resolve"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[primitive_value(ctx, cg)]))).0,
                ),
            )
            .cast();
            type_ = js_type::PROMISE;
        }
        _ => {
            value = new_error(ctx, cg);
            type_ = js_type::ERROR;
        }
    }
    if type_ == js_type::UNKNOWN {
        type_ = Builder::guess_type(value);
    }
    push(out, cg.declare(value, type_, string_view::of(c"o")));
    true
}

pub unsafe fn gen_builtin_instance_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_builtin_instance_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- ConstructorFunctionDecl ------------------------------------------------

pub static CONSTRUCTOR_FUNCTION_DECL_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_max_params() {
    CONSTRUCTOR_FUNCTION_DECL_MAX_PARAMS.p().construct(
        string_view::of(c"generators.ConstructorFunctionDecl.max_params"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"most parameters of the constructor function"),
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_default_chance() {
    CONSTRUCTOR_FUNCTION_DECL_DEFAULT_CHANCE.p().construct(
        string_view::of(c"generators.ConstructorFunctionDecl.default_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a parameter gets a default value"),
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_MAX_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_max_properties() {
    CONSTRUCTOR_FUNCTION_DECL_MAX_PROPERTIES.p().construct(
        string_view::of(c"generators.ConstructorFunctionDecl.max_properties"),
        3.0,
        1.0,
        12.0,
        string_view::of(c"most this.p = v stores in the constructor body"),
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_PROPERTY_NAMES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_property_names() {
    CONSTRUCTOR_FUNCTION_DECL_PROPERTY_NAMES.p().construct(
        string_view::of(c"generators.ConstructorFunctionDecl.property_names"),
        12.0,
        1.0,
        39.0,
        string_view::of(c"number of leading environment property names the stores use"),
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_MIN_INSTANCES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_min_instances() {
    CONSTRUCTOR_FUNCTION_DECL_MIN_INSTANCES.p().construct(
        string_view::of(c"generators.ConstructorFunctionDecl.min_instances"),
        1.0,
        1.0,
        16.0,
        string_view::of(c"fewest new C(...) calls after the declaration"),
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_MAX_INSTANCES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_max_instances() {
    CONSTRUCTOR_FUNCTION_DECL_MAX_INSTANCES.p().construct(
        string_view::of(c"generators.ConstructorFunctionDecl.max_instances"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most new C(...) calls after the declaration"),
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_variable_chance() {
    CONSTRUCTOR_FUNCTION_DECL_VARIABLE_CHANCE.p().construct(
        string_view::of(c"generators.ConstructorFunctionDecl.variable_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(
            c"probability that a stored value is a visible variable or a parameter rather than an integer literal",
        ),
    );
}

/// `function C(a, b) { this.x = a; this.y = v; }` and 1-4 instances, after
/// Fuzzilli's ObjectConstructorGenerator (CodeGenerators.swift:666). The
/// body only stores values, so the constructor calls cannot throw.
pub unsafe fn gen_constructor_function_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = ctx.rng();
    let t = self::t(ctx);
    let name = ctx.builder.fresh_name(string_view::of(c"C"));
    rt::object!(GenContext, nested = ctx.nested(true, false, false, false));
    let np = r.range(0, CONSTRUCTOR_FUNCTION_DECL_MAX_PARAMS.p().as_int() as isize) as i32;
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        params = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    for _ in 0..np {
        let param = ctx.builder.fresh_name(string_view::of(c"a"));
        let mut node = id(t, param).cast::<Expression>();
        if r.chance(CONSTRUCTOR_FUNCTION_DECL_DEFAULT_CHANCE.p().call()) {
            // The default value is computed in the caller's context at each call,
            // so it must not throw either.
            node = with_default(t, node, cg.value(js_type::UNKNOWN, 1)).cast();
        }
        params.push_back_copy(node);
        nested.declare(param, js_type::UNKNOWN, false);
    }
    let inner = CodeGen::new(nested);
    let pool = ctx.env.property_names().size().min(CONSTRUCTOR_FUNCTION_DECL_PROPERTY_NAMES.p().as_int() as usize);
    let count: i32 =
        1i32.wrapping_add(r.small_count(CONSTRUCTOR_FUNCTION_DECL_MAX_PROPERTIES.p().as_int().wrapping_sub(1), 0.5));
    rt::scoped!(vector<string_view, allocator<string_view>>, used = vector::<string_view, allocator<string_view>>::new());
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    for _ in 0..count {
        let property = *ctx.env.property_names().index(r.index(pool));
        if !eq_wrap_iter(find_ptr_wrap_iter_3(used.begin_mut(), used.end_mut(), property.p()), used.end_mut())
            || !is_identifier_name(property)
        {
            continue;
        }
        used.push_back_copy(property);
        let mut value: Ptr<Expression> = Ptr::null();
        if r.chance(CONSTRUCTOR_FUNCTION_DECL_VARIABLE_CHANCE.p().call()) {
            value = inner.variable(js_type::UNKNOWN).cast();
        }
        if value.is_null() {
            value = inner.integer();
        }
        body.push_back_move(
            cg.stmt(assign(t, member(t, this_(t).cast(), property).cast(), value, AssignOp::Assign).cast()),
        );
    }
    let decl = function_decl(
        t,
        name,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
        false,
        false,
    );
    decl.base_function_data.params.assign_move(params.p());
    push(out, decl.cast());
    ctx.declare(name, js_type::CLASS, false);
    let instances = r.range(
        CONSTRUCTOR_FUNCTION_DECL_MIN_INSTANCES.p().as_int() as isize,
        CONSTRUCTOR_FUNCTION_DECL_MIN_INSTANCES.p().as_int().max(CONSTRUCTOR_FUNCTION_DECL_MAX_INSTANCES.p().as_int())
            as isize,
    ) as i32;
    for _ in 0..instances {
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        for _ in 0..np {
            args.push_back_move(cg.value(js_type::UNKNOWN, 1));
        }
        push(
            out,
            cg.declare(
                make(t, id(t, name).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast(),
                js_type::OBJECT,
                string_view::of(c"o"),
            ),
        );
    }
    true
}

pub unsafe fn gen_constructor_function_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_constructor_function_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- IterableDecl -----------------------------------------------------------

pub static ITERABLE_DECL_MAX_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_max_count() {
    ITERABLE_DECL_MAX_COUNT.p().construct(
        string_view::of(c"generators.IterableDecl.max_count"),
        1e01,
        0.0,
        1e03,
        string_view::of(c"most values that a hand-written iterator produces (Fuzzilli: 10)"),
    );
}

pub static ITERABLE_DECL_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_generator_chance() {
    ITERABLE_DECL_GENERATOR_CHANCE.p().construct(
        string_view::of(c"generators.IterableDecl.generator_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that [Symbol.iterator] is a generator method instead of a hand-written next()"),
    );
}

pub static ITERABLE_DECL_MAX_YIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_max_yields() {
    ITERABLE_DECL_MAX_YIELDS.p().construct(
        string_view::of(c"generators.IterableDecl.max_yields"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most yield statements of the generator method"),
    );
}

pub static ITERABLE_DECL_RETURN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_return_chance() {
    ITERABLE_DECL_RETURN_CHANCE.p().construct(
        string_view::of(c"generators.IterableDecl.return_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(
            c"probability that the iterator also has a return() method, which a loop exit or a destructuring calls",
        ),
    );
}

pub static ITERABLE_DECL_COUNTER_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_counter_value_chance() {
    ITERABLE_DECL_COUNTER_VALUE_CHANCE.p().construct(
        string_view::of(c"generators.IterableDecl.counter_value_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that next() produces the counter rather than a visible variable or a literal"),
    );
}

/// A value that is safe to compute each time an iterator or a disposer
/// runs: a visible variable or a literal.
pub unsafe fn plain_value(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    if ctx.rng().coin() {
        let id = cg.variable(js_type::UNKNOWN);
        if !id.is_null() {
            return id.cast();
        }
    }
    cg.literal(ctx.rng().pick_initializer_list(initializer_list::of(&[
        js_type::NUMBER,
        js_type::STRING,
        js_type::BOOLEAN,
        js_type::NULLISH,
        js_type::BIGINT,
    ])))
}

/// An object with [Symbol.iterator], after Fuzzilli's IteratorGenerator
/// (CodeGenerators.swift:3550): a hand-written iterator with a counter, or
/// a generator method.
pub unsafe fn gen_iterable_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = ctx.rng();
    let t = self::t(ctx);
    let method: Ptr<FunctionExpression> =
        if r.chance(ITERABLE_DECL_GENERATOR_CHANCE.p().call()) {
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
            );
            let yields: i32 =
                1i32.wrapping_add(r.small_count(ITERABLE_DECL_MAX_YIELDS.p().as_int().wrapping_sub(1), 0.5));
            for _ in 0..yields {
                body.push_back_move(cg.stmt(yield_(t, plain_value(ctx, cg), false).cast()));
            }
            function(
                t,
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                /* is_async= */ false,
                /* is_generator= */ true,
            )
        } else {
            // A counter n starts at K, and next() decrements it. The test `n < 0`
            // ends the iteration after K values for any K >= 0.
            let counter = ctx.builder.fresh_name(string_view::of(c"n"));
            let count = r.range(0, ITERABLE_DECL_MAX_COUNT.p().as_int() as isize) as i32;
            let value: Ptr<Expression> = if r.chance(ITERABLE_DECL_COUNTER_VALUE_CHANCE.p().call()) {
                id(t, counter).cast()
            } else {
                plain_value(ctx, cg)
            };
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                next_body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
            );
            next_body.push_back_move(cg.stmt(update(t, UpdateOp::Decrement, false, id(t, counter).cast()).cast()));
            next_body.push_back_move(
                return_(
                    t,
                    object(
                        t,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                prop(
                                    t,
                                    string_view::of(c"done"),
                                    binary(t, BinaryOp::LessThan, id(t, counter).cast(), num(t, 0.0).cast()).cast(),
                                )
                                .cast(),
                                prop(t, string_view::of(c"value"), value).cast(),
                            ])))
                            .0,
                        ),
                    )
                    .cast(),
                )
                .cast(),
            );
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                iterator = vector::from_initializer_list(initializer_list::of(&[ast_builder::method(
                    t,
                    string_view::of(c"next"),
                    function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(next_body.p())).0),
                        false,
                        false
                    )
                )
                .cast()]))
            );
            if r.chance(ITERABLE_DECL_RETURN_CHANCE.p().call()) {
                iterator.push_back_move(
                    ast_builder::method(
                        t,
                        string_view::of(c"return"),
                        function(
                            t,
                            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[return_(
                                    t,
                                    object(
                                        t,
                                        Ptr::to(
                                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                                prop(t, string_view::of(c"done"), bool_(t, true).cast()).cast(),
                                            ])))
                                            .0,
                                        ),
                                    )
                                    .cast(),
                                )
                                .cast()])))
                                .0,
                            ),
                            false,
                            false,
                        ),
                    )
                    .cast(),
                );
            }
            function(
                t,
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        let_(t, counter, num(t, count as f64).cast()).cast(),
                        return_(t, object(t, Ptr::to(&mut rt::scoped(vector::new_move(iterator.p())).0)).cast()).cast(),
                    ])))
                    .0,
                ),
                false,
                false,
            )
        };
    let iterable = object(
        t,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[computed_method(
                t,
                well_known_symbol(t, string_view::of(c"iterator")),
                method,
            )
            .cast()])))
            .0,
        ),
    )
    .cast::<Expression>();
    push(out, cg.declare(iterable, js_type::OBJECT, string_view::of(c"it")));
    true
}

pub unsafe fn gen_iterable_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_iterable_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- DisposableDecl and AsyncDisposableDecl ---------------------------------

pub static DISPOSABLE_DECL_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_class_chance() {
    DISPOSABLE_DECL_CLASS_CHANCE.p().construct(
        string_view::of(c"generators.DisposableDecl.class_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the value is an instance of a new class instead of an object literal"),
    );
}

pub static DISPOSABLE_DECL_EMPTY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_empty_chance() {
    DISPOSABLE_DECL_EMPTY_CHANCE.p().construct(
        string_view::of(c"generators.DisposableDecl.empty_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that the dispose method has an empty body, as in the Fuzzilli prefix"),
    );
}

pub static DISPOSABLE_DECL_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_store_chance() {
    DISPOSABLE_DECL_STORE_CHANCE.p().construct(
        string_view::of(c"generators.DisposableDecl.store_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a dispose method with a body only stores a value into this"),
    );
}

pub static DISPOSABLE_DECL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_max_statements() {
    DISPOSABLE_DECL_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.DisposableDecl.max_statements"),
        2.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the dispose method"),
    );
}

pub static DISPOSABLE_DECL_ASYNC_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_async_method_chance() {
    DISPOSABLE_DECL_ASYNC_METHOD_CHANCE.p().construct(
        string_view::of(c"generators.DisposableDecl.async_method_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the asyncDispose method is an async method"),
    );
}

/// The dispose method of a new value: empty, a store into `this`, or
/// generated statements. It runs only at the end of a `using` scope or in a
/// dispose() call, so its statements are not limited.
pub unsafe fn dispose_method(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    is_async: bool,
    in_class: bool,
) -> Ptr<FunctionExpression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if !r.chance(DISPOSABLE_DECL_EMPTY_CHANCE.p().call()) {
        if r.chance(DISPOSABLE_DECL_STORE_CHANCE.p().call()) {
            body.push_back_move(
                cg.stmt(
                    assign(
                        t,
                        member(
                            t,
                            this_(t).cast(),
                            string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                                c"a".p(),
                                c"b".p(),
                                c"c".p(),
                                c"done".p(),
                            ]))),
                        )
                        .cast(),
                        plain_value(ctx, cg),
                        AssignOp::Assign,
                    )
                    .cast(),
                ),
            );
        } else {
            rt::object!(GenContext, nested = ctx.nested(true, false, is_async, false));
            nested.m().syntax.in_method = true;
            // Class bodies are strict code.
            nested.m().syntax.strict = nested.syntax.strict || in_class;
            let inner = CodeGen::new(nested);
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                t_2 = inner.body(
                    nested,
                    1i32.wrapping_add(r.small_count(DISPOSABLE_DECL_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
                )
            );
            body.assign_move(t_2);
        }
    }
    function(
        t,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
        is_async,
        false,
    )
}

/// A value with [Symbol.dispose] (or [Symbol.asyncDispose]). It is an object
/// literal, after Fuzzilli's DisposableGenerator and AsyncDisposableGenerator
/// (CodeGenerators.swift:3574, :3583). Or it is an instance of a class with
/// that method, after DisposableClassVariableGenerator (:843).
pub unsafe fn gen_disposable_value(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    is_async: bool,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = ctx.rng();
    let t = self::t(ctx);
    let symbol: string_view = if is_async { string_view::of(c"asyncDispose") } else { string_view::of(c"dispose") };
    let async_method = is_async && r.chance(DISPOSABLE_DECL_ASYNC_METHOD_CHANCE.p().call());
    let in_class = r.chance(DISPOSABLE_DECL_CLASS_CHANCE.p().call());
    let method = dispose_method(ctx, cg, async_method, in_class);
    if in_class {
        let cls = ctx.builder.fresh_name(string_view::of(c"D"));
        let member = class_method_expression(t, well_known_symbol(t, symbol), method, MethodKind::Method, false);
        member.m().computed = true;
        push(
            out,
            class_decl(
                t,
                cls,
                Ptr::null(),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[member.cast()]))).0),
            )
            .cast(),
        );
        ctx.declare(cls, js_type::CLASS, false);
        push(
            out,
            cg.declare(
                make(
                    t,
                    id(t, cls).cast(),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast(),
                js_type::OBJECT,
                if is_async { string_view::of(c"ad") } else { string_view::of(c"d") },
            ),
        );
        return true;
    }
    let value = object(
        t,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[computed_method(
                t,
                well_known_symbol(t, symbol),
                method,
            )
            .cast()])))
            .0,
        ),
    )
    .cast::<Expression>();
    push(
        out,
        cg.declare(value, js_type::OBJECT, if is_async { string_view::of(c"ad") } else { string_view::of(c"d") }),
    );
    true
}

pub unsafe fn gen_disposable_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    gen_disposable_value(ctx, cg, out, false)
}

pub unsafe fn gen_disposable_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_disposable_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub unsafe fn gen_async_disposable_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    gen_disposable_value(ctx, cg, out, true)
}

pub unsafe fn gen_async_disposable_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_async_disposable_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- ResizableBufferDecl ----------------------------------------------------

pub static RESIZABLE_BUFFER_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_max_length() {
    RESIZABLE_BUFFER_MAX_LENGTH.p().construct(
        string_view::of(c"generators.ResizableBufferDecl.max_length"),
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        string_view::of(c"largest initial byte length of a resizable buffer"),
    );
}

pub static RESIZABLE_BUFFER_MAX_BYTE_LENGTH_LOG2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_max_byte_length_log2() {
    RESIZABLE_BUFFER_MAX_BYTE_LENGTH_LOG2.p().construct(
        string_view::of(c"generators.ResizableBufferDecl.max_byte_length_log2"),
        32.0,
        0.0,
        52.0,
        string_view::of(
            c"log2 of the largest maxByteLength of a resizable buffer (Fuzzilli: randomSize(), at most 2^32)",
        ),
    );
}

pub static RESIZABLE_BUFFER_SHARED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_shared_chance() {
    RESIZABLE_BUFFER_SHARED_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBufferDecl.shared_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of a growable SharedArrayBuffer instead of a resizable ArrayBuffer"),
    );
}

pub static RESIZABLE_BUFFER_TRACKING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_tracking_chance() {
    RESIZABLE_BUFFER_TRACKING_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBufferDecl.tracking_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a view tracks the buffer length"),
    );
}

pub static RESIZABLE_BUFFER_FIXED_LENGTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_fixed_length_chance() {
    RESIZABLE_BUFFER_FIXED_LENGTH_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBufferDecl.fixed_length_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a view with an offset has a fixed length"),
    );
}

/// The parts of a new resizable buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferPlan {
    pub shared: bool,
    /// the initial byteLength
    pub length: isize,
    /// maxByteLength
    pub max_length: isize,
}

impl BufferPlan {
    #[inline]
    pub unsafe fn new() -> Self { Self { shared: false, length: 0, max_length: 0 } }
}

pub unsafe fn random_buffer_plan(ctx: Ptr<GenContext>) -> BufferPlan {
    let r = ctx.rng();
    let mut plan = BufferPlan::new();
    plan.shared = r.chance(RESIZABLE_BUFFER_SHARED_CHANCE.p().call());
    plan.length = random_size(r, ctx.env, RESIZABLE_BUFFER_MAX_LENGTH.p().as_int() as isize);
    // maxByteLength >= byteLength, with room to grow most of the time.
    let limit: isize = 1isize.wrapping_shl(RESIZABLE_BUFFER_MAX_BYTE_LENGTH_LOG2.p().as_int() as u32);
    plan.max_length = plan.length.wrapping_add(random_size(r, ctx.env, limit.wrapping_sub(plan.length).max(0)));
    plan
}

/// `new ArrayBuffer(n, {maxByteLength: m})`, or a SharedArrayBuffer.
pub unsafe fn new_resizable_buffer(t: Ptr<Tree>, plan: Ptr<BufferPlan>) -> Ptr<Expression> {
    make(
        t,
        id(t, if plan.shared { string_view::of(c"SharedArrayBuffer") } else { string_view::of(c"ArrayBuffer") }).cast(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                num(t, plan.length as f64).cast(),
                object(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                            t,
                            string_view::of(c"maxByteLength"),
                            num(t, plan.max_length as f64).cast(),
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast(),
            ])))
            .0,
        ),
    )
    .cast()
}

/// A view of a buffer of `byte_length` bytes: a typed array of `kind`, or a
/// DataView if `kind` is nullptr. It tracks the buffer length, or it has an
/// offset and maybe a fixed length. The offset and the length fit the
/// current byte length, so the constructor cannot throw. Sets *offset and
/// *length (-1 for a view that tracks the length) if they are not null.
pub unsafe fn new_view(
    ctx: Ptr<GenContext>,
    buffer: string_view,
    byte_length: isize,
    kind: Ptr<TypedArrayKind>,
    offset_out: Ptr<isize>,
    length_out: Ptr<isize>,
) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    let size = if !kind.is_null() { kind.element_size } else { 1i32 } as isize;
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::from_initializer_list(initializer_list::of(&[id(t, buffer).cast()]))
    );
    let mut offset: isize = 0;
    let mut length: isize = -1;
    if !r.chance(RESIZABLE_BUFFER_TRACKING_CHANCE.p().call()) {
        offset = size.wrapping_mul(r.range(0, rt::div(byte_length, size)));
        args.push_back_move(num(t, offset as f64).cast());
        if r.chance(RESIZABLE_BUFFER_FIXED_LENGTH_CHANCE.p().call()) {
            length = r.range(0, rt::div(byte_length.wrapping_sub(offset), size));
            args.push_back_move(num(t, length as f64).cast());
        }
    }
    if !offset_out.is_null() {
        *offset_out.m() = offset;
    }
    if !length_out.is_null() {
        *length_out.m() = length;
    }
    make(
        t,
        id(t, string_view::from_value(if !kind.is_null() { kind.name } else { c"DataView".p() })).cast(),
        Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
    )
    .cast()
}

/// A resizable ArrayBuffer or a growable SharedArrayBuffer with a typed
/// array view, after Fuzzilli's ResizableArrayBufferGenerator and
/// GrowableSharedArrayBufferGenerator (CodeGenerators.swift:3459, :3481).
pub unsafe fn gen_resizable_buffer_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let t = self::t(ctx);
    let plan = random_buffer_plan(ctx);
    let buffer = new_resizable_buffer(t, plan.p());
    push(
        out,
        cg.declare(
            buffer,
            Builder::guess_type(buffer),
            if plan.shared { string_view::of(c"gsab") } else { string_view::of(c"rab") },
        ),
    );
    let name = last_declared(ctx);
    let view = new_view(ctx, name, plan.length, random_typed_array_kind(ctx), Ptr::null(), Ptr::null());
    push(out, cg.declare(view, js_type::TYPED_ARRAY, string_view::of(c"ta")));
    true
}

pub unsafe fn gen_resizable_buffer_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_resizable_buffer_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- special values (SpecialValueDecl, CodeGen::Value) ----------------------

pub static SPECIAL_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_special_value_chance() {
    SPECIAL_VALUE_CHANCE.p().construct(string_view::of(c"codegen.value.special_chance"), 0.004, 0.0, 1.0, string_view::of(c"probability that CodeGen::Value() of a number, a string or an unknown type is a native call that makes a special value"));
}

pub static SPECIAL_VALUE_SLICE_MAX_OFFSET: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_special_value_slice_max_offset() {
    SPECIAL_VALUE_SLICE_MAX_OFFSET.p().construct(
        string_view::of(c"generators.SpecialValueDecl.slice_max_offset"),
        5.0,
        1.0,
        12.0,
        string_view::of(c"largest offset of %ConstructSlicedString (Fuzzilli: 1-5)"),
    );
}

/// A string long enough for the string shape natives: they return
/// undefined for short strings. One-byte and two-byte, as in Fuzzilli.
pub unsafe fn long_string(ctx: Ptr<GenContext>) -> Ptr<Expression> {
    str_(
        t(ctx),
        if ctx.rng().coin() {
            string_view::of(c"Long enough 1-byte string")
        } else {
            string_view::of(c"Long enoµgh 2-byte string")
        },
    )
    .cast()
}

/// A string operand for %ConstructConsString and its relatives.
pub unsafe fn string_operand(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    if ctx.rng().coin() {
        let id = variable_of_types(ctx, initializer_list::of(&[js_type::STRING]));
        if !id.is_null() {
            return id.cast();
        }
    }
    if ctx.rng().coin() { long_string(ctx) } else { cg.string() }
}

/// A number made by a native: the hole NaN, the undefined NaN, or a heap
/// number that could be a Smi (V8CommonProfile.swift:308-321).
pub unsafe fn special_number(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let t = self::t(ctx);
    match ctx.rng().index(3) {
        0 => native(
            t,
            string_view::of(c"GetHoleNaN"),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast(),
        1 => native(
            t,
            string_view::of(c"GetUndefinedNaN"),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast(),
        _ => {
            let mut value = variable_of_types(ctx, initializer_list::of(&[js_type::NUMBER])).cast::<Expression>();
            if value.is_null() {
                value = if ctx.rng().coin() { cg.integer() } else { cg.number() };
            }
            native(
                t,
                string_view::of(c"AllocateHeapNumberWithValue"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[value]))).0),
            )
            .cast()
        }
    }
}

/// A string of a special shape: cons, sliced, internalized or thin, after
/// Fuzzilli's StringShapeGenerator (V8CommonProfile.swift:323).
pub unsafe fn special_string(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let t = self::t(ctx);
    match ctx.rng().index(4) {
        0 => native(
            t,
            string_view::of(c"ConstructConsString"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    string_operand(ctx, cg),
                    long_string(ctx),
                ])))
                .0,
            ),
        )
        .cast(),
        1 => native(
            t,
            string_view::of(c"ConstructSlicedString"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    long_string(ctx),
                    num(t, ctx.rng().range(1, SPECIAL_VALUE_SLICE_MAX_OFFSET.p().as_int() as isize) as f64).cast(),
                ])))
                .0,
            ),
        )
        .cast(),
        2 => native(
            t,
            string_view::of(c"ConstructInternalizedString"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[string_operand(ctx, cg)]))).0),
        )
        .cast(),
        _ => native(
            t,
            string_view::of(c"ConstructThinString"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[long_string(ctx)]))).0),
        )
        .cast(),
    }
}

/// A Wasm GC object (V8CommonProfile.swift:290-296). It is opaque: loads
/// give undefined, and stores and conversions throw.
pub unsafe fn special_object(ctx: Ptr<GenContext>) -> Ptr<Expression> {
    native(
        t(ctx),
        if ctx.rng().coin() { string_view::of(c"WasmStruct") } else { string_view::of(c"WasmArray") },
        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
    )
    .cast()
}

pub static SPECIAL_VALUE_DECL_OBJECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_special_value_decl_object_chance() {
    SPECIAL_VALUE_DECL_OBJECT_CHANCE.p().construct(
        string_view::of(c"generators.SpecialValueDecl.object_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that SpecialValueDecl makes a Wasm struct or array"),
    );
}

pub static SPECIAL_VALUE_DECL_STRING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_special_value_decl_string_chance() {
    SPECIAL_VALUE_DECL_STRING_CHANCE.p().construct(
        string_view::of(c"generators.SpecialValueDecl.string_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that a special value that is not an object is a string rather than a number"),
    );
}

/// `let v = %native(...)` of a special value. These natives cannot throw
/// with --fuzzing.
pub unsafe fn gen_special_value_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = ctx.rng();
    if r.chance(SPECIAL_VALUE_DECL_OBJECT_CHANCE.p().call()) {
        // Unknown type: generators that store into objects must not pick it.
        push(out, cg.declare(special_object(ctx), js_type::UNKNOWN, string_view::of(c"w")));
    } else if r.chance(SPECIAL_VALUE_DECL_STRING_CHANCE.p().call()) {
        push(out, cg.declare(special_string(ctx, cg), js_type::STRING, string_view::of(c"s")));
    } else {
        push(out, cg.declare(special_number(ctx, cg), js_type::NUMBER, string_view::of(c"v")));
    }
    true
}

pub unsafe fn gen_special_value_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_special_value_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

/// For CodeGen::Value(). With a small probability, it returns a call of a
/// native that makes a special value of `type`. Examples are a hole NaN, a
/// thin string and a Wasm struct. In all other cases, it returns nullptr.
pub unsafe fn maybe_special_value(cg: Ptr<CodeGen>, type_: JsType) -> Ptr<Expression> {
    let ctx = cg.ctx();
    if type_ != js_type::NUMBER && type_ != js_type::STRING && type_ != js_type::UNKNOWN {
        return Ptr::null();
    }
    if !ctx.rng().chance(SPECIAL_VALUE_CHANCE.p().call()) {
        return Ptr::null();
    }
    match type_ {
        js_type::NUMBER => special_number(ctx, cg),
        js_type::STRING => special_string(ctx, cg),
        _ => match ctx.rng().index(3) {
            0 => special_number(ctx, cg),
            1 => special_string(ctx, cg),
            _ => {
                // Opaque objects make conversions throw: not in code that must
                // not throw.
                if ctx.cannot_throw { special_number(ctx, cg) } else { special_object(ctx) }
            }
        },
    }
}

// --- ResizableBuffer --------------------------------------------------------

pub static RESIZABLE_BUFFER_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_reuse_chance() {
    RESIZABLE_BUFFER_REUSE_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBuffer.reuse_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability to act on a visible resizable buffer instead of a new one"),
    );
}

pub static RESIZABLE_BUFFER_MAX_VIEWS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_max_views() {
    RESIZABLE_BUFFER_MAX_VIEWS.p().construct(
        string_view::of(c"generators.ResizableBuffer.max_views"),
        3.0,
        1.0,
        8.0,
        string_view::of(c"most views of the buffer"),
    );
}

pub static RESIZABLE_BUFFER_DATA_VIEW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_data_view_chance() {
    RESIZABLE_BUFFER_DATA_VIEW_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBuffer.data_view_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a view is a DataView"),
    );
}

pub static RESIZABLE_BUFFER_MIN_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_min_ops() {
    RESIZABLE_BUFFER_MIN_OPS.p().construct(
        string_view::of(c"generators.ResizableBuffer.min_ops"),
        2.0,
        1.0,
        32.0,
        string_view::of(c"fewest operations on the views and the buffer"),
    );
}

pub static RESIZABLE_BUFFER_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_max_ops() {
    RESIZABLE_BUFFER_MAX_OPS.p().construct(
        string_view::of(c"generators.ResizableBuffer.max_ops"),
        6.0,
        1.0,
        32.0,
        string_view::of(c"most operations on the views and the buffer"),
    );
}

pub static RESIZABLE_BUFFER_RESIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_resize_chance() {
    RESIZABLE_BUFFER_RESIZE_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBuffer.resize_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that an operation resizes or grows the buffer"),
    );
}

pub static RESIZABLE_BUFFER_BUILTIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_builtin_chance() {
    RESIZABLE_BUFFER_BUILTIN_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBuffer.builtin_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that an operation calls a TypedArray builtin"),
    );
}

pub static RESIZABLE_BUFFER_JIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_jit_chance() {
    RESIZABLE_BUFFER_JIT_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBuffer.jit_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(
            c"probability that the element accesses are in a function that is optimized, then called after a resize",
        ),
    );
}

pub static RESIZABLE_BUFFER_EDGE_INDEX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_edge_index_chance() {
    RESIZABLE_BUFFER_EDGE_INDEX_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBuffer.edge_index_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that an element access uses length - 1 or length instead of an index inside the view",
        ),
    );
}

pub static RESIZABLE_BUFFER_LITTLE_ENDIAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_little_endian_chance() {
    RESIZABLE_BUFFER_LITTLE_ENDIAN_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBuffer.little_endian_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a DataView access passes littleEndian"),
    );
}

/// A view that the generator made, and what it knows about it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ViewInfo {
    pub name: string_view,
    /// nullptr for a DataView
    pub kind: Ptr<TypedArrayKind>,
    pub offset: isize,
    /// elements (bytes of a DataView), -1 if it tracks
    pub length: isize,
}

impl ViewInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { name: string_view::new(), kind: Ptr::null(), offset: 0, length: -1 } }
}

pub unsafe fn element_size(view: Ptr<ViewInfo>) -> isize {
    (if !view.kind.is_null() { view.kind.element_size } else { 1i32 }) as isize
}

/// True if the view is inside a buffer of `byte_length` bytes. Methods of a
/// view that is out of bounds throw a type_error.
pub unsafe fn in_bounds(view: Ptr<ViewInfo>, byte_length: isize) -> bool {
    if view.offset > byte_length {
        return false;
    }
    view.length < 0 || view.offset.wrapping_add(view.length.wrapping_mul(element_size(view))) <= byte_length
}

/// The current number of elements (or bytes of a DataView) of the view.
pub unsafe fn current_length(view: Ptr<ViewInfo>, byte_length: isize) -> isize {
    if !in_bounds(view, byte_length) {
        return 0;
    }
    if view.length >= 0 {
        return view.length;
    }
    rt::div(byte_length.wrapping_sub(view.offset), element_size(view))
}

/// A value for an element of `view`: a BigInt for the BigInt arrays. Never
/// a symbol or an object, so the conversion of the value cannot throw.
pub unsafe fn element_value(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>, view: Ptr<ViewInfo>) -> Ptr<Expression> {
    let bigint = !view.kind.is_null() && view.kind.bigint;
    if ctx.rng().coin() {
        let id = variable_of_types(
            ctx,
            initializer_list::<u8>::of(&[if bigint { js_type::BIGINT } else { js_type::NUMBER }]),
        );
        if !id.is_null() {
            return id.cast();
        }
    }
    if bigint { cg.bigint() } else { cg.number() }
}

/// An index of `view`: inside the view, `length - 1` or `length`.
pub unsafe fn element_index(ctx: Ptr<GenContext>, view: Ptr<ViewInfo>, current: isize) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    if r.chance(RESIZABLE_BUFFER_EDGE_INDEX_CHANCE.p().call()) {
        let length = member(t, id(t, view.name).cast(), string_view::of(c"length")).cast::<Expression>();
        return if r.coin() { binary(t, BinaryOp::Sub, length, num(t, 1.0).cast()).cast() } else { length };
    }
    num(t, r.range(0, current.wrapping_sub(1).max(0)) as f64).cast()
}

/// The element types of the DataView get and set methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewType {
    pub name: Ptr<i8>,
    pub size: i32,
    pub bigint: bool,
}

pub static DATA_VIEW_TYPES: rt::Const<[DataViewType; 11]> = rt::Const::new([
    DataViewType { name: Ptr::new(c"Int8".as_ptr()), size: 1, bigint: false },
    DataViewType { name: Ptr::new(c"Uint8".as_ptr()), size: 1, bigint: false },
    DataViewType { name: Ptr::new(c"Int16".as_ptr()), size: 2, bigint: false },
    DataViewType { name: Ptr::new(c"Uint16".as_ptr()), size: 2, bigint: false },
    DataViewType { name: Ptr::new(c"Float16".as_ptr()), size: 2, bigint: false },
    DataViewType { name: Ptr::new(c"Int32".as_ptr()), size: 4, bigint: false },
    DataViewType { name: Ptr::new(c"Uint32".as_ptr()), size: 4, bigint: false },
    DataViewType { name: Ptr::new(c"Float32".as_ptr()), size: 4, bigint: false },
    DataViewType { name: Ptr::new(c"Float64".as_ptr()), size: 8, bigint: false },
    DataViewType { name: Ptr::new(c"BigInt64".as_ptr()), size: 8, bigint: true },
    DataViewType { name: Ptr::new(c"BigUint64".as_ptr()), size: 8, bigint: true },
]);

/// The state of the buffer that ResizableBuffer acts on.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferState {
    pub name: string_view,
    pub shared: bool,
    /// the current byteLength, -1 if not known
    pub length: isize,
    pub max_length: isize,
}

impl BufferState {
    #[inline]
    pub unsafe fn new() -> Self { Self { name: string_view::new(), shared: false, length: -1, max_length: -1 } }
}

/// Appends `statements`, in `try { ... } catch (e) {}` if `guard`.
pub unsafe fn push_maybe_guarded(
    ctx: Ptr<GenContext>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    statements: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    guard: bool,
) {
    if !guard {
        for s in rt::values(statements.begin_mut().__i, statements.end_mut().__i) {
            push(out, s);
        }
        return;
    }
    push(
        out,
        try_(
            t(ctx),
            Ptr::to(&mut rt::scoped(vector::new_move(statements)).0),
            ctx.builder.fresh_name(string_view::of(c"e")),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
            Ptr::null(),
        )
        .cast(),
    );
}

/// `buffer.resize(n)`, or `buffer.grow(n)` for a SharedArrayBuffer. If the
/// state is known, n is a length that the buffer accepts: shrink or grow
/// within maxByteLength, and only grow a SharedArrayBuffer. Fuzzilli:
/// ResizableBufferResizeGenerator and GrowableSharedBufferGrowGenerator
/// (CodeGenerators.swift:3637, :3653).
pub unsafe fn resize_op(
    ctx: Ptr<GenContext>,
    buffer: Ptr<BufferState>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    let t = self::t(ctx);
    let known = buffer.length >= 0;
    let length: isize = if known {
        // At most max_length bytes more: a huge length is slow to fill.
        let low: isize = if buffer.shared { buffer.length } else { 0 };
        r.range(
            low,
            buffer.max_length.min(buffer.length.wrapping_add(RESIZABLE_BUFFER_MAX_LENGTH.p().as_int() as isize)),
        )
    } else {
        random_size(r, ctx.env, RESIZABLE_BUFFER_MAX_LENGTH.p().as_int() as isize)
    };
    let call = call_method(
        t,
        id(t, buffer.name).cast(),
        if buffer.shared { string_view::of(c"grow") } else { string_view::of(c"resize") },
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[num(t, length as f64).cast()]))).0,
        ),
    )
    .cast::<Expression>();
    push_maybe_guarded(
        ctx,
        out,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[expr_stmt(t, call).cast()]))).0),
        !known,
    );
    buffer.m().length = if known { length } else { -1 };
}

/// `x = ta[i]` or `ta[i] = v`. Element accesses do not throw, also out of
/// bounds.
pub unsafe fn element_op(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    view: Ptr<ViewInfo>,
    buffer: Ptr<BufferState>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let t = self::t(ctx);
    let current: isize = if buffer.length >= 0 { current_length(view, buffer.length) } else { 0 };
    let element = index(t, id(t, view.name).cast(), element_index(ctx, view, current)).cast::<Expression>();
    if ctx.rng().coin() {
        push(
            out,
            cg.declare(
                element,
                if view.kind.bigint { js_type::UNKNOWN } else { js_type::NUMBER },
                string_view::of(c"v"),
            ),
        );
    } else {
        push(out, cg.stmt(assign(t, element, element_value(ctx, cg, view), AssignOp::Assign).cast()));
    }
}

/// `dv.getInt16(offset, le)` or `dv.setFloat64(offset, v, le)` with an
/// offset of the right type. Unguarded if the access is in bounds.
pub unsafe fn data_view_op(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    view: Ptr<ViewInfo>,
    buffer: Ptr<BufferState>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    let t = self::t(ctx);
    let type_ = DATA_VIEW_TYPES.p().cast::<DataViewType>().add(r.index(rt::len(DATA_VIEW_TYPES.p())));
    let current: isize = if buffer.length >= 0 { current_length(view, buffer.length) } else { -1 };
    let in_bounds = current >= type_.size as isize;
    let offset: Ptr<Expression> = if in_bounds && !r.chance(RESIZABLE_BUFFER_EDGE_INDEX_CHANCE.p().call()) {
        num(t, r.range(0, current.wrapping_sub(type_.size as isize)) as f64).cast()
    } else {
        // The last element, or one byte past it.
        binary(
            t,
            BinaryOp::Sub,
            member(t, id(t, view.name).cast(), string_view::of(c"byteLength")).cast(),
            num(t, type_.size.wrapping_sub(if r.coin() { 0 } else { 1 }) as f64).cast(),
        )
        .cast()
    };
    let guard = !in_bounds || !offset.is::<{ NumericLiteral::KIND as u8 }>();
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::from_initializer_list(initializer_list::of(&[offset]))
    );
    let is_set = r.coin();
    if is_set {
        args.push_back_move(if type_.bigint { cg.bigint() } else { cg.number() });
    }
    if r.chance(RESIZABLE_BUFFER_LITTLE_ENDIAN_CHANCE.p().call()) {
        args.push_back_move(cg.boolean());
    }
    let call: Ptr<Expression> = {
        let a = id(t, view.name).cast::<Expression>();
        rt::scoped!(
            string,
            t_2 = string::with_value(
                (if is_set { Ptr::new(rt::literal(b"set\0")) } else { Ptr::new(rt::literal(b"get\0")) }).cast(),
                rt::zeroed!(allocator<i8>)
            )
        );
        rt::object!(string, t_4 = add_string(t_2.p(), type_.name));
        let a_2 = t_4.to_basic_string_view();
        rt::scoped!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_3 = vector::new_copy(args.p()));
        call_method(t, a, a_2, t_3.p()).cast()
    };
    if is_set {
        push_maybe_guarded(
            ctx,
            out,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[expr_stmt(t, call).cast()]))).0,
            ),
            guard,
        );
    } else if guard {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            range = cg.declare_guarded(call, js_type::UNKNOWN, string_view::of(c"v"))
        );
        for s in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            push(out, s);
        }
    } else {
        push(out, cg.declare(call, js_type::UNKNOWN, string_view::of(c"v")));
    }
}

/// A TypedArray builtin on `view`. It throws for a view that is out of
/// bounds, and set() and with() also throw for some indices and lengths:
/// these calls are guarded.
pub unsafe fn builtin_op(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    view: Ptr<ViewInfo>,
    buffer: Ptr<BufferState>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    let t = self::t(ctx);
    let in_bounds = buffer.length >= 0 && self::in_bounds(view, buffer.length);
    let v = id(t, view.name);
    let method = string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
        c"fill".p(),
        c"set".p(),
        c"subarray".p(),
        c"slice".p(),
        c"indexOf".p(),
        c"includes".p(),
        c"at".p(),
        c"copyWithin".p(),
        c"sort".p(),
        c"reverse".p(),
        c"join".p(),
        c"toReversed".p(),
        c"with".p(),
        c"lastIndexOf".p(),
        c"entries".p(),
    ])));
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    let mut guard = !in_bounds;
    if eq(method, string_view::of(c"fill"))
        || eq(method, string_view::of(c"indexOf"))
        || eq(method, string_view::of(c"includes"))
        || eq(method, string_view::of(c"lastIndexOf"))
    {
        args.push_back_move(element_value(ctx, cg, view));
    } else if eq(method, string_view::of(c"set")) {
        args.push_back_move(
            array(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[element_value(
                        ctx, cg, view,
                    )])))
                    .0,
                ),
            )
            .cast(),
        );
        guard = true;
    } else if eq(method, string_view::of(c"with")) {
        args.push_back_move(cg.integer());
        args.push_back_move(element_value(ctx, cg, view));
        guard = true;
    } else if eq(method, string_view::of(c"subarray"))
        || eq(method, string_view::of(c"slice"))
        || eq(method, string_view::of(c"copyWithin"))
    {
        args.push_back_move(cg.integer());
        args.push_back_move(cg.integer());
    } else if eq(method, string_view::of(c"at")) {
        args.push_back_move(num(t, -1.0).cast());
    }
    let mut call =
        call_method(t, v.cast(), method, Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0)).cast::<Expression>();
    if eq(method, string_view::of(c"entries")) {
        call = array(
            t,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[spread(t, call).cast()]))).0),
        )
        .cast(); // run the iterator
    }
    if guard {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            range = cg.declare_guarded(call, js_type::UNKNOWN, string_view::of(c"v"))
        );
        for s in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            push(out, s);
        }
    } else {
        push(out, cg.declare(call, js_type::UNKNOWN, string_view::of(c"v")));
    }
}

pub static RESIZABLE_BUFFER_JIT_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_jit_warmup_calls() {
    RESIZABLE_BUFFER_JIT_WARMUP_CALLS.p().construct(
        string_view::of(c"generators.ResizableBuffer.jit_warmup_calls"),
        2.0,
        1.0,
        16.0,
        string_view::of(c"calls of the access function before it is optimized"),
    );
}

pub static RESIZABLE_BUFFER_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_turbofan_chance() {
    RESIZABLE_BUFFER_TURBOFAN_CHANCE.p().construct(
        string_view::of(c"generators.ResizableBuffer.turbofan_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(
            c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall for the access function",
        ),
    );
}

/// A function that loads and stores elements of its view argument. It is
/// warmed up on `view`, optimized and called. Then the buffer gets a new
/// length, and the optimized code runs again.
pub unsafe fn jit_access(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    view: Ptr<ViewInfo>,
    buffer: Ptr<BufferState>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    let t = self::t(ctx);
    let fn_ = ctx.builder.fresh_name(string_view::of(c"f"));
    let v = ctx.builder.fresh_name(string_view::of(c"a"));
    let i = ctx.builder.fresh_name(string_view::of(c"a"));
    let x = ctx.builder.fresh_name(string_view::of(c"a"));
    let mut last =
        binary(t, BinaryOp::Sub, member(t, id(t, v).cast(), string_view::of(c"length")).cast(), num(t, 1.0).cast())
            .cast::<Expression>();
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if r.coin() {
        body.push_back_move(cg.stmt(
            assign(t, index(t, id(t, v).cast(), id(t, i).cast()).cast(), id(t, x).cast(), AssignOp::Assign).cast(),
        ));
    }
    if r.coin() {
        body.push_back_move(
            cg.stmt(assign(t, index(t, id(t, v).cast(), last).cast(), id(t, x).cast(), AssignOp::Assign).cast()),
        );
        last =
            binary(t, BinaryOp::Sub, member(t, id(t, v).cast(), string_view::of(c"length")).cast(), num(t, 1.0).cast())
                .cast();
    }
    body.push_back_move(
        return_(
            t,
            (if r.coin() { index(t, id(t, v).cast(), id(t, i).cast()) } else { index(t, id(t, v).cast(), last) })
                .cast(),
        )
        .cast(),
    );
    push(
        out,
        function_decl(
            t,
            fn_,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[v, i, x]))).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
            false,
            false,
        )
        .cast(),
    );
    ctx.declare(fn_, js_type::FUNCTION, false);
    let current: isize = if buffer.length >= 0 { current_length(view, buffer.length) } else { 0 };
    let call = move || {
        push(
            out,
            cg.stmt(
                ast_builder::call(
                    t,
                    id(t, fn_).cast(),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            id(t, view.name).cast(),
                            element_index(ctx, view, current),
                            element_value(ctx, cg, view),
                        ])))
                        .0,
                    ),
                )
                .cast(),
            ),
        );
    };
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_).cast()]))).0),
            )
            .cast(),
        ),
    );
    let mut k: i32 = 0;
    while k < RESIZABLE_BUFFER_JIT_WARMUP_CALLS.p().as_int() {
        call();
        k += 1;
    }
    push(
        out,
        cg.stmt(
            native(
                t,
                if r.chance(RESIZABLE_BUFFER_TURBOFAN_CHANCE.p().call()) {
                    string_view::of(c"OptimizeFunctionOnNextCall")
                } else {
                    string_view::of(c"OptimizeMaglevOnNextCall")
                },
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, fn_).cast()]))).0),
            )
            .cast(),
        ),
    );
    call();
    resize_op(ctx, buffer, out);
    call();
}

/// A resizable buffer (new, or visible) with 1-3 views of all typed array
/// kinds and DataView. Then element and DataView accesses, resizes, accesses
/// at the edges and TypedArray builtins (gap report, item 4). Fuzzilli acts
/// on such buffers with TypedArrayFromBufferGenerator,
/// DataViewFromBufferGenerator, TypedArrayLastIndexGenerator (:460-485) and
/// the resize generators (:3637, :3653).
pub unsafe fn gen_resizable_buffer(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let mut buffer = BufferState::new();
    let mut shared = false;
    let mut visible = string_view::new();
    if r.chance(RESIZABLE_BUFFER_REUSE_CHANCE.p().call()) {
        visible = visible_resizable_buffer(ctx, shared.p());
    }
    if !visible.empty() {
        buffer.name = visible;
        buffer.shared = shared;
    } else {
        let plan = random_buffer_plan(ctx);
        let init = new_resizable_buffer(t, plan.p());
        push(
            out,
            cg.declare(
                init,
                Builder::guess_type(init),
                if plan.shared { string_view::of(c"gsab") } else { string_view::of(c"rab") },
            ),
        );
        buffer.name = last_declared(ctx);
        buffer.shared = plan.shared;
        buffer.length = plan.length;
        buffer.max_length = plan.max_length;
    }
    rt::scoped!(vector<ViewInfo, allocator<ViewInfo>>, views = vector::<ViewInfo, allocator<ViewInfo>>::new());
    let count: i32 = 1i32.wrapping_add(r.small_count(RESIZABLE_BUFFER_MAX_VIEWS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..count {
        let mut view = ViewInfo::new();
        if !r.chance(RESIZABLE_BUFFER_DATA_VIEW_CHANCE.p().call()) {
            view.kind = random_typed_array_kind(ctx);
        }
        let init: Ptr<Expression> = if buffer.length >= 0 {
            new_view(ctx, buffer.name, buffer.length, view.kind, view.offset.p(), view.length.p())
        } else {
            // The length is not known: a view that tracks it is always valid.
            make(
                t,
                id(t, string_view::from_value(if !view.kind.is_null() { view.kind.name } else { c"DataView".p() }))
                    .cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[id(t, buffer.name).cast()])))
                        .0,
                ),
            )
            .cast()
        };
        push(
            out,
            cg.declare(
                init,
                Builder::guess_type(init),
                if !view.kind.is_null() { string_view::of(c"ta") } else { string_view::of(c"dv") },
            ),
        );
        view.name = last_declared(ctx);
        views.push_back_copy_3(view.p());
    }
    rt::scoped!(
        vector<Ptr<ViewInfo>, allocator<Ptr<ViewInfo>>>,
        typed = vector::<Ptr<ViewInfo>, allocator<Ptr<ViewInfo>>>::new()
    );
    for view in rt::each(views.begin_mut().__i, views.end_mut().__i) {
        if !view.kind.is_null() {
            typed.push_back_move(view);
        }
    }
    if !typed.empty() && r.chance(RESIZABLE_BUFFER_JIT_CHANCE.p().call()) {
        jit_access(ctx, cg, *r.pick_mut(typed.p()), buffer.p(), out);
    }
    let ops = r.range(
        RESIZABLE_BUFFER_MIN_OPS.p().as_int() as isize,
        RESIZABLE_BUFFER_MIN_OPS.p().as_int().max(RESIZABLE_BUFFER_MAX_OPS.p().as_int()) as isize,
    ) as i32;
    for _ in 0..ops {
        if r.chance(RESIZABLE_BUFFER_RESIZE_CHANCE.p().call()) {
            resize_op(ctx, buffer.p(), out);
            continue;
        }
        let mut view = r.pick_mut(views.p());
        if view.kind.is_null() {
            data_view_op(ctx, cg, view, buffer.p(), out);
        } else if r.chance(RESIZABLE_BUFFER_BUILTIN_CHANCE.p().call()) {
            builtin_op(ctx, cg, view, buffer.p(), out);
        } else {
            element_op(ctx, cg, view, buffer.p(), out);
        }
    }
    true
}

pub unsafe fn gen_resizable_buffer_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_resizable_buffer(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- using, for-of with using, DisposableStack ------------------------------

pub static USING_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_reuse_chance() {
    USING_REUSE_CHANCE.p().construct(
        string_view::of(c"generators.UsingDecl.reuse_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that `using` binds a visible disposable value when one exists"),
    );
}

pub static USING_NULLISH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_nullish_chance() {
    USING_NULLISH_CHANCE.p().construct(
        string_view::of(c"generators.UsingDecl.nullish_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that `using` binds null or undefined, which it accepts"),
    );
}

pub static USING_STACK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_stack_chance() {
    USING_STACK_CHANCE.p().construct(
        string_view::of(c"generators.UsingDecl.stack_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that `using` binds a new DisposableStack or AsyncDisposableStack"),
    );
}

pub static USING_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_max_statements() {
    USING_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.UsingDecl.max_statements"),
        2.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the block before the disposal"),
    );
}

pub static USING_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_guard_chance() {
    USING_GUARD_CHANCE.p().construct(string_view::of(c"generators.UsingDecl.guard_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that the block is in a try statement, so that an error of the dispose method does not end the program"));
}

/// A value for `using` (or `await using`): a visible disposable, a new one,
/// a new DisposableStack, null or undefined.
pub unsafe fn using_operand(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>, is_await: bool) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    if r.chance(USING_NULLISH_CHANCE.p().call()) {
        return cg.nullish();
    }
    if r.chance(USING_REUSE_CHANCE.p().call()) {
        rt::object!(vector<string_view, allocator<string_view>>, names = visible_disposables(ctx, is_await));
        if !names.empty() {
            return id(t, *r.pick_mut(names)).cast();
        }
    }
    if r.chance(USING_STACK_CHANCE.p().call()) {
        return make(
            t,
            id(
                t,
                if is_await && r.coin() {
                    string_view::of(c"AsyncDisposableStack")
                } else {
                    string_view::of(c"DisposableStack")
                },
            )
            .cast(),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast();
    }
    let async_symbol = is_await && r.coin();
    let method = dispose_method(ctx, cg, async_symbol && r.coin(), /* in_class= */ false);
    object(
        t,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[computed_method(
                t,
                well_known_symbol(
                    t,
                    if async_symbol { string_view::of(c"asyncDispose") } else { string_view::of(c"dispose") },
                ),
                method,
            )
            .cast()])))
            .0,
        ),
    )
    .cast()
}

/// `{ using x = <disposable>; ... }`: code with x visible, then the disposal
/// at the end of the block. After Fuzzilli's DisposableObjVariableGenerator
/// and its relatives (CodeGenerators.swift:825-852), which use real
/// disposables.
pub unsafe fn using_block(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    is_await: bool,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let init = using_operand(ctx, cg, is_await);
    let name = ctx.builder.fresh_name(if is_await {
        string_view::of(c"await_using_var")
    } else {
        string_view::of(c"using_var")
    });
    rt::object!(GenContext, inner = ctx.inner(false, false));
    inner.declare(name, js_type::OBJECT, /* is_constant= */ true);
    let icg = CodeGen::new(inner);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::from_initializer_list(initializer_list::of(&[declare(
            t,
            if is_await { VariableKind::AwaitUsing } else { VariableKind::Using },
            name,
            init
        )
        .cast()]))
    );
    {
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            range = icg
                .body(inner, 1i32.wrapping_add(r.small_count(USING_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)))
        );
        for s in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            body.push_back_copy(s);
        }
    }
    if r.chance(USING_GUARD_CHANCE.p().call()) {
        push(
            out,
            try_(
                t,
                Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                ctx.builder.fresh_name(string_view::of(c"e")),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                Ptr::null(),
            )
            .cast(),
        );
    } else {
        push(out, block(t, Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0)).cast());
    }
    true
}

pub static FOR_OF_USING_MAX_VALUES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_using_max_values() {
    FOR_OF_USING_MAX_VALUES.p().construct(
        string_view::of(c"generators.ForOfUsing.max_values"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most disposable values that the loop iterates over"),
    );
}

pub static FOR_OF_USING_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_using_generator_chance() {
    FOR_OF_USING_GENERATOR_CHANCE.p().construct(string_view::of(c"generators.ForOfUsing.generator_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that an async loop iterates over an async generator that yields the values instead of an array"));
}

pub static FOR_OF_USING_AWAIT_USING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_using_await_using_chance() {
    FOR_OF_USING_AWAIT_USING_CHANCE.p().construct(
        string_view::of(c"generators.ForOfUsing.await_using_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of `await using` in an async context"),
    );
}

/// `for (using x of [d1, d2])`, `for (await using x of ...)` and
/// `for await (using x of g())` over an async generator that yields
/// disposables. Fuzzilli: ForOfWithUsingLoopGenerator and its three
/// relatives (CodeGenerators.swift:2912-2948), DisposableArrayGenerator and
/// AsyncIterableDisposableGenerator (:3794-3821).
pub unsafe fn gen_for_of_using(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let in_async = ctx.syntax.in_async && !ctx.syntax.in_static_block;
    let await_using = in_async && r.chance(FOR_OF_USING_AWAIT_USING_CHANCE.p().call());
    let for_await = in_async && r.coin();
    let count: i32 = 1i32.wrapping_add(r.small_count(FOR_OF_USING_MAX_VALUES.p().as_int().wrapping_sub(1), 0.5));
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        values = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    for _ in 0..count {
        values.push_back_move(using_operand(ctx, cg, await_using || for_await));
    }
    let iterable: Ptr<Expression> = if for_await && r.chance(FOR_OF_USING_GENERATOR_CHANCE.p().call()) {
        let gen_ = ctx.builder.fresh_name(string_view::of(c"g"));
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        for value in rt::values(values.begin_mut().__i, values.end_mut().__i) {
            body.push_back_move(cg.stmt(yield_(t, value, false).cast()));
        }
        push(
            out,
            function_decl(
                t,
                gen_,
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                /* is_async= */ true,
                /* is_generator= */ true,
            )
            .cast(),
        );
        ctx.declare(gen_, js_type::FUNCTION, false);
        call(
            t,
            id(t, gen_).cast(),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast()
    } else {
        array(t, Ptr::to(&mut rt::scoped(vector::new_move(values.p())).0)).cast()
    };
    let name = ctx.builder.fresh_name(string_view::of(c"e"));
    rt::object!(GenContext, inner = ctx.inner(true, false));
    inner.declare(name, js_type::OBJECT, /* is_constant= */ true);
    let icg = CodeGen::new(inner);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body =
            icg.body(inner, 1i32.wrapping_add(r.small_count(USING_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5)))
    );
    let loop_ = for_of(
        t,
        if await_using { VariableKind::AwaitUsing } else { VariableKind::Using },
        name,
        iterable,
        block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast(),
        for_await,
    )
    .cast::<Statement>();
    if r.chance(USING_GUARD_CHANCE.p().call()) {
        push(
            out,
            try_(
                t,
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[loop_]))).0),
                ctx.builder.fresh_name(string_view::of(c"e")),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                Ptr::null(),
            )
            .cast(),
        );
    } else {
        push(out, loop_);
    }
    true
}

pub unsafe fn gen_for_of_using_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_for_of_using(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static DISPOSABLE_STACK_MIN_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_min_ops() {
    DISPOSABLE_STACK_MIN_OPS.p().construct(
        string_view::of(c"generators.DisposableStackOps.min_ops"),
        1.0,
        1.0,
        16.0,
        string_view::of(c"fewest use, adopt and defer calls"),
    );
}

pub static DISPOSABLE_STACK_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_max_ops() {
    DISPOSABLE_STACK_MAX_OPS.p().construct(
        string_view::of(c"generators.DisposableStackOps.max_ops"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most use, adopt and defer calls"),
    );
}

pub static DISPOSABLE_STACK_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_throw_chance() {
    DISPOSABLE_STACK_THROW_CHANCE.p().construct(
        string_view::of(c"generators.DisposableStackOps.throw_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a callback throws, so that the disposal makes SuppressedError chains"),
    );
}

pub static DISPOSABLE_STACK_GENERATED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_generated_chance() {
    DISPOSABLE_STACK_GENERATED_CHANCE.p().construct(
        string_view::of(c"generators.DisposableStackOps.generated_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that a callback that does not throw has a generated body"),
    );
}

pub static DISPOSABLE_STACK_MOVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_move_chance() {
    DISPOSABLE_STACK_MOVE_CHANCE.p().construct(
        string_view::of(c"generators.DisposableStackOps.move_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of move() before the disposal"),
    );
}

pub static DISPOSABLE_STACK_DISPOSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_dispose_chance() {
    DISPOSABLE_STACK_DISPOSE_CHANCE.p().construct(
        string_view::of(c"generators.DisposableStackOps.dispose_chance"),
        0.9,
        0.0,
        1.0,
        string_view::of(c"probability that the stack is disposed at the end"),
    );
}

/// A callback for adopt() or defer(): it throws, runs generated code, or
/// stores a value. Sets *may_throw if it can throw.
pub unsafe fn stack_callback(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    is_async: bool,
    params: i32,
    may_throw: Ptr<bool>,
) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::object!(GenContext, nested = ctx.nested(true, true, is_async, false));
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..params {
        names.push_back_move(ctx.builder.fresh_name(string_view::of(c"a")));
        nested.declare(*names.back_mut(), js_type::UNKNOWN, false);
    }
    let inner = CodeGen::new(nested);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if r.chance(DISPOSABLE_STACK_THROW_CHANCE.p().call()) {
        body.push_back_move(throw(t, plain_value(ctx, cg)).cast());
        *may_throw.m() = true;
    } else if r.chance(DISPOSABLE_STACK_GENERATED_CHANCE.p().call()) {
        {
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                t_2 = inner.body(
                    nested,
                    1i32.wrapping_add(r.small_count(DISPOSABLE_DECL_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
                )
            );
            body.assign_move(t_2);
        }
        *may_throw.m() = true;
    } else {
        let target = inner.mutable_variable(js_type::UNKNOWN);
        if !target.is_null() {
            body.push_back_move(inner.stmt(assign(t, target.cast(), plain_value(ctx, cg), AssignOp::Assign).cast()));
        }
    }
    arrow(
        t,
        Ptr::to(&mut rt::scoped(vector::new_move(names.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
        is_async,
    )
    .cast()
}

/// A DisposableStack (or an AsyncDisposableStack in async code) with use(),
/// adopt() and defer() calls, maybe move(), then dispose() or
/// disposeAsync(). Throwing callbacks make SuppressedError chains (gap
/// report, item 5).
pub unsafe fn gen_disposable_stack_ops(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let is_async = ctx.syntax.in_async && !ctx.syntax.in_static_block && r.coin();
    push(
        out,
        cg.declare(
            make(
                t,
                id(
                    t,
                    if is_async {
                        string_view::of(c"AsyncDisposableStack")
                    } else {
                        string_view::of(c"DisposableStack")
                    },
                )
                .cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
            js_type::OBJECT,
            string_view::of(c"st"),
        ),
    );
    let mut stack = last_declared(ctx);
    let mut may_throw = false;
    let ops = r.range(
        DISPOSABLE_STACK_MIN_OPS.p().as_int() as isize,
        DISPOSABLE_STACK_MIN_OPS.p().as_int().max(DISPOSABLE_STACK_MAX_OPS.p().as_int()) as isize,
    ) as i32;
    for _ in 0..ops {
        let call: Ptr<Expression>;
        match r.index(3) {
            0 => {
                // use() takes a disposable, null or undefined. It returns it.
                call = call_method(
                    t,
                    id(t, stack).cast(),
                    string_view::of(c"use"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[using_operand(
                            ctx, cg, is_async,
                        )])))
                        .0,
                    ),
                )
                .cast();
                may_throw = true; // the dispose method may throw
            }
            1 => {
                call = call_method(
                    t,
                    id(t, stack).cast(),
                    string_view::of(c"adopt"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            plain_value(ctx, cg),
                            stack_callback(ctx, cg, is_async, 1, may_throw.p()),
                        ])))
                        .0,
                    ),
                )
                .cast();
            }
            _ => {
                call = call_method(
                    t,
                    id(t, stack).cast(),
                    string_view::of(c"defer"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[stack_callback(
                            ctx,
                            cg,
                            is_async,
                            0,
                            may_throw.p(),
                        )])))
                        .0,
                    ),
                )
                .cast();
            }
        }
        push(out, cg.stmt(call));
    }
    if r.chance(DISPOSABLE_STACK_MOVE_CHANCE.p().call()) {
        push(
            out,
            cg.declare(
                call_method(
                    t,
                    id(t, stack).cast(),
                    string_view::of(c"move"),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast(),
                js_type::OBJECT,
                string_view::of(c"st"),
            ),
        );
        stack = last_declared(ctx);
    }
    if r.chance(DISPOSABLE_STACK_DISPOSE_CHANCE.p().call()) {
        let mut dispose = call_method(
            t,
            id(t, stack).cast(),
            if is_async { string_view::of(c"disposeAsync") } else { string_view::of(c"dispose") },
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast::<Expression>();
        if is_async {
            dispose = await_(t, dispose).cast();
        }
        if may_throw {
            // The error is a SuppressedError when several callbacks threw.
            let error = ctx.builder.fresh_name(string_view::of(c"e"));
            let suppressed = member(t, id(t, error).cast(), string_view::of(c"suppressed"));
            suppressed.m().optional = true; // the thrown value can be null
            push(
                out,
                try_(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.stmt(dispose)]))).0,
                    ),
                    error,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            cg.stmt(chain(t, suppressed.cast()).cast())
                        ])))
                        .0,
                    ),
                    Ptr::null(),
                )
                .cast(),
            );
        } else {
            push(out, cg.stmt(dispose));
        }
    }
    push(
        out,
        cg.declare(
            member(t, id(t, stack).cast(), string_view::of(c"disposed")).cast(),
            js_type::BOOLEAN,
            string_view::of(c"b"),
        ),
    );
    true
}

pub unsafe fn gen_disposable_stack_ops_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_disposable_stack_ops(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- GC and allocation natives ----------------------------------------------

/// The GC interval of %set_allocation_timeout is a process-wide setting. It
/// stays for all later programs of the d8 process (REPRL). A GC after every
/// few hundred allocations makes these programs very slow. Fuzzilli uses 0.1.
pub static ALLOCATION_TIMEOUT_INTERVAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_interval_chance() {
    ALLOCATION_TIMEOUT_INTERVAL_CHANCE.p().construct(
        string_view::of(c"generators.GcNative.allocation_interval_chance"),
        0.0,
        0.0,
        1.0,
        string_view::of(c"probability that %SetAllocationTimeout sets a GC interval instead of -1"),
    );
}

pub static ALLOCATION_TIMEOUT_MIN_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_min_interval() {
    ALLOCATION_TIMEOUT_MIN_INTERVAL.p().construct(
        string_view::of(c"generators.GcNative.allocation_min_interval"),
        1e02,
        1.0,
        1e05,
        string_view::of(c"smallest allocation interval of %SetAllocationTimeout"),
    );
}

pub static ALLOCATION_TIMEOUT_MAX_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_max_interval() {
    ALLOCATION_TIMEOUT_MAX_INTERVAL.p().construct(
        string_view::of(c"generators.GcNative.allocation_max_interval"),
        1e04,
        1.0,
        1e05,
        string_view::of(c"largest allocation interval of %SetAllocationTimeout"),
    );
}

pub static ALLOCATION_TIMEOUT_SMALL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_small_max() {
    ALLOCATION_TIMEOUT_SMALL_MAX.p().construct(
        string_view::of(c"generators.GcNative.allocation_small_timeout"),
        1e01,
        0.0,
        1e03,
        string_view::of(c"largest timeout of %SetAllocationTimeout half of the time"),
    );
}

pub static ALLOCATION_TIMEOUT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_max() {
    ALLOCATION_TIMEOUT_MAX.p().construct(
        string_view::of(c"generators.GcNative.allocation_max_timeout"),
        1e02,
        0.0,
        1e03,
        string_view::of(c"largest timeout of %SetAllocationTimeout"),
    );
}

/// %SetDispatchTableGCInterval(n) makes a full GC after every n new dispatch
/// handles. It is also a process-wide setting that stays for all later
/// programs of the d8 process. Fuzzilli uses 1-10, which makes these
/// programs very slow.
pub static DISPATCH_TABLE_GC_MIN_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dispatch_table_gc_min_interval() {
    DISPATCH_TABLE_GC_MIN_INTERVAL.p().construct(
        string_view::of(c"generators.GcNative.dispatch_table_min_interval"),
        1e02,
        1.0,
        1e05,
        string_view::of(c"smallest interval of %SetDispatchTableGCInterval"),
    );
}

pub static DISPATCH_TABLE_GC_MAX_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dispatch_table_gc_max_interval() {
    DISPATCH_TABLE_GC_MAX_INTERVAL.p().construct(
        string_view::of(c"generators.GcNative.dispatch_table_max_interval"),
        1e03,
        1.0,
        1e05,
        string_view::of(c"largest interval of %SetDispatchTableGCInterval"),
    );
}

pub static GC_NATIVE_IN_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_gc_native_in_function_chance() {
    GC_NATIVE_IN_FUNCTION_CHANCE.p().construct(
        string_view::of(c"generators.GcNative.in_function_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(
            c"probability that JitOptimize and LazyDeopt put a GC native into the function that they optimize",
        ),
    );
}

/// `%set_allocation_timeout(interval, timeout)` with Fuzzilli's shapes
/// (V8CommonProfile.swift:117): interval -1 most of the time, small timeouts.
pub unsafe fn allocation_timeout_arguments(
    ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    ctx: Ptr<GenContext>,
) {
    let r = ctx.rng();
    let t = self::t(ctx);
    let interval: isize = if r.chance(ALLOCATION_TIMEOUT_INTERVAL_CHANCE.p().call()) {
        r.range(
            ALLOCATION_TIMEOUT_MIN_INTERVAL.p().as_int() as isize,
            ALLOCATION_TIMEOUT_MIN_INTERVAL.p().as_int().max(ALLOCATION_TIMEOUT_MAX_INTERVAL.p().as_int()) as isize,
        )
    } else {
        -1
    };
    let timeout = r.range(
        0,
        if r.coin() { ALLOCATION_TIMEOUT_SMALL_MAX.p().as_int() } else { ALLOCATION_TIMEOUT_MAX.p().as_int() } as isize,
    );
    *ret.m() = vector::from_initializer_list(initializer_list::of(&[
        num(t, interval as f64).cast(),
        num(t, timeout as f64).cast(),
    ]));
}

/// One GC or allocation call (V8CommonProfile.swift:103-130):
/// %MajorGCForCompilerTesting(), %set_allocation_timeout(i, t),
/// %SetDispatchTableGCInterval(n) or gc({type, execution}). This V8 has no
/// %PretenureAllocationSite (V8CommonProfile.swift:302).
pub unsafe fn gc_native_call(ctx: Ptr<GenContext>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    match r.index(4) {
        0 => native(
            t,
            string_view::of(c"MajorGCForCompilerTesting"),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast(),
        1 => {
            let a = string_view::of(c"SetAllocationTimeout");
            rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = allocation_timeout_arguments(ctx));
            native(t, a, t_2).cast()
        }
        2 => native(
            t,
            string_view::of(c"SetDispatchTableGCInterval"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[num(
                    t,
                    r.range(
                        DISPATCH_TABLE_GC_MIN_INTERVAL.p().as_int() as isize,
                        DISPATCH_TABLE_GC_MIN_INTERVAL.p().as_int().max(DISPATCH_TABLE_GC_MAX_INTERVAL.p().as_int())
                            as isize,
                    ) as f64,
                )
                .cast()])))
                .0,
            ),
        )
        .cast(),
        _ => {
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                options = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
            );
            if r.coin() {
                options.push_back_move(
                    prop(
                        t,
                        string_view::of(c"type"),
                        str_(t, if r.coin() { string_view::of(c"major") } else { string_view::of(c"minor") }).cast(),
                    )
                    .cast(),
                );
            }
            if r.coin() {
                options.push_back_move(
                    prop(
                        t,
                        string_view::of(c"execution"),
                        str_(t, if r.coin() { string_view::of(c"sync") } else { string_view::of(c"async") }).cast(),
                    )
                    .cast(),
                );
            }
            call(
                t,
                id(t, string_view::of(c"gc")).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[object(
                        t,
                        Ptr::to(&mut rt::scoped(vector::new_move(options.p())).0),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast()
        }
    }
}

pub unsafe fn gen_gc_native(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    push(out, cg.stmt(gc_native_call(ctx)));
    true
}

pub unsafe fn gen_gc_native_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_gc_native(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

/// `%verify_type(v)` on a visible value, after Fuzzilli's
/// TurbofanVerifyTypeGenerator (V8CommonProfile.swift:232 at the comparison
/// commit). It checks the type that Turbofan inferred for v.
pub unsafe fn gen_verify_type(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let value = cg.variable(js_type::UNKNOWN);
    if value.is_null() {
        return false;
    }
    push(
        out,
        cg.stmt(
            native(
                t(ctx),
                string_view::of(c"VerifyType"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[value.cast()]))).0),
            )
            .cast(),
        ),
    );
    true
}

pub unsafe fn gen_verify_type_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_verify_type(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

/// For the NativeCall generator: the arguments of the natives that need a
/// fixed argument shape (a long string and an integer offset for
/// %ConstructSlicedString). Returns false for the other natives.
pub unsafe fn native_arguments_for(
    cg: Ptr<CodeGen>,
    name: string_view,
    args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> bool {
    let ctx = cg.ctx();
    let t = self::t(ctx);
    if eq(name, string_view::of(c"ConstructConsString")) {
        args.assign_initializer_list(initializer_list::of(&[string_operand(ctx, cg), long_string(ctx)]));
    } else if eq(name, string_view::of(c"ConstructSlicedString")) {
        // An integer offset into a string that is long enough to slice.
        args.assign_initializer_list(initializer_list::of(&[
            long_string(ctx),
            num(t, ctx.rng().range(1, SPECIAL_VALUE_SLICE_MAX_OFFSET.p().as_int() as isize) as f64).cast(),
        ]));
    } else if eq(name, string_view::of(c"ConstructThinString")) {
        args.assign_initializer_list(initializer_list::of(&[long_string(ctx)]));
    } else if eq(name, string_view::of(c"ConstructInternalizedString"))
        || eq(name, string_view::of(c"InternalizeString"))
        || eq(name, string_view::of(c"FlattenString"))
    {
        args.assign_initializer_list(initializer_list::of(&[string_operand(ctx, cg)]));
    } else if eq(name, string_view::of(c"AllocateHeapNumberWithValue")) {
        let value = variable_of_types(ctx, initializer_list::of(&[js_type::NUMBER])).cast::<Expression>();
        args.assign_initializer_list(initializer_list::<Ptr<Expression>>::of(&[if !value.is_null() {
            value
        } else {
            cg.number()
        }]));
    } else if eq(name, string_view::of(c"SetAllocationTimeout")) {
        rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = allocation_timeout_arguments(ctx));
        args.assign_move(t_2);
    } else if eq(name, string_view::of(c"SetDispatchTableGCInterval")) {
        args.assign_initializer_list(initializer_list::of(&[num(
            t,
            ctx.rng().range(
                DISPATCH_TABLE_GC_MIN_INTERVAL.p().as_int() as isize,
                DISPATCH_TABLE_GC_MIN_INTERVAL.p().as_int().max(DISPATCH_TABLE_GC_MAX_INTERVAL.p().as_int()) as isize,
            ) as f64,
        )
        .cast()]));
    } else {
        return false;
    }
    true
}

/// For JitOptimize and LazyDeopt: sometimes inserts a GC or allocation
/// native at a random position of the body of the function to optimize.
pub unsafe fn maybe_insert_gc_native(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    if !ctx.rng().chance(GC_NATIVE_IN_FUNCTION_CHANCE.p().call()) {
        return;
    }
    // Before a final return, so that the call runs.
    let mut end = body.size();
    if end > 0 && (*body.back_mut()).is::<{ ReturnStatement::KIND as u8 }>() {
        end -= 1;
    }
    body.insert(
        __wrap_iter::from_ptr(body.begin_mut().add(ctx.rng().index(end.wrapping_add(1)) as isize)),
        Ptr::to(&mut cg.stmt(gc_native_call(ctx))),
    );
}

/// The body of the UsingDecl and AwaitUsingDecl generators. It is a block
/// with a `using` (or `await using`) declaration and generated code. The
/// value is a disposable value, null or undefined.
pub unsafe fn gen_using_block(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    is_await: bool,
) -> bool {
    using_block(ctx, cg, out, is_await)
}

/// The value declarations of values_generators.cc that cannot throw. The
/// Prefix mutator uses them in addition to its own list.
pub unsafe fn cannot_throw_value_generators() -> Ptr<vector<string, allocator<string>>> {
    if CANNOT_THROW_VALUE_GENERATORS_NAMES_GUARD.begin() {
        *CANNOT_THROW_VALUE_GENERATORS_NAMES.p().m() = {
            rt::temp!(t, [string; 7]);
            rt::new_at(
                rt::operator_new(size_of::<vector<string, allocator<string>>>())
                    .cast::<vector<string, allocator<string>>>(),
                vector::from_initializer_list_initializer_list(initializer_list::<string>::of(
                    ({
                        let a = t.p().cast::<string>();
                        *a.m() = string::with_value(c"BuiltinInstanceDecl".p(), rt::zeroed!(allocator<i8>));
                        *a.add(1).m() = string::with_value(c"ConstructorFunctionDecl".p(), rt::zeroed!(allocator<i8>));
                        *a.add(2).m() = string::with_value(c"IterableDecl".p(), rt::zeroed!(allocator<i8>));
                        *a.add(3).m() = string::with_value(c"DisposableDecl".p(), rt::zeroed!(allocator<i8>));
                        *a.add(4).m() = string::with_value(c"AsyncDisposableDecl".p(), rt::zeroed!(allocator<i8>));
                        *a.add(5).m() = string::with_value(c"ResizableBufferDecl".p(), rt::zeroed!(allocator<i8>));
                        *a.add(6).m() = string::with_value(c"SpecialValueDecl".p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    })
                    .raw(),
                )),
            )
        };
        CANNOT_THROW_VALUE_GENERATORS_NAMES_GUARD.end();
    }
    *CANNOT_THROW_VALUE_GENERATORS_NAMES.p()
}

pub static CANNOT_THROW_VALUE_GENERATORS_NAMES: rt::Global<Ptr<vector<string, allocator<string>>>> =
    rt::Global::zeroed();

pub static CANNOT_THROW_VALUE_GENERATORS_NAMES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Registers the generators of values_generators.cc.
pub unsafe fn add_value_generators(add: Ptr<functional::function>) {
    // Value declarations that cannot throw (Fuzzilli's useInPrefix
    // generators). The Prefix mutator uses them too.
    add.call(
        c"BuiltinInstanceDecl".p(),
        c"let o = new Map() / new WeakSet() / new Array(n) / Promise.resolve(v) / new TypeError(m)".p(),
        2.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_builtin_instance_decl_plain),
    );
    add.call(
        c"ConstructorFunctionDecl".p(),
        c"function C(a) { this.x = a; ... } and 1-4 new C(...)".p(),
        2.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_constructor_function_decl_plain),
    );
    add.call(
        c"IterableDecl".p(),
        c"let it = { [Symbol.iterator]() {...} }".p(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_iterable_decl_plain),
    );
    add.call(
        c"DisposableDecl".p(),
        c"let d = { [Symbol.dispose]() {...} } or a class instance".p(),
        1.0,
        GenRequirement::Recursive as u32,
        Some(gen_disposable_decl_plain),
    );
    add.call(
        c"AsyncDisposableDecl".p(),
        c"let ad = { [Symbol.asyncDispose]() {...} } or a class instance".p(),
        1.0,
        GenRequirement::Recursive as u32,
        Some(gen_async_disposable_decl_plain),
    );
    add.call(
        c"ResizableBufferDecl".p(),
        c"let rab = new ArrayBuffer(n, {maxByteLength: m}) (or a growable SharedArrayBuffer) and a view".p(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_resizable_buffer_decl_plain),
    );
    // Operations on the new kinds of values.
    add.call(c"ResizableBuffer".p(), c"resizable or growable buffer with typed array and DataView views, accesses at the edges, resize/grow, builtins, sometimes optimized".p(), 1.0, GenRequirement::NoRequirement as u32, Some(gen_resizable_buffer_plain));
    add.call(
        c"ForOfUsing".p(),
        c"for (using x of [d, ...]) / for (await using ...) / for await (using x of asyncGen())".p(),
        1.0,
        GenRequirement::Recursive as u32,
        Some(gen_for_of_using_plain),
    );
    add.call(
        c"DisposableStackOps".p(),
        c"new DisposableStack(): use/adopt/defer, move, dispose (or the async variant)".p(),
        1.0,
        GenRequirement::Recursive as u32,
        Some(gen_disposable_stack_ops_plain),
    );
    add.call(c"GcNative".p(), c"%MajorGCForCompilerTesting() / %SetAllocationTimeout(i, t) / %SetDispatchTableGCInterval(n) / gc({type, execution})".p(), 0.5, GenRequirement::NoRequirement as u32, Some(gen_gc_native_plain));
    add.call(
        c"VerifyType".p(),
        c"%VerifyType(v)".p(),
        0.3,
        GenRequirement::NoRequirement as u32,
        Some(gen_verify_type_plain),
    );
    add.call(
        c"SpecialValueDecl".p(),
        c"let v = %GetHoleNaN() / %ConstructThinString(s) / %WasmStruct() ...".p(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_special_value_decl_plain),
    );
}
