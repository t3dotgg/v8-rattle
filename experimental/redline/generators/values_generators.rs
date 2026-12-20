// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/values_generators.cc

use crate::experimental::redline::copies::lib::__algorithm::find::find_d83f;
use crate::experimental::redline::copies::lib::__functional::function::__Cr_function_fn_69b7d;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr, __wrap_iter_const_Node_ptr_ptr,
    __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_const_VariableDeclarator_ptr_ptr,
    op_eq___wrap_iter_Node_ptr_ptr_ref, op_eq___wrap_iter_Statement_ptr_ptr_ref,
    op_eq___wrap_iter_const_Node_ptr_ptr_ref, op_eq___wrap_iter_const_VariableDeclarator_ptr_ptr_ref,
    op_eq___wrap_iter_string_view_ptr_ref,
};
use crate::experimental::redline::copies::lib::__utility::pair::pair_string_view_bool;
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Expression_ptr, vector_Node_ptr, vector_Statement_ptr, vector_Variable, vector_VariableDeclarator_ptr,
    vector_ViewInfo, vector_const_ViewInfo_ptr, vector_pair_string_view_bool,
};
use crate::experimental::redline::copies::lib::initializer_list::{
    initializer_list_Expression_ptr, initializer_list_JsType, initializer_list_Node_ptr, initializer_list_Statement_ptr,
};
use crate::experimental::redline::core_::ast_builder::{
    Array, Arrow, Assign, Await, Binary, Block, Bool, Call, CallMethod, Chain, ClassDecl, ClassMethod_Expression_ptr,
    Declare, ExprStmt, ForOf, Function, FunctionDecl, Id, Index, Let, Member, Method, Native, New, Num, Object, Prop,
    Prop_Expression_ptr, Return, Spread, Str, This, Throw, Try, Update, WithDefault, Yield,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, Variable, js_type};
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ClassData, ClassDeclaration, ClassExpression, Expression, FunctionExpression, Identifier, MemberExpression,
    NewExpression, Node, ObjectExpression, Property, Statement, VariableDeclarator, assign_op, binary_op, method_kind,
    update_op, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, IsIdentifierName};
use crate::experimental::redline::generators::generator::{GenContext, kNoRequirement, kRecursive};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::vector_string;
use crate::lib::initializer_list::{initializer_list_const_i8_ptr, initializer_list_string, initializer_list_string_view};
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__vector::vector::{vector_f64, vector_isize, vector_string_view};

pub unsafe fn T(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn Push(out: *mut vector_Statement_ptr, s: *mut Statement) {
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const s);
}

// The name of the variable that the last Declare() registered.
pub unsafe fn LastDeclared(ctx: *mut GenContext) -> string_view {
    (*vector_Variable::front(&raw mut (*ctx).visible)).name
}

// Sets GenContext::cannot_throw while it lives. The value declarations of
// this file use it, so that their operands cannot throw in any context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CannotThrowScope {
    pub ctx_: *mut GenContext,
    pub saved_: bool,
}

impl rt::Destroy for CannotThrowScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut CannotThrowScope) { CannotThrowScope::dtor(this) }
}

impl CannotThrowScope {
    #[inline]
    pub unsafe fn new(ctx: *mut GenContext) -> Self {
        let this = Self { ctx_: ctx, saved_: (*ctx).cannot_throw };
        (*this.ctx_).cannot_throw = true;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).ctx_).cannot_throw = (*this).saved_; }
}

pub static kSizeSmallMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSizeSmallMax() {
    Tunable::ctor(
        kSizeSmallMax.p(),
        string_view { __data_: c"codegen.size.small_max".as_ptr(), __size_: 22 },
        16.0,
        0.0,
        (1i32 << 20) as f64,
        string_view { __data_: c"largest value of the small range of a random size".as_ptr(), __size_: 49 },
    );
}

pub static kSizeMediumMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSizeMediumMax() {
    Tunable::ctor(
        kSizeMediumMax.p(),
        string_view { __data_: c"codegen.size.medium_max".as_ptr(), __size_: 23 },
        256.0,
        0.0,
        (1i32 << 20) as f64,
        string_view { __data_: c"largest value of the medium range of a random size".as_ptr(), __size_: 50 },
    );
}

pub static kSizeLargeMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSizeLargeMax() {
    Tunable::ctor(
        kSizeLargeMax.p(),
        string_view { __data_: c"codegen.size.large_max".as_ptr(), __size_: 22 },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        string_view { __data_: c"largest value of the large range of a random size".as_ptr(), __size_: 49 },
    );
}

pub static kSizeInterestingChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSizeInterestingChance() {
    Tunable::ctor(
        kSizeInterestingChance.p(),
        string_view { __data_: c"codegen.size.interesting_chance".as_ptr(), __size_: 31 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a random size is an interesting integer of the environment".as_ptr(),
            __size_: 75,
        },
    );
}

// A size in [0, maximum], after Fuzzilli's randomSize(upTo:)
// (ProgramBuilder.swift:346): an interesting integer, or a uniform value in
// one of four ranges.
pub unsafe fn RandomSize(r: *mut Random, env: *const Environment, maximum: isize) -> isize {
    if maximum <= Tunable::AsInt(kSizeLargeMax.p()) as isize {
        return Random::Range(r, 0, maximum);
    }
    if Random::Chance(r, Tunable::call(kSizeInterestingChance.p())) {
        let mut sizes = vector_isize::new();
        let _sizes = rt::guard(&raw mut sizes);
        let range_1: *const vector_f64 = Environment::numbers(env);
        for d in rt::values(vector_f64::begin_const(range_1).__i_, vector_f64::end_const(range_1).__i_) {
            if d >= 0.0 && d <= maximum as f64 && d == rt::math::floor(d) {
                vector_isize::__Cr_push_back_isize_ref_5538c(&raw mut sizes, &mut rt::f64_to_isize(d));
            }
        }
        if !vector_isize::empty(&raw const sizes) {
            return *Random::Pick_isize(r, &raw mut sizes);
        }
    }
    match Random::Index(r, 4) {
        0 => Random::Range(r, 0, Tunable::AsInt(kSizeSmallMax.p()) as isize),
        1 => Random::Range(r, 0, Tunable::AsInt(kSizeMediumMax.p()) as isize),
        2 => Random::Range(r, 0, Tunable::AsInt(kSizeLargeMax.p()) as isize),
        _ => Random::Range(r, 0, maximum),
    }
}

// A typed array constructor and the size of its elements.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypedArrayKind {
    pub name: *const i8,
    pub element_size: i32,
    pub bigint: bool,
}

pub static kTypedArrayKinds: rt::Const<[TypedArrayKind; 12]> = rt::Const::new([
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

pub const kNumTypedArrayKinds: usize = size_of::<[TypedArrayKind; 12]>() / size_of::<TypedArrayKind>();

pub unsafe fn RandomTypedArrayKind(ctx: *mut GenContext) -> *const TypedArrayKind {
    let has_float16: bool =
        !Environment::Global((*ctx).env, string_view { __data_: c"Float16Array".as_ptr(), __size_: 12 }).is_null();
    loop {
        let kind: *const TypedArrayKind = (kTypedArrayKinds.p() as *const TypedArrayKind)
            .add(Random::Index(GenContext::rng(ctx), kNumTypedArrayKinds));
        if has_float16
            || !op_eq_i8_char_traits_i8_1(
                string_view::__Cr_new_i8_ptr_1bb49((*kind).name),
                string_view { __data_: c"Float16Array".as_ptr(), __size_: 12 },
            )
        {
            return kind;
        }
    }
}

// A visible variable whose type is one of `types`, or nullptr. Unlike
// CodeGen::Variable(), it never falls back to variables of unknown type.
pub unsafe fn VariableOfTypes(ctx: *mut GenContext, types: initializer_list_JsType) -> *mut Identifier {
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if op_eq_i8_char_traits_i8_1((*v).name, string_view { __data_: c"arguments".as_ptr(), __size_: 9 }) {
            continue;
        }
        for type_ in rt::values(types.begin(), types.end()) {
            if (*v).type_ == type_ {
                vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut names, &raw const (*v).name);
                break;
            }
        }
    }
    if vector_string_view::empty(&raw const names) {
        return std::ptr::null_mut::<Identifier>();
    }
    Id(T(ctx), *Random::Pick_string_view_83(GenContext::rng(ctx), &raw mut names))
}

// A primitive value: a visible variable of a primitive type, or a literal.
// It is never a symbol or an object, so a conversion to a string or a
// number cannot run user code.
pub unsafe fn PrimitiveValue(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let type_ = Random::Pick_JsType_initializer_list_JsType(
        GenContext::rng(ctx),
        initializer_list_JsType {
            __begin_: &[
                js_type::kNumber,
                js_type::kNumber,
                js_type::kString,
                js_type::kString,
                js_type::kBoolean,
                js_type::kNullish,
            ] as *const [JsType; 6] as *const JsType,
            __size_: 6,
        },
    );
    if Random::Coin(GenContext::rng(ctx)) {
        let id = VariableOfTypes(
            ctx,
            initializer_list_JsType { __begin_: &[type_] as *const [JsType; 1] as *const JsType, __size_: 1 },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    CodeGen::Literal(cg, type_)
}

// `Symbol.<name>`.
pub unsafe fn WellKnownSymbol(t: *mut Tree, name: string_view) -> *mut Expression {
    Member(t, Id(t, string_view { __data_: c"Symbol".as_ptr(), __size_: 6 }) as *mut Expression, name)
        as *mut Expression
}

// True if `key` is `Symbol.<name>`.
pub unsafe fn IsWellKnownSymbol(key: *const Expression, name: string_view) -> bool {
    let member: *const MemberExpression = if key.is_null() {
        std::ptr::null::<MemberExpression>()
    } else {
        Node::As_MemberExpression_const(key as *const Node)
    };
    if member.is_null() || (*member).computed || (*member).object.is_null() || (*member).property.is_null() {
        return false;
    }
    let object = Node::As_Identifier((*member).object as *mut Node) as *const Identifier;
    let property = Node::As_Identifier((*member).property as *mut Node) as *const Identifier;
    !object.is_null()
        && !property.is_null()
        && op_eq_i8_char_traits_i8_1((*object).name, string_view { __data_: c"Symbol".as_ptr(), __size_: 6 })
        && op_eq_i8_char_traits_i8_1((*property).name, name)
}

// The member `[key](...) {...}` of an object literal.
pub unsafe fn ComputedMethod(t: *mut Tree, key: *mut Expression, fn_: *mut FunctionExpression) -> *mut Property {
    let p = Prop_Expression_ptr(t, key, fn_ as *mut Expression, true);
    (*p).method = true;
    p
}

// True if the object literal has a computed method keyed `Symbol.<name>`.
pub unsafe fn HasSymbolMethod_ObjectExpression_ptr(object: *const ObjectExpression, name: string_view) -> bool {
    let range_1: *const vector_Node_ptr = &raw const (*object).properties;
    let mut begin_1 = vector_Node_ptr::begin_const(range_1);
    let end_1 = vector_Node_ptr::end_const(range_1);
    while !op_eq___wrap_iter_const_Node_ptr_ptr_ref(begin_1, end_1) {
        let node = *begin_1.op_deref() as *const Node;
        let p = Node::As_Property_const(node);
        if !p.is_null() && (*p).computed && IsWellKnownSymbol((*p).key, name) {
            return true;
        }
        __wrap_iter_const_Node_ptr_ptr::op_inc(&raw mut begin_1);
    }
    false
}

// True if the class has an instance method keyed `Symbol.<name>`.
pub unsafe fn HasSymbolMethod(cls: *const ClassData, name: string_view) -> bool {
    if (*cls).body.is_null() {
        return false;
    }
    let range_1: *mut vector_Node_ptr = &raw mut (*(*cls).body).members;
    let mut begin_1 = vector_Node_ptr::begin(range_1);
    let end_1 = vector_Node_ptr::end(range_1);
    while !op_eq___wrap_iter_Node_ptr_ptr_ref(begin_1, end_1) {
        let node = *begin_1.op_deref() as *const Node;
        let m = Node::As_MethodDefinition_const(node);
        if !m.is_null() && (*m).computed && !(*m).is_static && IsWellKnownSymbol((*m).key, name) {
            return true;
        }
        __wrap_iter_Node_ptr_ptr::op_inc(&raw mut begin_1);
    }
    false
}

// The initializer of a visible variable: the `init` of `let/const/var name =
// init`, if no code assigns to the variable. The variables of the current
// generation session have no binding yet: their declarations are in
// ctx.out. Returns nullptr if the initializer is not known.
pub unsafe fn InitializerOf(ctx: *mut GenContext, v: *const Variable) -> *const Expression {
    if !(*v).binding.is_null() {
        if (*(*v).binding).assigned || (*(*v).binding).declaration.is_null() {
            return std::ptr::null::<Expression>();
        }
        let declarator = Node::As_VariableDeclarator((*(*v).binding).declaration) as *const VariableDeclarator;
        if !declarator.is_null() && (*declarator).target == (*(*v).binding).identifier as *mut Expression {
            return (*declarator).init;
        }
        return std::ptr::null::<Expression>();
    }
    if (*ctx).out.is_null() {
        return std::ptr::null::<Expression>();
    }
    let range_1: *mut vector_Statement_ptr = (*ctx).out;
    let mut begin_1 = vector_Statement_ptr::begin(range_1);
    let end_1 = vector_Statement_ptr::end(range_1);
    while !op_eq___wrap_iter_Statement_ptr_ptr_ref(begin_1, end_1) {
        'next: {
            let s = *begin_1.op_deref() as *const Statement;
            let declaration = Node::As_VariableDeclaration_const(s as *const Node);
            if declaration.is_null() {
                break 'next;
            }
            let range_2: *const vector_VariableDeclarator_ptr = &raw const (*declaration).declarations;
            let mut begin_2 = vector_VariableDeclarator_ptr::begin_const(range_2);
            let end_2 = vector_VariableDeclarator_ptr::end_const(range_2);
            while !op_eq___wrap_iter_const_VariableDeclarator_ptr_ptr_ref(begin_2, end_2) {
                let d = *begin_2.op_deref() as *const VariableDeclarator;
                let id = if (*d).target.is_null() {
                    std::ptr::null_mut::<Identifier>()
                } else {
                    Node::As_Identifier((*d).target as *mut Node)
                } as *const Identifier;
                if !id.is_null() && op_eq_i8_char_traits_i8_1((*id).name, (*v).name) {
                    return (*d).init;
                }
                __wrap_iter_const_VariableDeclarator_ptr_ptr::op_inc(&raw mut begin_2);
            }
        }
        __wrap_iter_Statement_ptr_ptr::op_inc(&raw mut begin_1);
    }
    std::ptr::null::<Expression>()
}

// The class that a visible variable names, or nullptr.
pub unsafe fn ClassOf(ctx: *mut GenContext, name: string_view) -> *const ClassData {
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if !op_eq_i8_char_traits_i8_1((*v).name, name) {
            continue;
        }
        if !(*v).binding.is_null() && !(*(*v).binding).declaration.is_null() {
            let cls = Node::As_ClassDeclaration((*(*v).binding).declaration) as *const ClassDeclaration;
            if !cls.is_null() {
                return if cls.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*cls).base_ClassData };
            }
        }
        let init = InitializerOf(ctx, v);
        if !init.is_null() {
            let cls = Node::As_ClassExpression_const(init as *const Node);
            if !cls.is_null() {
                return if cls.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*cls).base_ClassData };
            }
        }
        if (*v).binding.is_null() && !(*ctx).out.is_null() {
            let range_2: *mut vector_Statement_ptr = (*ctx).out;
            let mut begin_2 = vector_Statement_ptr::begin(range_2);
            let end_2 = vector_Statement_ptr::end(range_2);
            while !op_eq___wrap_iter_Statement_ptr_ptr_ref(begin_2, end_2) {
                let s = *begin_2.op_deref() as *const Statement;
                let cls = Node::As_ClassDeclaration_const(s as *const Node);
                if !cls.is_null()
                    && !(*cls).base_ClassData.name.is_null()
                    && op_eq_i8_char_traits_i8_1((*(*cls).base_ClassData.name).name, name)
                {
                    return if cls.is_null() {
                        std::ptr::null::<ClassData>()
                    } else {
                        &raw const (*cls).base_ClassData
                    };
                }
                __wrap_iter_Statement_ptr_ptr::op_inc(&raw mut begin_2);
            }
        }
        return std::ptr::null::<ClassData>();
    }
    std::ptr::null::<ClassData>()
}

// The disposal that a value supports, judged from its initializer.
pub type Disposal = i32;
pub mod disposal {
    pub const kNone: i32 = 0;
    pub const kSync: i32 = 1;
    pub const kAsync: i32 = 2;
}

pub unsafe fn DisposalOf(ctx: *mut GenContext, init: *const Expression) -> Disposal {
    if init.is_null() {
        return disposal::kNone;
    }
    let object = Node::As_ObjectExpression_const(init as *const Node);
    if !object.is_null() {
        if HasSymbolMethod_ObjectExpression_ptr(object, string_view { __data_: c"dispose".as_ptr(), __size_: 7 }) {
            return disposal::kSync;
        }
        return if HasSymbolMethod_ObjectExpression_ptr(
            object,
            string_view { __data_: c"asyncDispose".as_ptr(), __size_: 12 },
        ) {
            disposal::kAsync
        } else {
            disposal::kNone
        };
    }
    let n = Node::As_NewExpression_const(init as *const Node);
    if n.is_null() || (*n).callee.is_null() {
        return disposal::kNone;
    }
    let mut cls: *const ClassData = std::ptr::null::<ClassData>();
    let callee = Node::As_Identifier((*n).callee as *mut Node) as *const Identifier;
    if !callee.is_null() {
        if op_eq_i8_char_traits_i8_1((*callee).name, string_view { __data_: c"DisposableStack".as_ptr(), __size_: 15 })
        {
            return disposal::kSync;
        }
        if op_eq_i8_char_traits_i8_1(
            (*callee).name,
            string_view { __data_: c"AsyncDisposableStack".as_ptr(), __size_: 20 },
        ) {
            return disposal::kAsync;
        }
        cls = ClassOf(ctx, (*callee).name);
    } else {
        let expression = Node::As_ClassExpression((*n).callee as *mut Node) as *const ClassExpression;
        if !expression.is_null() {
            cls = if expression.is_null() {
                std::ptr::null::<ClassData>()
            } else {
                &raw const (*expression).base_ClassData
            };
        }
    }
    if cls.is_null() {
        return disposal::kNone;
    }
    if HasSymbolMethod(cls, string_view { __data_: c"dispose".as_ptr(), __size_: 7 }) {
        return disposal::kSync;
    }
    if HasSymbolMethod(cls, string_view { __data_: c"asyncDispose".as_ptr(), __size_: 12 }) {
        disposal::kAsync
    } else {
        disposal::kNone
    }
}

// The visible variables that hold disposable values. With `async_ok`, the
// values that have only [Symbol.asyncDispose] count too (`await using`).
pub unsafe fn VisibleDisposables(ret: *mut vector_string_view, ctx: *mut GenContext, async_ok: bool) {
    *ret = vector_string_view::new();
    let _names = rt::guard(ret);
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        let d = DisposalOf(ctx, InitializerOf(ctx, v));
        if d == disposal::kSync || (async_ok && d == disposal::kAsync) {
            vector_string_view::__Cr_push_back_string_view_ref_d2951(ret, &raw const (*v).name);
        }
    }
    _names.forget();
}

// True for `new ArrayBuffer(n, {maxByteLength: m})` and for the same with a
// SharedArrayBuffer. Sets *shared for the latter.
pub unsafe fn IsResizableBufferInit(init: *const Expression, shared: *mut bool) -> bool {
    let n: *const NewExpression = if init.is_null() {
        std::ptr::null::<NewExpression>()
    } else {
        Node::As_NewExpression_const(init as *const Node)
    };
    if n.is_null()
        || (*n).callee.is_null()
        || vector_Expression_ptr::size(&raw const (*n).arguments) < 2
        || (*vector_Expression_ptr::op_index_const(&raw const (*n).arguments, 1)).is_null()
    {
        return false;
    }
    let callee = Node::As_Identifier((*n).callee as *mut Node) as *const Identifier;
    let options =
        Node::As_ObjectExpression(*vector_Expression_ptr::op_index_const(&raw const (*n).arguments, 1) as *mut Node)
            as *const ObjectExpression;
    if callee.is_null()
        || options.is_null()
        || (!op_eq_i8_char_traits_i8_1((*callee).name, string_view { __data_: c"ArrayBuffer".as_ptr(), __size_: 11 })
            && !op_eq_i8_char_traits_i8_1(
                (*callee).name,
                string_view { __data_: c"SharedArrayBuffer".as_ptr(), __size_: 17 },
            ))
    {
        return false;
    }
    let range_1: *const vector_Node_ptr = &raw const (*options).properties;
    let mut begin_1 = vector_Node_ptr::begin_const(range_1);
    let end_1 = vector_Node_ptr::end_const(range_1);
    while !op_eq___wrap_iter_const_Node_ptr_ptr_ref(begin_1, end_1) {
        let node = *begin_1.op_deref() as *const Node;
        let p = Node::As_Property_const(node);
        let key = if p.is_null() || (*p).computed || (*p).key.is_null() {
            std::ptr::null_mut::<Identifier>()
        } else {
            Node::As_Identifier((*p).key as *mut Node)
        } as *const Identifier;
        if !key.is_null()
            && op_eq_i8_char_traits_i8_1((*key).name, string_view { __data_: c"maxByteLength".as_ptr(), __size_: 13 })
        {
            *shared = op_eq_i8_char_traits_i8_1(
                (*callee).name,
                string_view { __data_: c"SharedArrayBuffer".as_ptr(), __size_: 17 },
            );
            return true;
        }
        __wrap_iter_const_Node_ptr_ptr::op_inc(&raw mut begin_1);
    }
    false
}

// A visible resizable ArrayBuffer or growable SharedArrayBuffer, or an empty
// name. Sets *shared for a SharedArrayBuffer.
pub unsafe fn VisibleResizableBuffer(ctx: *mut GenContext, shared: *mut bool) -> string_view {
    let mut buffers = vector_pair_string_view_bool::new();
    let _buffers = rt::guard(&raw mut buffers);
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        let mut is_shared: bool = false;
        if IsResizableBufferInit(InitializerOf(ctx, v), &raw mut is_shared) {
            vector_pair_string_view_bool::emplace_back_string_view_ref_bool_ref(
                &raw mut buffers,
                &raw const (*v).name,
                &raw mut is_shared,
            );
        }
    }
    if vector_pair_string_view_bool::empty(&raw const buffers) {
        return string_view::__Cr_new_41bb1();
    }
    let picked: *const pair_string_view_bool =
        Random::Pick_pair_string_view_bool(GenContext::rng(ctx), &raw mut buffers);
    *shared = (*picked).second;
    (*picked).first
}

pub static kBuiltinInstanceDeclContentsChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinInstanceDeclContentsChance() {
    Tunable::ctor(
        kBuiltinInstanceDeclContentsChance.p(),
        string_view { __data_: c"generators.BuiltinInstanceDecl.contents_chance".as_ptr(), __size_: 46 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a Map, Set, WeakMap, WeakSet or Date gets constructor arguments".as_ptr(),
            __size_: 80,
        },
    );
}

pub static kBuiltinInstanceDeclMaxEntries: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinInstanceDeclMaxEntries() {
    Tunable::ctor(
        kBuiltinInstanceDeclMaxEntries.p(),
        string_view { __data_: c"generators.BuiltinInstanceDecl.max_entries".as_ptr(), __size_: 42 },
        3.0,
        1.0,
        16.0,
        string_view { __data_: c"most entries of the iterable passed to new Map or new Set".as_ptr(), __size_: 57 },
    );
}

pub static kBuiltinInstanceDeclMaxArrayLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinInstanceDeclMaxArrayLength() {
    Tunable::ctor(
        kBuiltinInstanceDeclMaxArrayLength.p(),
        string_view { __data_: c"generators.BuiltinInstanceDecl.max_array_length".as_ptr(), __size_: 47 },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        string_view { __data_: c"largest n of new Array(n)".as_ptr(), __size_: 25 },
    );
}

pub static kBuiltinInstanceDeclCauseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinInstanceDeclCauseChance() {
    Tunable::ctor(
        kBuiltinInstanceDeclCauseChance.p(),
        string_view { __data_: c"generators.BuiltinInstanceDecl.cause_chance".as_ptr(), __size_: 43 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability that a new error gets an options bag with a cause".as_ptr(), __size_: 61 },
    );
}

// A key that WeakMap and WeakSet accept: an object.
pub unsafe fn WeakKey(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    if Random::Coin(GenContext::rng(ctx)) {
        let id = VariableOfTypes(
            ctx,
            initializer_list_JsType {
                __begin_: &[js_type::kObject, js_type::kArray, js_type::kFunction] as *const [JsType; 3]
                    as *const JsType,
                __size_: 3,
            },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    if Random::Coin(GenContext::rng(ctx)) { CodeGen::ObjectLiteral(cg, 1) } else { CodeGen::ArrayLiteral(cg, 1) }
}

// The entries of `new Map(...)`, `new WeakMap(...)`, `new Set(...)` or
// `new WeakSet(...)`.
pub unsafe fn CollectionEntries(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    is_map: bool,
    is_weak: bool,
) -> *mut Expression {
    let t = T(ctx);
    let n: i32 = 1i32.wrapping_add(Random::SmallCount(
        GenContext::rng(ctx),
        Tunable::AsInt(kBuiltinInstanceDeclMaxEntries.p()).wrapping_sub(1),
        0.5,
    ));
    let mut entries = vector_Expression_ptr::new();
    let _entries = rt::guard(&raw mut entries);
    for _ in 0..n {
        let key: *mut Expression = if is_weak { WeakKey(ctx, cg) } else { CodeGen::Value(cg, js_type::kUnknown, 1) };
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_1, vector_Expression_ptr);
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut entries,
                &mut if is_map {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_1.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_2 = [key, CodeGen::Value(cg, js_type::kUnknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    Array(t, t_1.live()) as *mut Expression
                } else {
                    key
                },
            );
        }
    }
    Array(t, &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut entries)).0)
        as *mut Expression
}

// A new error object. The constructors of all error types accept any
// message, and AggregateError gets an array of errors.
pub unsafe fn NewError(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let kind = string_view::__Cr_new_i8_ptr_1bb49(Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
        r,
        initializer_list_const_i8_ptr {
            __begin_: &[
                c"Error".as_ptr(),
                c"TypeError".as_ptr(),
                c"RangeError".as_ptr(),
                c"SyntaxError".as_ptr(),
                c"ReferenceError".as_ptr(),
                c"EvalError".as_ptr(),
                c"URIError".as_ptr(),
                c"AggregateError".as_ptr(),
            ] as *const [*const i8; 8] as *const *const i8,
            __size_: 8,
        },
    ));
    let mut args = vector_Expression_ptr::new();
    let _args = rt::guard(&raw mut args);
    if op_eq_i8_char_traits_i8_1(kind, string_view { __data_: c"AggregateError".as_ptr(), __size_: 14 }) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, vector_Expression_ptr);
            vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                t_1.p(),
                initializer_list_Expression_ptr {
                    __begin_: {
                        t_2 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut args,
                &mut (Array(t, t_1.live()) as *mut Expression),
            );
        }
    }
    vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(&raw mut args, &mut PrimitiveValue(ctx, cg));
    if Random::Chance(r, Tunable::call(kBuiltinInstanceDeclCauseChance.p())) {
        {
            let mut t_4 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, vector_Node_ptr);
            vector_Node_ptr::ctor_initializer_list_Node_ptr(
                t_3.p(),
                initializer_list_Node_ptr {
                    __begin_: {
                        t_4 = [Prop(
                            t,
                            string_view { __data_: c"cause".as_ptr(), __size_: 5 },
                            CodeGen::Value(cg, js_type::kUnknown, 1),
                        ) as *mut Node];
                        &raw const t_4
                    } as *const *mut Node,
                    __size_: 1,
                },
            );
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut args,
                &mut (Object(t, t_3.live()) as *mut Expression),
            );
        }
    }
    New(
        t,
        Id(t, kind) as *mut Expression,
        &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
    ) as *mut Expression
}

// A builtin instance made by a constructor that cannot throw, after
// Fuzzilli's BuiltinObjectInstanceGenerator (CodeGenerators.swift:394). It
// also makes resolved promises and errors, and sometimes gives a
// collection initial contents.
pub unsafe fn GenBuiltinInstanceDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let contents = Random::Chance(r, Tunable::call(kBuiltinInstanceDeclContentsChance.p()));
    let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
    let mut type_: JsType = js_type::kUnknown;
    match Random::Index(r, 8) {
        0 => {
            let length = RandomSize(r, (*ctx).env, Tunable::AsInt(kBuiltinInstanceDeclMaxArrayLength.p()) as isize);
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, vector_Expression_ptr);
                value = New(t, Id(t, string_view { __data_: c"Array".as_ptr(), __size_: 5 }) as *mut Expression, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_1.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_2 = [Num(t, length as f64) as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                }) as *mut Expression;
            }
        }
        1 | 2 | 3 | 4 => {
            let is_map = Random::Coin(r);
            let is_weak = Random::Coin(r);
            let name = string_view::__Cr_new_i8_ptr_1bb49(if is_map {
                if is_weak { c"WeakMap".as_ptr() } else { c"Map".as_ptr() }
            } else if is_weak {
                c"WeakSet".as_ptr()
            } else {
                c"Set".as_ptr()
            });
            let mut args = vector_Expression_ptr::new();
            let _args = rt::guard(&raw mut args);
            if contents {
                vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                    &raw mut args,
                    &mut CollectionEntries(ctx, cg, is_map, is_weak),
                );
            }
            value = New(
                t,
                Id(t, name) as *mut Expression,
                &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
            ) as *mut Expression;
        }
        5 => {
            let mut args = vector_Expression_ptr::new();
            let _args_2 = rt::guard(&raw mut args);
            if contents {
                vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                    &raw mut args,
                    &mut if Random::Coin(r) { CodeGen::Number(cg) } else { CodeGen::String_(cg) },
                );
            }
            value = New(
                t,
                Id(t, string_view { __data_: c"Date".as_ptr(), __size_: 4 }) as *mut Expression,
                &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
            ) as *mut Expression;
        }
        6 => {
            {
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, vector_Expression_ptr);
                value = CallMethod(
                    t,
                    Id(t, string_view { __data_: c"Promise".as_ptr(), __size_: 7 }) as *mut Expression,
                    string_view { __data_: c"resolve".as_ptr(), __size_: 7 },
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_3.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_4 = [PrimitiveValue(ctx, cg)];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
            type_ = js_type::kPromise;
        }
        _ => {
            value = NewError(ctx, cg);
            type_ = js_type::kError;
        }
    }
    if type_ == js_type::kUnknown {
        type_ = Builder::GuessType_Expression_ptr(value);
    }
    Push(out, CodeGen::Declare(cg, value, type_, string_view { __data_: c"o".as_ptr(), __size_: 1 }));
    true
}

pub static kConstructorFunctionDeclMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclMaxParams() {
    Tunable::ctor(
        kConstructorFunctionDeclMaxParams.p(),
        string_view { __data_: c"generators.ConstructorFunctionDecl.max_params".as_ptr(), __size_: 45 },
        3.0,
        0.0,
        8.0,
        string_view { __data_: c"most parameters of the constructor function".as_ptr(), __size_: 43 },
    );
}

pub static kConstructorFunctionDeclDefaultChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclDefaultChance() {
    Tunable::ctor(
        kConstructorFunctionDeclDefaultChance.p(),
        string_view { __data_: c"generators.ConstructorFunctionDecl.default_chance".as_ptr(), __size_: 49 },
        0.1,
        0.0,
        1.0,
        string_view { __data_: c"probability that a parameter gets a default value".as_ptr(), __size_: 49 },
    );
}

pub static kConstructorFunctionDeclMaxProperties: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclMaxProperties() {
    Tunable::ctor(
        kConstructorFunctionDeclMaxProperties.p(),
        string_view { __data_: c"generators.ConstructorFunctionDecl.max_properties".as_ptr(), __size_: 49 },
        3.0,
        1.0,
        12.0,
        string_view { __data_: c"most this.p = v stores in the constructor body".as_ptr(), __size_: 46 },
    );
}

pub static kConstructorFunctionDeclPropertyNames: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclPropertyNames() {
    Tunable::ctor(
        kConstructorFunctionDeclPropertyNames.p(),
        string_view { __data_: c"generators.ConstructorFunctionDecl.property_names".as_ptr(), __size_: 49 },
        12.0,
        1.0,
        39.0,
        string_view { __data_: c"number of leading environment property names the stores use".as_ptr(), __size_: 59 },
    );
}

pub static kConstructorFunctionDeclMinInstances: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclMinInstances() {
    Tunable::ctor(
        kConstructorFunctionDeclMinInstances.p(),
        string_view { __data_: c"generators.ConstructorFunctionDecl.min_instances".as_ptr(), __size_: 48 },
        1.0,
        1.0,
        16.0,
        string_view { __data_: c"fewest new C(...) calls after the declaration".as_ptr(), __size_: 45 },
    );
}

pub static kConstructorFunctionDeclMaxInstances: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclMaxInstances() {
    Tunable::ctor(
        kConstructorFunctionDeclMaxInstances.p(),
        string_view { __data_: c"generators.ConstructorFunctionDecl.max_instances".as_ptr(), __size_: 48 },
        4.0,
        1.0,
        16.0,
        string_view { __data_: c"most new C(...) calls after the declaration".as_ptr(), __size_: 43 },
    );
}

pub static kConstructorFunctionDeclVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclVariableChance() {
    Tunable::ctor(
        kConstructorFunctionDeclVariableChance.p(),
        string_view { __data_: c"generators.ConstructorFunctionDecl.variable_chance".as_ptr(), __size_: 50 },
        0.8,
        0.0,
        1.0,
        string_view {
            __data_:
                c"probability that a stored value is a visible variable or a parameter rather than an integer literal"
                    .as_ptr(),
            __size_: 99,
        },
    );
}

// `function C(a, b) { this.x = a; this.y = v; }` and 1-4 instances, after
// Fuzzilli's ObjectConstructorGenerator (CodeGenerators.swift:666). The
// body only stores values, so the constructor calls cannot throw.
pub unsafe fn GenConstructorFunctionDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector_Statement_ptr,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let name = Builder::FreshName((*ctx).builder, string_view { __data_: c"C".as_ptr(), __size_: 1 });
    rt::large!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, false, false);
    let _nested = rt::guard(nested);
    let np = Random::Range(r, 0, Tunable::AsInt(kConstructorFunctionDeclMaxParams.p()) as isize) as i32;
    let mut params = vector_Expression_ptr::new();
    let _params = rt::guard(&raw mut params);
    for _ in 0..np {
        let param = Builder::FreshName((*ctx).builder, string_view { __data_: c"a".as_ptr(), __size_: 1 });
        let mut node = Id(t, param) as *mut Expression;
        if Random::Chance(r, Tunable::call(kConstructorFunctionDeclDefaultChance.p())) {
            // The default value is computed in the caller's context at each call,
            // so it must not throw either.
            node = WithDefault(t, node, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Expression;
        }
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_0c8e0(&raw mut params, &raw const node);
        GenContext::Declare(nested, param, js_type::kUnknown, false);
    }
    let mut inner = CodeGen::new(nested);
    let pool: usize = vector_string_view::size(Environment::property_names((*ctx).env))
        .min(Tunable::AsInt(kConstructorFunctionDeclPropertyNames.p()) as usize);
    let count: i32 = 1i32.wrapping_add(Random::SmallCount(
        r,
        Tunable::AsInt(kConstructorFunctionDeclMaxProperties.p()).wrapping_sub(1),
        0.5,
    ));
    let mut used = vector_string_view::new();
    let _used = rt::guard(&raw mut used);
    let mut body = vector_Statement_ptr::new();
    let _body = rt::guard(&raw mut body);
    for _ in 0..count {
        let property =
            *vector_string_view::op_index_const(Environment::property_names((*ctx).env), Random::Index(r, pool));
        if !op_eq___wrap_iter_string_view_ptr_ref(
            find_d83f(
                vector_string_view::begin(&raw mut used),
                vector_string_view::end(&raw mut used),
                &raw const property,
            ),
            vector_string_view::end(&raw mut used),
        ) || !IsIdentifierName(property)
        {
            continue;
        }
        vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut used, &raw const property);
        let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::Chance(r, Tunable::call(kConstructorFunctionDeclVariableChance.p())) {
            value = CodeGen::Variable(&raw mut inner, js_type::kUnknown) as *mut Expression;
        }
        if value.is_null() {
            value = CodeGen::Integer(&raw mut inner);
        }
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut body,
            &mut CodeGen::Stmt(
                cg,
                Assign(t, Member(t, This(t) as *mut Expression, property) as *mut Expression, value, assign_op::kAssign)
                    as *mut Expression,
            ),
        );
    }
    let decl = FunctionDecl(
        t,
        name,
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
        false,
        false,
    );
    vector_Expression_ptr::op_assign(&raw mut (*decl).base_FunctionData.params, &raw mut params);
    Push(out, decl as *mut Statement);
    GenContext::Declare(ctx, name, js_type::kClass, false);
    let instances = Random::Range(
        r,
        Tunable::AsInt(kConstructorFunctionDeclMinInstances.p()) as isize,
        Tunable::AsInt(kConstructorFunctionDeclMinInstances.p())
            .max(Tunable::AsInt(kConstructorFunctionDeclMaxInstances.p())) as isize,
    ) as i32;
    for _ in 0..instances {
        let mut args = vector_Expression_ptr::new();
        let _args = rt::guard(&raw mut args);
        for _ in 0..np {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut args,
                &mut CodeGen::Value(cg, js_type::kUnknown, 1),
            );
        }
        Push(
            out,
            CodeGen::Declare(
                cg,
                New(
                    t,
                    Id(t, name) as *mut Expression,
                    &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
                ) as *mut Expression,
                js_type::kObject,
                string_view { __data_: c"o".as_ptr(), __size_: 1 },
            ),
        );
    }
    true
}

pub static kIterableDeclMaxCount: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclMaxCount() {
    Tunable::ctor(
        kIterableDeclMaxCount.p(),
        string_view { __data_: c"generators.IterableDecl.max_count".as_ptr(), __size_: 33 },
        1e01,
        0.0,
        1e03,
        string_view {
            __data_: c"most values that a hand-written iterator produces (Fuzzilli: 10)".as_ptr(),
            __size_: 64,
        },
    );
}

pub static kIterableDeclGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclGeneratorChance() {
    Tunable::ctor(
        kIterableDeclGeneratorChance.p(),
        string_view { __data_: c"generators.IterableDecl.generator_chance".as_ptr(), __size_: 40 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that [Symbol.iterator] is a generator method instead of a hand-written next()"
                .as_ptr(),
            __size_: 89,
        },
    );
}

pub static kIterableDeclMaxYields: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclMaxYields() {
    Tunable::ctor(
        kIterableDeclMaxYields.p(),
        string_view { __data_: c"generators.IterableDecl.max_yields".as_ptr(), __size_: 34 },
        3.0,
        1.0,
        16.0,
        string_view { __data_: c"most yield statements of the generator method".as_ptr(), __size_: 45 },
    );
}

pub static kIterableDeclReturnChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclReturnChance() {
    Tunable::ctor(
        kIterableDeclReturnChance.p(),
        string_view { __data_: c"generators.IterableDecl.return_chance".as_ptr(), __size_: 37 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_:
                c"probability that the iterator also has a return() method, which a loop exit or a destructuring calls"
                    .as_ptr(),
            __size_: 100,
        },
    );
}

pub static kIterableDeclCounterValueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclCounterValueChance() {
    Tunable::ctor(
        kIterableDeclCounterValueChance.p(),
        string_view { __data_: c"generators.IterableDecl.counter_value_chance".as_ptr(), __size_: 44 },
        0.7,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that next() produces the counter rather than a visible variable or a literal"
                .as_ptr(),
            __size_: 88,
        },
    );
}

// A value that is safe to compute each time an iterator or a disposer
// runs: a visible variable or a literal.
pub unsafe fn PlainValue(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    if Random::Coin(GenContext::rng(ctx)) {
        let id = CodeGen::Variable(cg, js_type::kUnknown);
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    CodeGen::Literal(
        cg,
        Random::Pick_JsType_initializer_list_JsType(
            GenContext::rng(ctx),
            initializer_list_JsType {
                __begin_: &[js_type::kNumber, js_type::kString, js_type::kBoolean, js_type::kNullish, js_type::kBigInt]
                    as *const [JsType; 5] as *const JsType,
                __size_: 5,
            },
        ),
    )
}

// An object with [Symbol.iterator], after Fuzzilli's IteratorGenerator
// (CodeGenerators.swift:3550): a hand-written iterator with a counter, or
// a generator method.
pub unsafe fn GenIterableDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let mut method: *mut FunctionExpression = std::ptr::null_mut::<FunctionExpression>();
    if Random::Chance(r, Tunable::call(kIterableDeclGeneratorChance.p())) {
        let mut body = vector_Statement_ptr::new();
        let _body = rt::guard(&raw mut body);
        let yields: i32 =
            1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kIterableDeclMaxYields.p()).wrapping_sub(1), 0.5));
        for _ in 0..yields {
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut body,
                &mut CodeGen::Stmt(cg, Yield(t, PlainValue(ctx, cg), false) as *mut Expression),
            );
        }
        method = Function(
            t,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
            false,
            true,
        );
    } else {
        // A counter n starts at K, and next() decrements it. The test `n < 0`
        // ends the iteration after K values for any K >= 0.
        let counter = Builder::FreshName((*ctx).builder, string_view { __data_: c"n".as_ptr(), __size_: 1 });
        let count = Random::Range(r, 0, Tunable::AsInt(kIterableDeclMaxCount.p()) as isize) as i32;
        let value: *mut Expression = if Random::Chance(r, Tunable::call(kIterableDeclCounterValueChance.p())) {
            Id(t, counter) as *mut Expression
        } else {
            PlainValue(ctx, cg)
        };
        let mut next_body = vector_Statement_ptr::new();
        let _next_body = rt::guard(&raw mut next_body);
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut next_body,
            &mut CodeGen::Stmt(
                cg,
                Update(t, update_op::kDecrement, false, Id(t, counter) as *mut Expression) as *mut Expression,
            ),
        );
        {
            let mut t_2 = rt::room!([*mut Node; 2]);
            rt::temp!(t_1, vector_Node_ptr);
            vector_Node_ptr::ctor_initializer_list_Node_ptr(
                t_1.p(),
                initializer_list_Node_ptr {
                    __begin_: {
                        t_2 = [
                            Prop(
                                t,
                                string_view { __data_: c"done".as_ptr(), __size_: 4 },
                                Binary(
                                    t,
                                    binary_op::kLessThan,
                                    Id(t, counter) as *mut Expression,
                                    Num(t, 0.0) as *mut Expression,
                                ) as *mut Expression,
                            ) as *mut Node,
                            Prop(t, string_view { __data_: c"value".as_ptr(), __size_: 5 }, value) as *mut Node,
                        ];
                        &raw const t_2
                    } as *const *mut Node,
                    __size_: 2,
                },
            );
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut next_body,
                &mut (Return(t, Object(t, t_1.live()) as *mut Expression) as *mut Statement),
            );
        }
        let mut iterator = rt::room!(vector_Node_ptr);
        vector_Node_ptr::ctor_initializer_list_Node_ptr(
            &raw mut iterator,
            initializer_list_Node_ptr {
                __begin_: &[Method(
                    t,
                    string_view { __data_: c"next".as_ptr(), __size_: 4 },
                    Function(
                        t,
                        string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                        &mut rt::scoped(vector_string_view::new()).0,
                        &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut next_body)).0,
                        false,
                        false,
                    ),
                ) as *mut Node] as *const [*mut Node; 1] as *const *mut Node,
                __size_: 1,
            },
        );
        let _iterator = rt::guard(&raw mut iterator);
        if Random::Chance(r, Tunable::call(kIterableDeclReturnChance.p())) {
            {
                rt::temp!(t_5, vector_string_view);
                let mut t_6 = rt::room!([*mut Node; 1]);
                rt::temp!(t_4, vector_Node_ptr);
                let mut t_7 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, vector_Statement_ptr);
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    &raw mut iterator,
                    &mut (Method(
                        t,
                        string_view { __data_: c"return".as_ptr(), __size_: 6 },
                        Function(
                            t,
                            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                            {
                                *t_5.p() = vector_string_view::new();
                                t_5.live()
                            },
                            {
                                vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                                    t_3.p(),
                                    initializer_list_Statement_ptr {
                                        __begin_: {
                                            vector_Node_ptr::ctor_initializer_list_Node_ptr(
                                                t_4.p(),
                                                initializer_list_Node_ptr {
                                                    __begin_: {
                                                        t_6 = [Prop(
                                                            t,
                                                            string_view { __data_: c"done".as_ptr(), __size_: 4 },
                                                            Bool(t, true) as *mut Expression,
                                                        )
                                                            as *mut Node];
                                                        &raw const t_6
                                                    }
                                                        as *const *mut Node,
                                                    __size_: 1,
                                                },
                                            );
                                            t_7 =
                                                [Return(t, Object(t, t_4.live()) as *mut Expression) as *mut Statement];
                                            &raw const t_7
                                        } as *const *mut Statement,
                                        __size_: 1,
                                    },
                                );
                                t_3.live()
                            },
                            false,
                            false,
                        ),
                    ) as *mut Node),
                );
            }
        }
        {
            rt::temp!(t_9, vector_string_view);
            rt::temp!(t_10, vector_Node_ptr);
            let mut t_11 = rt::room!([*mut Statement; 2]);
            rt::temp!(t_8, vector_Statement_ptr);
            method = Function(
                t,
                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                {
                    *t_9.p() = vector_string_view::new();
                    t_9.live()
                },
                {
                    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                        t_8.p(),
                        initializer_list_Statement_ptr {
                            __begin_: {
                                t_11 = [
                                    Let(t, counter, Num(t, count as f64) as *mut Expression) as *mut Statement,
                                    Return(
                                        t,
                                        Object(t, {
                                            *t_10.p() = vector_Node_ptr::new_vector_Node_ptr_ref(&raw mut iterator);
                                            t_10.live()
                                        }) as *mut Expression,
                                    ) as *mut Statement,
                                ];
                                &raw const t_11
                            } as *const *mut Statement,
                            __size_: 2,
                        },
                    );
                    t_8.live()
                },
                false,
                false,
            );
        }
    }
    let iterable: *mut Expression = {
        let mut t_13 = rt::room!([*mut Node; 1]);
        rt::temp!(t_12, vector_Node_ptr);
        vector_Node_ptr::ctor_initializer_list_Node_ptr(
            t_12.p(),
            initializer_list_Node_ptr {
                __begin_: {
                    t_13 = [ComputedMethod(
                        t,
                        WellKnownSymbol(t, string_view { __data_: c"iterator".as_ptr(), __size_: 8 }),
                        method,
                    ) as *mut Node];
                    &raw const t_13
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_12.live()) as *mut Expression
    };
    Push(out, CodeGen::Declare(cg, iterable, js_type::kObject, string_view { __data_: c"it".as_ptr(), __size_: 2 }));
    true
}

pub static kDisposableDeclClassChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclClassChance() {
    Tunable::ctor(
        kDisposableDeclClassChance.p(),
        string_view { __data_: c"generators.DisposableDecl.class_chance".as_ptr(), __size_: 38 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the value is an instance of a new class instead of an object literal".as_ptr(),
            __size_: 85,
        },
    );
}

pub static kDisposableDeclEmptyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclEmptyChance() {
    Tunable::ctor(
        kDisposableDeclEmptyChance.p(),
        string_view { __data_: c"generators.DisposableDecl.empty_chance".as_ptr(), __size_: 38 },
        0.4,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the dispose method has an empty body, as in the Fuzzilli prefix".as_ptr(),
            __size_: 80,
        },
    );
}

pub static kDisposableDeclStoreChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclStoreChance() {
    Tunable::ctor(
        kDisposableDeclStoreChance.p(),
        string_view { __data_: c"generators.DisposableDecl.store_chance".as_ptr(), __size_: 38 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a dispose method with a body only stores a value into this".as_ptr(),
            __size_: 75,
        },
    );
}

pub static kDisposableDeclMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclMaxStatements() {
    Tunable::ctor(
        kDisposableDeclMaxStatements.p(),
        string_view { __data_: c"generators.DisposableDecl.max_statements".as_ptr(), __size_: 40 },
        2.0,
        1.0,
        16.0,
        string_view { __data_: c"most generated statements in the dispose method".as_ptr(), __size_: 47 },
    );
}

pub static kDisposableDeclAsyncMethodChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclAsyncMethodChance() {
    Tunable::ctor(
        kDisposableDeclAsyncMethodChance.p(),
        string_view { __data_: c"generators.DisposableDecl.async_method_chance".as_ptr(), __size_: 45 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability that the asyncDispose method is an async method".as_ptr(), __size_: 59 },
    );
}

// The dispose method of a new value: empty, a store into `this`, or
// generated statements. It runs only at the end of a `using` scope or in a
// dispose() call, so its statements are not limited.
pub unsafe fn DisposeMethod(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    is_async: bool,
    in_class: bool,
) -> *mut FunctionExpression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let mut body = vector_Statement_ptr::new();
    let _body = rt::guard(&raw mut body);
    if !Random::Chance(r, Tunable::call(kDisposableDeclEmptyChance.p())) {
        if Random::Chance(r, Tunable::call(kDisposableDeclStoreChance.p())) {
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut body,
                &mut CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        Member(
                            t,
                            This(t) as *mut Expression,
                            string_view::__Cr_new_i8_ptr_1bb49(
                                Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
                                    r,
                                    initializer_list_const_i8_ptr {
                                        __begin_: &[c"a".as_ptr(), c"b".as_ptr(), c"c".as_ptr(), c"done".as_ptr()]
                                            as *const [*const i8; 4]
                                            as *const *const i8,
                                        __size_: 4,
                                    },
                                ),
                            ),
                        ) as *mut Expression,
                        PlainValue(ctx, cg),
                        assign_op::kAssign,
                    ) as *mut Expression,
                ),
            );
        } else {
            rt::large!(nested, GenContext);
            GenContext::Nested(nested, ctx, true, false, is_async, false);
            let _nested = rt::guard(nested);
            (*nested).syntax.in_method = true;
            // Class bodies are strict code.
            (*nested).syntax.strict = (*nested).syntax.strict || in_class;
            let mut inner = CodeGen::new(nested);
            {
                rt::temp!(t_1, vector_Statement_ptr);
                CodeGen::Body(
                    t_1.p(),
                    &raw mut inner,
                    nested,
                    1i32.wrapping_add(Random::SmallCount(
                        r,
                        Tunable::AsInt(kDisposableDeclMaxStatements.p()).wrapping_sub(1),
                        0.5,
                    )),
                );
                vector_Statement_ptr::op_assign(&raw mut body, t_1.live())
            };
        }
    }
    Function(
        t,
        string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
        is_async,
        false,
    )
}

// A value with [Symbol.dispose] (or [Symbol.asyncDispose]). It is an object
// literal, after Fuzzilli's DisposableGenerator and AsyncDisposableGenerator
// (CodeGenerators.swift:3574, :3583). Or it is an instance of a class with
// that method, after DisposableClassVariableGenerator (:843).
pub unsafe fn GenDisposableValue(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector_Statement_ptr,
    is_async: bool,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let symbol =
        string_view::__Cr_new_i8_ptr_1bb49(if is_async { c"asyncDispose".as_ptr() } else { c"dispose".as_ptr() });
    let async_method: bool = is_async && Random::Chance(r, Tunable::call(kDisposableDeclAsyncMethodChance.p()));
    let in_class = Random::Chance(r, Tunable::call(kDisposableDeclClassChance.p()));
    let method = DisposeMethod(ctx, cg, async_method, in_class);
    if in_class {
        let cls = Builder::FreshName((*ctx).builder, string_view { __data_: c"D".as_ptr(), __size_: 1 });
        let member = ClassMethod_Expression_ptr(t, WellKnownSymbol(t, symbol), method, method_kind::kMethod, false);
        (*member).computed = true;
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_1, vector_Node_ptr);
            vector_Node_ptr::ctor_initializer_list_Node_ptr(
                t_1.p(),
                initializer_list_Node_ptr {
                    __begin_: {
                        t_2 = [member as *mut Node];
                        &raw const t_2
                    } as *const *mut Node,
                    __size_: 1,
                },
            );
            Push(out, ClassDecl(t, cls, std::ptr::null_mut::<Expression>(), t_1.live()) as *mut Statement);
        }
        GenContext::Declare(ctx, cls, js_type::kClass, false);
        Push(
            out,
            CodeGen::Declare(
                cg,
                New(t, Id(t, cls) as *mut Expression, &mut rt::scoped(vector_Expression_ptr::new()).0)
                    as *mut Expression,
                js_type::kObject,
                string_view::__Cr_new_i8_ptr_1bb49(if is_async { c"ad".as_ptr() } else { c"d".as_ptr() }),
            ),
        );
        return true;
    }
    let value: *mut Expression = {
        let mut t_4 = rt::room!([*mut Node; 1]);
        rt::temp!(t_3, vector_Node_ptr);
        vector_Node_ptr::ctor_initializer_list_Node_ptr(
            t_3.p(),
            initializer_list_Node_ptr {
                __begin_: {
                    t_4 = [ComputedMethod(t, WellKnownSymbol(t, symbol), method) as *mut Node];
                    &raw const t_4
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_3.live()) as *mut Expression
    };
    Push(
        out,
        CodeGen::Declare(
            cg,
            value,
            js_type::kObject,
            string_view::__Cr_new_i8_ptr_1bb49(if is_async { c"ad".as_ptr() } else { c"d".as_ptr() }),
        ),
    );
    true
}

pub unsafe fn GenDisposableDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    GenDisposableValue(ctx, cg, out, false)
}

pub unsafe fn GenAsyncDisposableDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    GenDisposableValue(ctx, cg, out, true)
}

pub static kResizableBufferMaxLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMaxLength() {
    Tunable::ctor(
        kResizableBufferMaxLength.p(),
        string_view { __data_: c"generators.ResizableBufferDecl.max_length".as_ptr(), __size_: 41 },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        string_view { __data_: c"largest initial byte length of a resizable buffer".as_ptr(), __size_: 49 },
    );
}

pub static kResizableBufferMaxByteLengthLog2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMaxByteLengthLog2() {
    Tunable::ctor(
        kResizableBufferMaxByteLengthLog2.p(),
        string_view { __data_: c"generators.ResizableBufferDecl.max_byte_length_log2".as_ptr(), __size_: 51 },
        32.0,
        0.0,
        52.0,
        string_view {
            __data_: c"log2 of the largest maxByteLength of a resizable buffer (Fuzzilli: randomSize(), at most 2^32)"
                .as_ptr(),
            __size_: 94,
        },
    );
}

pub static kResizableBufferSharedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferSharedChance() {
    Tunable::ctor(
        kResizableBufferSharedChance.p(),
        string_view { __data_: c"generators.ResizableBufferDecl.shared_chance".as_ptr(), __size_: 44 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of a growable SharedArrayBuffer instead of a resizable ArrayBuffer".as_ptr(),
            __size_: 78,
        },
    );
}

pub static kResizableBufferTrackingChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferTrackingChance() {
    Tunable::ctor(
        kResizableBufferTrackingChance.p(),
        string_view { __data_: c"generators.ResizableBufferDecl.tracking_chance".as_ptr(), __size_: 46 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability that a view tracks the buffer length".as_ptr(), __size_: 48 },
    );
}

pub static kResizableBufferFixedLengthChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferFixedLengthChance() {
    Tunable::ctor(
        kResizableBufferFixedLengthChance.p(),
        string_view { __data_: c"generators.ResizableBufferDecl.fixed_length_chance".as_ptr(), __size_: 50 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability that a view with an offset has a fixed length".as_ptr(), __size_: 57 },
    );
}

// The parts of a new resizable buffer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferPlan {
    pub shared: bool,
    pub length: isize,
    pub max_length: isize,
}

impl BufferPlan {
    #[inline]
    pub unsafe fn new() -> Self { Self { shared: false, length: 0, max_length: 0 } }
}

pub unsafe fn RandomBufferPlan(ctx: *mut GenContext) -> BufferPlan {
    let r: *mut Random = GenContext::rng(ctx);
    let mut plan = BufferPlan::new();
    plan.shared = Random::Chance(r, Tunable::call(kResizableBufferSharedChance.p()));
    plan.length = RandomSize(r, (*ctx).env, Tunable::AsInt(kResizableBufferMaxLength.p()) as isize);
    // maxByteLength >= byteLength, with room to grow most of the time.
    let limit: isize = 1isize.wrapping_shl(Tunable::AsInt(kResizableBufferMaxByteLengthLog2.p()) as u32);
    plan.max_length = plan.length.wrapping_add(RandomSize(r, (*ctx).env, limit.wrapping_sub(plan.length).max(0)));
    plan
}

// `new ArrayBuffer(n, {maxByteLength: m})`, or a SharedArrayBuffer.
pub unsafe fn NewResizableBuffer(t: *mut Tree, plan: *const BufferPlan) -> *mut Expression {
    let mut t_3 = rt::room!([*mut Node; 1]);
    rt::temp!(t_2, vector_Node_ptr);
    let mut t_4 = rt::room!([*mut Expression; 2]);
    rt::temp!(t_1, vector_Expression_ptr);
    New(
        t,
        Id(
            t,
            string_view::__Cr_new_i8_ptr_1bb49(if (*plan).shared {
                c"SharedArrayBuffer".as_ptr()
            } else {
                c"ArrayBuffer".as_ptr()
            }),
        ) as *mut Expression,
        {
            vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                t_1.p(),
                initializer_list_Expression_ptr {
                    __begin_: {
                        t_4 = [
                            Num(t, (*plan).length as f64) as *mut Expression,
                            Object(t, {
                                vector_Node_ptr::ctor_initializer_list_Node_ptr(
                                    t_2.p(),
                                    initializer_list_Node_ptr {
                                        __begin_: {
                                            t_3 = [Prop(
                                                t,
                                                string_view { __data_: c"maxByteLength".as_ptr(), __size_: 13 },
                                                Num(t, (*plan).max_length as f64) as *mut Expression,
                                            ) as *mut Node];
                                            &raw const t_3
                                        } as *const *mut Node,
                                        __size_: 1,
                                    },
                                );
                                t_2.live()
                            }) as *mut Expression,
                        ];
                        &raw const t_4
                    } as *const *mut Expression,
                    __size_: 2,
                },
            );
            t_1.live()
        },
    ) as *mut Expression
}

// A view of a buffer of `byte_length` bytes: a typed array of `kind`, or a
// DataView if `kind` is nullptr. It tracks the buffer length, or it has an
// offset and maybe a fixed length. The offset and the length fit the
// current byte length, so the constructor cannot throw. Sets *offset and
// *length (-1 for a view that tracks the length) if they are not null.
pub unsafe fn NewView(
    ctx: *mut GenContext,
    buffer: string_view,
    byte_length: isize,
    kind: *const TypedArrayKind,
    offset_out: *mut isize,
    length_out: *mut isize,
) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let size = if !kind.is_null() { (*kind).element_size } else { 1i32 } as isize;
    let mut args = rt::room!(vector_Expression_ptr);
    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
        &raw mut args,
        initializer_list_Expression_ptr {
            __begin_: &[Id(t, buffer) as *mut Expression] as *const [*mut Expression; 1] as *const *mut Expression,
            __size_: 1,
        },
    );
    let _args = rt::guard(&raw mut args);
    let mut offset: isize = 0;
    let mut length: isize = -1;
    if !Random::Chance(r, Tunable::call(kResizableBufferTrackingChance.p())) {
        offset = size.wrapping_mul(Random::Range(r, 0, rt::div(byte_length, size)));
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
            &raw mut args,
            &mut (Num(t, offset as f64) as *mut Expression),
        );
        if Random::Chance(r, Tunable::call(kResizableBufferFixedLengthChance.p())) {
            length = Random::Range(r, 0, rt::div(byte_length.wrapping_sub(offset), size));
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut args,
                &mut (Num(t, length as f64) as *mut Expression),
            );
        }
    }
    if !offset_out.is_null() {
        *offset_out = offset;
    }
    if !length_out.is_null() {
        *length_out = length;
    }
    New(
        t,
        Id(t, string_view::__Cr_new_i8_ptr_1bb49(if !kind.is_null() { (*kind).name } else { c"DataView".as_ptr() }))
            as *mut Expression,
        &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
    ) as *mut Expression
}

// A resizable ArrayBuffer or a growable SharedArrayBuffer with a typed
// array view, after Fuzzilli's ResizableArrayBufferGenerator and
// GrowableSharedArrayBufferGenerator (CodeGenerators.swift:3459, :3481).
pub unsafe fn GenResizableBufferDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let t = T(ctx);
    let plan = RandomBufferPlan(ctx);
    let buffer = NewResizableBuffer(t, &raw const plan);
    Push(
        out,
        CodeGen::Declare(
            cg,
            buffer,
            Builder::GuessType_Expression_ptr(buffer),
            string_view::__Cr_new_i8_ptr_1bb49(if plan.shared { c"gsab".as_ptr() } else { c"rab".as_ptr() }),
        ),
    );
    let name = LastDeclared(ctx);
    let view = NewView(
        ctx,
        name,
        plan.length,
        RandomTypedArrayKind(ctx),
        std::ptr::null_mut::<isize>(),
        std::ptr::null_mut::<isize>(),
    );
    Push(out, CodeGen::Declare(cg, view, js_type::kTypedArray, string_view { __data_: c"ta".as_ptr(), __size_: 2 }));
    true
}

pub static kSpecialValueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpecialValueChance() {
    Tunable::ctor(kSpecialValueChance.p(), string_view { __data_: c"codegen.value.special_chance".as_ptr(), __size_: 28 }, 0.004, 0.0, 1.0, string_view { __data_: c"probability that CodeGen::Value() of a number, a string or an unknown type is a native call that makes a special value".as_ptr(), __size_: 118 });
}

pub static kSpecialValueSliceMaxOffset: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpecialValueSliceMaxOffset() {
    Tunable::ctor(
        kSpecialValueSliceMaxOffset.p(),
        string_view { __data_: c"generators.SpecialValueDecl.slice_max_offset".as_ptr(), __size_: 44 },
        5.0,
        1.0,
        12.0,
        string_view { __data_: c"largest offset of %ConstructSlicedString (Fuzzilli: 1-5)".as_ptr(), __size_: 56 },
    );
}

// A string long enough for the string shape natives: they return
// undefined for short strings. One-byte and two-byte, as in Fuzzilli.
pub unsafe fn LongString(ctx: *mut GenContext) -> *mut Expression {
    Str(
        T(ctx),
        string_view::__Cr_new_i8_ptr_1bb49(if Random::Coin(GenContext::rng(ctx)) {
            c"Long enough 1-byte string".as_ptr()
        } else {
            c"Long enoµgh 2-byte string".as_ptr()
        }),
    ) as *mut Expression
}

// A string operand for %ConstructConsString and its relatives.
pub unsafe fn StringOperand(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    if Random::Coin(GenContext::rng(ctx)) {
        let id = VariableOfTypes(
            ctx,
            initializer_list_JsType {
                __begin_: &[js_type::kString] as *const [JsType; 1] as *const JsType,
                __size_: 1,
            },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    if Random::Coin(GenContext::rng(ctx)) { LongString(ctx) } else { CodeGen::String_(cg) }
}

// A number made by a native: the hole NaN, the undefined NaN, or a heap
// number that could be a Smi (V8CommonProfile.swift:308-321).
pub unsafe fn SpecialNumber(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let t = T(ctx);
    match Random::Index(GenContext::rng(ctx), 3) {
        0 => Native(
            t,
            string_view { __data_: c"GetHoleNaN".as_ptr(), __size_: 10 },
            &mut rt::scoped(vector_Expression_ptr::new()).0,
        ) as *mut Expression,
        1 => Native(
            t,
            string_view { __data_: c"GetUndefinedNaN".as_ptr(), __size_: 15 },
            &mut rt::scoped(vector_Expression_ptr::new()).0,
        ) as *mut Expression,
        _ => {
            let mut value = VariableOfTypes(
                ctx,
                initializer_list_JsType {
                    __begin_: &[js_type::kNumber] as *const [JsType; 1] as *const JsType,
                    __size_: 1,
                },
            ) as *mut Expression;
            if value.is_null() {
                value = if Random::Coin(GenContext::rng(ctx)) { CodeGen::Integer(cg) } else { CodeGen::Number(cg) };
            }
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, vector_Expression_ptr);
                Native(t, string_view { __data_: c"AllocateHeapNumberWithValue".as_ptr(), __size_: 27 }, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_1.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_2 = [value];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                }) as *mut Expression
            }
        }
    }
}

// A string of a special shape: cons, sliced, internalized or thin, after
// Fuzzilli's StringShapeGenerator (V8CommonProfile.swift:323).
pub unsafe fn SpecialString(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let t = T(ctx);
    match Random::Index(GenContext::rng(ctx), 4) {
        0 => {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_1, vector_Expression_ptr);
            Native(t, string_view { __data_: c"ConstructConsString".as_ptr(), __size_: 19 }, {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_1.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_2 = [StringOperand(ctx, cg), LongString(ctx)];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size_: 2,
                    },
                );
                t_1.live()
            }) as *mut Expression
        }
        1 => {
            let mut t_4 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, vector_Expression_ptr);
            Native(t, string_view { __data_: c"ConstructSlicedString".as_ptr(), __size_: 21 }, {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_3.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_4 = [
                                LongString(ctx),
                                Num(
                                    t,
                                    Random::Range(
                                        GenContext::rng(ctx),
                                        1,
                                        Tunable::AsInt(kSpecialValueSliceMaxOffset.p()) as isize,
                                    ) as f64,
                                ) as *mut Expression,
                            ];
                            &raw const t_4
                        } as *const *mut Expression,
                        __size_: 2,
                    },
                );
                t_3.live()
            }) as *mut Expression
        }
        2 => {
            let mut t_6 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, vector_Expression_ptr);
            Native(t, string_view { __data_: c"ConstructInternalizedString".as_ptr(), __size_: 27 }, {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_5.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_6 = [StringOperand(ctx, cg)];
                            &raw const t_6
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_5.live()
            }) as *mut Expression
        }
        _ => {
            let mut t_8 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_7, vector_Expression_ptr);
            Native(t, string_view { __data_: c"ConstructThinString".as_ptr(), __size_: 19 }, {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_7.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_8 = [LongString(ctx)];
                            &raw const t_8
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_7.live()
            }) as *mut Expression
        }
    }
}

// A Wasm GC object (V8CommonProfile.swift:290-296). It is opaque: loads
// give undefined, and stores and conversions throw.
pub unsafe fn SpecialObject(ctx: *mut GenContext) -> *mut Expression {
    Native(
        T(ctx),
        string_view::__Cr_new_i8_ptr_1bb49(if Random::Coin(GenContext::rng(ctx)) {
            c"WasmStruct".as_ptr()
        } else {
            c"WasmArray".as_ptr()
        }),
        &mut rt::scoped(vector_Expression_ptr::new()).0,
    ) as *mut Expression
}

pub static kSpecialValueDeclObjectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpecialValueDeclObjectChance() {
    Tunable::ctor(
        kSpecialValueDeclObjectChance.p(),
        string_view { __data_: c"generators.SpecialValueDecl.object_chance".as_ptr(), __size_: 41 },
        0.4,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that SpecialValueDecl makes a Wasm struct or array".as_ptr(),
            __size_: 62,
        },
    );
}

pub static kSpecialValueDeclStringChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpecialValueDeclStringChance() {
    Tunable::ctor(
        kSpecialValueDeclStringChance.p(),
        string_view { __data_: c"generators.SpecialValueDecl.string_chance".as_ptr(), __size_: 41 },
        0.4,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a special value that is not an object is a string rather than a number"
                .as_ptr(),
            __size_: 87,
        },
    );
}

// `let v = %Native(...)` of a special value. These natives cannot throw
// with --fuzzing.
pub unsafe fn GenSpecialValueDecl(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r: *mut Random = GenContext::rng(ctx);
    if Random::Chance(r, Tunable::call(kSpecialValueDeclObjectChance.p())) {
        // Unknown type: generators that store into objects must not pick it.
        Push(
            out,
            CodeGen::Declare(
                cg,
                SpecialObject(ctx),
                js_type::kUnknown,
                string_view { __data_: c"w".as_ptr(), __size_: 1 },
            ),
        );
    } else if Random::Chance(r, Tunable::call(kSpecialValueDeclStringChance.p())) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                SpecialString(ctx, cg),
                js_type::kString,
                string_view { __data_: c"s".as_ptr(), __size_: 1 },
            ),
        );
    } else {
        Push(
            out,
            CodeGen::Declare(
                cg,
                SpecialNumber(ctx, cg),
                js_type::kNumber,
                string_view { __data_: c"v".as_ptr(), __size_: 1 },
            ),
        );
    }
    true
}

pub unsafe fn MaybeSpecialValue(cg: *mut CodeGen, type_: JsType) -> *mut Expression {
    let ctx: *mut GenContext = CodeGen::ctx(cg);
    if type_ != js_type::kNumber && type_ != js_type::kString && type_ != js_type::kUnknown {
        return std::ptr::null_mut::<Expression>();
    }
    if !Random::Chance(GenContext::rng(ctx), Tunable::call(kSpecialValueChance.p())) {
        return std::ptr::null_mut::<Expression>();
    }
    match type_ {
        js_type::kNumber => SpecialNumber(ctx, cg),
        js_type::kString => SpecialString(ctx, cg),
        _ => match Random::Index(GenContext::rng(ctx), 3) {
            0 => SpecialNumber(ctx, cg),
            1 => SpecialString(ctx, cg),
            _ => {
                // Opaque objects make conversions throw: not in code that must
                // not throw.
                if (*ctx).cannot_throw { SpecialNumber(ctx, cg) } else { SpecialObject(ctx) }
            }
        },
    }
}

pub static kResizableBufferReuseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferReuseChance() {
    Tunable::ctor(
        kResizableBufferReuseChance.p(),
        string_view { __data_: c"generators.ResizableBuffer.reuse_chance".as_ptr(), __size_: 39 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability to act on a visible resizable buffer instead of a new one".as_ptr(),
            __size_: 69,
        },
    );
}

pub static kResizableBufferMaxViews: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMaxViews() {
    Tunable::ctor(
        kResizableBufferMaxViews.p(),
        string_view { __data_: c"generators.ResizableBuffer.max_views".as_ptr(), __size_: 36 },
        3.0,
        1.0,
        8.0,
        string_view { __data_: c"most views of the buffer".as_ptr(), __size_: 24 },
    );
}

pub static kResizableBufferDataViewChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferDataViewChance() {
    Tunable::ctor(
        kResizableBufferDataViewChance.p(),
        string_view { __data_: c"generators.ResizableBuffer.data_view_chance".as_ptr(), __size_: 43 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability that a view is a DataView".as_ptr(), __size_: 37 },
    );
}

pub static kResizableBufferMinOps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMinOps() {
    Tunable::ctor(
        kResizableBufferMinOps.p(),
        string_view { __data_: c"generators.ResizableBuffer.min_ops".as_ptr(), __size_: 34 },
        2.0,
        1.0,
        32.0,
        string_view { __data_: c"fewest operations on the views and the buffer".as_ptr(), __size_: 45 },
    );
}

pub static kResizableBufferMaxOps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMaxOps() {
    Tunable::ctor(
        kResizableBufferMaxOps.p(),
        string_view { __data_: c"generators.ResizableBuffer.max_ops".as_ptr(), __size_: 34 },
        6.0,
        1.0,
        32.0,
        string_view { __data_: c"most operations on the views and the buffer".as_ptr(), __size_: 43 },
    );
}

pub static kResizableBufferResizeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferResizeChance() {
    Tunable::ctor(
        kResizableBufferResizeChance.p(),
        string_view { __data_: c"generators.ResizableBuffer.resize_chance".as_ptr(), __size_: 40 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability that an operation resizes or grows the buffer".as_ptr(), __size_: 57 },
    );
}

pub static kResizableBufferBuiltinChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferBuiltinChance() {
    Tunable::ctor(
        kResizableBufferBuiltinChance.p(),
        string_view { __data_: c"generators.ResizableBuffer.builtin_chance".as_ptr(), __size_: 41 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability that an operation calls a TypedArray builtin".as_ptr(), __size_: 56 },
    );
}

pub static kResizableBufferJitChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferJitChance() {
    Tunable::ctor(
        kResizableBufferJitChance.p(),
        string_view { __data_: c"generators.ResizableBuffer.jit_chance".as_ptr(), __size_: 37 },
        0.25,
        0.0,
        1.0,
        string_view {
            __data_:
                c"probability that the element accesses are in a function that is optimized, then called after a resize"
                    .as_ptr(),
            __size_: 101,
        },
    );
}

pub static kResizableBufferEdgeIndexChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferEdgeIndexChance() {
    Tunable::ctor(
        kResizableBufferEdgeIndexChance.p(),
        string_view { __data_: c"generators.ResizableBuffer.edge_index_chance".as_ptr(), __size_: 44 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_:
                c"probability that an element access uses length - 1 or length instead of an index inside the view"
                    .as_ptr(),
            __size_: 96,
        },
    );
}

pub static kResizableBufferLittleEndianChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferLittleEndianChance() {
    Tunable::ctor(
        kResizableBufferLittleEndianChance.p(),
        string_view { __data_: c"generators.ResizableBuffer.little_endian_chance".as_ptr(), __size_: 47 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability that a DataView access passes littleEndian".as_ptr(), __size_: 54 },
    );
}

// A view that the generator made, and what it knows about it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ViewInfo {
    pub name: string_view,
    pub kind: *const TypedArrayKind,
    pub offset: isize,
    pub length: isize,
}

impl ViewInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { name: string_view::__Cr_new_41bb1(), kind: std::ptr::null::<TypedArrayKind>(), offset: 0, length: -1 }
    }
}

pub unsafe fn ElementSize(view: *const ViewInfo) -> isize {
    (if !(*view).kind.is_null() { (*(*view).kind).element_size } else { 1i32 }) as isize
}

// True if the view is inside a buffer of `byte_length` bytes. Methods of a
// view that is out of bounds throw a TypeError.
pub unsafe fn InBounds(view: *const ViewInfo, byte_length: isize) -> bool {
    if (*view).offset > byte_length {
        return false;
    }
    (*view).length < 0 || (*view).offset.wrapping_add((*view).length.wrapping_mul(ElementSize(view))) <= byte_length
}

// The current number of elements (or bytes of a DataView) of the view.
pub unsafe fn CurrentLength(view: *const ViewInfo, byte_length: isize) -> isize {
    if !InBounds(view, byte_length) {
        return 0;
    }
    if (*view).length >= 0 {
        return (*view).length;
    }
    rt::div(byte_length.wrapping_sub((*view).offset), ElementSize(view))
}

// A value for an element of `view`: a BigInt for the BigInt arrays. Never
// a symbol or an object, so the conversion of the value cannot throw.
pub unsafe fn ElementValue(ctx: *mut GenContext, cg: *mut CodeGen, view: *const ViewInfo) -> *mut Expression {
    let bigint: bool = !(*view).kind.is_null() && (*(*view).kind).bigint;
    if Random::Coin(GenContext::rng(ctx)) {
        let id = VariableOfTypes(
            ctx,
            initializer_list_JsType {
                __begin_: &[if bigint { js_type::kBigInt } else { js_type::kNumber }] as *const [JsType; 1]
                    as *const JsType,
                __size_: 1,
            },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    if bigint { CodeGen::BigInt(cg) } else { CodeGen::Number(cg) }
}

// An index of `view`: inside the view, `length - 1` or `length`.
pub unsafe fn ElementIndex(ctx: *mut GenContext, view: *const ViewInfo, current: isize) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Chance(r, Tunable::call(kResizableBufferEdgeIndexChance.p())) {
        let length =
            Member(t, Id(t, (*view).name) as *mut Expression, string_view { __data_: c"length".as_ptr(), __size_: 6 })
                as *mut Expression;
        return if Random::Coin(r) {
            Binary(t, binary_op::kSub, length, Num(t, 1.0) as *mut Expression) as *mut Expression
        } else {
            length
        };
    }
    Num(t, Random::Range(r, 0, current.wrapping_sub(1).max(0)) as f64) as *mut Expression
}

// The element types of the DataView get and set methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataViewType {
    pub name: *const i8,
    pub size: i32,
    pub bigint: bool,
}

pub static kDataViewTypes: rt::Const<[DataViewType; 11]> = rt::Const::new([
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

// The state of the buffer that ResizableBuffer acts on.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferState {
    pub name: string_view,
    pub shared: bool,
    pub length: isize,
    pub max_length: isize,
}

impl BufferState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { name: string_view::__Cr_new_41bb1(), shared: false, length: -1, max_length: -1 }
    }
}

// Appends `statements`, in `try { ... } catch (e) {}` if `guard`.
pub unsafe fn PushMaybeGuarded(
    ctx: *mut GenContext,
    out: *mut vector_Statement_ptr,
    statements: *mut vector_Statement_ptr,
    guard: bool,
) {
    if !guard {
        for s in rt::values(vector_Statement_ptr::begin(statements).__i_, vector_Statement_ptr::end(statements).__i_) {
            Push(out, s);
        }
        return;
    }
    Push(
        out,
        Try(
            T(ctx),
            &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(statements)).0,
            Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 }),
            &mut rt::scoped(vector_Statement_ptr::new()).0,
            std::ptr::null_mut::<vector_Statement_ptr>(),
        ) as *mut Statement,
    );
}

// `buffer.resize(n)`, or `buffer.grow(n)` for a SharedArrayBuffer. If the
// state is known, n is a length that the buffer accepts: shrink or grow
// within maxByteLength, and only grow a SharedArrayBuffer. Fuzzilli:
// ResizableBufferResizeGenerator and GrowableSharedBufferGrowGenerator
// (CodeGenerators.swift:3637, :3653).
pub unsafe fn ResizeOp(ctx: *mut GenContext, buffer: *mut BufferState, out: *mut vector_Statement_ptr) {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let known: bool = (*buffer).length >= 0;
    let mut length: isize = 0;
    if known {
        // At most max_length bytes more: a huge length is slow to fill.
        let low: isize = if (*buffer).shared { (*buffer).length } else { 0 };
        length = Random::Range(
            r,
            low,
            (*buffer)
                .max_length
                .min((*buffer).length.wrapping_add(Tunable::AsInt(kResizableBufferMaxLength.p()) as isize)),
        );
    } else {
        length = RandomSize(r, (*ctx).env, Tunable::AsInt(kResizableBufferMaxLength.p()) as isize);
    }
    let call: *mut Expression = {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, vector_Expression_ptr);
        CallMethod(
            t,
            Id(t, (*buffer).name) as *mut Expression,
            string_view::__Cr_new_i8_ptr_1bb49(if (*buffer).shared { c"grow".as_ptr() } else { c"resize".as_ptr() }),
            {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_1.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_2 = [Num(t, length as f64) as *mut Expression];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_1.live()
            },
        ) as *mut Expression
    };
    {
        let mut t_4 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, vector_Statement_ptr);
        vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
            t_3.p(),
            initializer_list_Statement_ptr {
                __begin_: {
                    t_4 = [ExprStmt(t, call) as *mut Statement];
                    &raw const t_4
                } as *const *mut Statement,
                __size_: 1,
            },
        );
        PushMaybeGuarded(ctx, out, t_3.live(), !known);
    }
    (*buffer).length = if known { length } else { -1 };
}

// `x = ta[i]` or `ta[i] = v`. Element accesses do not throw, also out of
// bounds.
pub unsafe fn ElementOp(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *const BufferState,
    out: *mut vector_Statement_ptr,
) {
    let t = T(ctx);
    let current: isize = if (*buffer).length >= 0 { CurrentLength(view, (*buffer).length) } else { 0 };
    let element = Index(t, Id(t, (*view).name) as *mut Expression, ElementIndex(ctx, view, current)) as *mut Expression;
    if Random::Coin(GenContext::rng(ctx)) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                element,
                if (*(*view).kind).bigint { js_type::kUnknown } else { js_type::kNumber },
                string_view { __data_: c"v".as_ptr(), __size_: 1 },
            ),
        );
    } else {
        Push(
            out,
            CodeGen::Stmt(cg, Assign(t, element, ElementValue(ctx, cg, view), assign_op::kAssign) as *mut Expression),
        );
    }
}

// `dv.getInt16(offset, le)` or `dv.setFloat64(offset, v, le)` with an
// offset of the right type. Unguarded if the access is in bounds.
pub unsafe fn DataViewOp(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *const BufferState,
    out: *mut vector_Statement_ptr,
) {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let type_: *const DataViewType = (kDataViewTypes.p() as *const DataViewType)
        .add(Random::Index(r, size_of::<[DataViewType; 11]>() / size_of::<DataViewType>()));
    let current: isize = if (*buffer).length >= 0 { CurrentLength(view, (*buffer).length) } else { -1 };
    let in_bounds: bool = current >= (*type_).size as isize;
    let mut offset: *mut Expression = std::ptr::null_mut::<Expression>();
    if in_bounds && !Random::Chance(r, Tunable::call(kResizableBufferEdgeIndexChance.p())) {
        offset = Num(t, Random::Range(r, 0, current.wrapping_sub((*type_).size as isize)) as f64) as *mut Expression;
    } else {
        // The last element, or one byte past it.
        offset = Binary(
            t,
            binary_op::kSub,
            Member(
                t,
                Id(t, (*view).name) as *mut Expression,
                string_view { __data_: c"byteLength".as_ptr(), __size_: 10 },
            ) as *mut Expression,
            Num(t, (*type_).size.wrapping_sub(if Random::Coin(r) { 0 } else { 1 }) as f64) as *mut Expression,
        ) as *mut Expression;
    }
    let guard: bool = !in_bounds || !(*offset).base.Is_NumericLiteral();
    let mut args = rt::room!(vector_Expression_ptr);
    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
        &raw mut args,
        initializer_list_Expression_ptr {
            __begin_: &[offset] as *const [*mut Expression; 1] as *const *mut Expression,
            __size_: 1,
        },
    );
    let _args = rt::guard(&raw mut args);
    let is_set = Random::Coin(r);
    if is_set {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
            &raw mut args,
            &mut if (*type_).bigint { CodeGen::BigInt(cg) } else { CodeGen::Number(cg) },
        );
    }
    if Random::Chance(r, Tunable::call(kResizableBufferLittleEndianChance.p())) {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(&raw mut args, &mut CodeGen::Boolean(cg));
    }
    let call: *mut Expression = {
        rt::temp!(t_2, string);
        rt::temp!(t_1, string);
        rt::temp!(t_3, vector_Expression_ptr);
        CallMethod(
            t,
            Id(t, (*view).name) as *mut Expression,
            string::to_string_view({
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        string::ctor_0(
                            t_2.p(),
                            if is_set { c"set".as_ptr() as *const [i8; 4] } else { c"get".as_ptr() as *const [i8; 4] }
                                as *const i8,
                            rt::zeroed!(allocator_i8),
                        );
                        t_2.live()
                    },
                    (*type_).name,
                );
                t_1.live()
            }),
            {
                vector_Expression_ptr::ctor(t_3.p(), &raw const args);
                t_3.live()
            },
        ) as *mut Expression
    };
    if is_set {
        {
            let mut t_5 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_4.p(),
                initializer_list_Statement_ptr {
                    __begin_: {
                        t_5 = [ExprStmt(t, call) as *mut Statement];
                        &raw const t_5
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            PushMaybeGuarded(ctx, out, t_4.live(), guard);
        }
    } else if guard {
        {
            let mut range_1 = rt::room!(vector_Statement_ptr);
            CodeGen::DeclareGuarded(
                &raw mut range_1,
                cg,
                call,
                js_type::kUnknown,
                string_view { __data_: c"v".as_ptr(), __size_: 1 },
            );
            let ___range4 = rt::guard(&raw mut range_1);
            for s in rt::values(
                vector_Statement_ptr::begin(&raw mut range_1).__i_,
                vector_Statement_ptr::end(&raw mut range_1).__i_,
            ) {
                Push(out, s);
            }
        }
    } else {
        Push(out, CodeGen::Declare(cg, call, js_type::kUnknown, string_view { __data_: c"v".as_ptr(), __size_: 1 }));
    }
}

// A TypedArray builtin on `view`. It throws for a view that is out of
// bounds, and set() and with() also throw for some indices and lengths:
// these calls are guarded.
pub unsafe fn BuiltinOp(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *const BufferState,
    out: *mut vector_Statement_ptr,
) {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let in_bounds: bool = (*buffer).length >= 0 && InBounds(view, (*buffer).length);
    let v = Id(t, (*view).name);
    let method = string_view::__Cr_new_i8_ptr_1bb49(Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
        r,
        initializer_list_const_i8_ptr {
            __begin_: &[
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
            __size_: 15,
        },
    ));
    let mut args = vector_Expression_ptr::new();
    let _args = rt::guard(&raw mut args);
    let mut guard: bool = !in_bounds;
    if op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"fill".as_ptr(), __size_: 4 })
        || op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"indexOf".as_ptr(), __size_: 7 })
        || op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"includes".as_ptr(), __size_: 8 })
        || op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"lastIndexOf".as_ptr(), __size_: 11 })
    {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(&raw mut args, &mut ElementValue(ctx, cg, view));
    } else if op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"set".as_ptr(), __size_: 3 }) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, vector_Expression_ptr);
            vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                t_1.p(),
                initializer_list_Expression_ptr {
                    __begin_: {
                        t_2 = [ElementValue(ctx, cg, view)];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut args,
                &mut (Array(t, t_1.live()) as *mut Expression),
            );
        }
        guard = true;
    } else if op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"with".as_ptr(), __size_: 4 }) {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(&raw mut args, &mut CodeGen::Integer(cg));
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(&raw mut args, &mut ElementValue(ctx, cg, view));
        guard = true;
    } else if op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"subarray".as_ptr(), __size_: 8 })
        || op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"slice".as_ptr(), __size_: 5 })
        || op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"copyWithin".as_ptr(), __size_: 10 })
    {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(&raw mut args, &mut CodeGen::Integer(cg));
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(&raw mut args, &mut CodeGen::Integer(cg));
    } else if op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"at".as_ptr(), __size_: 2 }) {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
            &raw mut args,
            &mut (Num(t, -1.0) as *mut Expression),
        );
    }
    let mut call = CallMethod(
        t,
        v as *mut Expression,
        method,
        &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
    ) as *mut Expression;
    if op_eq_i8_char_traits_i8_1(method, string_view { __data_: c"entries".as_ptr(), __size_: 7 }) {
        {
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, vector_Expression_ptr);
            vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                t_3.p(),
                initializer_list_Expression_ptr {
                    __begin_: {
                        t_4 = [Spread(t, call) as *mut Expression];
                        &raw const t_4
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            call = Array(t, t_3.live()) as *mut Expression;
        }
    }
    if guard {
        {
            let mut range_1 = rt::room!(vector_Statement_ptr);
            CodeGen::DeclareGuarded(
                &raw mut range_1,
                cg,
                call,
                js_type::kUnknown,
                string_view { __data_: c"v".as_ptr(), __size_: 1 },
            );
            let ___range3 = rt::guard(&raw mut range_1);
            for s in rt::values(
                vector_Statement_ptr::begin(&raw mut range_1).__i_,
                vector_Statement_ptr::end(&raw mut range_1).__i_,
            ) {
                Push(out, s);
            }
        }
    } else {
        Push(out, CodeGen::Declare(cg, call, js_type::kUnknown, string_view { __data_: c"v".as_ptr(), __size_: 1 }));
    }
}

pub static kResizableBufferJitWarmupCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferJitWarmupCalls() {
    Tunable::ctor(
        kResizableBufferJitWarmupCalls.p(),
        string_view { __data_: c"generators.ResizableBuffer.jit_warmup_calls".as_ptr(), __size_: 43 },
        2.0,
        1.0,
        16.0,
        string_view { __data_: c"calls of the access function before it is optimized".as_ptr(), __size_: 51 },
    );
}

pub static kResizableBufferTurbofanChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferTurbofanChance() {
    Tunable::ctor(kResizableBufferTurbofanChance.p(), string_view { __data_: c"generators.ResizableBuffer.turbofan_chance".as_ptr(), __size_: 42 }, 0.6, 0.0, 1.0, string_view { __data_: c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall for the access function".as_ptr(), __size_: 104 });
}

// A function that loads and stores elements of its view argument. It is
// warmed up on `view`, optimized and called. Then the buffer gets a new
// length, and the optimized code runs again.
pub unsafe fn JitAccess(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *mut BufferState,
    mut out: *mut vector_Statement_ptr,
) {
    let r: *mut Random = GenContext::rng(ctx);
    let mut t = T(ctx);
    let mut fn_ = Builder::FreshName((*ctx).builder, string_view { __data_: c"f".as_ptr(), __size_: 1 });
    let v = Builder::FreshName((*ctx).builder, string_view { __data_: c"a".as_ptr(), __size_: 1 });
    let i = Builder::FreshName((*ctx).builder, string_view { __data_: c"a".as_ptr(), __size_: 1 });
    let x = Builder::FreshName((*ctx).builder, string_view { __data_: c"a".as_ptr(), __size_: 1 });
    let mut last = Binary(
        t,
        binary_op::kSub,
        Member(t, Id(t, v) as *mut Expression, string_view { __data_: c"length".as_ptr(), __size_: 6 })
            as *mut Expression,
        Num(t, 1.0) as *mut Expression,
    ) as *mut Expression;
    let mut body = vector_Statement_ptr::new();
    let _body = rt::guard(&raw mut body);
    if Random::Coin(r) {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut body,
            &mut CodeGen::Stmt(
                cg,
                Assign(
                    t,
                    Index(t, Id(t, v) as *mut Expression, Id(t, i) as *mut Expression) as *mut Expression,
                    Id(t, x) as *mut Expression,
                    assign_op::kAssign,
                ) as *mut Expression,
            ),
        );
    }
    if Random::Coin(r) {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut body,
            &mut CodeGen::Stmt(
                cg,
                Assign(
                    t,
                    Index(t, Id(t, v) as *mut Expression, last) as *mut Expression,
                    Id(t, x) as *mut Expression,
                    assign_op::kAssign,
                ) as *mut Expression,
            ),
        );
        last = Binary(
            t,
            binary_op::kSub,
            Member(t, Id(t, v) as *mut Expression, string_view { __data_: c"length".as_ptr(), __size_: 6 })
                as *mut Expression,
            Num(t, 1.0) as *mut Expression,
        ) as *mut Expression;
    }
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
        &raw mut body,
        &mut (Return(
            t,
            if Random::Coin(r) {
                Index(t, Id(t, v) as *mut Expression, Id(t, i) as *mut Expression)
            } else {
                Index(t, Id(t, v) as *mut Expression, last)
            } as *mut Expression,
        ) as *mut Statement),
    );
    {
        let mut t_2 = rt::room!([string_view; 3]);
        rt::temp!(t_1, vector_string_view);
        rt::temp!(t_3, vector_Statement_ptr);
        Push(
            out,
            FunctionDecl(
                t,
                fn_,
                {
                    vector_string_view::ctor_initializer_list_string_view(
                        t_1.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_2 = [v, i, x];
                                &raw const t_2
                            } as *const string_view,
                            __size_: 3,
                        },
                    );
                    t_1.live()
                },
                {
                    *t_3.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body);
                    t_3.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::Declare(ctx, fn_, js_type::kFunction, false);
    let current: isize = if (*buffer).length >= 0 { CurrentLength(view, (*buffer).length) } else { 0 };
    let call = JitAccess_Lambda {
        out: &raw mut out,
        cg,
        t: &raw mut t,
        fn_: &raw mut fn_,
        view,
        ctx,
        current: &raw const current,
    };
    {
        let mut t_5 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_4, vector_Expression_ptr);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(t, string_view { __data_: c"PrepareFunctionForOptimization".as_ptr(), __size_: 30 }, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_4.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_5 = [Id(t, fn_) as *mut Expression];
                                &raw const t_5
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_4.live()
                }) as *mut Expression,
            ),
        );
    }
    let mut k: i32 = 0;
    while k < Tunable::AsInt(kResizableBufferJitWarmupCalls.p()) {
        JitAccess_Lambda::call(&raw const call);
        k = k.wrapping_add(1);
    }
    {
        let mut t_7 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_6, vector_Expression_ptr);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    string_view::__Cr_new_i8_ptr_1bb49(
                        if Random::Chance(r, Tunable::call(kResizableBufferTurbofanChance.p())) {
                            c"OptimizeFunctionOnNextCall".as_ptr()
                        } else {
                            c"OptimizeMaglevOnNextCall".as_ptr()
                        },
                    ),
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_6.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_7 = [Id(t, fn_) as *mut Expression];
                                    &raw const t_7
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_6.live()
                    },
                ) as *mut Expression,
            ),
        );
    }
    JitAccess_Lambda::call(&raw const call);
    ResizeOp(ctx, buffer, out);
    JitAccess_Lambda::call(&raw const call);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JitAccess_Lambda {
    pub out: *mut *mut vector_Statement_ptr,
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub fn_: *mut string_view,
    pub view: *const ViewInfo,
    pub ctx: *mut GenContext,
    pub current: *const isize,
}

impl JitAccess_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut t_2 = rt::room!([*mut Expression; 3]);
            rt::temp!(t_1, vector_Expression_ptr);
            Push(
                *(*this).out,
                CodeGen::Stmt(
                    (*this).cg,
                    Call(*(*this).t, Id(*(*this).t, *(*this).fn_) as *mut Expression, {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_1.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_2 = [
                                        Id(*(*this).t, (*(*this).view).name) as *mut Expression,
                                        ElementIndex((*this).ctx, (*this).view, *(*this).current),
                                        ElementValue((*this).ctx, (*this).cg, (*this).view),
                                    ];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 3,
                            },
                        );
                        t_1.live()
                    }) as *mut Expression,
                ),
            );
        }
    }
}

// A resizable buffer (new, or visible) with 1-3 views of all typed array
// kinds and DataView. Then element and DataView accesses, resizes, accesses
// at the edges and TypedArray builtins (gap report, item 4). Fuzzilli acts
// on such buffers with TypedArrayFromBufferGenerator,
// DataViewFromBufferGenerator, TypedArrayLastIndexGenerator (:460-485) and
// the resize generators (:3637, :3653).
pub unsafe fn GenResizableBuffer(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let mut buffer = BufferState::new();
    let mut shared: bool = false;
    let mut visible = string_view::__Cr_new_41bb1();
    if Random::Chance(r, Tunable::call(kResizableBufferReuseChance.p())) {
        visible = VisibleResizableBuffer(ctx, &raw mut shared);
    }
    if !visible.__Cr_empty_const_13357() {
        buffer.name = visible;
        buffer.shared = shared;
    } else {
        let plan = RandomBufferPlan(ctx);
        let mut init = NewResizableBuffer(t, &raw const plan);
        Push(
            out,
            CodeGen::Declare(
                cg,
                init,
                Builder::GuessType_Expression_ptr(init),
                string_view::__Cr_new_i8_ptr_1bb49(if plan.shared { c"gsab".as_ptr() } else { c"rab".as_ptr() }),
            ),
        );
        buffer.name = LastDeclared(ctx);
        buffer.shared = plan.shared;
        buffer.length = plan.length;
        buffer.max_length = plan.max_length;
    }
    let mut views = vector_ViewInfo::new();
    let _views = rt::guard(&raw mut views);
    let count: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kResizableBufferMaxViews.p()).wrapping_sub(1), 0.5));
    for _ in 0..count {
        let mut view = ViewInfo::new();
        if !Random::Chance(r, Tunable::call(kResizableBufferDataViewChance.p())) {
            view.kind = RandomTypedArrayKind(ctx);
        }
        let mut init: *mut Expression = std::ptr::null_mut::<Expression>();
        if buffer.length >= 0 {
            init = NewView(ctx, buffer.name, buffer.length, view.kind, &raw mut view.offset, &raw mut view.length);
        } else {
            // The length is not known: a view that tracks it is always valid.
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, vector_Expression_ptr);
                init = New(
                    t,
                    Id(
                        t,
                        string_view::__Cr_new_i8_ptr_1bb49(if !view.kind.is_null() {
                            (*view.kind).name
                        } else {
                            c"DataView".as_ptr()
                        }),
                    ) as *mut Expression,
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_1.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_2 = [Id(t, buffer.name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression;
            }
        }
        Push(
            out,
            CodeGen::Declare(
                cg,
                init,
                Builder::GuessType_Expression_ptr(init),
                string_view::__Cr_new_i8_ptr_1bb49(if !view.kind.is_null() {
                    c"ta".as_ptr() as *const [i8; 3]
                } else {
                    c"dv".as_ptr() as *const [i8; 3]
                } as *const i8),
            ),
        );
        view.name = LastDeclared(ctx);
        vector_ViewInfo::push_back(&raw mut views, &raw const view);
    }
    let mut typed = vector_const_ViewInfo_ptr::new();
    let _typed = rt::guard(&raw mut typed);
    for view in rt::each(vector_ViewInfo::begin(&raw mut views).__i_, vector_ViewInfo::end(&raw mut views).__i_) {
        if !(*view).kind.is_null() {
            vector_const_ViewInfo_ptr::push_back(&raw mut typed, &mut (view as *const ViewInfo));
        }
    }
    if !vector_const_ViewInfo_ptr::empty(&raw const typed)
        && Random::Chance(r, Tunable::call(kResizableBufferJitChance.p()))
    {
        JitAccess(ctx, cg, *Random::Pick_const_ViewInfo_ptr(r, &raw mut typed), &raw mut buffer, out);
    }
    let ops = Random::Range(
        r,
        Tunable::AsInt(kResizableBufferMinOps.p()) as isize,
        Tunable::AsInt(kResizableBufferMinOps.p()).max(Tunable::AsInt(kResizableBufferMaxOps.p())) as isize,
    ) as i32;
    for _ in 0..ops {
        if Random::Chance(r, Tunable::call(kResizableBufferResizeChance.p())) {
            ResizeOp(ctx, &raw mut buffer, out);
            continue;
        }
        let mut view: *const ViewInfo = Random::Pick_ViewInfo(r, &raw mut views);
        if (*view).kind.is_null() {
            DataViewOp(ctx, cg, view, &raw const buffer, out);
        } else if Random::Chance(r, Tunable::call(kResizableBufferBuiltinChance.p())) {
            BuiltinOp(ctx, cg, view, &raw const buffer, out);
        } else {
            ElementOp(ctx, cg, view, &raw const buffer, out);
        }
    }
    true
}

pub static kUsingReuseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingReuseChance() {
    Tunable::ctor(
        kUsingReuseChance.p(),
        string_view { __data_: c"generators.UsingDecl.reuse_chance".as_ptr(), __size_: 33 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that `using` binds a visible disposable value when one exists".as_ptr(),
            __size_: 73,
        },
    );
}

pub static kUsingNullishChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingNullishChance() {
    Tunable::ctor(
        kUsingNullishChance.p(),
        string_view { __data_: c"generators.UsingDecl.nullish_chance".as_ptr(), __size_: 35 },
        0.15,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that `using` binds null or undefined, which it accepts".as_ptr(),
            __size_: 66,
        },
    );
}

pub static kUsingStackChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingStackChance() {
    Tunable::ctor(
        kUsingStackChance.p(),
        string_view { __data_: c"generators.UsingDecl.stack_chance".as_ptr(), __size_: 33 },
        0.15,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that `using` binds a new DisposableStack or AsyncDisposableStack".as_ptr(),
            __size_: 76,
        },
    );
}

pub static kUsingMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingMaxStatements() {
    Tunable::ctor(
        kUsingMaxStatements.p(),
        string_view { __data_: c"generators.UsingDecl.max_statements".as_ptr(), __size_: 35 },
        2.0,
        1.0,
        16.0,
        string_view { __data_: c"most generated statements in the block before the disposal".as_ptr(), __size_: 58 },
    );
}

pub static kUsingGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingGuardChance() {
    Tunable::ctor(kUsingGuardChance.p(), string_view { __data_: c"generators.UsingDecl.guard_chance".as_ptr(), __size_: 33 }, 0.3, 0.0, 1.0, string_view { __data_: c"probability that the block is in a try statement, so that an error of the dispose method does not end the program".as_ptr(), __size_: 113 });
}

// A value for `using` (or `await using`): a visible disposable, a new one,
// a new DisposableStack, null or undefined.
pub unsafe fn UsingOperand(ctx: *mut GenContext, cg: *mut CodeGen, is_await: bool) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Chance(r, Tunable::call(kUsingNullishChance.p())) {
        return CodeGen::Nullish(cg);
    }
    if Random::Chance(r, Tunable::call(kUsingReuseChance.p())) {
        let mut names = rt::room!(vector_string_view);
        VisibleDisposables(&raw mut names, ctx, is_await);
        let _names = rt::guard(&raw mut names);
        if !vector_string_view::empty(&raw const names) {
            return Id(t, *Random::Pick_string_view_83(r, &raw mut names)) as *mut Expression;
        }
    }
    if Random::Chance(r, Tunable::call(kUsingStackChance.p())) {
        return New(
            t,
            Id(
                t,
                string_view::__Cr_new_i8_ptr_1bb49(if is_await && Random::Coin(r) {
                    c"AsyncDisposableStack".as_ptr()
                } else {
                    c"DisposableStack".as_ptr()
                }),
            ) as *mut Expression,
            &mut rt::scoped(vector_Expression_ptr::new()).0,
        ) as *mut Expression;
    }
    let async_symbol: bool = is_await && Random::Coin(r);
    let method = DisposeMethod(ctx, cg, async_symbol && Random::Coin(r), false);
    {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_1, vector_Node_ptr);
        vector_Node_ptr::ctor_initializer_list_Node_ptr(
            t_1.p(),
            initializer_list_Node_ptr {
                __begin_: {
                    t_2 = [ComputedMethod(
                        t,
                        WellKnownSymbol(
                            t,
                            string_view::__Cr_new_i8_ptr_1bb49(if async_symbol {
                                c"asyncDispose".as_ptr()
                            } else {
                                c"dispose".as_ptr()
                            }),
                        ),
                        method,
                    ) as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_1.live()) as *mut Expression
    }
}

// `{ using x = <disposable>; ... }`: code with x visible, then the disposal
// at the end of the block. After Fuzzilli's DisposableObjVariableGenerator
// and its relatives (CodeGenerators.swift:825-852), which use real
// disposables.
pub unsafe fn UsingBlock(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector_Statement_ptr,
    is_await: bool,
) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let init = UsingOperand(ctx, cg, is_await);
    let name = Builder::FreshName(
        (*ctx).builder,
        string_view::__Cr_new_i8_ptr_1bb49(if is_await { c"await_using_var".as_ptr() } else { c"using_var".as_ptr() }),
    );
    rt::large!(inner, GenContext);
    GenContext::Inner(inner, ctx, false, false);
    let _inner = rt::guard(inner);
    GenContext::Declare(inner, name, js_type::kObject, true);
    let mut icg = CodeGen::new(inner);
    let mut body = rt::room!(vector_Statement_ptr);
    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
        &raw mut body,
        initializer_list_Statement_ptr {
            __begin_: &[Declare(
                t,
                if is_await { variable_kind::kAwaitUsing } else { variable_kind::kUsing },
                name,
                init,
            ) as *mut Statement] as *const [*mut Statement; 1] as *const *mut Statement,
            __size_: 1,
        },
    );
    let _body = rt::guard(&raw mut body);
    {
        let mut range_1 = rt::room!(vector_Statement_ptr);
        CodeGen::Body(
            &raw mut range_1,
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kUsingMaxStatements.p()).wrapping_sub(1), 0.5)),
        );
        let ___range2 = rt::guard(&raw mut range_1);
        for s in rt::values(
            vector_Statement_ptr::begin(&raw mut range_1).__i_,
            vector_Statement_ptr::end(&raw mut range_1).__i_,
        ) {
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(&raw mut body, &raw const s);
        }
    }
    if Random::Chance(r, Tunable::call(kUsingGuardChance.p())) {
        Push(
            out,
            Try(
                t,
                &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
                Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 }),
                &mut rt::scoped(vector_Statement_ptr::new()).0,
                std::ptr::null_mut::<vector_Statement_ptr>(),
            ) as *mut Statement,
        );
    } else {
        Push(
            out,
            Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0)
                as *mut Statement,
        );
    }
    true
}

pub static kForOfUsingMaxValues: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfUsingMaxValues() {
    Tunable::ctor(
        kForOfUsingMaxValues.p(),
        string_view { __data_: c"generators.ForOfUsing.max_values".as_ptr(), __size_: 32 },
        3.0,
        1.0,
        16.0,
        string_view { __data_: c"most disposable values that the loop iterates over".as_ptr(), __size_: 50 },
    );
}

pub static kForOfUsingGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfUsingGeneratorChance() {
    Tunable::ctor(kForOfUsingGeneratorChance.p(), string_view { __data_: c"generators.ForOfUsing.generator_chance".as_ptr(), __size_: 38 }, 0.5, 0.0, 1.0, string_view { __data_: c"probability that an async loop iterates over an async generator that yields the values instead of an array".as_ptr(), __size_: 106 });
}

pub static kForOfUsingAwaitUsingChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfUsingAwaitUsingChance() {
    Tunable::ctor(
        kForOfUsingAwaitUsingChance.p(),
        string_view { __data_: c"generators.ForOfUsing.await_using_chance".as_ptr(), __size_: 40 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability of `await using` in an async context".as_ptr(), __size_: 48 },
    );
}

// `for (using x of [d1, d2])`, `for (await using x of ...)` and
// `for await (using x of g())` over an async generator that yields
// disposables. Fuzzilli: ForOfWithUsingLoopGenerator and its three
// relatives (CodeGenerators.swift:2912-2948), DisposableArrayGenerator and
// AsyncIterableDisposableGenerator (:3794-3821).
pub unsafe fn GenForOfUsing(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let in_async: bool = (*ctx).syntax.in_async && !(*ctx).syntax.in_static_block;
    let await_using: bool = in_async && Random::Chance(r, Tunable::call(kForOfUsingAwaitUsingChance.p()));
    let for_await: bool = in_async && Random::Coin(r);
    let count: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kForOfUsingMaxValues.p()).wrapping_sub(1), 0.5));
    let mut values = vector_Expression_ptr::new();
    let _values = rt::guard(&raw mut values);
    for _ in 0..count {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
            &raw mut values,
            &mut UsingOperand(ctx, cg, await_using || for_await),
        );
    }
    let mut iterable: *mut Expression = std::ptr::null_mut::<Expression>();
    if for_await && Random::Chance(r, Tunable::call(kForOfUsingGeneratorChance.p())) {
        let gen_ = Builder::FreshName((*ctx).builder, string_view { __data_: c"g".as_ptr(), __size_: 1 });
        let mut body = vector_Statement_ptr::new();
        let _body = rt::guard(&raw mut body);
        for value in rt::values(
            vector_Expression_ptr::begin(&raw mut values).__i_,
            vector_Expression_ptr::end(&raw mut values).__i_,
        ) {
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut body,
                &mut CodeGen::Stmt(cg, Yield(t, value, false) as *mut Expression),
            );
        }
        Push(
            out,
            FunctionDecl(
                t,
                gen_,
                &mut rt::scoped(vector_string_view::new()).0,
                &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
                true,
                true,
            ) as *mut Statement,
        );
        GenContext::Declare(ctx, gen_, js_type::kFunction, false);
        iterable =
            Call(t, Id(t, gen_) as *mut Expression, &mut rt::scoped(vector_Expression_ptr::new()).0) as *mut Expression;
    } else {
        iterable = Array(t, &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut values)).0)
            as *mut Expression;
    }
    let name = Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 });
    rt::large!(inner, GenContext);
    GenContext::Inner(inner, ctx, true, false);
    let _inner = rt::guard(inner);
    GenContext::Declare(inner, name, js_type::kObject, true);
    let mut icg = CodeGen::new(inner);
    let mut body = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut body,
        &raw mut icg,
        inner,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kUsingMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body_2 = rt::guard(&raw mut body);
    let loop_ = ForOf(
        t,
        if await_using { variable_kind::kAwaitUsing } else { variable_kind::kUsing },
        name,
        iterable,
        Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0)
            as *mut Statement,
        for_await,
    ) as *mut Statement;
    if Random::Chance(r, Tunable::call(kUsingGuardChance.p())) {
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, vector_Statement_ptr);
            rt::temp!(t_3, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_1.p(),
                initializer_list_Statement_ptr {
                    __begin_: {
                        t_2 = [loop_];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            Push(
                out,
                Try(
                    t,
                    t_1.live(),
                    Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 }),
                    {
                        *t_3.p() = vector_Statement_ptr::new();
                        t_3.live()
                    },
                    std::ptr::null_mut::<vector_Statement_ptr>(),
                ) as *mut Statement,
            );
        }
    } else {
        Push(out, loop_);
    }
    true
}

pub static kDisposableStackMinOps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackMinOps() {
    Tunable::ctor(
        kDisposableStackMinOps.p(),
        string_view { __data_: c"generators.DisposableStackOps.min_ops".as_ptr(), __size_: 37 },
        1.0,
        1.0,
        16.0,
        string_view { __data_: c"fewest use, adopt and defer calls".as_ptr(), __size_: 33 },
    );
}

pub static kDisposableStackMaxOps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackMaxOps() {
    Tunable::ctor(
        kDisposableStackMaxOps.p(),
        string_view { __data_: c"generators.DisposableStackOps.max_ops".as_ptr(), __size_: 37 },
        4.0,
        1.0,
        16.0,
        string_view { __data_: c"most use, adopt and defer calls".as_ptr(), __size_: 31 },
    );
}

pub static kDisposableStackThrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackThrowChance() {
    Tunable::ctor(
        kDisposableStackThrowChance.p(),
        string_view { __data_: c"generators.DisposableStackOps.throw_chance".as_ptr(), __size_: 42 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a callback throws, so that the disposal makes SuppressedError chains".as_ptr(),
            __size_: 85,
        },
    );
}

pub static kDisposableStackGeneratedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackGeneratedChance() {
    Tunable::ctor(
        kDisposableStackGeneratedChance.p(),
        string_view { __data_: c"generators.DisposableStackOps.generated_chance".as_ptr(), __size_: 46 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a callback that does not throw has a generated body".as_ptr(),
            __size_: 68,
        },
    );
}

pub static kDisposableStackMoveChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackMoveChance() {
    Tunable::ctor(
        kDisposableStackMoveChance.p(),
        string_view { __data_: c"generators.DisposableStackOps.move_chance".as_ptr(), __size_: 41 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability of move() before the disposal".as_ptr(), __size_: 41 },
    );
}

pub static kDisposableStackDisposeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackDisposeChance() {
    Tunable::ctor(
        kDisposableStackDisposeChance.p(),
        string_view { __data_: c"generators.DisposableStackOps.dispose_chance".as_ptr(), __size_: 44 },
        0.9,
        0.0,
        1.0,
        string_view { __data_: c"probability that the stack is disposed at the end".as_ptr(), __size_: 49 },
    );
}

// A callback for adopt() or defer(): it throws, runs generated code, or
// stores a value. Sets *may_throw if it can throw.
pub unsafe fn StackCallback(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    is_async: bool,
    params: i32,
    may_throw: *mut bool,
) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    rt::large!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, true, is_async, false);
    let _nested = rt::guard(nested);
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    for _ in 0..params {
        vector_string_view::__Cr_push_back_string_view_ref_3b6a1(
            &raw mut names,
            &mut Builder::FreshName((*ctx).builder, string_view { __data_: c"a".as_ptr(), __size_: 1 }),
        );
        GenContext::Declare(nested, *vector_string_view::back(&raw mut names), js_type::kUnknown, false);
    }
    let mut inner = CodeGen::new(nested);
    let mut body = vector_Statement_ptr::new();
    let _body = rt::guard(&raw mut body);
    if Random::Chance(r, Tunable::call(kDisposableStackThrowChance.p())) {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut body,
            &mut (Throw(t, PlainValue(ctx, cg)) as *mut Statement),
        );
        *may_throw = true;
    } else if Random::Chance(r, Tunable::call(kDisposableStackGeneratedChance.p())) {
        {
            rt::temp!(t_1, vector_Statement_ptr);
            CodeGen::Body(
                t_1.p(),
                &raw mut inner,
                nested,
                1i32.wrapping_add(Random::SmallCount(
                    r,
                    Tunable::AsInt(kDisposableDeclMaxStatements.p()).wrapping_sub(1),
                    0.5,
                )),
            );
            vector_Statement_ptr::op_assign(&raw mut body, t_1.live())
        };
        *may_throw = true;
    } else {
        let target = CodeGen::MutableVariable(&raw mut inner, js_type::kUnknown);
        if !target.is_null() {
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut body,
                &mut CodeGen::Stmt(
                    &raw mut inner,
                    Assign(t, target as *mut Expression, PlainValue(ctx, cg), assign_op::kAssign) as *mut Expression,
                ),
            );
        }
    }
    Arrow(
        t,
        &mut rt::scoped(vector_string_view::new_vector_string_view_ref(&raw mut names)).0,
        &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
        is_async,
    ) as *mut Expression
}

// A DisposableStack (or an AsyncDisposableStack in async code) with use(),
// adopt() and defer() calls, maybe move(), then dispose() or
// disposeAsync(). Throwing callbacks make SuppressedError chains (gap
// report, item 5).
pub unsafe fn GenDisposableStackOps(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let is_async: bool = (*ctx).syntax.in_async && !(*ctx).syntax.in_static_block && Random::Coin(r);
    Push(
        out,
        CodeGen::Declare(
            cg,
            New(
                t,
                Id(
                    t,
                    string_view::__Cr_new_i8_ptr_1bb49(if is_async {
                        c"AsyncDisposableStack".as_ptr()
                    } else {
                        c"DisposableStack".as_ptr()
                    }),
                ) as *mut Expression,
                &mut rt::scoped(vector_Expression_ptr::new()).0,
            ) as *mut Expression,
            js_type::kObject,
            string_view { __data_: c"st".as_ptr(), __size_: 2 },
        ),
    );
    let mut stack = LastDeclared(ctx);
    let mut may_throw: bool = false;
    let ops = Random::Range(
        r,
        Tunable::AsInt(kDisposableStackMinOps.p()) as isize,
        Tunable::AsInt(kDisposableStackMinOps.p()).max(Tunable::AsInt(kDisposableStackMaxOps.p())) as isize,
    ) as i32;
    for _ in 0..ops {
        let mut call: *mut Expression = std::ptr::null_mut::<Expression>();
        match Random::Index(r, 3) {
            0 => {
                // use() takes a disposable, null or undefined. It returns it.
                {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_1, vector_Expression_ptr);
                    call = CallMethod(
                        t,
                        Id(t, stack) as *mut Expression,
                        string_view { __data_: c"use".as_ptr(), __size_: 3 },
                        {
                            vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                                t_1.p(),
                                initializer_list_Expression_ptr {
                                    __begin_: {
                                        t_2 = [UsingOperand(ctx, cg, is_async)];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_1.live()
                        },
                    ) as *mut Expression;
                }
                may_throw = true;
            }
            1 => {
                let mut t_4 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, vector_Expression_ptr);
                call = CallMethod(
                    t,
                    Id(t, stack) as *mut Expression,
                    string_view { __data_: c"adopt".as_ptr(), __size_: 5 },
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_3.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_4 =
                                        [PlainValue(ctx, cg), StackCallback(ctx, cg, is_async, 1, &raw mut may_throw)];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
            _ => {
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, vector_Expression_ptr);
                call = CallMethod(
                    t,
                    Id(t, stack) as *mut Expression,
                    string_view { __data_: c"defer".as_ptr(), __size_: 5 },
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_5.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_6 = [StackCallback(ctx, cg, is_async, 0, &raw mut may_throw)];
                                    &raw const t_6
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_5.live()
                    },
                ) as *mut Expression;
            }
        }
        Push(out, CodeGen::Stmt(cg, call));
    }
    if Random::Chance(r, Tunable::call(kDisposableStackMoveChance.p())) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                CallMethod(
                    t,
                    Id(t, stack) as *mut Expression,
                    string_view { __data_: c"move".as_ptr(), __size_: 4 },
                    &mut rt::scoped(vector_Expression_ptr::new()).0,
                ) as *mut Expression,
                js_type::kObject,
                string_view { __data_: c"st".as_ptr(), __size_: 2 },
            ),
        );
        stack = LastDeclared(ctx);
    }
    if Random::Chance(r, Tunable::call(kDisposableStackDisposeChance.p())) {
        let mut dispose = CallMethod(
            t,
            Id(t, stack) as *mut Expression,
            string_view::__Cr_new_i8_ptr_1bb49(if is_async { c"disposeAsync".as_ptr() } else { c"dispose".as_ptr() }),
            &mut rt::scoped(vector_Expression_ptr::new()).0,
        ) as *mut Expression;
        if is_async {
            dispose = Await(t, dispose) as *mut Expression;
        }
        if may_throw {
            // The error is a SuppressedError when several callbacks threw.
            let error = Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 });
            let suppressed = Member(
                t,
                Id(t, error) as *mut Expression,
                string_view { __data_: c"suppressed".as_ptr(), __size_: 10 },
            );
            (*suppressed).optional = true;
            {
                let mut t_9 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_7, vector_Statement_ptr);
                let mut t_10 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_8, vector_Statement_ptr);
                vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                    t_7.p(),
                    initializer_list_Statement_ptr {
                        __begin_: {
                            t_9 = [CodeGen::Stmt(cg, dispose)];
                            &raw const t_9
                        } as *const *mut Statement,
                        __size_: 1,
                    },
                );
                Push(
                    out,
                    Try(
                        t,
                        t_7.live(),
                        error,
                        {
                            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                                t_8.p(),
                                initializer_list_Statement_ptr {
                                    __begin_: {
                                        t_10 = [CodeGen::Stmt(
                                            cg,
                                            Chain(t, suppressed as *mut Expression) as *mut Expression,
                                        )];
                                        &raw const t_10
                                    } as *const *mut Statement,
                                    __size_: 1,
                                },
                            );
                            t_8.live()
                        },
                        std::ptr::null_mut::<vector_Statement_ptr>(),
                    ) as *mut Statement,
                );
            }
        } else {
            Push(out, CodeGen::Stmt(cg, dispose));
        }
    }
    Push(
        out,
        CodeGen::Declare(
            cg,
            Member(t, Id(t, stack) as *mut Expression, string_view { __data_: c"disposed".as_ptr(), __size_: 8 })
                as *mut Expression,
            js_type::kBoolean,
            string_view { __data_: c"b".as_ptr(), __size_: 1 },
        ),
    );
    true
}

pub static kAllocationTimeoutIntervalChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutIntervalChance() {
    Tunable::ctor(
        kAllocationTimeoutIntervalChance.p(),
        string_view { __data_: c"generators.GcNative.allocation_interval_chance".as_ptr(), __size_: 46 },
        0.0,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that %SetAllocationTimeout sets a GC interval instead of -1".as_ptr(),
            __size_: 71,
        },
    );
}

pub static kAllocationTimeoutMinInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutMinInterval() {
    Tunable::ctor(
        kAllocationTimeoutMinInterval.p(),
        string_view { __data_: c"generators.GcNative.allocation_min_interval".as_ptr(), __size_: 43 },
        1e02,
        1.0,
        1e05,
        string_view { __data_: c"smallest allocation interval of %SetAllocationTimeout".as_ptr(), __size_: 53 },
    );
}

pub static kAllocationTimeoutMaxInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutMaxInterval() {
    Tunable::ctor(
        kAllocationTimeoutMaxInterval.p(),
        string_view { __data_: c"generators.GcNative.allocation_max_interval".as_ptr(), __size_: 43 },
        1e04,
        1.0,
        1e05,
        string_view { __data_: c"largest allocation interval of %SetAllocationTimeout".as_ptr(), __size_: 52 },
    );
}

pub static kAllocationTimeoutSmallMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutSmallMax() {
    Tunable::ctor(
        kAllocationTimeoutSmallMax.p(),
        string_view { __data_: c"generators.GcNative.allocation_small_timeout".as_ptr(), __size_: 44 },
        1e01,
        0.0,
        1e03,
        string_view { __data_: c"largest timeout of %SetAllocationTimeout half of the time".as_ptr(), __size_: 57 },
    );
}

pub static kAllocationTimeoutMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutMax() {
    Tunable::ctor(
        kAllocationTimeoutMax.p(),
        string_view { __data_: c"generators.GcNative.allocation_max_timeout".as_ptr(), __size_: 42 },
        1e02,
        0.0,
        1e03,
        string_view { __data_: c"largest timeout of %SetAllocationTimeout".as_ptr(), __size_: 40 },
    );
}

pub static kDispatchTableGcMinInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDispatchTableGcMinInterval() {
    Tunable::ctor(
        kDispatchTableGcMinInterval.p(),
        string_view { __data_: c"generators.GcNative.dispatch_table_min_interval".as_ptr(), __size_: 47 },
        1e02,
        1.0,
        1e05,
        string_view { __data_: c"smallest interval of %SetDispatchTableGCInterval".as_ptr(), __size_: 48 },
    );
}

pub static kDispatchTableGcMaxInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDispatchTableGcMaxInterval() {
    Tunable::ctor(
        kDispatchTableGcMaxInterval.p(),
        string_view { __data_: c"generators.GcNative.dispatch_table_max_interval".as_ptr(), __size_: 47 },
        1e03,
        1.0,
        1e05,
        string_view { __data_: c"largest interval of %SetDispatchTableGCInterval".as_ptr(), __size_: 47 },
    );
}

pub static kGcNativeInFunctionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGcNativeInFunctionChance() {
    Tunable::ctor(
        kGcNativeInFunctionChance.p(),
        string_view { __data_: c"generators.GcNative.in_function_chance".as_ptr(), __size_: 38 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that JitOptimize and LazyDeopt put a GC native into the function that they optimize"
                .as_ptr(),
            __size_: 95,
        },
    );
}

// `%SetAllocationTimeout(interval, timeout)` with Fuzzilli's shapes
// (V8CommonProfile.swift:117): interval -1 most of the time, small timeouts.
pub unsafe fn AllocationTimeoutArguments(ret: *mut vector_Expression_ptr, ctx: *mut GenContext) {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let interval: isize = if Random::Chance(r, Tunable::call(kAllocationTimeoutIntervalChance.p())) {
        Random::Range(
            r,
            Tunable::AsInt(kAllocationTimeoutMinInterval.p()) as isize,
            Tunable::AsInt(kAllocationTimeoutMinInterval.p()).max(Tunable::AsInt(kAllocationTimeoutMaxInterval.p()))
                as isize,
        )
    } else {
        -1
    };
    let timeout = Random::Range(
        r,
        0,
        if Random::Coin(r) {
            Tunable::AsInt(kAllocationTimeoutSmallMax.p())
        } else {
            Tunable::AsInt(kAllocationTimeoutMax.p())
        } as isize,
    );
    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
        ret,
        initializer_list_Expression_ptr {
            __begin_: &[Num(t, interval as f64) as *mut Expression, Num(t, timeout as f64) as *mut Expression]
                as *const [*mut Expression; 2] as *const *mut Expression,
            __size_: 2,
        },
    );
}

// One GC or allocation call (V8CommonProfile.swift:103-130):
// %MajorGCForCompilerTesting(), %SetAllocationTimeout(i, t),
// %SetDispatchTableGCInterval(n) or gc({type, execution}). This V8 has no
// %PretenureAllocationSite (V8CommonProfile.swift:302).
pub unsafe fn GcNativeCall(ctx: *mut GenContext) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    match Random::Index(r, 4) {
        0 => Native(
            t,
            string_view { __data_: c"MajorGCForCompilerTesting".as_ptr(), __size_: 25 },
            &mut rt::scoped(vector_Expression_ptr::new()).0,
        ) as *mut Expression,
        1 => {
            rt::temp!(t_1, vector_Expression_ptr);
            Native(t, string_view { __data_: c"SetAllocationTimeout".as_ptr(), __size_: 20 }, {
                AllocationTimeoutArguments(t_1.p(), ctx);
                t_1.live()
            }) as *mut Expression
        }
        2 => {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, vector_Expression_ptr);
            Native(t, string_view { __data_: c"SetDispatchTableGCInterval".as_ptr(), __size_: 26 }, {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_2.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_3 = [Num(
                                t,
                                Random::Range(
                                    r,
                                    Tunable::AsInt(kDispatchTableGcMinInterval.p()) as isize,
                                    Tunable::AsInt(kDispatchTableGcMinInterval.p())
                                        .max(Tunable::AsInt(kDispatchTableGcMaxInterval.p()))
                                        as isize,
                                ) as f64,
                            ) as *mut Expression];
                            &raw const t_3
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_2.live()
            }) as *mut Expression
        }
        _ => {
            let mut options = vector_Node_ptr::new();
            let _options = rt::guard(&raw mut options);
            if Random::Coin(r) {
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    &raw mut options,
                    &mut (Prop(
                        t,
                        string_view { __data_: c"type".as_ptr(), __size_: 4 },
                        Str(
                            t,
                            string_view::__Cr_new_i8_ptr_1bb49(if Random::Coin(r) {
                                c"major".as_ptr() as *const [i8; 6]
                            } else {
                                c"minor".as_ptr() as *const [i8; 6]
                            } as *const i8),
                        ) as *mut Expression,
                    ) as *mut Node),
                );
            }
            if Random::Coin(r) {
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    &raw mut options,
                    &mut (Prop(
                        t,
                        string_view { __data_: c"execution".as_ptr(), __size_: 9 },
                        Str(
                            t,
                            string_view::__Cr_new_i8_ptr_1bb49(if Random::Coin(r) {
                                c"sync".as_ptr()
                            } else {
                                c"async".as_ptr()
                            }),
                        ) as *mut Expression,
                    ) as *mut Node),
                );
            }
            {
                rt::temp!(t_5, vector_Node_ptr);
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_4, vector_Expression_ptr);
                Call(t, Id(t, string_view { __data_: c"gc".as_ptr(), __size_: 2 }) as *mut Expression, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_4.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                *t_5.p() = vector_Node_ptr::new_vector_Node_ptr_ref(&raw mut options);
                                t_6 = [Object(t, t_5.live()) as *mut Expression];
                                &raw const t_6
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_4.live()
                }) as *mut Expression
            }
        }
    }
}

pub unsafe fn GenGcNative(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    Push(out, CodeGen::Stmt(cg, GcNativeCall(ctx)));
    true
}

// `%VerifyType(v)` on a visible value, after Fuzzilli's
// TurbofanVerifyTypeGenerator (V8CommonProfile.swift:232 at the comparison
// commit). It checks the type that Turbofan inferred for v.
pub unsafe fn GenVerifyType(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let value = CodeGen::Variable(cg, js_type::kUnknown);
    if value.is_null() {
        return false;
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, vector_Expression_ptr);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(T(ctx), string_view { __data_: c"VerifyType".as_ptr(), __size_: 10 }, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_1.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_2 = [value as *mut Expression];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                }) as *mut Expression,
            ),
        );
    }
    true
}

pub unsafe fn NativeArgumentsFor(cg: *mut CodeGen, name: string_view, args: *mut vector_Expression_ptr) -> bool {
    let ctx: *mut GenContext = CodeGen::ctx(cg);
    let t = T(ctx);
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"ConstructConsString".as_ptr(), __size_: 19 }) {
        vector_Expression_ptr::op_assign_initializer_list_Expression_ptr(
            args,
            initializer_list_Expression_ptr {
                __begin_: &[StringOperand(ctx, cg), LongString(ctx)] as *const [*mut Expression; 2]
                    as *const *mut Expression,
                __size_: 2,
            },
        );
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"ConstructSlicedString".as_ptr(), __size_: 21 }) {
        // An integer offset into a string that is long enough to slice.
        vector_Expression_ptr::op_assign_initializer_list_Expression_ptr(
            args,
            initializer_list_Expression_ptr {
                __begin_: &[
                    LongString(ctx),
                    Num(
                        t,
                        Random::Range(GenContext::rng(ctx), 1, Tunable::AsInt(kSpecialValueSliceMaxOffset.p()) as isize)
                            as f64,
                    ) as *mut Expression,
                ] as *const [*mut Expression; 2] as *const *mut Expression,
                __size_: 2,
            },
        );
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"ConstructThinString".as_ptr(), __size_: 19 }) {
        vector_Expression_ptr::op_assign_initializer_list_Expression_ptr(
            args,
            initializer_list_Expression_ptr {
                __begin_: &[LongString(ctx)] as *const [*mut Expression; 1] as *const *mut Expression,
                __size_: 1,
            },
        );
    } else if op_eq_i8_char_traits_i8_1(
        name,
        string_view { __data_: c"ConstructInternalizedString".as_ptr(), __size_: 27 },
    ) || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"InternalizeString".as_ptr(), __size_: 17 })
        || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"FlattenString".as_ptr(), __size_: 13 })
    {
        vector_Expression_ptr::op_assign_initializer_list_Expression_ptr(
            args,
            initializer_list_Expression_ptr {
                __begin_: &[StringOperand(ctx, cg)] as *const [*mut Expression; 1] as *const *mut Expression,
                __size_: 1,
            },
        );
    } else if op_eq_i8_char_traits_i8_1(
        name,
        string_view { __data_: c"AllocateHeapNumberWithValue".as_ptr(), __size_: 27 },
    ) {
        let value = VariableOfTypes(
            ctx,
            initializer_list_JsType {
                __begin_: &[js_type::kNumber] as *const [JsType; 1] as *const JsType,
                __size_: 1,
            },
        ) as *mut Expression;
        vector_Expression_ptr::op_assign_initializer_list_Expression_ptr(
            args,
            initializer_list_Expression_ptr {
                __begin_: &[if !value.is_null() { value } else { CodeGen::Number(cg) }] as *const [*mut Expression; 1]
                    as *const *mut Expression,
                __size_: 1,
            },
        );
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"SetAllocationTimeout".as_ptr(), __size_: 20 }) {
        {
            rt::temp!(t_1, vector_Expression_ptr);
            AllocationTimeoutArguments(t_1.p(), ctx);
            vector_Expression_ptr::op_assign(args, t_1.live())
        };
    } else if op_eq_i8_char_traits_i8_1(
        name,
        string_view { __data_: c"SetDispatchTableGCInterval".as_ptr(), __size_: 26 },
    ) {
        vector_Expression_ptr::op_assign_initializer_list_Expression_ptr(
            args,
            initializer_list_Expression_ptr {
                __begin_: &[Num(
                    t,
                    Random::Range(
                        GenContext::rng(ctx),
                        Tunable::AsInt(kDispatchTableGcMinInterval.p()) as isize,
                        Tunable::AsInt(kDispatchTableGcMinInterval.p())
                            .max(Tunable::AsInt(kDispatchTableGcMaxInterval.p())) as isize,
                    ) as f64,
                ) as *mut Expression] as *const [*mut Expression; 1]
                    as *const *mut Expression,
                __size_: 1,
            },
        );
    } else {
        return false;
    }
    true
}

pub unsafe fn MaybeInsertGcNative(ctx: *mut GenContext, cg: *mut CodeGen, body: *mut vector_Statement_ptr) {
    if !Random::Chance(GenContext::rng(ctx), Tunable::call(kGcNativeInFunctionChance.p())) {
        return;
    }
    // Before a final return, so that the call runs.
    let mut end = vector_Statement_ptr::size(body);
    if end > 0 && (**vector_Statement_ptr::back(body)).base.Is_ReturnStatement() {
        end = end.wrapping_sub(1);
    }
    vector_Statement_ptr::__Cr_insert___wrap_iter_const_Statement_ptr_ptr_Statement_p_657c0(
        body,
        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
            vector_Statement_ptr::begin(body).op_add(Random::Index(GenContext::rng(ctx), end.wrapping_add(1)) as isize),
        ),
        &mut CodeGen::Stmt(cg, GcNativeCall(ctx)),
    );
}

pub unsafe fn GenUsingBlock(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector_Statement_ptr,
    is_await: bool,
) -> bool {
    UsingBlock(ctx, cg, out, is_await)
}

pub unsafe fn CannotThrowValueGenerators() -> *const vector_string {
    if CannotThrowValueGenerators_names_guard.begin() {
        *CannotThrowValueGenerators_names.p() = {
            rt::large_temp!(t_2, [string; 7]);
            let p_1 = rt::operator_new(size_of::<vector_string>()) as *mut vector_string;
            let a_3 = t_2.p() as *mut string;
            string::ctor_0(a_3, c"BuiltinInstanceDecl".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_3.add(1), c"ConstructorFunctionDecl".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_3.add(2), c"IterableDecl".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_3.add(3), c"DisposableDecl".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_3.add(4), c"AsyncDisposableDecl".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_3.add(5), c"ResizableBufferDecl".as_ptr(), rt::zeroed!(allocator_i8));
            string::ctor_0(a_3.add(6), c"SpecialValueDecl".as_ptr(), rt::zeroed!(allocator_i8));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                p_1,
                initializer_list_string { __begin_: t_2.live() as *const string, __size_: 7 },
            );
            p_1
        };
        CannotThrowValueGenerators_names_guard.end();
    }
    *CannotThrowValueGenerators_names.p()
}

pub static CannotThrowValueGenerators_names: rt::Global<*const vector_string> = rt::Global::zeroed();

pub static CannotThrowValueGenerators_names_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn AddValueGenerators(add: *const __Cr_function_fn_69b7d) {
    // Value declarations that cannot throw (Fuzzilli's useInPrefix
    // generators). The Prefix mutator uses them too.
    __Cr_function_fn_69b7d::call(
        add,
        c"BuiltinInstanceDecl".as_ptr(),
        c"let o = new Map() / new WeakSet() / new Array(n) / Promise.resolve(v) / new TypeError(m)".as_ptr(),
        2.0,
        kNoRequirement,
        Some(GenBuiltinInstanceDecl),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"ConstructorFunctionDecl".as_ptr(),
        c"function C(a) { this.x = a; ... } and 1-4 new C(...)".as_ptr(),
        2.0,
        kNoRequirement,
        Some(GenConstructorFunctionDecl),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"IterableDecl".as_ptr(),
        c"let it = { [Symbol.iterator]() {...} }".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenIterableDecl),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"DisposableDecl".as_ptr(),
        c"let d = { [Symbol.dispose]() {...} } or a class instance".as_ptr(),
        1.0,
        kRecursive,
        Some(GenDisposableDecl),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"AsyncDisposableDecl".as_ptr(),
        c"let ad = { [Symbol.asyncDispose]() {...} } or a class instance".as_ptr(),
        1.0,
        kRecursive,
        Some(GenAsyncDisposableDecl),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"ResizableBufferDecl".as_ptr(),
        c"let rab = new ArrayBuffer(n, {maxByteLength: m}) (or a growable SharedArrayBuffer) and a view".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenResizableBufferDecl),
    );
    // Operations on the new kinds of values.
    __Cr_function_fn_69b7d::call(add, c"ResizableBuffer".as_ptr(), c"resizable or growable buffer with typed array and DataView views, accesses at the edges, resize/grow, builtins, sometimes optimized".as_ptr(), 1.0, kNoRequirement, Some(GenResizableBuffer));
    __Cr_function_fn_69b7d::call(
        add,
        c"ForOfUsing".as_ptr(),
        c"for (using x of [d, ...]) / for (await using ...) / for await (using x of asyncGen())".as_ptr(),
        1.0,
        kRecursive,
        Some(GenForOfUsing),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"DisposableStackOps".as_ptr(),
        c"new DisposableStack(): use/adopt/defer, move, dispose (or the async variant)".as_ptr(),
        1.0,
        kRecursive,
        Some(GenDisposableStackOps),
    );
    __Cr_function_fn_69b7d::call(add, c"GcNative".as_ptr(), c"%MajorGCForCompilerTesting() / %SetAllocationTimeout(i, t) / %SetDispatchTableGCInterval(n) / gc({type, execution})".as_ptr(), 0.5, kNoRequirement, Some(GenGcNative));
    __Cr_function_fn_69b7d::call(
        add,
        c"VerifyType".as_ptr(),
        c"%VerifyType(v)".as_ptr(),
        0.3,
        kNoRequirement,
        Some(GenVerifyType),
    );
    __Cr_function_fn_69b7d::call(
        add,
        c"SpecialValueDecl".as_ptr(),
        c"let v = %GetHoleNaN() / %ConstructThinString(s) / %WasmStruct() ...".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenSpecialValueDecl),
    );
}
