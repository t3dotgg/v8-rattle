// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/values_generators.cc

use crate::experimental::redline::copies::lib::functional;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, assign, await_, binary, block, bool_, call, call_method, chain, class_decl, class_method_expression,
    declare, expr_stmt, for_of, function, function_decl, id, index, let_, make, member, native, num, object, prop,
    prop_expression, return_, spread, str_, this_, throw, try_, update, with_default, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, Variable};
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
use crate::lib::algorithm::find_ptr___wrap_iter;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_move_str, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringViewBasicStringViewBool;
use crate::lib::vector::{
    VectorExpressionPtrAllocator, VectorF64Allocator, VectorIsizeAllocator, VectorNodePtrAllocator,
    VectorStatementPtrAllocator, VectorStringAllocator, VectorStringViewAllocator, VectorStringViewPairAllocatorBool,
    VectorVariableAllocator, VectorVariableDeclarator, VectorViewInfoAllocator, VectorViewInfoPtrAllocator,
};

pub unsafe fn t(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn push(out: *mut VectorStatementPtrAllocator, s: *mut Statement) {
    VectorStatementPtrAllocator::push_back(out, s);
}

/// The name of the variable that the last Declare() registered.
pub unsafe fn last_declared(ctx: *mut GenContext) -> basic_string_view<i8, CharTraitsI8> {
    (*VectorVariableAllocator::front(&raw mut (*ctx).visible)).name
}

/// Sets GenContext::cannot_throw while it lives. The value declarations of
/// this file use it, so that their operands cannot throw in any context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CannotThrowScope {
    pub ctx: *mut GenContext,
    pub saved: bool,
}

impl CannotThrowScope {
    #[inline]
    pub unsafe fn new(ctx: *mut GenContext) -> Self {
        let this = Self { ctx, saved: (*ctx).cannot_throw };
        (*this.ctx).cannot_throw = true;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).ctx).cannot_throw = (*this).saved; }
}

impl rt::Destroy for CannotThrowScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CannotThrowScope) { CannotThrowScope::destroy(this) }
}

// --- shared helpers --------------------------------------------------------

pub static SIZE_SMALL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_size_small_max() {
    Tunable::construct(
        SIZE_SMALL_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.size.small_max".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
        16.0,
        0.0,
        (1i32 << 20) as f64,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest value of the small range of a random size".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SIZE_MEDIUM_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_size_medium_max() {
    Tunable::construct(
        SIZE_MEDIUM_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.size.medium_max".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
        256.0,
        0.0,
        (1i32 << 20) as f64,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest value of the medium range of a random size".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SIZE_LARGE_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_size_large_max() {
    Tunable::construct(
        SIZE_LARGE_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.size.large_max".as_ptr(),
            __size: 22,
            _of: std::marker::PhantomData,
        },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest value of the large range of a random size".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SIZE_INTERESTING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_size_interesting_chance() {
    Tunable::construct(
        SIZE_INTERESTING_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.size.interesting_chance".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a random size is an interesting integer of the environment".as_ptr(),
            __size: 75,
            _of: std::marker::PhantomData,
        },
    );
}

/// A size in [0, maximum], after Fuzzilli's randomSize(upTo:)
/// (ProgramBuilder.swift:346): an interesting integer, or a uniform value in
/// one of four ranges.
pub unsafe fn random_size(r: *mut Random, env: *const Environment, maximum: isize) -> isize {
    if maximum <= Tunable::as_int(SIZE_LARGE_MAX.p()) as isize {
        return Random::range(r, 0, maximum);
    }
    if Random::chance(r, Tunable::call(SIZE_INTERESTING_CHANCE.p())) {
        rt::scoped!(VectorIsizeAllocator, sizes = VectorIsizeAllocator::new());
        let range = Environment::numbers(env);
        for d in rt::values(VectorF64Allocator::begin_const(range).__i, VectorF64Allocator::end_const(range).__i) {
            if d >= 0.0 && d <= maximum as f64 && d == rt::math::floor(d) {
                VectorIsizeAllocator::push_back_move_move(&raw mut sizes, rt::f64_to_isize(d));
            }
        }
        if !VectorIsizeAllocator::empty(&raw const sizes) {
            return *Random::pick_ref::<isize>(r, &raw mut sizes);
        }
    }
    match Random::index(r, 4) {
        0 => Random::range(r, 0, Tunable::as_int(SIZE_SMALL_MAX.p()) as isize),
        1 => Random::range(r, 0, Tunable::as_int(SIZE_MEDIUM_MAX.p()) as isize),
        2 => Random::range(r, 0, Tunable::as_int(SIZE_LARGE_MAX.p()) as isize),
        _ => Random::range(r, 0, maximum),
    }
}

/// A typed array constructor and the size of its elements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayKind {
    pub name: *const i8,
    pub element_size: i32,
    pub bigint: bool,
}

pub static TYPED_ARRAY_KINDS: rt::Const<[TypedArrayKind; 12]> = rt::Const::new([
    TypedArrayKind { name: c"Int8Array".as_ptr(), element_size: 1, bigint: false },
    TypedArrayKind { name: c"Uint8Array".as_ptr(), element_size: 1, bigint: false },
    TypedArrayKind { name: c"Uint8ClampedArray".as_ptr(), element_size: 1, bigint: false },
    TypedArrayKind { name: c"Int16Array".as_ptr(), element_size: 2, bigint: false },
    TypedArrayKind { name: c"Uint16Array".as_ptr(), element_size: 2, bigint: false },
    TypedArrayKind { name: c"Float16Array".as_ptr(), element_size: 2, bigint: false },
    TypedArrayKind { name: c"Int32Array".as_ptr(), element_size: 4, bigint: false },
    TypedArrayKind { name: c"Uint32Array".as_ptr(), element_size: 4, bigint: false },
    TypedArrayKind { name: c"Float32Array".as_ptr(), element_size: 4, bigint: false },
    TypedArrayKind { name: c"Float64Array".as_ptr(), element_size: 8, bigint: false },
    TypedArrayKind { name: c"BigInt64Array".as_ptr(), element_size: 8, bigint: true },
    TypedArrayKind { name: c"BigUint64Array".as_ptr(), element_size: 8, bigint: true },
]);

pub const NUM_TYPED_ARRAY_KINDS: usize = size_of::<[TypedArrayKind; 12]>() / size_of::<TypedArrayKind>();

pub unsafe fn random_typed_array_kind(ctx: *mut GenContext) -> *const TypedArrayKind {
    let has_float16 = !Environment::global(
        (*ctx).env,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Float16Array".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
    )
    .is_null();
    loop {
        let kind = (TYPED_ARRAY_KINDS.p() as *const TypedArrayKind)
            .add(Random::index(GenContext::rng(ctx), NUM_TYPED_ARRAY_KINDS));
        if has_float16
            || !eq(
                basic_string_view::<i8, CharTraitsI8>::from_s((*kind).name),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Float16Array".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
            )
        {
            return kind;
        }
    }
}

/// A visible variable whose type is one of `types`, or nullptr. Unlike
/// CodeGen::Variable(), it never falls back to variables of unknown type.
pub unsafe fn variable_of_types(ctx: *mut GenContext, types: initializer_list<JsType>) -> *mut Identifier {
    rt::scoped!(VectorStringViewAllocator, names = VectorStringViewAllocator::new());
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        if eq(
            (*v).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"arguments".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            continue;
        }
        for type_ in rt::values(types.begin(), types.end()) {
            if (*v).type_ == type_ {
                VectorStringViewAllocator::push_back(&raw mut names, (*v).name);
                break;
            }
        }
    }
    if VectorStringViewAllocator::empty(&raw const names) {
        return std::ptr::null_mut::<Identifier>();
    }
    id(t(ctx), *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(GenContext::rng(ctx), &raw mut names))
}

/// A primitive value: a visible variable of a primitive type, or a literal.
/// It is never a symbol or an object, so a conversion to a string or a
/// number cannot run user code.
pub unsafe fn primitive_value(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let type_ = Random::pick_initializer_list::<JsType>(
        GenContext::rng(ctx),
        initializer_list::<JsType> {
            __begin: &[JsType::Number, JsType::Number, JsType::String, JsType::String, JsType::Boolean, JsType::Nullish]
                as *const [JsType; 6] as *const JsType,
            __size: 6,
        },
    );
    if Random::coin(GenContext::rng(ctx)) {
        let id = variable_of_types(
            ctx,
            initializer_list::<JsType> { __begin: &[type_] as *const [JsType; 1] as *const JsType, __size: 1 },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    CodeGen::literal(cg, type_)
}

/// `Symbol.<name>`.
pub unsafe fn well_known_symbol(t: *mut Tree, name: basic_string_view<i8, CharTraitsI8>) -> *mut Expression {
    member(
        t,
        id(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        name,
    ) as *mut Expression
}

/// True if `key` is `Symbol.<name>`.
pub unsafe fn is_well_known_symbol(key: *const Expression, name: basic_string_view<i8, CharTraitsI8>) -> bool {
    let member: *const MemberExpression = if key.is_null() {
        std::ptr::null::<MemberExpression>()
    } else {
        Node::as_const::<MemberExpression, { MemberExpression::KIND as u8 }>(key as *const Node)
    };
    if member.is_null() || (*member).computed || (*member).object.is_null() || (*member).property.is_null() {
        return false;
    }
    let object =
        Node::as_::<Identifier, { Identifier::KIND as u8 }>((*member).object as *mut Node) as *const Identifier;
    let property =
        Node::as_::<Identifier, { Identifier::KIND as u8 }>((*member).property as *mut Node) as *const Identifier;
    !object.is_null()
        && !property.is_null()
        && eq(
            (*object).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        )
        && eq((*property).name, name)
}

/// The member `[key](...) {...}` of an object literal.
pub unsafe fn computed_method(t: *mut Tree, key: *mut Expression, fn_: *mut FunctionExpression) -> *mut Property {
    let p = prop_expression(t, key, fn_ as *mut Expression, /* computed= */ true);
    (*p).method = true;
    p
}

/// True if the object literal has a computed method keyed `Symbol.<name>`.
pub unsafe fn has_symbol_method(object: *const ObjectExpression, name: basic_string_view<i8, CharTraitsI8>) -> bool {
    let mut begin = VectorNodePtrAllocator::begin_const(&raw const (*object).properties);
    let end = VectorNodePtrAllocator::end_const(&raw const (*object).properties);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        let node = *begin.deref() as *const Node;
        let p = Node::as_const::<Property, { Property::KIND as u8 }>(node);
        if !p.is_null() && (*p).computed && is_well_known_symbol((*p).key, name) {
            return true;
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
    false
}

/// True if the class has an instance method keyed `Symbol.<name>`.
pub unsafe fn has_symbol_method_class_data(cls: *const ClassData, name: basic_string_view<i8, CharTraitsI8>) -> bool {
    if (*cls).body.is_null() {
        return false;
    }
    let mut begin = VectorNodePtrAllocator::begin(&raw mut (*(*cls).body).members);
    let end = VectorNodePtrAllocator::end(&raw mut (*(*cls).body).members);
    while !eq_wrap_iter::<*mut Node>(begin, end) {
        let node = *begin.deref() as *const Node;
        let m = Node::as_const::<MethodDefinition, { MethodDefinition::KIND as u8 }>(node);
        if !m.is_null() && (*m).computed && !(*m).is_static && is_well_known_symbol((*m).key, name) {
            return true;
        }
        __wrap_iter::<*mut *mut Node>::inc_2(&raw mut begin);
    }
    false
}

/// The initializer of a visible variable: the `init` of `let/const/var name =
/// init`, if no code assigns to the variable. The variables of the current
/// generation session have no binding yet: their declarations are in
/// ctx.out. Returns nullptr if the initializer is not known.
pub unsafe fn initializer_of(ctx: *mut GenContext, v: *const Variable) -> *const Expression {
    if !(*v).binding.is_null() {
        if (*(*v).binding).assigned || (*(*v).binding).declaration.is_null() {
            return std::ptr::null::<Expression>();
        }
        let declarator =
            Node::as_::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>((*(*v).binding).declaration)
                as *const VariableDeclarator;
        if !declarator.is_null() && (*declarator).target == (*(*v).binding).identifier as *mut Expression {
            return (*declarator).init;
        }
        return std::ptr::null::<Expression>();
    }
    if (*ctx).out.is_null() {
        return std::ptr::null::<Expression>();
    }
    let mut begin = VectorStatementPtrAllocator::begin((*ctx).out);
    let end = VectorStatementPtrAllocator::end((*ctx).out);
    while !eq_wrap_iter::<*mut Statement>(begin, end) {
        'next: {
            let s = *begin.deref() as *const Statement;
            let declaration =
                Node::as_const::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(s as *const Node);
            if declaration.is_null() {
                break 'next;
            }
            let mut begin_2 = VectorVariableDeclarator::begin_const(&raw const (*declaration).declarations);
            let end_2 = VectorVariableDeclarator::end_const(&raw const (*declaration).declarations);
            while !eq_wrap_iter_wrap_iter::<*mut VariableDeclarator>(begin_2, end_2) {
                let d = *begin_2.deref() as *const VariableDeclarator;
                let id = if (*d).target.is_null() {
                    std::ptr::null_mut::<Identifier>()
                } else {
                    Node::as_::<Identifier, { Identifier::KIND as u8 }>((*d).target as *mut Node)
                } as *const Identifier;
                if !id.is_null() && eq((*id).name, (*v).name) {
                    return (*d).init;
                }
                __wrap_iter::<*const *mut VariableDeclarator>::inc(&raw mut begin_2);
            }
        }
        __wrap_iter::<*mut *mut Statement>::inc_2(&raw mut begin);
    }
    std::ptr::null::<Expression>()
}

/// The class that a visible variable names, or nullptr.
pub unsafe fn class_of(ctx: *mut GenContext, name: basic_string_view<i8, CharTraitsI8>) -> *const ClassData {
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        if !eq((*v).name, name) {
            continue;
        }
        if !(*v).binding.is_null() && !(*(*v).binding).declaration.is_null() {
            let cls = Node::as_::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>((*(*v).binding).declaration)
                as *const ClassDeclaration;
            if !cls.is_null() {
                return if cls.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*cls).base_class_data };
            }
        }
        let init = initializer_of(ctx, v);
        if !init.is_null() {
            let cls = Node::as_const::<ClassExpression, { ClassExpression::KIND as u8 }>(init as *const Node);
            if !cls.is_null() {
                return if cls.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*cls).base_class_data };
            }
        }
        if (*v).binding.is_null() && !(*ctx).out.is_null() {
            let mut begin = VectorStatementPtrAllocator::begin((*ctx).out);
            let end = VectorStatementPtrAllocator::end((*ctx).out);
            while !eq_wrap_iter::<*mut Statement>(begin, end) {
                let s = *begin.deref() as *const Statement;
                let cls = Node::as_const::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>(s as *const Node);
                if !cls.is_null()
                    && !(*cls).base_class_data.name.is_null()
                    && eq((*(*cls).base_class_data.name).name, name)
                {
                    return if cls.is_null() {
                        std::ptr::null::<ClassData>()
                    } else {
                        &raw const (*cls).base_class_data
                    };
                }
                __wrap_iter::<*mut *mut Statement>::inc_2(&raw mut begin);
            }
        }
        return std::ptr::null::<ClassData>();
    }
    std::ptr::null::<ClassData>()
}

/// The disposal that a value supports, judged from its initializer.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Disposal {
    None,
    Sync,
    Async,
}

pub unsafe fn disposal_of(ctx: *mut GenContext, init: *const Expression) -> Disposal {
    if init.is_null() {
        return Disposal::None;
    }
    let object = Node::as_const::<ObjectExpression, { ObjectExpression::KIND as u8 }>(init as *const Node);
    if !object.is_null() {
        if has_symbol_method(
            object,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"dispose".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            return Disposal::Sync;
        }
        return if has_symbol_method(
            object,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"asyncDispose".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            },
        ) {
            Disposal::Async
        } else {
            Disposal::None
        };
    }
    let n = Node::as_const::<NewExpression, { NewExpression::KIND as u8 }>(init as *const Node);
    if n.is_null() || (*n).callee.is_null() {
        return Disposal::None;
    }
    let mut cls: *const ClassData = std::ptr::null::<ClassData>();
    let callee = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*n).callee as *mut Node) as *const Identifier;
    if !callee.is_null() {
        if eq(
            (*callee).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"DisposableStack".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
        ) {
            return Disposal::Sync;
        }
        if eq(
            (*callee).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"AsyncDisposableStack".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            },
        ) {
            return Disposal::Async;
        }
        cls = class_of(ctx, (*callee).name);
    } else {
        let expression = Node::as_::<ClassExpression, { ClassExpression::KIND as u8 }>((*n).callee as *mut Node)
            as *const ClassExpression;
        if !expression.is_null() {
            cls = if expression.is_null() {
                std::ptr::null::<ClassData>()
            } else {
                &raw const (*expression).base_class_data
            };
        }
    }
    if cls.is_null() {
        return Disposal::None;
    }
    if has_symbol_method_class_data(
        cls,
        basic_string_view::<i8, CharTraitsI8> { __data: c"dispose".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        return Disposal::Sync;
    }
    if has_symbol_method_class_data(
        cls,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"asyncDispose".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
    ) {
        Disposal::Async
    } else {
        Disposal::None
    }
}

/// The visible variables that hold disposable values. With `async_ok`, the
/// values that have only [Symbol.asyncDispose] count too (`await using`).
pub unsafe fn visible_disposables(ret: *mut VectorStringViewAllocator, ctx: *mut GenContext, async_ok: bool) {
    *ret = VectorStringViewAllocator::new();
    let _names = rt::guard(ret);
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        let d = disposal_of(ctx, initializer_of(ctx, v));
        if matches!(d, Disposal::Sync) || (async_ok && matches!(d, Disposal::Async)) {
            VectorStringViewAllocator::push_back(ret, (*v).name);
        }
    }
    core::mem::forget(_names);
}

/// True for `new ArrayBuffer(n, {maxByteLength: m})` and for the same with a
/// SharedArrayBuffer. Sets *shared for the latter.
pub unsafe fn is_resizable_buffer_init(init: *const Expression, shared: *mut bool) -> bool {
    let n: *const NewExpression = if init.is_null() {
        std::ptr::null::<NewExpression>()
    } else {
        Node::as_const::<NewExpression, { NewExpression::KIND as u8 }>(init as *const Node)
    };
    if n.is_null()
        || (*n).callee.is_null()
        || VectorExpressionPtrAllocator::size(&raw const (*n).arguments) < 2
        || (*VectorExpressionPtrAllocator::index_const(&raw const (*n).arguments, 1)).is_null()
    {
        return false;
    }
    let callee = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*n).callee as *mut Node) as *const Identifier;
    let options = Node::as_::<ObjectExpression, { ObjectExpression::KIND as u8 }>(
        *VectorExpressionPtrAllocator::index_const(&raw const (*n).arguments, 1) as *mut Node,
    ) as *const ObjectExpression;
    if callee.is_null()
        || options.is_null()
        || (!eq(
            (*callee).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ArrayBuffer".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ) && !eq(
            (*callee).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"SharedArrayBuffer".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            },
        ))
    {
        return false;
    }
    let mut begin = VectorNodePtrAllocator::begin_const(&raw const (*options).properties);
    let end = VectorNodePtrAllocator::end_const(&raw const (*options).properties);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        let node = *begin.deref() as *const Node;
        let p = Node::as_const::<Property, { Property::KIND as u8 }>(node);
        let key = if p.is_null() || (*p).computed || (*p).key.is_null() {
            std::ptr::null_mut::<Identifier>()
        } else {
            Node::as_::<Identifier, { Identifier::KIND as u8 }>((*p).key as *mut Node)
        } as *const Identifier;
        if !key.is_null()
            && eq(
                (*key).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"maxByteLength".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
            )
        {
            *shared = eq(
                (*callee).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"SharedArrayBuffer".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
            );
            return true;
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
    false
}

/// A visible resizable ArrayBuffer or growable SharedArrayBuffer, or an empty
/// name. Sets *shared for a SharedArrayBuffer.
pub unsafe fn visible_resizable_buffer(ctx: *mut GenContext, shared: *mut bool) -> basic_string_view<i8, CharTraitsI8> {
    rt::scoped!(VectorStringViewPairAllocatorBool, buffers = VectorStringViewPairAllocatorBool::new());
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        let mut is_shared = false;
        if is_resizable_buffer_init(initializer_of(ctx, v), &raw mut is_shared) {
            VectorStringViewPairAllocatorBool::emplace_back::<
                basic_string_view<i8, CharTraitsI8>,
                bool,
                *const basic_string_view<i8, CharTraitsI8>,
                *mut bool,
            >(&raw mut buffers, (*v).name, is_shared);
        }
    }
    if VectorStringViewPairAllocatorBool::empty(&raw const buffers) {
        return basic_string_view::new();
    }
    let picked = Random::pick_ref::<PairStringViewBasicStringViewBool>(GenContext::rng(ctx), &raw mut buffers)
        as *const PairStringViewBasicStringViewBool;
    *shared = (*picked).second;
    (*picked).first
}

// --- BuiltinInstanceDecl ----------------------------------------------------

pub static BUILTIN_INSTANCE_DECL_CONTENTS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_instance_decl_contents_chance() {
    Tunable::construct(
        BUILTIN_INSTANCE_DECL_CONTENTS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinInstanceDecl.contents_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a Map, Set, WeakMap, WeakSet or Date gets constructor arguments".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static BUILTIN_INSTANCE_DECL_MAX_ENTRIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_instance_decl_max_entries() {
    Tunable::construct(
        BUILTIN_INSTANCE_DECL_MAX_ENTRIES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinInstanceDecl.max_entries".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most entries of the iterable passed to new Map or new Set".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static BUILTIN_INSTANCE_DECL_MAX_ARRAY_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_instance_decl_max_array_length() {
    Tunable::construct(
        BUILTIN_INSTANCE_DECL_MAX_ARRAY_LENGTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinInstanceDecl.max_array_length".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest n of new Array(n)".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    );
}

pub static BUILTIN_INSTANCE_DECL_CAUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_builtin_instance_decl_cause_chance() {
    Tunable::construct(
        BUILTIN_INSTANCE_DECL_CAUSE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.BuiltinInstanceDecl.cause_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a new error gets an options bag with a cause".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

/// A key that WeakMap and WeakSet accept: an object.
pub unsafe fn weak_key(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    if Random::coin(GenContext::rng(ctx)) {
        let id = variable_of_types(
            ctx,
            initializer_list::<JsType> {
                __begin: &[JsType::Object, JsType::Array, JsType::Function] as *const [JsType; 3] as *const JsType,
                __size: 3,
            },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    if Random::coin(GenContext::rng(ctx)) { CodeGen::object_literal(cg, 1) } else { CodeGen::array_literal(cg, 1) }
}

/// The entries of `new Map(...)`, `new WeakMap(...)`, `new Set(...)` or
/// `new WeakSet(...)`.
pub unsafe fn collection_entries(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    is_map: bool,
    is_weak: bool,
) -> *mut Expression {
    let t = self::t(ctx);
    let n: i32 = 1i32.wrapping_add(Random::small_count(
        GenContext::rng(ctx),
        Tunable::as_int(BUILTIN_INSTANCE_DECL_MAX_ENTRIES.p()).wrapping_sub(1),
        0.5,
    ));
    rt::scoped!(VectorExpressionPtrAllocator, entries = VectorExpressionPtrAllocator::new());
    for _ in 0..n {
        let key: *mut Expression = if is_weak { weak_key(ctx, cg) } else { CodeGen::value(cg, JsType::Unknown, 1) };
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut entries,
                if is_map {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [key, CodeGen::value(cg, JsType::Unknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    array(t, t_3.live()) as *mut Expression
                } else {
                    key
                },
            );
        }
    }
    array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut entries)).0) as *mut Expression
}

/// A new error object. The constructors of all error types accept any
/// message, and AggregateError gets an array of errors.
pub unsafe fn new_error(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let kind = basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
        r,
        initializer_list::<*const i8> {
            __begin: &[
                c"Error".as_ptr(),
                c"TypeError".as_ptr(),
                c"RangeError".as_ptr(),
                c"SyntaxError".as_ptr(),
                c"ReferenceError".as_ptr(),
                c"EvalError".as_ptr(),
                c"URIError".as_ptr(),
                c"AggregateError".as_ptr(),
            ] as *const [*const i8; 8] as *const *const i8,
            __size: 8,
        },
    ));
    rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
    if eq(
        kind,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"AggregateError".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_2 = [CodeGen::value(cg, JsType::Unknown, 1)];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size: 1,
                },
            );
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, array(t, t_3.live()) as *mut Expression);
        }
    }
    VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, primitive_value(ctx, cg));
    if Random::chance(r, Tunable::call(BUILTIN_INSTANCE_DECL_CAUSE_CHANCE.p())) {
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, VectorNodePtrAllocator);
            VectorNodePtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Node> {
                    __begin: {
                        t_2 = [prop(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"cause".as_ptr(),
                                __size: 5,
                                _of: std::marker::PhantomData,
                            },
                            CodeGen::value(cg, JsType::Unknown, 1),
                        ) as *mut Node];
                        &raw const t_2
                    } as *const *mut Node,
                    __size: 1,
                },
            );
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, object(t, t_3.live()) as *mut Expression);
        }
    }
    make(t, id(t, kind) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0)
        as *mut Expression
}

/// A builtin instance made by a constructor that cannot throw, after
/// Fuzzilli's BuiltinObjectInstanceGenerator (CodeGenerators.swift:394). It
/// also makes resolved promises and errors, and sometimes gives a
/// collection initial contents.
pub unsafe fn gen_builtin_instance_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let contents = Random::chance(r, Tunable::call(BUILTIN_INSTANCE_DECL_CONTENTS_CHANCE.p()));
    let mut type_ = JsType::Unknown;
    let value: *mut Expression;
    match Random::index(r, 8) {
        0 => {
            let length =
                random_size(r, (*ctx).env, Tunable::as_int(BUILTIN_INSTANCE_DECL_MAX_ARRAY_LENGTH.p()) as isize);
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                value = make(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Array".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [num(t, length as f64) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
        }
        1 | 2 | 3 | 4 => {
            let is_map = Random::coin(r);
            let is_weak = Random::coin(r);
            let name = basic_string_view::<i8, CharTraitsI8>::from_s(if is_map {
                if is_weak { c"WeakMap".as_ptr() } else { c"Map".as_ptr() }
            } else if is_weak {
                c"WeakSet".as_ptr()
            } else {
                c"Set".as_ptr()
            });
            rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
            if contents {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut args,
                    collection_entries(ctx, cg, is_map, is_weak),
                );
            }
            value = make(
                t,
                id(t, name) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression;
        }
        5 => {
            rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
            if contents {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut args,
                    if Random::coin(r) { CodeGen::number(cg) } else { CodeGen::string(cg) },
                );
            }
            value = make(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Date".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression;
        }
        6 => {
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                value = call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Promise".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"resolve".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [primitive_value(ctx, cg)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
            type_ = JsType::Promise;
        }
        _ => {
            value = new_error(ctx, cg);
            type_ = JsType::Error;
        }
    }
    if matches!(type_, JsType::Unknown) {
        type_ = Builder::guess_type(value);
    }
    push(
        out,
        CodeGen::declare(
            cg,
            value,
            type_,
            basic_string_view::<i8, CharTraitsI8> { __data: c"o".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

// --- ConstructorFunctionDecl ------------------------------------------------

pub static CONSTRUCTOR_FUNCTION_DECL_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_max_params() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_DECL_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunctionDecl.max_params".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of the constructor function".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_DEFAULT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_default_chance() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_DECL_DEFAULT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunctionDecl.default_chance".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a parameter gets a default value".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_MAX_PROPERTIES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_max_properties() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_DECL_MAX_PROPERTIES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunctionDecl.max_properties".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        12.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most this.p = v stores in the constructor body".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_PROPERTY_NAMES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_property_names() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_DECL_PROPERTY_NAMES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunctionDecl.property_names".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
        12.0,
        1.0,
        39.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"number of leading environment property names the stores use".as_ptr(),
            __size: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_MIN_INSTANCES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_min_instances() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_DECL_MIN_INSTANCES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunctionDecl.min_instances".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
        1.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest new C(...) calls after the declaration".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_MAX_INSTANCES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_max_instances() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_DECL_MAX_INSTANCES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunctionDecl.max_instances".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most new C(...) calls after the declaration".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static CONSTRUCTOR_FUNCTION_DECL_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_constructor_function_decl_variable_chance() {
    Tunable::construct(
        CONSTRUCTOR_FUNCTION_DECL_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ConstructorFunctionDecl.variable_chance".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that a stored value is a visible variable or a parameter rather than an integer literal"
                    .as_ptr(),
            __size: 99,
            _of: std::marker::PhantomData,
        },
    );
}

/// `function C(a, b) { this.x = a; this.y = v; }` and 1-4 instances, after
/// Fuzzilli's ObjectConstructorGenerator (CodeGenerators.swift:666). The
/// body only stores values, so the constructor calls cannot throw.
pub unsafe fn gen_constructor_function_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"C".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    let np = Random::range(r, 0, Tunable::as_int(CONSTRUCTOR_FUNCTION_DECL_MAX_PARAMS.p()) as isize) as i32;
    rt::scoped!(VectorExpressionPtrAllocator, params = VectorExpressionPtrAllocator::new());
    for _ in 0..np {
        let param = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let mut node = id(t, param) as *mut Expression;
        if Random::chance(r, Tunable::call(CONSTRUCTOR_FUNCTION_DECL_DEFAULT_CHANCE.p())) {
            // The default value is computed in the caller's context at each call,
            // so it must not throw either.
            node = with_default(t, node, CodeGen::value(cg, JsType::Unknown, 1)) as *mut Expression;
        }
        VectorExpressionPtrAllocator::push_back(&raw mut params, node);
        GenContext::declare(nested, param, JsType::Unknown, false);
    }
    let mut inner = CodeGen::new(nested);
    let pool = VectorStringViewAllocator::size(Environment::property_names((*ctx).env))
        .min(Tunable::as_int(CONSTRUCTOR_FUNCTION_DECL_PROPERTY_NAMES.p()) as usize);
    let count: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(CONSTRUCTOR_FUNCTION_DECL_MAX_PROPERTIES.p()).wrapping_sub(1),
        0.5,
    ));
    rt::scoped!(VectorStringViewAllocator, used = VectorStringViewAllocator::new());
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    for _ in 0..count {
        let property =
            *VectorStringViewAllocator::index_const(Environment::property_names((*ctx).env), Random::index(r, pool));
        if !eq_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
            find_ptr___wrap_iter::<*mut basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                VectorStringViewAllocator::begin(&raw mut used),
                VectorStringViewAllocator::end(&raw mut used),
                &raw const property,
            ),
            VectorStringViewAllocator::end(&raw mut used),
        ) || !is_identifier_name(property)
        {
            continue;
        }
        VectorStringViewAllocator::push_back(&raw mut used, property);
        let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::chance(r, Tunable::call(CONSTRUCTOR_FUNCTION_DECL_VARIABLE_CHANCE.p())) {
            value = CodeGen::variable(&raw mut inner, JsType::Unknown) as *mut Expression;
        }
        if value.is_null() {
            value = CodeGen::integer(&raw mut inner);
        }
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            CodeGen::stmt(
                cg,
                assign(t, member(t, this_(t) as *mut Expression, property) as *mut Expression, value, AssignOp::Assign)
                    as *mut Expression,
            ),
        );
    }
    let decl = function_decl(
        t,
        name,
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
        false,
        false,
    );
    VectorExpressionPtrAllocator::assign_move(&raw mut (*decl).base_function_data.params, &raw mut params);
    push(out, decl as *mut Statement);
    GenContext::declare(ctx, name, JsType::Class, false);
    let instances = Random::range(
        r,
        Tunable::as_int(CONSTRUCTOR_FUNCTION_DECL_MIN_INSTANCES.p()) as isize,
        Tunable::as_int(CONSTRUCTOR_FUNCTION_DECL_MIN_INSTANCES.p())
            .max(Tunable::as_int(CONSTRUCTOR_FUNCTION_DECL_MAX_INSTANCES.p())) as isize,
    ) as i32;
    for _ in 0..instances {
        rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
        for _ in 0..np {
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, CodeGen::value(cg, JsType::Unknown, 1));
        }
        push(
            out,
            CodeGen::declare(
                cg,
                make(
                    t,
                    id(t, name) as *mut Expression,
                    &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
                ) as *mut Expression,
                JsType::Object,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"o".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    true
}

// --- IterableDecl -----------------------------------------------------------

pub static ITERABLE_DECL_MAX_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_max_count() {
    Tunable::construct(
        ITERABLE_DECL_MAX_COUNT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IterableDecl.max_count".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        1e01,
        0.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most values that a hand-written iterator produces (Fuzzilli: 10)".as_ptr(),
            __size: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ITERABLE_DECL_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_generator_chance() {
    Tunable::construct(
        ITERABLE_DECL_GENERATOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IterableDecl.generator_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that [Symbol.iterator] is a generator method instead of a hand-written next()"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ITERABLE_DECL_MAX_YIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_max_yields() {
    Tunable::construct(
        ITERABLE_DECL_MAX_YIELDS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IterableDecl.max_yields".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most yield statements of the generator method".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ITERABLE_DECL_RETURN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_return_chance() {
    Tunable::construct(
        ITERABLE_DECL_RETURN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IterableDecl.return_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that the iterator also has a return() method, which a loop exit or a destructuring calls"
                    .as_ptr(),
            __size: 100,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ITERABLE_DECL_COUNTER_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterable_decl_counter_value_chance() {
    Tunable::construct(
        ITERABLE_DECL_COUNTER_VALUE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IterableDecl.counter_value_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that next() produces the counter rather than a visible variable or a literal"
                .as_ptr(),
            __size: 88,
            _of: std::marker::PhantomData,
        },
    );
}

/// A value that is safe to compute each time an iterator or a disposer
/// runs: a visible variable or a literal.
pub unsafe fn plain_value(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    if Random::coin(GenContext::rng(ctx)) {
        let id = CodeGen::variable(cg, JsType::Unknown);
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    CodeGen::literal(
        cg,
        Random::pick_initializer_list::<JsType>(
            GenContext::rng(ctx),
            initializer_list::<JsType> {
                __begin: &[JsType::Number, JsType::String, JsType::Boolean, JsType::Nullish, JsType::BigInt]
                    as *const [JsType; 5] as *const JsType,
                __size: 5,
            },
        ),
    )
}

/// An object with [Symbol.iterator], after Fuzzilli's IteratorGenerator
/// (CodeGenerators.swift:3550): a hand-written iterator with a counter, or
/// a generator method.
pub unsafe fn gen_iterable_decl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let method: *mut FunctionExpression = if Random::chance(r, Tunable::call(ITERABLE_DECL_GENERATOR_CHANCE.p())) {
        rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
        let yields: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(ITERABLE_DECL_MAX_YIELDS.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..yields {
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut body,
                CodeGen::stmt(cg, yield_(t, plain_value(ctx, cg), false) as *mut Expression),
            );
        }
        function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorStringViewAllocator::new()).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
            /* is_async= */ false,
            /* is_generator= */ true,
        )
    } else {
        // A counter n starts at K, and next() decrements it. The test `n < 0`
        // ends the iteration after K values for any K >= 0.
        let counter = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"n".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let count = Random::range(r, 0, Tunable::as_int(ITERABLE_DECL_MAX_COUNT.p()) as isize) as i32;
        let value: *mut Expression = if Random::chance(r, Tunable::call(ITERABLE_DECL_COUNTER_VALUE_CHANCE.p())) {
            id(t, counter) as *mut Expression
        } else {
            plain_value(ctx, cg)
        };
        rt::scoped!(VectorStatementPtrAllocator, next_body = VectorStatementPtrAllocator::new());
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut next_body,
            CodeGen::stmt(
                cg,
                update(t, UpdateOp::Decrement, false, id(t, counter) as *mut Expression) as *mut Expression,
            ),
        );
        {
            let mut t_2 = rt::room!([*mut Node; 2]);
            rt::temp!(t_3, VectorNodePtrAllocator);
            VectorNodePtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Node> {
                    __begin: {
                        t_2 = [
                            prop(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"done".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                binary(
                                    t,
                                    BinaryOp::LessThan,
                                    id(t, counter) as *mut Expression,
                                    num(t, 0.0) as *mut Expression,
                                ) as *mut Expression,
                            ) as *mut Node,
                            prop(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"value".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                value,
                            ) as *mut Node,
                        ];
                        &raw const t_2
                    } as *const *mut Node,
                    __size: 2,
                },
            );
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut next_body,
                return_(t, object(t, t_3.live()) as *mut Expression) as *mut Statement,
            );
        }
        rt::object!(
            iterator = VectorNodePtrAllocator::construct_from_initializer_list(initializer_list::<*mut Node> {
                __begin: &[ast_builder::method(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"next".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData
                    },
                    function(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData
                        },
                        &mut rt::scoped(VectorStringViewAllocator::new()).0,
                        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut next_body)).0,
                        false,
                        false
                    )
                ) as *mut Node] as *const [*mut Node; 1] as *const *mut Node,
                __size: 1
            })
        );
        if Random::chance(r, Tunable::call(ITERABLE_DECL_RETURN_CHANCE.p())) {
            {
                rt::temp!(t_2, VectorStringViewAllocator);
                let mut t_5 = rt::room!([*mut Node; 1]);
                rt::temp!(t_4, VectorNodePtrAllocator);
                let mut t_6 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                VectorNodePtrAllocator::push_back_move_move(
                    iterator,
                    ast_builder::method(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"return".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                        function(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: rt::EMPTY.as_ptr(),
                                __size: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                *t_2.p() = VectorStringViewAllocator::new();
                                t_2.live()
                            },
                            {
                                VectorStatementPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Statement> {
                                        __begin: {
                                            VectorNodePtrAllocator::construct_from_initializer_list(
                                                t_4.p(),
                                                initializer_list::<*mut Node> {
                                                    __begin: {
                                                        t_5 = [prop(
                                                            t,
                                                            basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"done".as_ptr(),
                                                                __size: 4,
                                                                _of: std::marker::PhantomData,
                                                            },
                                                            bool_(t, true) as *mut Expression,
                                                        )
                                                            as *mut Node];
                                                        &raw const t_5
                                                    }
                                                        as *const *mut Node,
                                                    __size: 1,
                                                },
                                            );
                                            t_6 =
                                                [return_(t, object(t, t_4.live()) as *mut Expression)
                                                    as *mut Statement];
                                            &raw const t_6
                                        } as *const *mut Statement,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            },
                            false,
                            false,
                        ),
                    ) as *mut Node,
                );
            }
        }
        {
            rt::temp!(t_2, VectorStringViewAllocator);
            rt::temp!(t_3, VectorNodePtrAllocator);
            let mut t_4 = rt::room!([*mut Statement; 2]);
            rt::temp!(t_5, VectorStatementPtrAllocator);
            function(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    *t_2.p() = VectorStringViewAllocator::new();
                    t_2.live()
                },
                {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_4 = [
                                    let_(t, counter, num(t, count as f64) as *mut Expression) as *mut Statement,
                                    return_(
                                        t,
                                        object(t, {
                                            *t_3.p() = VectorNodePtrAllocator::new_move(iterator);
                                            t_3.live()
                                        }) as *mut Expression,
                                    ) as *mut Statement,
                                ];
                                &raw const t_4
                            } as *const *mut Statement,
                            __size: 2,
                        },
                    );
                    t_5.live()
                },
                false,
                false,
            )
        }
    };
    let iterable: *mut Expression = {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_3, VectorNodePtrAllocator);
        VectorNodePtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Node> {
                __begin: {
                    t_2 = [computed_method(
                        t,
                        well_known_symbol(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"iterator".as_ptr(),
                                __size: 8,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        method,
                    ) as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size: 1,
            },
        );
        object(t, t_3.live()) as *mut Expression
    };
    push(
        out,
        CodeGen::declare(
            cg,
            iterable,
            JsType::Object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"it".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        ),
    );
    true
}

// --- DisposableDecl and AsyncDisposableDecl ---------------------------------

pub static DISPOSABLE_DECL_CLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_class_chance() {
    Tunable::construct(
        DISPOSABLE_DECL_CLASS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableDecl.class_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the value is an instance of a new class instead of an object literal".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPOSABLE_DECL_EMPTY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_empty_chance() {
    Tunable::construct(
        DISPOSABLE_DECL_EMPTY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableDecl.empty_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the dispose method has an empty body, as in the Fuzzilli prefix".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPOSABLE_DECL_STORE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_store_chance() {
    Tunable::construct(
        DISPOSABLE_DECL_STORE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableDecl.store_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a dispose method with a body only stores a value into this".as_ptr(),
            __size: 75,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPOSABLE_DECL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_max_statements() {
    Tunable::construct(
        DISPOSABLE_DECL_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableDecl.max_statements".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in the dispose method".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPOSABLE_DECL_ASYNC_METHOD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_decl_async_method_chance() {
    Tunable::construct(
        DISPOSABLE_DECL_ASYNC_METHOD_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableDecl.async_method_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the asyncDispose method is an async method".as_ptr(),
            __size: 59,
            _of: std::marker::PhantomData,
        },
    );
}

/// The dispose method of a new value: empty, a store into `this`, or
/// generated statements. It runs only at the end of a `using` scope or in a
/// dispose() call, so its statements are not limited.
pub unsafe fn dispose_method(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    is_async: bool,
    in_class: bool,
) -> *mut FunctionExpression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    if !Random::chance(r, Tunable::call(DISPOSABLE_DECL_EMPTY_CHANCE.p())) {
        if Random::chance(r, Tunable::call(DISPOSABLE_DECL_STORE_CHANCE.p())) {
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut body,
                CodeGen::stmt(
                    cg,
                    assign(
                        t,
                        member(
                            t,
                            this_(t) as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                                r,
                                initializer_list::<*const i8> {
                                    __begin: &[c"a".as_ptr(), c"b".as_ptr(), c"c".as_ptr(), c"done".as_ptr()]
                                        as *const [*const i8; 4]
                                        as *const *const i8,
                                    __size: 4,
                                },
                            )),
                        ) as *mut Expression,
                        plain_value(ctx, cg),
                        AssignOp::Assign,
                    ) as *mut Expression,
                ),
            );
        } else {
            rt::object!(nested = GenContext::nested(ctx, true, false, is_async, false));
            (*nested).syntax.in_method = true;
            // Class bodies are strict code.
            (*nested).syntax.strict = (*nested).syntax.strict || in_class;
            let mut inner = CodeGen::new(nested);
            {
                rt::temp!(t_2, VectorStatementPtrAllocator);
                CodeGen::body(
                    t_2.p(),
                    &raw mut inner,
                    nested,
                    1i32.wrapping_add(Random::small_count(
                        r,
                        Tunable::as_int(DISPOSABLE_DECL_MAX_STATEMENTS.p()).wrapping_sub(1),
                        0.5,
                    )),
                );
                VectorStatementPtrAllocator::assign_move(&raw mut body, t_2.live());
            }
        }
    }
    function(
        t,
        basic_string_view::<i8, CharTraitsI8> { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
        is_async,
        false,
    )
}

/// A value with [Symbol.dispose] (or [Symbol.asyncDispose]). It is an object
/// literal, after Fuzzilli's DisposableGenerator and AsyncDisposableGenerator
/// (CodeGenerators.swift:3574, :3583). Or it is an instance of a class with
/// that method, after DisposableClassVariableGenerator (:843).
pub unsafe fn gen_disposable_value(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    is_async: bool,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let symbol: basic_string_view<i8, CharTraitsI8> = if is_async {
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"asyncDispose".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        }
    } else {
        basic_string_view::<i8, CharTraitsI8> { __data: c"dispose".as_ptr(), __size: 7, _of: std::marker::PhantomData }
    };
    let async_method = is_async && Random::chance(r, Tunable::call(DISPOSABLE_DECL_ASYNC_METHOD_CHANCE.p()));
    let in_class = Random::chance(r, Tunable::call(DISPOSABLE_DECL_CLASS_CHANCE.p()));
    let method = dispose_method(ctx, cg, async_method, in_class);
    if in_class {
        let cls = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"D".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        let member = class_method_expression(t, well_known_symbol(t, symbol), method, MethodKind::Method, false);
        (*member).computed = true;
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, VectorNodePtrAllocator);
            VectorNodePtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Node> {
                    __begin: {
                        t_2 = [member as *mut Node];
                        &raw const t_2
                    } as *const *mut Node,
                    __size: 1,
                },
            );
            push(out, class_decl(t, cls, std::ptr::null_mut::<Expression>(), t_3.live()) as *mut Statement);
        }
        GenContext::declare(ctx, cls, JsType::Class, false);
        push(
            out,
            CodeGen::declare(
                cg,
                make(t, id(t, cls) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
                    as *mut Expression,
                JsType::Object,
                if is_async {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"ad".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"d".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    }
                },
            ),
        );
        return true;
    }
    let value: *mut Expression = {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_3, VectorNodePtrAllocator);
        VectorNodePtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Node> {
                __begin: {
                    t_2 = [computed_method(t, well_known_symbol(t, symbol), method) as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size: 1,
            },
        );
        object(t, t_3.live()) as *mut Expression
    };
    push(
        out,
        CodeGen::declare(
            cg,
            value,
            JsType::Object,
            if is_async {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ad".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                }
            },
        ),
    );
    true
}

pub unsafe fn gen_disposable_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    gen_disposable_value(ctx, cg, out, false)
}

pub unsafe fn gen_async_disposable_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    gen_disposable_value(ctx, cg, out, true)
}

// --- ResizableBufferDecl ----------------------------------------------------

pub static RESIZABLE_BUFFER_MAX_LENGTH: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_max_length() {
    Tunable::construct(
        RESIZABLE_BUFFER_MAX_LENGTH.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBufferDecl.max_length".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest initial byte length of a resizable buffer".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_MAX_BYTE_LENGTH_LOG2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_max_byte_length_log2() {
    Tunable::construct(
        RESIZABLE_BUFFER_MAX_BYTE_LENGTH_LOG2.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBufferDecl.max_byte_length_log2".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
        32.0,
        0.0,
        52.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"log2 of the largest maxByteLength of a resizable buffer (Fuzzilli: randomSize(), at most 2^32)"
                .as_ptr(),
            __size: 94,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_SHARED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_shared_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_SHARED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBufferDecl.shared_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a growable SharedArrayBuffer instead of a resizable ArrayBuffer".as_ptr(),
            __size: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_TRACKING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_tracking_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_TRACKING_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBufferDecl.tracking_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a view tracks the buffer length".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_FIXED_LENGTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_fixed_length_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_FIXED_LENGTH_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBufferDecl.fixed_length_chance".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a view with an offset has a fixed length".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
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

pub unsafe fn random_buffer_plan(ctx: *mut GenContext) -> BufferPlan {
    let r = GenContext::rng(ctx);
    let mut plan = BufferPlan::new();
    plan.shared = Random::chance(r, Tunable::call(RESIZABLE_BUFFER_SHARED_CHANCE.p()));
    plan.length = random_size(r, (*ctx).env, Tunable::as_int(RESIZABLE_BUFFER_MAX_LENGTH.p()) as isize);
    // maxByteLength >= byteLength, with room to grow most of the time.
    let limit: isize = 1isize.wrapping_shl(Tunable::as_int(RESIZABLE_BUFFER_MAX_BYTE_LENGTH_LOG2.p()) as u32);
    plan.max_length = plan.length.wrapping_add(random_size(r, (*ctx).env, limit.wrapping_sub(plan.length).max(0)));
    plan
}

/// `new ArrayBuffer(n, {maxByteLength: m})`, or a SharedArrayBuffer.
pub unsafe fn new_resizable_buffer(t: *mut Tree, plan: *const BufferPlan) -> *mut Expression {
    let mut t_3 = rt::room!([*mut Node; 1]);
    rt::temp!(t_2, VectorNodePtrAllocator);
    let mut t_4 = rt::room!([*mut Expression; 2]);
    rt::temp!(t_5, VectorExpressionPtrAllocator);
    make(
        t,
        id(
            t,
            if (*plan).shared {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"SharedArrayBuffer".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ArrayBuffer".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                }
            },
        ) as *mut Expression,
        {
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_5.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_4 = [
                            num(t, (*plan).length as f64) as *mut Expression,
                            object(t, {
                                VectorNodePtrAllocator::construct_from_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Node> {
                                        __begin: {
                                            t_3 = [prop(
                                                t,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"maxByteLength".as_ptr(),
                                                    __size: 13,
                                                    _of: std::marker::PhantomData,
                                                },
                                                num(t, (*plan).max_length as f64) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_3
                                        } as *const *mut Node,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            }) as *mut Expression,
                        ];
                        &raw const t_4
                    } as *const *mut Expression,
                    __size: 2,
                },
            );
            t_5.live()
        },
    ) as *mut Expression
}

/// A view of a buffer of `byte_length` bytes: a typed array of `kind`, or a
/// DataView if `kind` is nullptr. It tracks the buffer length, or it has an
/// offset and maybe a fixed length. The offset and the length fit the
/// current byte length, so the constructor cannot throw. Sets *offset and
/// *length (-1 for a view that tracks the length) if they are not null.
pub unsafe fn new_view(
    ctx: *mut GenContext,
    buffer: basic_string_view<i8, CharTraitsI8>,
    byte_length: isize,
    kind: *const TypedArrayKind,
    offset_out: *mut isize,
    length_out: *mut isize,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let size = if !kind.is_null() { (*kind).element_size } else { 1i32 } as isize;
    rt::object!(
        args = VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Expression> {
            __begin: &[id(t, buffer) as *mut Expression] as *const [*mut Expression; 1] as *const *mut Expression,
            __size: 1
        })
    );
    let mut offset: isize = 0;
    let mut length: isize = -1;
    if !Random::chance(r, Tunable::call(RESIZABLE_BUFFER_TRACKING_CHANCE.p())) {
        offset = size.wrapping_mul(Random::range(r, 0, rt::div(byte_length, size)));
        VectorExpressionPtrAllocator::push_back_move_move(args, num(t, offset as f64) as *mut Expression);
        if Random::chance(r, Tunable::call(RESIZABLE_BUFFER_FIXED_LENGTH_CHANCE.p())) {
            length = Random::range(r, 0, rt::div(byte_length.wrapping_sub(offset), size));
            VectorExpressionPtrAllocator::push_back_move_move(args, num(t, length as f64) as *mut Expression);
        }
    }
    if !offset_out.is_null() {
        *offset_out = offset;
    }
    if !length_out.is_null() {
        *length_out = length;
    }
    make(
        t,
        id(
            t,
            basic_string_view::<i8, CharTraitsI8>::from_s(if !kind.is_null() {
                (*kind).name
            } else {
                c"DataView".as_ptr()
            }),
        ) as *mut Expression,
        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
    ) as *mut Expression
}

/// A resizable ArrayBuffer or a growable SharedArrayBuffer with a typed
/// array view, after Fuzzilli's ResizableArrayBufferGenerator and
/// GrowableSharedArrayBufferGenerator (CodeGenerators.swift:3459, :3481).
pub unsafe fn gen_resizable_buffer_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let t = self::t(ctx);
    let plan = random_buffer_plan(ctx);
    let buffer = new_resizable_buffer(t, &raw const plan);
    push(
        out,
        CodeGen::declare(
            cg,
            buffer,
            Builder::guess_type(buffer),
            if plan.shared {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"gsab".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"rab".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                }
            },
        ),
    );
    let name = last_declared(ctx);
    let view = new_view(
        ctx,
        name,
        plan.length,
        random_typed_array_kind(ctx),
        std::ptr::null_mut::<isize>(),
        std::ptr::null_mut::<isize>(),
    );
    push(
        out,
        CodeGen::declare(
            cg,
            view,
            JsType::TypedArray,
            basic_string_view::<i8, CharTraitsI8> { __data: c"ta".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        ),
    );
    true
}

// --- special values (SpecialValueDecl, CodeGen::Value) ----------------------

pub static SPECIAL_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_special_value_chance() {
    Tunable::construct(SPECIAL_VALUE_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"codegen.value.special_chance".as_ptr(), __size: 28, _of: std::marker::PhantomData }, 0.004, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that CodeGen::Value() of a number, a string or an unknown type is a native call that makes a special value".as_ptr(), __size: 118, _of: std::marker::PhantomData });
}

pub static SPECIAL_VALUE_SLICE_MAX_OFFSET: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_special_value_slice_max_offset() {
    Tunable::construct(
        SPECIAL_VALUE_SLICE_MAX_OFFSET.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SpecialValueDecl.slice_max_offset".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        12.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest offset of %ConstructSlicedString (Fuzzilli: 1-5)".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

/// A string long enough for the string shape natives: they return
/// undefined for short strings. One-byte and two-byte, as in Fuzzilli.
pub unsafe fn long_string(ctx: *mut GenContext) -> *mut Expression {
    str_(
        t(ctx),
        if Random::coin(GenContext::rng(ctx)) {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Long enough 1-byte string".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Long enoµgh 2-byte string".as_ptr(),
                __size: 26,
                _of: std::marker::PhantomData,
            }
        },
    ) as *mut Expression
}

/// A string operand for %ConstructConsString and its relatives.
pub unsafe fn string_operand(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    if Random::coin(GenContext::rng(ctx)) {
        let id = variable_of_types(
            ctx,
            initializer_list::<JsType> { __begin: &[JsType::String] as *const [JsType; 1] as *const JsType, __size: 1 },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    if Random::coin(GenContext::rng(ctx)) { long_string(ctx) } else { CodeGen::string(cg) }
}

/// A number made by a native: the hole NaN, the undefined NaN, or a heap
/// number that could be a Smi (V8CommonProfile.swift:308-321).
pub unsafe fn special_number(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let t = self::t(ctx);
    match Random::index(GenContext::rng(ctx), 3) {
        0 => native(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"GetHoleNaN".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ) as *mut Expression,
        1 => native(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"GetUndefinedNaN".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ) as *mut Expression,
        _ => {
            let mut value = variable_of_types(
                ctx,
                initializer_list::<JsType> {
                    __begin: &[JsType::Number] as *const [JsType; 1] as *const JsType,
                    __size: 1,
                },
            ) as *mut Expression;
            if value.is_null() {
                value = if Random::coin(GenContext::rng(ctx)) { CodeGen::integer(cg) } else { CodeGen::number(cg) };
            }
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                native(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"AllocateHeapNumberWithValue".as_ptr(),
                        __size: 27,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [value];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
        }
    }
}

/// A string of a special shape: cons, sliced, internalized or thin, after
/// Fuzzilli's StringShapeGenerator (V8CommonProfile.swift:323).
pub unsafe fn special_string(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let t = self::t(ctx);
    match Random::index(GenContext::rng(ctx), 4) {
        0 => {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            native(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ConstructConsString".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [string_operand(ctx, cg), long_string(ctx)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            native(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ConstructSlicedString".as_ptr(),
                    __size: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [
                                    long_string(ctx),
                                    num(
                                        t,
                                        Random::range(
                                            GenContext::rng(ctx),
                                            1,
                                            Tunable::as_int(SPECIAL_VALUE_SLICE_MAX_OFFSET.p()) as isize,
                                        ) as f64,
                                    ) as *mut Expression,
                                ];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        2 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            native(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ConstructInternalizedString".as_ptr(),
                    __size: 27,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [string_operand(ctx, cg)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        _ => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            native(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ConstructThinString".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [long_string(ctx)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
    }
}

/// A Wasm GC object (V8CommonProfile.swift:290-296). It is opaque: loads
/// give undefined, and stores and conversions throw.
pub unsafe fn special_object(ctx: *mut GenContext) -> *mut Expression {
    native(
        t(ctx),
        if Random::coin(GenContext::rng(ctx)) {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"WasmStruct".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"WasmArray".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            }
        },
        &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
    ) as *mut Expression
}

pub static SPECIAL_VALUE_DECL_OBJECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_special_value_decl_object_chance() {
    Tunable::construct(
        SPECIAL_VALUE_DECL_OBJECT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SpecialValueDecl.object_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that SpecialValueDecl makes a Wasm struct or array".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SPECIAL_VALUE_DECL_STRING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_special_value_decl_string_chance() {
    Tunable::construct(
        SPECIAL_VALUE_DECL_STRING_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SpecialValueDecl.string_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a special value that is not an object is a string rather than a number".as_ptr(),
            __size: 87,
            _of: std::marker::PhantomData,
        },
    );
}

/// `let v = %native(...)` of a special value. These natives cannot throw
/// with --fuzzing.
pub unsafe fn gen_special_value_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    if Random::chance(r, Tunable::call(SPECIAL_VALUE_DECL_OBJECT_CHANCE.p())) {
        // Unknown type: generators that store into objects must not pick it.
        push(
            out,
            CodeGen::declare(
                cg,
                special_object(ctx),
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"w".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else if Random::chance(r, Tunable::call(SPECIAL_VALUE_DECL_STRING_CHANCE.p())) {
        push(
            out,
            CodeGen::declare(
                cg,
                special_string(ctx, cg),
                JsType::String,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"s".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(
            out,
            CodeGen::declare(
                cg,
                special_number(ctx, cg),
                JsType::Number,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    true
}

/// For CodeGen::Value(). With a small probability, it returns a call of a
/// native that makes a special value of `type`. Examples are a hole NaN, a
/// thin string and a Wasm struct. In all other cases, it returns nullptr.
pub unsafe fn maybe_special_value(cg: *mut CodeGen, type_: JsType) -> *mut Expression {
    let ctx = CodeGen::ctx(cg);
    if !matches!(type_, JsType::Number | JsType::String | JsType::Unknown) {
        return std::ptr::null_mut::<Expression>();
    }
    if !Random::chance(GenContext::rng(ctx), Tunable::call(SPECIAL_VALUE_CHANCE.p())) {
        return std::ptr::null_mut::<Expression>();
    }
    match type_ {
        JsType::Number => special_number(ctx, cg),
        JsType::String => special_string(ctx, cg),
        _ => match Random::index(GenContext::rng(ctx), 3) {
            0 => special_number(ctx, cg),
            1 => special_string(ctx, cg),
            _ => {
                // Opaque objects make conversions throw: not in code that must
                // not throw.
                if (*ctx).cannot_throw { special_number(ctx, cg) } else { special_object(ctx) }
            }
        },
    }
}

// --- ResizableBuffer --------------------------------------------------------

pub static RESIZABLE_BUFFER_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_reuse_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_REUSE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.reuse_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability to act on a visible resizable buffer instead of a new one".as_ptr(),
            __size: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_MAX_VIEWS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_max_views() {
    Tunable::construct(
        RESIZABLE_BUFFER_MAX_VIEWS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.max_views".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most views of the buffer".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_DATA_VIEW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_data_view_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_DATA_VIEW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.data_view_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a view is a DataView".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_MIN_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_min_ops() {
    Tunable::construct(
        RESIZABLE_BUFFER_MIN_OPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.min_ops".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest operations on the views and the buffer".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_max_ops() {
    Tunable::construct(
        RESIZABLE_BUFFER_MAX_OPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.max_ops".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most operations on the views and the buffer".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_RESIZE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_resize_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_RESIZE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.resize_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an operation resizes or grows the buffer".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_BUILTIN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_builtin_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_BUILTIN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.builtin_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an operation calls a TypedArray builtin".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_JIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_jit_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_JIT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.jit_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that the element accesses are in a function that is optimized, then called after a resize"
                    .as_ptr(),
            __size: 101,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_EDGE_INDEX_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_edge_index_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_EDGE_INDEX_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.edge_index_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an element access uses length - 1 or length instead of an index inside the view"
                .as_ptr(),
            __size: 96,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_LITTLE_ENDIAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_little_endian_chance() {
    Tunable::construct(
        RESIZABLE_BUFFER_LITTLE_ENDIAN_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.little_endian_chance".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a DataView access passes littleEndian".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

/// A view that the generator made, and what it knows about it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ViewInfo {
    pub name: basic_string_view<i8, CharTraitsI8>,
    /// nullptr for a DataView
    pub kind: *const TypedArrayKind,
    pub offset: isize,
    /// elements (bytes of a DataView), -1 if it tracks
    pub length: isize,
}

impl ViewInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: basic_string_view::<i8, CharTraitsI8>::new(),
            kind: std::ptr::null::<TypedArrayKind>(),
            offset: 0,
            length: -1,
        }
    }
}

pub unsafe fn element_size(view: *const ViewInfo) -> isize {
    (if !(*view).kind.is_null() { (*(*view).kind).element_size } else { 1i32 }) as isize
}

/// True if the view is inside a buffer of `byte_length` bytes. Methods of a
/// view that is out of bounds throw a type_error.
pub unsafe fn in_bounds(view: *const ViewInfo, byte_length: isize) -> bool {
    if (*view).offset > byte_length {
        return false;
    }
    (*view).length < 0 || (*view).offset.wrapping_add((*view).length.wrapping_mul(element_size(view))) <= byte_length
}

/// The current number of elements (or bytes of a DataView) of the view.
pub unsafe fn current_length(view: *const ViewInfo, byte_length: isize) -> isize {
    if !in_bounds(view, byte_length) {
        return 0;
    }
    if (*view).length >= 0 {
        return (*view).length;
    }
    rt::div(byte_length.wrapping_sub((*view).offset), element_size(view))
}

/// A value for an element of `view`: a BigInt for the BigInt arrays. Never
/// a symbol or an object, so the conversion of the value cannot throw.
pub unsafe fn element_value(ctx: *mut GenContext, cg: *mut CodeGen, view: *const ViewInfo) -> *mut Expression {
    let bigint = !(*view).kind.is_null() && (*(*view).kind).bigint;
    if Random::coin(GenContext::rng(ctx)) {
        let id = variable_of_types(
            ctx,
            initializer_list::<JsType> {
                __begin: &[if bigint { JsType::BigInt } else { JsType::Number }] as *const [JsType; 1] as *const JsType,
                __size: 1,
            },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    if bigint { CodeGen::bigint(cg) } else { CodeGen::number(cg) }
}

/// An index of `view`: inside the view, `length - 1` or `length`.
pub unsafe fn element_index(ctx: *mut GenContext, view: *const ViewInfo, current: isize) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::chance(r, Tunable::call(RESIZABLE_BUFFER_EDGE_INDEX_CHANCE.p())) {
        let length = member(
            t,
            id(t, (*view).name) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"length".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression;
        return if Random::coin(r) {
            binary(t, BinaryOp::Sub, length, num(t, 1.0) as *mut Expression) as *mut Expression
        } else {
            length
        };
    }
    num(t, Random::range(r, 0, current.wrapping_sub(1).max(0)) as f64) as *mut Expression
}

/// The element types of the DataView get and set methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewType {
    pub name: *const i8,
    pub size: i32,
    pub bigint: bool,
}

pub static DATA_VIEW_TYPES: rt::Const<[DataViewType; 11]> = rt::Const::new([
    DataViewType { name: c"Int8".as_ptr(), size: 1, bigint: false },
    DataViewType { name: c"Uint8".as_ptr(), size: 1, bigint: false },
    DataViewType { name: c"Int16".as_ptr(), size: 2, bigint: false },
    DataViewType { name: c"Uint16".as_ptr(), size: 2, bigint: false },
    DataViewType { name: c"Float16".as_ptr(), size: 2, bigint: false },
    DataViewType { name: c"Int32".as_ptr(), size: 4, bigint: false },
    DataViewType { name: c"Uint32".as_ptr(), size: 4, bigint: false },
    DataViewType { name: c"Float32".as_ptr(), size: 4, bigint: false },
    DataViewType { name: c"Float64".as_ptr(), size: 8, bigint: false },
    DataViewType { name: c"BigInt64".as_ptr(), size: 8, bigint: true },
    DataViewType { name: c"BigUint64".as_ptr(), size: 8, bigint: true },
]);

/// The state of the buffer that ResizableBuffer acts on.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferState {
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub shared: bool,
    /// the current byteLength, -1 if not known
    pub length: isize,
    pub max_length: isize,
}

impl BufferState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { name: basic_string_view::<i8, CharTraitsI8>::new(), shared: false, length: -1, max_length: -1 }
    }
}

/// Appends `statements`, in `try { ... } catch (e) {}` if `guard`.
pub unsafe fn push_maybe_guarded(
    ctx: *mut GenContext,
    out: *mut VectorStatementPtrAllocator,
    statements: *mut VectorStatementPtrAllocator,
    guard: bool,
) {
    if !guard {
        for s in rt::values(
            VectorStatementPtrAllocator::begin(statements).__i,
            VectorStatementPtrAllocator::end(statements).__i,
        ) {
            push(out, s);
        }
        return;
    }
    push(
        out,
        try_(
            t(ctx),
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(statements)).0,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"e".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            &mut rt::scoped(VectorStatementPtrAllocator::new()).0,
            std::ptr::null_mut::<VectorStatementPtrAllocator>(),
        ) as *mut Statement,
    );
}

/// `buffer.resize(n)`, or `buffer.grow(n)` for a SharedArrayBuffer. If the
/// state is known, n is a length that the buffer accepts: shrink or grow
/// within maxByteLength, and only grow a SharedArrayBuffer. Fuzzilli:
/// ResizableBufferResizeGenerator and GrowableSharedBufferGrowGenerator
/// (CodeGenerators.swift:3637, :3653).
pub unsafe fn resize_op(ctx: *mut GenContext, buffer: *mut BufferState, out: *mut VectorStatementPtrAllocator) {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let known = (*buffer).length >= 0;
    let length: isize = if known {
        // At most max_length bytes more: a huge length is slow to fill.
        let low: isize = if (*buffer).shared { (*buffer).length } else { 0 };
        Random::range(
            r,
            low,
            (*buffer)
                .max_length
                .min((*buffer).length.wrapping_add(Tunable::as_int(RESIZABLE_BUFFER_MAX_LENGTH.p()) as isize)),
        )
    } else {
        random_size(r, (*ctx).env, Tunable::as_int(RESIZABLE_BUFFER_MAX_LENGTH.p()) as isize)
    };
    let call: *mut Expression = {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        call_method(
            t,
            id(t, (*buffer).name) as *mut Expression,
            if (*buffer).shared {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"grow".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"resize".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                }
            },
            {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [num(t, length as f64) as *mut Expression];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_3.live()
            },
        ) as *mut Expression
    };
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Statement> {
                __begin: {
                    t_2 = [expr_stmt(t, call) as *mut Statement];
                    &raw const t_2
                } as *const *mut Statement,
                __size: 1,
            },
        );
        push_maybe_guarded(ctx, out, t_3.live(), !known);
    }
    (*buffer).length = if known { length } else { -1 };
}

/// `x = ta[i]` or `ta[i] = v`. Element accesses do not throw, also out of
/// bounds.
pub unsafe fn element_op(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *const BufferState,
    out: *mut VectorStatementPtrAllocator,
) {
    let t = self::t(ctx);
    let current: isize = if (*buffer).length >= 0 { current_length(view, (*buffer).length) } else { 0 };
    let element =
        index(t, id(t, (*view).name) as *mut Expression, element_index(ctx, view, current)) as *mut Expression;
    if Random::coin(GenContext::rng(ctx)) {
        push(
            out,
            CodeGen::declare(
                cg,
                element,
                if (*(*view).kind).bigint { JsType::Unknown } else { JsType::Number },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        push(
            out,
            CodeGen::stmt(cg, assign(t, element, element_value(ctx, cg, view), AssignOp::Assign) as *mut Expression),
        );
    }
}

/// `dv.getInt16(offset, le)` or `dv.setFloat64(offset, v, le)` with an
/// offset of the right type. Unguarded if the access is in bounds.
pub unsafe fn data_view_op(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *const BufferState,
    out: *mut VectorStatementPtrAllocator,
) {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let type_ = (DATA_VIEW_TYPES.p() as *const DataViewType)
        .add(Random::index(r, size_of::<[DataViewType; 11]>() / size_of::<DataViewType>()));
    let current: isize = if (*buffer).length >= 0 { current_length(view, (*buffer).length) } else { -1 };
    let in_bounds = current >= (*type_).size as isize;
    let offset: *mut Expression =
        if in_bounds && !Random::chance(r, Tunable::call(RESIZABLE_BUFFER_EDGE_INDEX_CHANCE.p())) {
            num(t, Random::range(r, 0, current.wrapping_sub((*type_).size as isize)) as f64) as *mut Expression
        } else {
            // The last element, or one byte past it.
            binary(
                t,
                BinaryOp::Sub,
                member(
                    t,
                    id(t, (*view).name) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"byteLength".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                num(t, (*type_).size.wrapping_sub(if Random::coin(r) { 0 } else { 1 }) as f64) as *mut Expression,
            ) as *mut Expression
        };
    let guard = !in_bounds || !(*offset).base.is::<{ NumericLiteral::KIND as u8 }>();
    rt::object!(
        args = VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Expression> {
            __begin: &[offset] as *const [*mut Expression; 1] as *const *mut Expression,
            __size: 1
        })
    );
    let is_set = Random::coin(r);
    if is_set {
        VectorExpressionPtrAllocator::push_back_move_move(
            args,
            if (*type_).bigint { CodeGen::bigint(cg) } else { CodeGen::number(cg) },
        );
    }
    if Random::chance(r, Tunable::call(RESIZABLE_BUFFER_LITTLE_ENDIAN_CHANCE.p())) {
        VectorExpressionPtrAllocator::push_back_move_move(args, CodeGen::boolean(cg));
    }
    let call: *mut Expression = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        call_method(
            t,
            id(t, (*view).name) as *mut Expression,
            <basic_string<i8>>::to_string_view({
                add_move_str(
                    t_4.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            if is_set { rt::literal(b"set\0") } else { rt::literal(b"get\0") } as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    (*type_).name,
                );
                t_4.live()
            }),
            {
                VectorExpressionPtrAllocator::construct_copy(t_3.p(), args);
                t_3.live()
            },
        ) as *mut Expression
    };
    if is_set {
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_4.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_2 = [expr_stmt(t, call) as *mut Statement];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            push_maybe_guarded(ctx, out, t_4.live(), guard);
        }
    } else if guard {
        {
            rt::object!(
                VectorStatementPtrAllocator,
                range = CodeGen::declare_guarded(
                    cg,
                    call,
                    JsType::Unknown,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData
                    }
                )
            );
            for s in
                rt::values(VectorStatementPtrAllocator::begin(range).__i, VectorStatementPtrAllocator::end(range).__i)
            {
                push(out, s);
            }
        }
    } else {
        push(
            out,
            CodeGen::declare(
                cg,
                call,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
}

/// A TypedArray builtin on `view`. It throws for a view that is out of
/// bounds, and set() and with() also throw for some indices and lengths:
/// these calls are guarded.
pub unsafe fn builtin_op(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *const BufferState,
    out: *mut VectorStatementPtrAllocator,
) {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let in_bounds = (*buffer).length >= 0 && self::in_bounds(view, (*buffer).length);
    let v = id(t, (*view).name);
    let method = basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
        r,
        initializer_list::<*const i8> {
            __begin: &[
                c"fill".as_ptr(),
                c"set".as_ptr(),
                c"subarray".as_ptr(),
                c"slice".as_ptr(),
                c"indexOf".as_ptr(),
                c"includes".as_ptr(),
                c"at".as_ptr(),
                c"copyWithin".as_ptr(),
                c"sort".as_ptr(),
                c"reverse".as_ptr(),
                c"join".as_ptr(),
                c"toReversed".as_ptr(),
                c"with".as_ptr(),
                c"lastIndexOf".as_ptr(),
                c"entries".as_ptr(),
            ] as *const [*const i8; 15] as *const *const i8,
            __size: 15,
        },
    ));
    rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
    let mut guard = !in_bounds;
    if eq(
        method,
        basic_string_view::<i8, CharTraitsI8> { __data: c"fill".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) || eq(
        method,
        basic_string_view::<i8, CharTraitsI8> { __data: c"indexOf".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) || eq(
        method,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"includes".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        method,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"lastIndexOf".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, element_value(ctx, cg, view));
    } else if eq(
        method,
        basic_string_view::<i8, CharTraitsI8> { __data: c"set".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_2 = [element_value(ctx, cg, view)];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size: 1,
                },
            );
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, array(t, t_3.live()) as *mut Expression);
        }
        guard = true;
    } else if eq(
        method,
        basic_string_view::<i8, CharTraitsI8> { __data: c"with".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, CodeGen::integer(cg));
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, element_value(ctx, cg, view));
        guard = true;
    } else if eq(
        method,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"subarray".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        method,
        basic_string_view::<i8, CharTraitsI8> { __data: c"slice".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) || eq(
        method,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"copyWithin".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
    ) {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, CodeGen::integer(cg));
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, CodeGen::integer(cg));
    } else if eq(
        method,
        basic_string_view::<i8, CharTraitsI8> { __data: c"at".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    ) {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, num(t, -1.0) as *mut Expression);
    }
    let mut call = call_method(
        t,
        v as *mut Expression,
        method,
        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
    ) as *mut Expression;
    if eq(
        method,
        basic_string_view::<i8, CharTraitsI8> { __data: c"entries".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_2 = [spread(t, call) as *mut Expression];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size: 1,
                },
            );
            call = array(t, t_3.live()) as *mut Expression;
        } // run the iterator
    }
    if guard {
        {
            rt::object!(
                VectorStatementPtrAllocator,
                range = CodeGen::declare_guarded(
                    cg,
                    call,
                    JsType::Unknown,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"v".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData
                    }
                )
            );
            for s in
                rt::values(VectorStatementPtrAllocator::begin(range).__i, VectorStatementPtrAllocator::end(range).__i)
            {
                push(out, s);
            }
        }
    } else {
        push(
            out,
            CodeGen::declare(
                cg,
                call,
                JsType::Unknown,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
}

pub static RESIZABLE_BUFFER_JIT_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_jit_warmup_calls() {
    Tunable::construct(
        RESIZABLE_BUFFER_JIT_WARMUP_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ResizableBuffer.jit_warmup_calls".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"calls of the access function before it is optimized".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static RESIZABLE_BUFFER_TURBOFAN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_resizable_buffer_turbofan_chance() {
    Tunable::construct(RESIZABLE_BUFFER_TURBOFAN_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.ResizableBuffer.turbofan_chance".as_ptr(), __size: 42, _of: std::marker::PhantomData }, 0.6, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall for the access function".as_ptr(), __size: 104, _of: std::marker::PhantomData });
}

/// A function that loads and stores elements of its view argument. It is
/// warmed up on `view`, optimized and called. Then the buffer gets a new
/// length, and the optimized code runs again.
pub unsafe fn jit_access(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *mut BufferState,
    mut out: *mut VectorStatementPtrAllocator,
) {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let mut fn_ = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let v = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let i = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let x = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let mut last = binary(
        t,
        BinaryOp::Sub,
        member(
            t,
            id(t, v) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"length".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        num(t, 1.0) as *mut Expression,
    ) as *mut Expression;
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    if Random::coin(r) {
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            CodeGen::stmt(
                cg,
                assign(
                    t,
                    index(t, id(t, v) as *mut Expression, id(t, i) as *mut Expression) as *mut Expression,
                    id(t, x) as *mut Expression,
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
    }
    if Random::coin(r) {
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            CodeGen::stmt(
                cg,
                assign(
                    t,
                    index(t, id(t, v) as *mut Expression, last) as *mut Expression,
                    id(t, x) as *mut Expression,
                    AssignOp::Assign,
                ) as *mut Expression,
            ),
        );
        last = binary(
            t,
            BinaryOp::Sub,
            member(
                t,
                id(t, v) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"length".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            num(t, 1.0) as *mut Expression,
        ) as *mut Expression;
    }
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut body,
        return_(
            t,
            if Random::coin(r) {
                index(t, id(t, v) as *mut Expression, id(t, i) as *mut Expression)
            } else {
                index(t, id(t, v) as *mut Expression, last)
            } as *mut Expression,
        ) as *mut Statement,
    );
    {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 3]);
        rt::temp!(t_4, VectorStringViewAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        push(
            out,
            function_decl(
                t,
                fn_,
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_4.p(),
                        InitializerListStringView {
                            __begin: {
                                t_2 = [v, i, x];
                                &raw const t_2
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 3,
                        },
                    );
                    t_4.live()
                },
                {
                    *t_3.p() = VectorStatementPtrAllocator::new_move(&raw mut body);
                    t_3.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, fn_, JsType::Function, false);
    let current: isize = if (*buffer).length >= 0 { current_length(view, (*buffer).length) } else { 0 };
    let call = JitAccessClosure {
        out: &raw mut out,
        cg,
        t: &raw mut t,
        fn_: &raw mut fn_,
        view,
        ctx,
        current: &raw const current,
    };
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_4, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"PrepareFunctionForOptimization".as_ptr(),
                        __size: 30,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, fn_) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    let mut k: i32 = 0;
    while k < Tunable::as_int(RESIZABLE_BUFFER_JIT_WARMUP_CALLS.p()) {
        JitAccessClosure::call(&raw const call);
        k += 1;
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    t,
                    if Random::chance(r, Tunable::call(RESIZABLE_BUFFER_TURBOFAN_CHANCE.p())) {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"OptimizeFunctionOnNextCall".as_ptr(),
                            __size: 26,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"OptimizeMaglevOnNextCall".as_ptr(),
                            __size: 24,
                            _of: std::marker::PhantomData,
                        }
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, fn_) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    JitAccessClosure::call(&raw const call);
    resize_op(ctx, buffer, out);
    JitAccessClosure::call(&raw const call);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitAccessClosure {
    pub out: *mut *mut VectorStatementPtrAllocator,
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub fn_: *mut basic_string_view<i8, CharTraitsI8>,
    pub view: *const ViewInfo,
    pub ctx: *mut GenContext,
    pub current: *const isize,
}

impl JitAccessClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut t = rt::room!([*mut Expression; 3]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            push(
                *(*this).out,
                CodeGen::stmt(
                    (*this).cg,
                    call(*(*this).t, id(*(*this).t, *(*this).fn_) as *mut Expression, {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [
                                        id(*(*this).t, (*(*this).view).name) as *mut Expression,
                                        element_index((*this).ctx, (*this).view, *(*this).current),
                                        element_value((*this).ctx, (*this).cg, (*this).view),
                                    ];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 3,
                            },
                        );
                        t_2.live()
                    }) as *mut Expression,
                ),
            );
        }
    }
}

/// A resizable buffer (new, or visible) with 1-3 views of all typed array
/// kinds and DataView. Then element and DataView accesses, resizes, accesses
/// at the edges and TypedArray builtins (gap report, item 4). Fuzzilli acts
/// on such buffers with TypedArrayFromBufferGenerator,
/// DataViewFromBufferGenerator, TypedArrayLastIndexGenerator (:460-485) and
/// the resize generators (:3637, :3653).
pub unsafe fn gen_resizable_buffer(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut buffer = BufferState::new();
    let mut shared = false;
    let mut visible = basic_string_view::<i8, CharTraitsI8>::new();
    if Random::chance(r, Tunable::call(RESIZABLE_BUFFER_REUSE_CHANCE.p())) {
        visible = visible_resizable_buffer(ctx, &raw mut shared);
    }
    if !visible.empty() {
        buffer.name = visible;
        buffer.shared = shared;
    } else {
        let plan = random_buffer_plan(ctx);
        let init = new_resizable_buffer(t, &raw const plan);
        push(
            out,
            CodeGen::declare(
                cg,
                init,
                Builder::guess_type(init),
                if plan.shared {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"gsab".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"rab".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    }
                },
            ),
        );
        buffer.name = last_declared(ctx);
        buffer.shared = plan.shared;
        buffer.length = plan.length;
        buffer.max_length = plan.max_length;
    }
    rt::scoped!(VectorViewInfoAllocator, views = VectorViewInfoAllocator::new());
    let count: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(RESIZABLE_BUFFER_MAX_VIEWS.p()).wrapping_sub(1), 0.5));
    for _ in 0..count {
        let mut view = ViewInfo::new();
        if !Random::chance(r, Tunable::call(RESIZABLE_BUFFER_DATA_VIEW_CHANCE.p())) {
            view.kind = random_typed_array_kind(ctx);
        }
        let init: *mut Expression = if buffer.length >= 0 {
            new_view(ctx, buffer.name, buffer.length, view.kind, &raw mut view.offset, &raw mut view.length)
        } else {
            // The length is not known: a view that tracks it is always valid.
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                make(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8>::from_s(if !view.kind.is_null() {
                            (*view.kind).name
                        } else {
                            c"DataView".as_ptr()
                        }),
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, buffer.name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression
            }
        };
        push(
            out,
            CodeGen::declare(
                cg,
                init,
                Builder::guess_type(init),
                if !view.kind.is_null() {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"ta".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"dv".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    }
                },
            ),
        );
        view.name = last_declared(ctx);
        VectorViewInfoAllocator::push_back_5(&raw mut views, &raw const view);
    }
    rt::scoped!(VectorViewInfoPtrAllocator, typed = VectorViewInfoPtrAllocator::new());
    for view in
        rt::each(VectorViewInfoAllocator::begin(&raw mut views).__i, VectorViewInfoAllocator::end(&raw mut views).__i)
    {
        if !(*view).kind.is_null() {
            VectorViewInfoPtrAllocator::push_back_move_move(&raw mut typed, view);
        }
    }
    if !VectorViewInfoPtrAllocator::empty(&raw const typed)
        && Random::chance(r, Tunable::call(RESIZABLE_BUFFER_JIT_CHANCE.p()))
    {
        jit_access(ctx, cg, *Random::pick_ref::<*const ViewInfo>(r, &raw mut typed), &raw mut buffer, out);
    }
    let ops = Random::range(
        r,
        Tunable::as_int(RESIZABLE_BUFFER_MIN_OPS.p()) as isize,
        Tunable::as_int(RESIZABLE_BUFFER_MIN_OPS.p()).max(Tunable::as_int(RESIZABLE_BUFFER_MAX_OPS.p())) as isize,
    ) as i32;
    for _ in 0..ops {
        if Random::chance(r, Tunable::call(RESIZABLE_BUFFER_RESIZE_CHANCE.p())) {
            resize_op(ctx, &raw mut buffer, out);
            continue;
        }
        let mut view = Random::pick_ref::<ViewInfo>(r, &raw mut views) as *const ViewInfo;
        if (*view).kind.is_null() {
            data_view_op(ctx, cg, view, &raw const buffer, out);
        } else if Random::chance(r, Tunable::call(RESIZABLE_BUFFER_BUILTIN_CHANCE.p())) {
            builtin_op(ctx, cg, view, &raw const buffer, out);
        } else {
            element_op(ctx, cg, view, &raw const buffer, out);
        }
    }
    true
}

// --- using, for-of with using, DisposableStack ------------------------------

pub static USING_REUSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_reuse_chance() {
    Tunable::construct(
        USING_REUSE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UsingDecl.reuse_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that `using` binds a visible disposable value when one exists".as_ptr(),
            __size: 73,
            _of: std::marker::PhantomData,
        },
    );
}

pub static USING_NULLISH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_nullish_chance() {
    Tunable::construct(
        USING_NULLISH_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UsingDecl.nullish_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that `using` binds null or undefined, which it accepts".as_ptr(),
            __size: 66,
            _of: std::marker::PhantomData,
        },
    );
}

pub static USING_STACK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_stack_chance() {
    Tunable::construct(
        USING_STACK_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UsingDecl.stack_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that `using` binds a new DisposableStack or AsyncDisposableStack".as_ptr(),
            __size: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static USING_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_max_statements() {
    Tunable::construct(
        USING_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.UsingDecl.max_statements".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in the block before the disposal".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static USING_GUARD_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_using_guard_chance() {
    Tunable::construct(USING_GUARD_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.UsingDecl.guard_chance".as_ptr(), __size: 33, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the block is in a try statement, so that an error of the dispose method does not end the program".as_ptr(), __size: 113, _of: std::marker::PhantomData });
}

/// A value for `using` (or `await using`): a visible disposable, a new one,
/// a new DisposableStack, null or undefined.
pub unsafe fn using_operand(ctx: *mut GenContext, cg: *mut CodeGen, is_await: bool) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::chance(r, Tunable::call(USING_NULLISH_CHANCE.p())) {
        return CodeGen::nullish(cg);
    }
    if Random::chance(r, Tunable::call(USING_REUSE_CHANCE.p())) {
        rt::object!(VectorStringViewAllocator, names = visible_disposables(ctx, is_await));
        if !VectorStringViewAllocator::empty(names) {
            return id(t, *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, names)) as *mut Expression;
        }
    }
    if Random::chance(r, Tunable::call(USING_STACK_CHANCE.p())) {
        return make(
            t,
            id(
                t,
                if is_await && Random::coin(r) {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"AsyncDisposableStack".as_ptr(),
                        __size: 20,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"DisposableStack".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    }
                },
            ) as *mut Expression,
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ) as *mut Expression;
    }
    let async_symbol = is_await && Random::coin(r);
    let method = dispose_method(ctx, cg, async_symbol && Random::coin(r), /* in_class= */ false);
    {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_3, VectorNodePtrAllocator);
        VectorNodePtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Node> {
                __begin: {
                    t_2 = [computed_method(
                        t,
                        well_known_symbol(
                            t,
                            if async_symbol {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"asyncDispose".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"dispose".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        ),
                        method,
                    ) as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size: 1,
            },
        );
        object(t, t_3.live()) as *mut Expression
    }
}

/// `{ using x = <disposable>; ... }`: code with x visible, then the disposal
/// at the end of the block. After Fuzzilli's DisposableObjVariableGenerator
/// and its relatives (CodeGenerators.swift:825-852), which use real
/// disposables.
pub unsafe fn using_block(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    is_await: bool,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let init = using_operand(ctx, cg, is_await);
    let name = Builder::fresh_name(
        (*ctx).builder,
        if is_await {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"await_using_var".as_ptr(),
                __size: 15,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"using_var".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            }
        },
    );
    rt::object!(inner = GenContext::inner(ctx, false, false));
    GenContext::declare(inner, name, JsType::Object, /* is_constant= */ true);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        body = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
            __begin: &[declare(t, if is_await { VariableKind::AwaitUsing } else { VariableKind::Using }, name, init)
                as *mut Statement] as *const [*mut Statement; 1] as *const *mut Statement,
            __size: 1
        })
    );
    {
        rt::object!(
            VectorStatementPtrAllocator,
            range = CodeGen::body(
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(USING_MAX_STATEMENTS.p()).wrapping_sub(1),
                    0.5
                ))
            )
        );
        for s in rt::values(VectorStatementPtrAllocator::begin(range).__i, VectorStatementPtrAllocator::end(range).__i)
        {
            VectorStatementPtrAllocator::push_back(body, s);
        }
    }
    if Random::chance(r, Tunable::call(USING_GUARD_CHANCE.p())) {
        push(
            out,
            try_(
                t,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
                Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"e".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                &mut rt::scoped(VectorStatementPtrAllocator::new()).0,
                std::ptr::null_mut::<VectorStatementPtrAllocator>(),
            ) as *mut Statement,
        );
    } else {
        push(out, block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement);
    }
    true
}

pub static FOR_OF_USING_MAX_VALUES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_using_max_values() {
    Tunable::construct(
        FOR_OF_USING_MAX_VALUES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfUsing.max_values".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most disposable values that the loop iterates over".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static FOR_OF_USING_GENERATOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_using_generator_chance() {
    Tunable::construct(FOR_OF_USING_GENERATOR_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.ForOfUsing.generator_chance".as_ptr(), __size: 38, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that an async loop iterates over an async generator that yields the values instead of an array".as_ptr(), __size: 106, _of: std::marker::PhantomData });
}

pub static FOR_OF_USING_AWAIT_USING_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_for_of_using_await_using_chance() {
    Tunable::construct(
        FOR_OF_USING_AWAIT_USING_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ForOfUsing.await_using_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of `await using` in an async context".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

/// `for (using x of [d1, d2])`, `for (await using x of ...)` and
/// `for await (using x of g())` over an async generator that yields
/// disposables. Fuzzilli: ForOfWithUsingLoopGenerator and its three
/// relatives (CodeGenerators.swift:2912-2948), DisposableArrayGenerator and
/// AsyncIterableDisposableGenerator (:3794-3821).
pub unsafe fn gen_for_of_using(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let in_async = (*ctx).syntax.in_async && !(*ctx).syntax.in_static_block;
    let await_using = in_async && Random::chance(r, Tunable::call(FOR_OF_USING_AWAIT_USING_CHANCE.p()));
    let for_await = in_async && Random::coin(r);
    let count: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(FOR_OF_USING_MAX_VALUES.p()).wrapping_sub(1), 0.5));
    rt::scoped!(VectorExpressionPtrAllocator, values = VectorExpressionPtrAllocator::new());
    for _ in 0..count {
        VectorExpressionPtrAllocator::push_back_move_move(
            &raw mut values,
            using_operand(ctx, cg, await_using || for_await),
        );
    }
    let iterable: *mut Expression = if for_await && Random::chance(r, Tunable::call(FOR_OF_USING_GENERATOR_CHANCE.p()))
    {
        let gen_ = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"g".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
        for value in rt::values(
            VectorExpressionPtrAllocator::begin(&raw mut values).__i,
            VectorExpressionPtrAllocator::end(&raw mut values).__i,
        ) {
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut body,
                CodeGen::stmt(cg, yield_(t, value, false) as *mut Expression),
            );
        }
        push(
            out,
            function_decl(
                t,
                gen_,
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
                /* is_async= */ true,
                /* is_generator= */ true,
            ) as *mut Statement,
        );
        GenContext::declare(ctx, gen_, JsType::Function, false);
        call(t, id(t, gen_) as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0)
            as *mut Expression
    } else {
        array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut values)).0) as *mut Expression
    };
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(inner = GenContext::inner(ctx, true, false));
    GenContext::declare(inner, name, JsType::Object, /* is_constant= */ true);
    let mut icg = CodeGen::new(inner);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::small_count(r, Tunable::as_int(USING_MAX_STATEMENTS.p()).wrapping_sub(1), 0.5))
        )
    );
    let loop_ = for_of(
        t,
        if await_using { VariableKind::AwaitUsing } else { VariableKind::Using },
        name,
        iterable,
        block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement,
        for_await,
    ) as *mut Statement;
    if Random::chance(r, Tunable::call(USING_GUARD_CHANCE.p())) {
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_4.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_2 = [loop_];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            push(
                out,
                try_(
                    t,
                    t_4.live(),
                    Builder::fresh_name(
                        (*ctx).builder,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"e".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    {
                        *t_3.p() = VectorStatementPtrAllocator::new();
                        t_3.live()
                    },
                    std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                ) as *mut Statement,
            );
        }
    } else {
        push(out, loop_);
    }
    true
}

pub static DISPOSABLE_STACK_MIN_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_min_ops() {
    Tunable::construct(
        DISPOSABLE_STACK_MIN_OPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableStackOps.min_ops".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        1.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest use, adopt and defer calls".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPOSABLE_STACK_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_max_ops() {
    Tunable::construct(
        DISPOSABLE_STACK_MAX_OPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableStackOps.max_ops".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most use, adopt and defer calls".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPOSABLE_STACK_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_throw_chance() {
    Tunable::construct(
        DISPOSABLE_STACK_THROW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableStackOps.throw_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callback throws, so that the disposal makes SuppressedError chains".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPOSABLE_STACK_GENERATED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_generated_chance() {
    Tunable::construct(
        DISPOSABLE_STACK_GENERATED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableStackOps.generated_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callback that does not throw has a generated body".as_ptr(),
            __size: 68,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPOSABLE_STACK_MOVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_move_chance() {
    Tunable::construct(
        DISPOSABLE_STACK_MOVE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableStackOps.move_chance".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of move() before the disposal".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPOSABLE_STACK_DISPOSE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_disposable_stack_dispose_chance() {
    Tunable::construct(
        DISPOSABLE_STACK_DISPOSE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.DisposableStackOps.dispose_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the stack is disposed at the end".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

/// A callback for adopt() or defer(): it throws, runs generated code, or
/// stores a value. Sets *may_throw if it can throw.
pub unsafe fn stack_callback(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    is_async: bool,
    params: i32,
    may_throw: *mut bool,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(nested = GenContext::nested(ctx, true, true, is_async, false));
    rt::scoped!(VectorStringViewAllocator, names = VectorStringViewAllocator::new());
    for _ in 0..params {
        VectorStringViewAllocator::push_back_move_move(
            &raw mut names,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        GenContext::declare(nested, *VectorStringViewAllocator::back(&raw mut names), JsType::Unknown, false);
    }
    let mut inner = CodeGen::new(nested);
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    if Random::chance(r, Tunable::call(DISPOSABLE_STACK_THROW_CHANCE.p())) {
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut body,
            throw(t, plain_value(ctx, cg)) as *mut Statement,
        );
        *may_throw = true;
    } else if Random::chance(r, Tunable::call(DISPOSABLE_STACK_GENERATED_CHANCE.p())) {
        {
            rt::temp!(t_2, VectorStatementPtrAllocator);
            CodeGen::body(
                t_2.p(),
                &raw mut inner,
                nested,
                1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(DISPOSABLE_DECL_MAX_STATEMENTS.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            VectorStatementPtrAllocator::assign_move(&raw mut body, t_2.live());
        }
        *may_throw = true;
    } else {
        let target = CodeGen::mutable_variable(&raw mut inner, JsType::Unknown);
        if !target.is_null() {
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut body,
                CodeGen::stmt(
                    &raw mut inner,
                    assign(t, target as *mut Expression, plain_value(ctx, cg), AssignOp::Assign) as *mut Expression,
                ),
            );
        }
    }
    arrow(
        t,
        &mut rt::scoped(VectorStringViewAllocator::new_move(&raw mut names)).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
        is_async,
    ) as *mut Expression
}

/// A DisposableStack (or an AsyncDisposableStack in async code) with use(),
/// adopt() and defer() calls, maybe move(), then dispose() or
/// disposeAsync(). Throwing callbacks make SuppressedError chains (gap
/// report, item 5).
pub unsafe fn gen_disposable_stack_ops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let is_async = (*ctx).syntax.in_async && !(*ctx).syntax.in_static_block && Random::coin(r);
    push(
        out,
        CodeGen::declare(
            cg,
            make(
                t,
                id(
                    t,
                    if is_async {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"AsyncDisposableStack".as_ptr(),
                            __size: 20,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"DisposableStack".as_ptr(),
                            __size: 15,
                            _of: std::marker::PhantomData,
                        }
                    },
                ) as *mut Expression,
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression,
            JsType::Object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"st".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        ),
    );
    let mut stack = last_declared(ctx);
    let mut may_throw = false;
    let ops = Random::range(
        r,
        Tunable::as_int(DISPOSABLE_STACK_MIN_OPS.p()) as isize,
        Tunable::as_int(DISPOSABLE_STACK_MIN_OPS.p()).max(Tunable::as_int(DISPOSABLE_STACK_MAX_OPS.p())) as isize,
    ) as i32;
    for _ in 0..ops {
        let call: *mut Expression;
        match Random::index(r, 3) {
            0 => {
                // use() takes a disposable, null or undefined. It returns it.
                {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    call = call_method(
                        t,
                        id(t, stack) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"use".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [using_operand(ctx, cg, is_async)];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression;
                }
                may_throw = true; // the dispose method may throw
            }
            1 => {
                let mut t_2 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call = call_method(
                    t,
                    id(t, stack) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"adopt".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [
                                        plain_value(ctx, cg),
                                        stack_callback(ctx, cg, is_async, 1, &raw mut may_throw),
                                    ];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
            _ => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                call = call_method(
                    t,
                    id(t, stack) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"defer".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [stack_callback(ctx, cg, is_async, 0, &raw mut may_throw)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
        }
        push(out, CodeGen::stmt(cg, call));
    }
    if Random::chance(r, Tunable::call(DISPOSABLE_STACK_MOVE_CHANCE.p())) {
        push(
            out,
            CodeGen::declare(
                cg,
                call_method(
                    t,
                    id(t, stack) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"move".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
                ) as *mut Expression,
                JsType::Object,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"st".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        stack = last_declared(ctx);
    }
    if Random::chance(r, Tunable::call(DISPOSABLE_STACK_DISPOSE_CHANCE.p())) {
        let mut dispose = call_method(
            t,
            id(t, stack) as *mut Expression,
            if is_async {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"disposeAsync".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dispose".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                }
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ) as *mut Expression;
        if is_async {
            dispose = await_(t, dispose) as *mut Expression;
        }
        if may_throw {
            // The error is a SuppressedError when several callbacks threw.
            let error = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"e".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let suppressed = member(
                t,
                id(t, error) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"suppressed".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            );
            (*suppressed).optional = true; // the thrown value can be null
            {
                let mut t_2 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                let mut t_4 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_5, VectorStatementPtrAllocator);
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Statement> {
                        __begin: {
                            t_2 = [CodeGen::stmt(cg, dispose)];
                            &raw const t_2
                        } as *const *mut Statement,
                        __size: 1,
                    },
                );
                push(
                    out,
                    try_(
                        t,
                        t_3.live(),
                        error,
                        {
                            VectorStatementPtrAllocator::construct_from_initializer_list(
                                t_5.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t_4 = [CodeGen::stmt(
                                            cg,
                                            chain(t, suppressed as *mut Expression) as *mut Expression,
                                        )];
                                        &raw const t_4
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_5.live()
                        },
                        std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                    ) as *mut Statement,
                );
            }
        } else {
            push(out, CodeGen::stmt(cg, dispose));
        }
    }
    push(
        out,
        CodeGen::declare(
            cg,
            member(
                t,
                id(t, stack) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"disposed".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            JsType::Boolean,
            basic_string_view::<i8, CharTraitsI8> { __data: c"b".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

// --- GC and allocation natives ----------------------------------------------

/// The GC interval of %set_allocation_timeout is a process-wide setting. It
/// stays for all later programs of the d8 process (REPRL). A GC after every
/// few hundred allocations makes these programs very slow. Fuzzilli uses 0.1.
pub static ALLOCATION_TIMEOUT_INTERVAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_interval_chance() {
    Tunable::construct(
        ALLOCATION_TIMEOUT_INTERVAL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GcNative.allocation_interval_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.0,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that %SetAllocationTimeout sets a GC interval instead of -1".as_ptr(),
            __size: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ALLOCATION_TIMEOUT_MIN_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_min_interval() {
    Tunable::construct(
        ALLOCATION_TIMEOUT_MIN_INTERVAL.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GcNative.allocation_min_interval".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        1e02,
        1.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest allocation interval of %SetAllocationTimeout".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ALLOCATION_TIMEOUT_MAX_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_max_interval() {
    Tunable::construct(
        ALLOCATION_TIMEOUT_MAX_INTERVAL.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GcNative.allocation_max_interval".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        1e04,
        1.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest allocation interval of %SetAllocationTimeout".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ALLOCATION_TIMEOUT_SMALL_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_small_max() {
    Tunable::construct(
        ALLOCATION_TIMEOUT_SMALL_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GcNative.allocation_small_timeout".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        1e01,
        0.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest timeout of %SetAllocationTimeout half of the time".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ALLOCATION_TIMEOUT_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_allocation_timeout_max() {
    Tunable::construct(
        ALLOCATION_TIMEOUT_MAX.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GcNative.allocation_max_timeout".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        1e02,
        0.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest timeout of %SetAllocationTimeout".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
    );
}

/// %SetDispatchTableGCInterval(n) makes a full GC after every n new dispatch
/// handles. It is also a process-wide setting that stays for all later
/// programs of the d8 process. Fuzzilli uses 1-10, which makes these
/// programs very slow.
pub static DISPATCH_TABLE_GC_MIN_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dispatch_table_gc_min_interval() {
    Tunable::construct(
        DISPATCH_TABLE_GC_MIN_INTERVAL.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GcNative.dispatch_table_min_interval".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        1e02,
        1.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"smallest interval of %SetDispatchTableGCInterval".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static DISPATCH_TABLE_GC_MAX_INTERVAL: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_dispatch_table_gc_max_interval() {
    Tunable::construct(
        DISPATCH_TABLE_GC_MAX_INTERVAL.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GcNative.dispatch_table_max_interval".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        1e03,
        1.0,
        1e05,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest interval of %SetDispatchTableGCInterval".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static GC_NATIVE_IN_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_gc_native_in_function_chance() {
    Tunable::construct(
        GC_NATIVE_IN_FUNCTION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.GcNative.in_function_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that JitOptimize and LazyDeopt put a GC native into the function that they optimize"
                .as_ptr(),
            __size: 95,
            _of: std::marker::PhantomData,
        },
    );
}

/// `%set_allocation_timeout(interval, timeout)` with Fuzzilli's shapes
/// (V8CommonProfile.swift:117): interval -1 most of the time, small timeouts.
pub unsafe fn allocation_timeout_arguments(ret: *mut VectorExpressionPtrAllocator, ctx: *mut GenContext) {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let interval: isize = if Random::chance(r, Tunable::call(ALLOCATION_TIMEOUT_INTERVAL_CHANCE.p())) {
        Random::range(
            r,
            Tunable::as_int(ALLOCATION_TIMEOUT_MIN_INTERVAL.p()) as isize,
            Tunable::as_int(ALLOCATION_TIMEOUT_MIN_INTERVAL.p())
                .max(Tunable::as_int(ALLOCATION_TIMEOUT_MAX_INTERVAL.p())) as isize,
        )
    } else {
        -1
    };
    let timeout = Random::range(
        r,
        0,
        if Random::coin(r) {
            Tunable::as_int(ALLOCATION_TIMEOUT_SMALL_MAX.p())
        } else {
            Tunable::as_int(ALLOCATION_TIMEOUT_MAX.p())
        } as isize,
    );
    VectorExpressionPtrAllocator::construct_from_initializer_list(
        ret,
        initializer_list::<*mut Expression> {
            __begin: &[num(t, interval as f64) as *mut Expression, num(t, timeout as f64) as *mut Expression]
                as *const [*mut Expression; 2] as *const *mut Expression,
            __size: 2,
        },
    );
}

/// One GC or allocation call (V8CommonProfile.swift:103-130):
/// %MajorGCForCompilerTesting(), %set_allocation_timeout(i, t),
/// %SetDispatchTableGCInterval(n) or gc({type, execution}). This V8 has no
/// %PretenureAllocationSite (V8CommonProfile.swift:302).
pub unsafe fn gc_native_call(ctx: *mut GenContext) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    match Random::index(r, 4) {
        0 => native(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"MajorGCForCompilerTesting".as_ptr(),
                __size: 25,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ) as *mut Expression,
        1 => {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            native(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"SetAllocationTimeout".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    allocation_timeout_arguments(t_2.p(), ctx);
                    t_2.live()
                },
            ) as *mut Expression
        }
        2 => {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            native(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"SetDispatchTableGCInterval".as_ptr(),
                    __size: 26,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_3 = [num(
                                    t,
                                    Random::range(
                                        r,
                                        Tunable::as_int(DISPATCH_TABLE_GC_MIN_INTERVAL.p()) as isize,
                                        Tunable::as_int(DISPATCH_TABLE_GC_MIN_INTERVAL.p())
                                            .max(Tunable::as_int(DISPATCH_TABLE_GC_MAX_INTERVAL.p()))
                                            as isize,
                                    ) as f64,
                                ) as *mut Expression];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            ) as *mut Expression
        }
        _ => {
            rt::scoped!(VectorNodePtrAllocator, options = VectorNodePtrAllocator::new());
            if Random::coin(r) {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut options,
                    prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"type".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                        str_(
                            t,
                            if Random::coin(r) {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"major".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"minor".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        ) as *mut Expression,
                    ) as *mut Node,
                );
            }
            if Random::coin(r) {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut options,
                    prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"execution".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                        str_(
                            t,
                            if Random::coin(r) {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"sync".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"async".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        ) as *mut Expression,
                    ) as *mut Node,
                );
            }
            {
                rt::temp!(t_2, VectorNodePtrAllocator);
                let mut t_3 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_4, VectorExpressionPtrAllocator);
                call(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"gc".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    *t_2.p() = VectorNodePtrAllocator::new_move(&raw mut options);
                                    t_3 = [object(t, t_2.live()) as *mut Expression];
                                    &raw const t_3
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression
            }
        }
    }
}

pub unsafe fn gen_gc_native(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    push(out, CodeGen::stmt(cg, gc_native_call(ctx)));
    true
}

/// `%verify_type(v)` on a visible value, after Fuzzilli's
/// TurbofanVerifyTypeGenerator (V8CommonProfile.swift:232 at the comparison
/// commit). It checks the type that Turbofan inferred for v.
pub unsafe fn gen_verify_type(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let value = CodeGen::variable(cg, JsType::Unknown);
    if value.is_null() {
        return false;
    }
    {
        let mut t = rt::room!([*mut Expression; 1]);
        rt::temp!(t_2, VectorExpressionPtrAllocator);
        push(
            out,
            CodeGen::stmt(
                cg,
                native(
                    self::t(ctx),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"VerifyType".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [value as *mut Expression];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    true
}

/// For the NativeCall generator: the arguments of the natives that need a
/// fixed argument shape (a long string and an integer offset for
/// %ConstructSlicedString). Returns false for the other natives.
pub unsafe fn native_arguments_for(
    cg: *mut CodeGen,
    name: basic_string_view<i8, CharTraitsI8>,
    args: *mut VectorExpressionPtrAllocator,
) -> bool {
    let ctx = CodeGen::ctx(cg);
    let t = self::t(ctx);
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"ConstructConsString".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
    ) {
        VectorExpressionPtrAllocator::assign_initializer_list(
            args,
            initializer_list::<*mut Expression> {
                __begin: &[string_operand(ctx, cg), long_string(ctx)] as *const [*mut Expression; 2]
                    as *const *mut Expression,
                __size: 2,
            },
        );
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"ConstructSlicedString".as_ptr(),
            __size: 21,
            _of: std::marker::PhantomData,
        },
    ) {
        // An integer offset into a string that is long enough to slice.
        VectorExpressionPtrAllocator::assign_initializer_list(
            args,
            initializer_list::<*mut Expression> {
                __begin: &[
                    long_string(ctx),
                    num(
                        t,
                        Random::range(
                            GenContext::rng(ctx),
                            1,
                            Tunable::as_int(SPECIAL_VALUE_SLICE_MAX_OFFSET.p()) as isize,
                        ) as f64,
                    ) as *mut Expression,
                ] as *const [*mut Expression; 2] as *const *mut Expression,
                __size: 2,
            },
        );
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"ConstructThinString".as_ptr(),
            __size: 19,
            _of: std::marker::PhantomData,
        },
    ) {
        VectorExpressionPtrAllocator::assign_initializer_list(
            args,
            initializer_list::<*mut Expression> {
                __begin: &[long_string(ctx)] as *const [*mut Expression; 1] as *const *mut Expression,
                __size: 1,
            },
        );
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"ConstructInternalizedString".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"InternalizeString".as_ptr(),
            __size: 17,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"FlattenString".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
    ) {
        VectorExpressionPtrAllocator::assign_initializer_list(
            args,
            initializer_list::<*mut Expression> {
                __begin: &[string_operand(ctx, cg)] as *const [*mut Expression; 1] as *const *mut Expression,
                __size: 1,
            },
        );
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"AllocateHeapNumberWithValue".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    ) {
        let value = variable_of_types(
            ctx,
            initializer_list::<JsType> { __begin: &[JsType::Number] as *const [JsType; 1] as *const JsType, __size: 1 },
        ) as *mut Expression;
        VectorExpressionPtrAllocator::assign_initializer_list(
            args,
            initializer_list::<*mut Expression> {
                __begin: &[if !value.is_null() { value } else { CodeGen::number(cg) }] as *const [*mut Expression; 1]
                    as *const *mut Expression,
                __size: 1,
            },
        );
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"SetAllocationTimeout".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            allocation_timeout_arguments(t_2.p(), ctx);
            VectorExpressionPtrAllocator::assign_move(args, t_2.live());
        }
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"SetDispatchTableGCInterval".as_ptr(),
            __size: 26,
            _of: std::marker::PhantomData,
        },
    ) {
        VectorExpressionPtrAllocator::assign_initializer_list(
            args,
            initializer_list::<*mut Expression> {
                __begin: &[num(
                    t,
                    Random::range(
                        GenContext::rng(ctx),
                        Tunable::as_int(DISPATCH_TABLE_GC_MIN_INTERVAL.p()) as isize,
                        Tunable::as_int(DISPATCH_TABLE_GC_MIN_INTERVAL.p())
                            .max(Tunable::as_int(DISPATCH_TABLE_GC_MAX_INTERVAL.p())) as isize,
                    ) as f64,
                ) as *mut Expression] as *const [*mut Expression; 1] as *const *mut Expression,
                __size: 1,
            },
        );
    } else {
        return false;
    }
    true
}

/// For JitOptimize and LazyDeopt: sometimes inserts a GC or allocation
/// native at a random position of the body of the function to optimize.
pub unsafe fn maybe_insert_gc_native(ctx: *mut GenContext, cg: *mut CodeGen, body: *mut VectorStatementPtrAllocator) {
    if !Random::chance(GenContext::rng(ctx), Tunable::call(GC_NATIVE_IN_FUNCTION_CHANCE.p())) {
        return;
    }
    // Before a final return, so that the call runs.
    let mut end = VectorStatementPtrAllocator::size(body);
    if end > 0 && (**VectorStatementPtrAllocator::back(body)).base.is::<{ ReturnStatement::KIND as u8 }>() {
        end -= 1;
    }
    VectorStatementPtrAllocator::insert_move(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(body).add(Random::index(
            GenContext::rng(ctx),
            end.wrapping_add(1),
        )
            as isize)),
        &mut CodeGen::stmt(cg, gc_native_call(ctx)),
    );
}

/// The body of the UsingDecl and AwaitUsingDecl generators. It is a block
/// with a `using` (or `await using`) declaration and generated code. The
/// value is a disposable value, null or undefined.
pub unsafe fn gen_using_block(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    is_await: bool,
) -> bool {
    using_block(ctx, cg, out, is_await)
}

/// The value declarations of values_generators.cc that cannot throw. The
/// Prefix mutator uses them in addition to its own list.
pub unsafe fn cannot_throw_value_generators() -> *const VectorStringAllocator {
    if CANNOT_THROW_VALUE_GENERATORS_NAMES_GUARD.begin() {
        *CANNOT_THROW_VALUE_GENERATORS_NAMES.p() = {
            rt::temp!(t, [basic_string<i8>; 7]);
            let p = rt::operator_new(size_of::<VectorStringAllocator>()) as *mut VectorStringAllocator;
            let a = t.p() as *mut basic_string<i8>;
            <basic_string<i8>>::construct_with_s(a, c"BuiltinInstanceDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(
                a.add(1),
                c"ConstructorFunctionDecl".as_ptr(),
                rt::zeroed!(allocator<i8>),
            );
            <basic_string<i8>>::construct_with_s(a.add(2), c"IterableDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(3), c"DisposableDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(4), c"AsyncDisposableDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(5), c"ResizableBufferDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::construct_with_s(a.add(6), c"SpecialValueDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            VectorStringAllocator::construct_from_initializer_list_string_basic_string(
                p,
                initializer_list::<basic_string<i8>> { __begin: t.live() as *const basic_string<i8>, __size: 7 },
            );
            p
        };
        CANNOT_THROW_VALUE_GENERATORS_NAMES_GUARD.end();
    }
    *CANNOT_THROW_VALUE_GENERATORS_NAMES.p()
}

pub static CANNOT_THROW_VALUE_GENERATORS_NAMES: rt::Global<*const VectorStringAllocator> = rt::Global::zeroed();

pub static CANNOT_THROW_VALUE_GENERATORS_NAMES_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Registers the generators of values_generators.cc.
pub unsafe fn add_value_generators(add: *const functional::function) {
    // Value declarations that cannot throw (Fuzzilli's useInPrefix
    // generators). The Prefix mutator uses them too.
    functional::function::call(
        add,
        c"BuiltinInstanceDecl".as_ptr(),
        c"let o = new Map() / new WeakSet() / new Array(n) / Promise.resolve(v) / new TypeError(m)".as_ptr(),
        2.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_builtin_instance_decl),
    );
    functional::function::call(
        add,
        c"ConstructorFunctionDecl".as_ptr(),
        c"function C(a) { this.x = a; ... } and 1-4 new C(...)".as_ptr(),
        2.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_constructor_function_decl),
    );
    functional::function::call(
        add,
        c"IterableDecl".as_ptr(),
        c"let it = { [Symbol.iterator]() {...} }".as_ptr(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_iterable_decl),
    );
    functional::function::call(
        add,
        c"DisposableDecl".as_ptr(),
        c"let d = { [Symbol.dispose]() {...} } or a class instance".as_ptr(),
        1.0,
        GenRequirement::Recursive as u32,
        Some(gen_disposable_decl),
    );
    functional::function::call(
        add,
        c"AsyncDisposableDecl".as_ptr(),
        c"let ad = { [Symbol.asyncDispose]() {...} } or a class instance".as_ptr(),
        1.0,
        GenRequirement::Recursive as u32,
        Some(gen_async_disposable_decl),
    );
    functional::function::call(
        add,
        c"ResizableBufferDecl".as_ptr(),
        c"let rab = new ArrayBuffer(n, {maxByteLength: m}) (or a growable SharedArrayBuffer) and a view".as_ptr(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_resizable_buffer_decl),
    );
    // Operations on the new kinds of values.
    functional::function::call(add, c"ResizableBuffer".as_ptr(), c"resizable or growable buffer with typed array and DataView views, accesses at the edges, resize/grow, builtins, sometimes optimized".as_ptr(), 1.0, GenRequirement::NoRequirement as u32, Some(gen_resizable_buffer));
    functional::function::call(
        add,
        c"ForOfUsing".as_ptr(),
        c"for (using x of [d, ...]) / for (await using ...) / for await (using x of asyncGen())".as_ptr(),
        1.0,
        GenRequirement::Recursive as u32,
        Some(gen_for_of_using),
    );
    functional::function::call(
        add,
        c"DisposableStackOps".as_ptr(),
        c"new DisposableStack(): use/adopt/defer, move, dispose (or the async variant)".as_ptr(),
        1.0,
        GenRequirement::Recursive as u32,
        Some(gen_disposable_stack_ops),
    );
    functional::function::call(add, c"GcNative".as_ptr(), c"%MajorGCForCompilerTesting() / %SetAllocationTimeout(i, t) / %SetDispatchTableGCInterval(n) / gc({type, execution})".as_ptr(), 0.5, GenRequirement::NoRequirement as u32, Some(gen_gc_native));
    functional::function::call(
        add,
        c"VerifyType".as_ptr(),
        c"%VerifyType(v)".as_ptr(),
        0.3,
        GenRequirement::NoRequirement as u32,
        Some(gen_verify_type),
    );
    functional::function::call(
        add,
        c"SpecialValueDecl".as_ptr(),
        c"let v = %GetHoleNaN() / %ConstructThinString(s) / %WasmStruct() ...".as_ptr(),
        1.0,
        GenRequirement::NoRequirement as u32,
        Some(gen_special_value_decl),
    );
}
