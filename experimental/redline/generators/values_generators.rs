// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/values_generators.cc

use crate::experimental::redline::copies::lib::__algorithm::find::find_d83f;
use crate::experimental::redline::copies::lib::__functional::function::function_fn;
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
    MethodDefinition, NewExpression, Node, NumericLiteral, ObjectExpression, Property, ReturnStatement, Statement,
    VariableDeclaration, VariableDeclarator, assign_op, binary_op, method_kind, update_op, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, IsIdentifierName};
use crate::experimental::redline::generators::generator::{GenContext, kNoRequirement, kRecursive};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair_string_view_bool;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Statement_ptr_35b77, vector_Variable,
    vector_VariableDeclarator_ptr, vector_ViewInfo, vector_const_ViewInfo_ptr, vector_f64, vector_isize,
    vector_pair_string_view_bool, vector_string, vector_string_view,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

pub unsafe fn T(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn Push(out: *mut __Cr_vector_Statement_ptr_35b77, s: *mut Statement) {
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(out, s);
}

/// The name of the variable that the last Declare() registered.
pub unsafe fn LastDeclared(ctx: *mut GenContext) -> basic_string_view<i8, char_traits_i8> {
    (*vector_Variable::front(&raw mut (*ctx).visible)).name
}

/// Sets GenContext::cannot_throw while it lives. The value declarations of
/// this file use it, so that their operands cannot throw in any context.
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

// --- shared helpers --------------------------------------------------------

pub static kSizeSmallMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSizeSmallMax() {
    Tunable::ctor(
        kSizeSmallMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.size.small_max".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        },
        16.0,
        0.0,
        (1i32 << 20) as f64,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest value of the small range of a random size".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSizeMediumMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSizeMediumMax() {
    Tunable::ctor(
        kSizeMediumMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.size.medium_max".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        },
        256.0,
        0.0,
        (1i32 << 20) as f64,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest value of the medium range of a random size".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSizeLargeMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSizeLargeMax() {
    Tunable::ctor(
        kSizeLargeMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.size.large_max".as_ptr(),
            __size_: 22,
            _of: std::marker::PhantomData,
        },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest value of the large range of a random size".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSizeInterestingChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSizeInterestingChance() {
    Tunable::ctor(
        kSizeInterestingChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"codegen.size.interesting_chance".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a random size is an interesting integer of the environment".as_ptr(),
            __size_: 75,
            _of: std::marker::PhantomData,
        },
    );
}

/// A size in [0, maximum], after Fuzzilli's randomSize(upTo:)
/// (ProgramBuilder.swift:346): an interesting integer, or a uniform value in
/// one of four ranges.
pub unsafe fn RandomSize(r: *mut Random, env: *const Environment, maximum: isize) -> isize {
    if maximum <= Tunable::AsInt(kSizeLargeMax.p()) as isize {
        return Random::Range(r, 0, maximum);
    }
    if Random::Chance(r, Tunable::call(kSizeInterestingChance.p())) {
        let mut sizes = vector_isize::new();
        let _sizes = rt::guard(&raw mut sizes);
        let range_1 = Environment::numbers(env);
        for d in rt::values(vector_f64::begin_const(range_1).__i_, vector_f64::end_const(range_1).__i_) {
            if d >= 0.0 && d <= maximum as f64 && d == rt::math::floor(d) {
                vector_isize::__Cr_push_back_T_780bf(&raw mut sizes, rt::f64_to_isize(d));
            }
        }
        if !vector_isize::empty(&raw const sizes) {
            return *Random::Pick_83::<isize>(r, &raw mut sizes);
        }
    }
    match Random::Index(r, 4) {
        0 => Random::Range(r, 0, Tunable::AsInt(kSizeSmallMax.p()) as isize),
        1 => Random::Range(r, 0, Tunable::AsInt(kSizeMediumMax.p()) as isize),
        2 => Random::Range(r, 0, Tunable::AsInt(kSizeLargeMax.p()) as isize),
        _ => Random::Range(r, 0, maximum),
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
    let has_float16 = !Environment::Global(
        (*ctx).env,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"Float16Array".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
    )
    .is_null();
    loop {
        let kind = (kTypedArrayKinds.p() as *const TypedArrayKind)
            .add(Random::Index(GenContext::rng(ctx), kNumTypedArrayKinds));
        if has_float16
            || !op_eq_i8_char_traits_i8_1(
                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49((*kind).name),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Float16Array".as_ptr(),
                    __size_: 12,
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
pub unsafe fn VariableOfTypes(ctx: *mut GenContext, types: initializer_list<u8>) -> *mut Identifier {
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if op_eq_i8_char_traits_i8_1(
            (*v).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"arguments".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            continue;
        }
        for type_ in rt::values(types.begin(), types.end()) {
            if (*v).type_ == type_ {
                vector_string_view::__Cr_push_back_T_7444b(&raw mut names, (*v).name);
                break;
            }
        }
    }
    if vector_string_view::empty(&raw const names) {
        return std::ptr::null_mut::<Identifier>();
    }
    Id(T(ctx), *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(GenContext::rng(ctx), &raw mut names))
}

/// A primitive value: a visible variable of a primitive type, or a literal.
/// It is never a symbol or an object, so a conversion to a string or a
/// number cannot run user code.
pub unsafe fn PrimitiveValue(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let type_ = Random::Pick_87::<JsType>(
        GenContext::rng(ctx),
        initializer_list::<u8> {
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
            initializer_list::<u8> { __begin_: &[type_] as *const [JsType; 1] as *const JsType, __size_: 1 },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    CodeGen::Literal(cg, type_)
}

/// `Symbol.<name>`.
pub unsafe fn WellKnownSymbol(t: *mut Tree, name: basic_string_view<i8, char_traits_i8>) -> *mut Expression {
    Member(
        t,
        Id(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        name,
    ) as *mut Expression
}

/// True if `key` is `Symbol.<name>`.
pub unsafe fn IsWellKnownSymbol(key: *const Expression, name: basic_string_view<i8, char_traits_i8>) -> bool {
    let member: *const MemberExpression = if key.is_null() {
        std::ptr::null::<MemberExpression>()
    } else {
        Node::As_const::<MemberExpression, { MemberExpression::kKind }>(key as *const Node)
    };
    if member.is_null() || (*member).computed || (*member).object.is_null() || (*member).property.is_null() {
        return false;
    }
    let object = Node::As::<Identifier, { Identifier::kKind }>((*member).object as *mut Node) as *const Identifier;
    let property = Node::As::<Identifier, { Identifier::kKind }>((*member).property as *mut Node) as *const Identifier;
    !object.is_null()
        && !property.is_null()
        && op_eq_i8_char_traits_i8_1(
            (*object).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Symbol".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        )
        && op_eq_i8_char_traits_i8_1((*property).name, name)
}

/// The member `[key](...) {...}` of an object literal.
pub unsafe fn ComputedMethod(t: *mut Tree, key: *mut Expression, fn_: *mut FunctionExpression) -> *mut Property {
    let p = Prop_Expression_ptr(t, key, fn_ as *mut Expression, /* computed= */ true);
    (*p).method = true;
    p
}

/// True if the object literal has a computed method keyed `Symbol.<name>`.
pub unsafe fn HasSymbolMethod_ObjectExpression_ptr(
    object: *const ObjectExpression,
    name: basic_string_view<i8, char_traits_i8>,
) -> bool {
    let mut begin_1 = __Cr_vector_Node_ptr_bfb49::begin_const(&raw const (*object).properties);
    let end_1 = __Cr_vector_Node_ptr_bfb49::end_const(&raw const (*object).properties);
    while !__Cr_op_eq_T_T_1f82b::<*mut Node>(begin_1, end_1) {
        let node = *begin_1.op_deref() as *const Node;
        let p = Node::As_const::<Property, { Property::kKind }>(node);
        if !p.is_null() && (*p).computed && IsWellKnownSymbol((*p).key, name) {
            return true;
        }
        __wrap_iter::<*const *mut Node>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    false
}

/// True if the class has an instance method keyed `Symbol.<name>`.
pub unsafe fn HasSymbolMethod(cls: *const ClassData, name: basic_string_view<i8, char_traits_i8>) -> bool {
    if (*cls).body.is_null() {
        return false;
    }
    let mut begin_1 = __Cr_vector_Node_ptr_bfb49::begin(&raw mut (*(*cls).body).members);
    let end_1 = __Cr_vector_Node_ptr_bfb49::end(&raw mut (*(*cls).body).members);
    while !__Cr_op_eq_T_T_bc68b::<*mut Node>(begin_1, end_1) {
        let node = *begin_1.op_deref() as *const Node;
        let m = Node::As_const::<MethodDefinition, { MethodDefinition::kKind }>(node);
        if !m.is_null() && (*m).computed && !(*m).is_static && IsWellKnownSymbol((*m).key, name) {
            return true;
        }
        __wrap_iter::<*mut *mut Node>::__Cr_op_inc_0be8d(&raw mut begin_1);
    }
    false
}

/// The initializer of a visible variable: the `init` of `let/const/var name =
/// init`, if no code assigns to the variable. The variables of the current
/// generation session have no binding yet: their declarations are in
/// ctx.out. Returns nullptr if the initializer is not known.
pub unsafe fn InitializerOf(ctx: *mut GenContext, v: *const Variable) -> *const Expression {
    if !(*v).binding.is_null() {
        if (*(*v).binding).assigned || (*(*v).binding).declaration.is_null() {
            return std::ptr::null::<Expression>();
        }
        let declarator = Node::As::<VariableDeclarator, { VariableDeclarator::kKind }>((*(*v).binding).declaration)
            as *const VariableDeclarator;
        if !declarator.is_null() && (*declarator).target == (*(*v).binding).identifier as *mut Expression {
            return (*declarator).init;
        }
        return std::ptr::null::<Expression>();
    }
    if (*ctx).out.is_null() {
        return std::ptr::null::<Expression>();
    }
    let mut begin_1 = __Cr_vector_Statement_ptr_35b77::begin((*ctx).out);
    let end_1 = __Cr_vector_Statement_ptr_35b77::end((*ctx).out);
    while !__Cr_op_eq_T_T_bc68b::<*mut Statement>(begin_1, end_1) {
        'next: {
            let s = *begin_1.op_deref() as *const Statement;
            let declaration = Node::As_const::<VariableDeclaration, { VariableDeclaration::kKind }>(s as *const Node);
            if declaration.is_null() {
                break 'next;
            }
            let mut begin_2 = vector_VariableDeclarator_ptr::begin_const(&raw const (*declaration).declarations);
            let end_2 = vector_VariableDeclarator_ptr::end_const(&raw const (*declaration).declarations);
            while !__Cr_op_eq_T_T_1f82b::<*mut VariableDeclarator>(begin_2, end_2) {
                let d = *begin_2.op_deref() as *const VariableDeclarator;
                let id = if (*d).target.is_null() {
                    std::ptr::null_mut::<Identifier>()
                } else {
                    Node::As::<Identifier, { Identifier::kKind }>((*d).target as *mut Node)
                } as *const Identifier;
                if !id.is_null() && op_eq_i8_char_traits_i8_1((*id).name, (*v).name) {
                    return (*d).init;
                }
                __wrap_iter::<*const *mut VariableDeclarator>::__Cr_op_inc_9f5ff(&raw mut begin_2);
            }
        }
        __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut begin_1);
    }
    std::ptr::null::<Expression>()
}

/// The class that a visible variable names, or nullptr.
pub unsafe fn ClassOf(ctx: *mut GenContext, name: basic_string_view<i8, char_traits_i8>) -> *const ClassData {
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if !op_eq_i8_char_traits_i8_1((*v).name, name) {
            continue;
        }
        if !(*v).binding.is_null() && !(*(*v).binding).declaration.is_null() {
            let cls = Node::As::<ClassDeclaration, { ClassDeclaration::kKind }>((*(*v).binding).declaration)
                as *const ClassDeclaration;
            if !cls.is_null() {
                return if cls.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*cls).base_ClassData };
            }
        }
        let init = InitializerOf(ctx, v);
        if !init.is_null() {
            let cls = Node::As_const::<ClassExpression, { ClassExpression::kKind }>(init as *const Node);
            if !cls.is_null() {
                return if cls.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*cls).base_ClassData };
            }
        }
        if (*v).binding.is_null() && !(*ctx).out.is_null() {
            let mut begin_2 = __Cr_vector_Statement_ptr_35b77::begin((*ctx).out);
            let end_2 = __Cr_vector_Statement_ptr_35b77::end((*ctx).out);
            while !__Cr_op_eq_T_T_bc68b::<*mut Statement>(begin_2, end_2) {
                let s = *begin_2.op_deref() as *const Statement;
                let cls = Node::As_const::<ClassDeclaration, { ClassDeclaration::kKind }>(s as *const Node);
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
                __wrap_iter::<*mut *mut Statement>::__Cr_op_inc_0be8d(&raw mut begin_2);
            }
        }
        return std::ptr::null::<ClassData>();
    }
    std::ptr::null::<ClassData>()
}

/// The disposal that a value supports, judged from its initializer.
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
    let object = Node::As_const::<ObjectExpression, { ObjectExpression::kKind }>(init as *const Node);
    if !object.is_null() {
        if HasSymbolMethod_ObjectExpression_ptr(
            object,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"dispose".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            return disposal::kSync;
        }
        return if HasSymbolMethod_ObjectExpression_ptr(
            object,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"asyncDispose".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            },
        ) {
            disposal::kAsync
        } else {
            disposal::kNone
        };
    }
    let n = Node::As_const::<NewExpression, { NewExpression::kKind }>(init as *const Node);
    if n.is_null() || (*n).callee.is_null() {
        return disposal::kNone;
    }
    let mut cls: *const ClassData = std::ptr::null::<ClassData>();
    let callee = Node::As::<Identifier, { Identifier::kKind }>((*n).callee as *mut Node) as *const Identifier;
    if !callee.is_null() {
        if op_eq_i8_char_traits_i8_1(
            (*callee).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"DisposableStack".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
        ) {
            return disposal::kSync;
        }
        if op_eq_i8_char_traits_i8_1(
            (*callee).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"AsyncDisposableStack".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            },
        ) {
            return disposal::kAsync;
        }
        cls = ClassOf(ctx, (*callee).name);
    } else {
        let expression =
            Node::As::<ClassExpression, { ClassExpression::kKind }>((*n).callee as *mut Node) as *const ClassExpression;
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
    if HasSymbolMethod(
        cls,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"dispose".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) {
        return disposal::kSync;
    }
    if HasSymbolMethod(
        cls,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"asyncDispose".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        },
    ) {
        disposal::kAsync
    } else {
        disposal::kNone
    }
}

/// The visible variables that hold disposable values. With `async_ok`, the
/// values that have only [Symbol.asyncDispose] count too (`await using`).
pub unsafe fn VisibleDisposables(ret: *mut vector_string_view, ctx: *mut GenContext, async_ok: bool) {
    *ret = vector_string_view::new();
    let _names = rt::guard(ret);
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        let d = DisposalOf(ctx, InitializerOf(ctx, v));
        if d == disposal::kSync || (async_ok && d == disposal::kAsync) {
            vector_string_view::__Cr_push_back_T_7444b(ret, (*v).name);
        }
    }
    core::mem::forget(_names);
}

/// True for `new ArrayBuffer(n, {maxByteLength: m})` and for the same with a
/// SharedArrayBuffer. Sets *shared for the latter.
pub unsafe fn IsResizableBufferInit(init: *const Expression, shared: *mut bool) -> bool {
    let n: *const NewExpression = if init.is_null() {
        std::ptr::null::<NewExpression>()
    } else {
        Node::As_const::<NewExpression, { NewExpression::kKind }>(init as *const Node)
    };
    if n.is_null()
        || (*n).callee.is_null()
        || __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).arguments) < 2
        || (*__Cr_vector_Expression_ptr_1a37f::op_index_const(&raw const (*n).arguments, 1)).is_null()
    {
        return false;
    }
    let callee = Node::As::<Identifier, { Identifier::kKind }>((*n).callee as *mut Node) as *const Identifier;
    let options = Node::As::<ObjectExpression, { ObjectExpression::kKind }>(
        *__Cr_vector_Expression_ptr_1a37f::op_index_const(&raw const (*n).arguments, 1) as *mut Node,
    ) as *const ObjectExpression;
    if callee.is_null()
        || options.is_null()
        || (!op_eq_i8_char_traits_i8_1(
            (*callee).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ArrayBuffer".as_ptr(),
                __size_: 11,
                _of: std::marker::PhantomData,
            },
        ) && !op_eq_i8_char_traits_i8_1(
            (*callee).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"SharedArrayBuffer".as_ptr(),
                __size_: 17,
                _of: std::marker::PhantomData,
            },
        ))
    {
        return false;
    }
    let mut begin_1 = __Cr_vector_Node_ptr_bfb49::begin_const(&raw const (*options).properties);
    let end_1 = __Cr_vector_Node_ptr_bfb49::end_const(&raw const (*options).properties);
    while !__Cr_op_eq_T_T_1f82b::<*mut Node>(begin_1, end_1) {
        let node = *begin_1.op_deref() as *const Node;
        let p = Node::As_const::<Property, { Property::kKind }>(node);
        let key = if p.is_null() || (*p).computed || (*p).key.is_null() {
            std::ptr::null_mut::<Identifier>()
        } else {
            Node::As::<Identifier, { Identifier::kKind }>((*p).key as *mut Node)
        } as *const Identifier;
        if !key.is_null()
            && op_eq_i8_char_traits_i8_1(
                (*key).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"maxByteLength".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
            )
        {
            *shared = op_eq_i8_char_traits_i8_1(
                (*callee).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"SharedArrayBuffer".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
            );
            return true;
        }
        __wrap_iter::<*const *mut Node>::__Cr_op_inc_9f5ff(&raw mut begin_1);
    }
    false
}

/// A visible resizable ArrayBuffer or growable SharedArrayBuffer, or an empty
/// name. Sets *shared for a SharedArrayBuffer.
pub unsafe fn VisibleResizableBuffer(ctx: *mut GenContext, shared: *mut bool) -> basic_string_view<i8, char_traits_i8> {
    let mut buffers = vector_pair_string_view_bool::new();
    let _buffers = rt::guard(&raw mut buffers);
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        let mut is_shared = false;
        if IsResizableBufferInit(InitializerOf(ctx, v), &raw mut is_shared) {
            vector_pair_string_view_bool::__Cr_emplace_back_T_T_1091_e37cb(&raw mut buffers, (*v).name, is_shared);
        }
    }
    if vector_pair_string_view_bool::empty(&raw const buffers) {
        return basic_string_view::<i8, char_traits_i8>::new();
    }
    let picked = Random::Pick_83::<pair_string_view_bool>(GenContext::rng(ctx), &raw mut buffers)
        as *const pair_string_view_bool;
    *shared = (*picked).second;
    (*picked).first
}

// --- BuiltinInstanceDecl ----------------------------------------------------

pub static kBuiltinInstanceDeclContentsChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinInstanceDeclContentsChance() {
    Tunable::ctor(
        kBuiltinInstanceDeclContentsChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinInstanceDecl.contents_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a Map, Set, WeakMap, WeakSet or Date gets constructor arguments".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kBuiltinInstanceDeclMaxEntries: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinInstanceDeclMaxEntries() {
    Tunable::ctor(
        kBuiltinInstanceDeclMaxEntries.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinInstanceDecl.max_entries".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most entries of the iterable passed to new Map or new Set".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kBuiltinInstanceDeclMaxArrayLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinInstanceDeclMaxArrayLength() {
    Tunable::ctor(
        kBuiltinInstanceDeclMaxArrayLength.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinInstanceDecl.max_array_length".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest n of new Array(n)".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kBuiltinInstanceDeclCauseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kBuiltinInstanceDeclCauseChance() {
    Tunable::ctor(
        kBuiltinInstanceDeclCauseChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.BuiltinInstanceDecl.cause_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a new error gets an options bag with a cause".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

/// A key that WeakMap and WeakSet accept: an object.
pub unsafe fn WeakKey(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    if Random::Coin(GenContext::rng(ctx)) {
        let id = VariableOfTypes(
            ctx,
            initializer_list::<u8> {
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

/// The entries of `new Map(...)`, `new WeakMap(...)`, `new Set(...)` or
/// `new WeakSet(...)`.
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
    let mut entries = __Cr_vector_Expression_ptr_1a37f::new();
    let _entries = rt::guard(&raw mut entries);
    for _ in 0..n {
        let key: *mut Expression = if is_weak { WeakKey(ctx, cg) } else { CodeGen::Value(cg, js_type::kUnknown, 1) };
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut entries,
                if is_map {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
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
    Array(t, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut entries)).0) as *mut Expression
}

/// A new error object. The constructors of all error types accept any
/// message, and AggregateError gets an array of errors.
pub unsafe fn NewError(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let kind = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
        r,
        initializer_list::<*const i8> {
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
    let mut args = __Cr_vector_Expression_ptr_1a37f::new();
    let _args = rt::guard(&raw mut args);
    if op_eq_i8_char_traits_i8_1(
        kind,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"AggregateError".as_ptr(),
            __size_: 14,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_2 = [CodeGen::Value(cg, js_type::kUnknown, 1)];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut args,
                Array(t, t_1.live()) as *mut Expression,
            );
        }
    }
    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut args, PrimitiveValue(ctx, cg));
    if Random::Chance(r, Tunable::call(kBuiltinInstanceDeclCauseChance.p())) {
        {
            let mut t_4 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, __Cr_vector_Node_ptr_bfb49);
            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                t_3.p(),
                initializer_list::<*mut Node> {
                    __begin_: {
                        t_4 = [Prop(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"cause".as_ptr(),
                                __size_: 5,
                                _of: std::marker::PhantomData,
                            },
                            CodeGen::Value(cg, js_type::kUnknown, 1),
                        ) as *mut Node];
                        &raw const t_4
                    } as *const *mut Node,
                    __size_: 1,
                },
            );
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut args,
                Object(t, t_3.live()) as *mut Expression,
            );
        }
    }
    New(
        t,
        Id(t, kind) as *mut Expression,
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
    ) as *mut Expression
}

/// A builtin instance made by a constructor that cannot throw, after
/// Fuzzilli's BuiltinObjectInstanceGenerator (CodeGenerators.swift:394). It
/// also makes resolved promises and errors, and sometimes gives a
/// collection initial contents.
pub unsafe fn GenBuiltinInstanceDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let contents = Random::Chance(r, Tunable::call(kBuiltinInstanceDeclContentsChance.p()));
    let mut type_ = js_type::kUnknown;
    let value: *mut Expression;
    match Random::Index(r, 8) {
        0 => {
            let length = RandomSize(r, (*ctx).env, Tunable::AsInt(kBuiltinInstanceDeclMaxArrayLength.p()) as isize);
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                value = New(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Array".as_ptr(),
                            __size_: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [Num(t, length as f64) as *mut Expression];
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
        1 | 2 | 3 | 4 => {
            let is_map = Random::Coin(r);
            let is_weak = Random::Coin(r);
            let name = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(if is_map {
                if is_weak { c"WeakMap".as_ptr() } else { c"Map".as_ptr() }
            } else if is_weak {
                c"WeakSet".as_ptr()
            } else {
                c"Set".as_ptr()
            });
            let mut args = __Cr_vector_Expression_ptr_1a37f::new();
            let _args = rt::guard(&raw mut args);
            if contents {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut args,
                    CollectionEntries(ctx, cg, is_map, is_weak),
                );
            }
            value = New(
                t,
                Id(t, name) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression;
        }
        5 => {
            let mut args = __Cr_vector_Expression_ptr_1a37f::new();
            let _args_2 = rt::guard(&raw mut args);
            if contents {
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut args,
                    if Random::Coin(r) { CodeGen::Number(cg) } else { CodeGen::String_(cg) },
                );
            }
            value = New(
                t,
                Id(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Date".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
            ) as *mut Expression;
        }
        6 => {
            {
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                value = CallMethod(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"Promise".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"resolve".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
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
    Push(
        out,
        CodeGen::Declare(
            cg,
            value,
            type_,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"o".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

// --- ConstructorFunctionDecl ------------------------------------------------

pub static kConstructorFunctionDeclMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclMaxParams() {
    Tunable::ctor(
        kConstructorFunctionDeclMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunctionDecl.max_params".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters of the constructor function".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionDeclDefaultChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclDefaultChance() {
    Tunable::ctor(
        kConstructorFunctionDeclDefaultChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunctionDecl.default_chance".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a parameter gets a default value".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionDeclMaxProperties: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclMaxProperties() {
    Tunable::ctor(
        kConstructorFunctionDeclMaxProperties.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunctionDecl.max_properties".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        12.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most this.p = v stores in the constructor body".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionDeclPropertyNames: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclPropertyNames() {
    Tunable::ctor(
        kConstructorFunctionDeclPropertyNames.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunctionDecl.property_names".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
        12.0,
        1.0,
        39.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"number of leading environment property names the stores use".as_ptr(),
            __size_: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionDeclMinInstances: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclMinInstances() {
    Tunable::ctor(
        kConstructorFunctionDeclMinInstances.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunctionDecl.min_instances".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
        1.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest new C(...) calls after the declaration".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionDeclMaxInstances: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclMaxInstances() {
    Tunable::ctor(
        kConstructorFunctionDeclMaxInstances.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunctionDecl.max_instances".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most new C(...) calls after the declaration".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kConstructorFunctionDeclVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kConstructorFunctionDeclVariableChance() {
    Tunable::ctor(
        kConstructorFunctionDeclVariableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ConstructorFunctionDecl.variable_chance".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that a stored value is a visible variable or a parameter rather than an integer literal"
                    .as_ptr(),
            __size_: 99,
            _of: std::marker::PhantomData,
        },
    );
}

/// `function C(a, b) { this.x = a; this.y = v; }` and 1-4 instances, after
/// Fuzzilli's ObjectConstructorGenerator (CodeGenerators.swift:666). The
/// body only stores values, so the constructor calls cannot throw.
pub unsafe fn GenConstructorFunctionDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"C".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, false, false);
    let _nested = rt::guard(nested);
    let np = Random::Range(r, 0, Tunable::AsInt(kConstructorFunctionDeclMaxParams.p()) as isize) as i32;
    let mut params = __Cr_vector_Expression_ptr_1a37f::new();
    let _params = rt::guard(&raw mut params);
    for _ in 0..np {
        let param = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"a".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let mut node = Id(t, param) as *mut Expression;
        if Random::Chance(r, Tunable::call(kConstructorFunctionDeclDefaultChance.p())) {
            // The default value is computed in the caller's context at each call,
            // so it must not throw either.
            node = WithDefault(t, node, CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Expression;
        }
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut params, node);
        GenContext::Declare(nested, param, js_type::kUnknown, false);
    }
    let mut inner = CodeGen::new(nested);
    let pool = vector_string_view::size(Environment::property_names((*ctx).env))
        .min(Tunable::AsInt(kConstructorFunctionDeclPropertyNames.p()) as usize);
    let count: i32 = 1i32.wrapping_add(Random::SmallCount(
        r,
        Tunable::AsInt(kConstructorFunctionDeclMaxProperties.p()).wrapping_sub(1),
        0.5,
    ));
    let mut used = vector_string_view::new();
    let _used = rt::guard(&raw mut used);
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    for _ in 0..count {
        let property =
            *vector_string_view::op_index_const(Environment::property_names((*ctx).env), Random::Index(r, pool));
        if !__Cr_op_eq_T_T_bc68b::<basic_string_view<i8, char_traits_i8>>(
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
        vector_string_view::__Cr_push_back_T_7444b(&raw mut used, property);
        let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
        if Random::Chance(r, Tunable::call(kConstructorFunctionDeclVariableChance.p())) {
            value = CodeGen::Variable(&raw mut inner, js_type::kUnknown) as *mut Expression;
        }
        if value.is_null() {
            value = CodeGen::Integer(&raw mut inner);
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            CodeGen::Stmt(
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
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
        false,
        false,
    );
    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(
        &raw mut (*decl).base_FunctionData.params,
        &raw mut params,
    );
    Push(out, decl as *mut Statement);
    GenContext::Declare(ctx, name, js_type::kClass, false);
    let instances = Random::Range(
        r,
        Tunable::AsInt(kConstructorFunctionDeclMinInstances.p()) as isize,
        Tunable::AsInt(kConstructorFunctionDeclMinInstances.p())
            .max(Tunable::AsInt(kConstructorFunctionDeclMaxInstances.p())) as isize,
    ) as i32;
    for _ in 0..instances {
        let mut args = __Cr_vector_Expression_ptr_1a37f::new();
        let _args = rt::guard(&raw mut args);
        for _ in 0..np {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut args,
                CodeGen::Value(cg, js_type::kUnknown, 1),
            );
        }
        Push(
            out,
            CodeGen::Declare(
                cg,
                New(
                    t,
                    Id(t, name) as *mut Expression,
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
                ) as *mut Expression,
                js_type::kObject,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"o".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    true
}

// --- IterableDecl -----------------------------------------------------------

pub static kIterableDeclMaxCount: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclMaxCount() {
    Tunable::ctor(
        kIterableDeclMaxCount.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.IterableDecl.max_count".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        1e01,
        0.0,
        1e03,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most values that a hand-written iterator produces (Fuzzilli: 10)".as_ptr(),
            __size_: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kIterableDeclGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclGeneratorChance() {
    Tunable::ctor(
        kIterableDeclGeneratorChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.IterableDecl.generator_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that [Symbol.iterator] is a generator method instead of a hand-written next()"
                .as_ptr(),
            __size_: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kIterableDeclMaxYields: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclMaxYields() {
    Tunable::ctor(
        kIterableDeclMaxYields.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.IterableDecl.max_yields".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most yield statements of the generator method".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kIterableDeclReturnChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclReturnChance() {
    Tunable::ctor(
        kIterableDeclReturnChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.IterableDecl.return_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that the iterator also has a return() method, which a loop exit or a destructuring calls"
                    .as_ptr(),
            __size_: 100,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kIterableDeclCounterValueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIterableDeclCounterValueChance() {
    Tunable::ctor(
        kIterableDeclCounterValueChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.IterableDecl.counter_value_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that next() produces the counter rather than a visible variable or a literal"
                .as_ptr(),
            __size_: 88,
            _of: std::marker::PhantomData,
        },
    );
}

/// A value that is safe to compute each time an iterator or a disposer
/// runs: a visible variable or a literal.
pub unsafe fn PlainValue(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    if Random::Coin(GenContext::rng(ctx)) {
        let id = CodeGen::Variable(cg, js_type::kUnknown);
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    CodeGen::Literal(
        cg,
        Random::Pick_87::<JsType>(
            GenContext::rng(ctx),
            initializer_list::<u8> {
                __begin_: &[js_type::kNumber, js_type::kString, js_type::kBoolean, js_type::kNullish, js_type::kBigInt]
                    as *const [JsType; 5] as *const JsType,
                __size_: 5,
            },
        ),
    )
}

/// An object with [Symbol.iterator], after Fuzzilli's IteratorGenerator
/// (CodeGenerators.swift:3550): a hand-written iterator with a counter, or
/// a generator method.
pub unsafe fn GenIterableDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let method: *mut FunctionExpression = if Random::Chance(r, Tunable::call(kIterableDeclGeneratorChance.p())) {
        let mut body = __Cr_vector_Statement_ptr_35b77::new();
        let _body = rt::guard(&raw mut body);
        let yields: i32 =
            1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kIterableDeclMaxYields.p()).wrapping_sub(1), 0.5));
        for _ in 0..yields {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                CodeGen::Stmt(cg, Yield(t, PlainValue(ctx, cg), false) as *mut Expression),
            );
        }
        Function(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(vector_string_view::new()).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
            /* is_async= */ false,
            /* is_generator= */ true,
        )
    } else {
        // A counter n starts at K, and next() decrements it. The test `n < 0`
        // ends the iteration after K values for any K >= 0.
        let counter = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"n".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let count = Random::Range(r, 0, Tunable::AsInt(kIterableDeclMaxCount.p()) as isize) as i32;
        let value: *mut Expression = if Random::Chance(r, Tunable::call(kIterableDeclCounterValueChance.p())) {
            Id(t, counter) as *mut Expression
        } else {
            PlainValue(ctx, cg)
        };
        let mut next_body = __Cr_vector_Statement_ptr_35b77::new();
        let _next_body = rt::guard(&raw mut next_body);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut next_body,
            CodeGen::Stmt(
                cg,
                Update(t, update_op::kDecrement, false, Id(t, counter) as *mut Expression) as *mut Expression,
            ),
        );
        {
            let mut t_2 = rt::room!([*mut Node; 2]);
            rt::temp!(t_1, __Cr_vector_Node_ptr_bfb49);
            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Node> {
                    __begin_: {
                        t_2 = [
                            Prop(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"done".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                Binary(
                                    t,
                                    binary_op::kLessThan,
                                    Id(t, counter) as *mut Expression,
                                    Num(t, 0.0) as *mut Expression,
                                ) as *mut Expression,
                            ) as *mut Node,
                            Prop(
                                t,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"value".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                value,
                            ) as *mut Node,
                        ];
                        &raw const t_2
                    } as *const *mut Node,
                    __size_: 2,
                },
            );
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut next_body,
                Return(t, Object(t, t_1.live()) as *mut Expression) as *mut Statement,
            );
        }
        rt::local!(iterator, __Cr_vector_Node_ptr_bfb49);
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
            iterator,
            initializer_list::<*mut Node> {
                __begin_: &[Method(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"next".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    Function(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        &mut rt::scoped(vector_string_view::new()).0,
                        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut next_body)).0,
                        false,
                        false,
                    ),
                ) as *mut Node] as *const [*mut Node; 1] as *const *mut Node,
                __size_: 1,
            },
        );
        let _iterator = rt::guard(iterator);
        if Random::Chance(r, Tunable::call(kIterableDeclReturnChance.p())) {
            {
                rt::temp!(t_5, vector_string_view);
                let mut t_6 = rt::room!([*mut Node; 1]);
                rt::temp!(t_4, __Cr_vector_Node_ptr_bfb49);
                let mut t_7 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    iterator,
                    Method(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"return".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                        Function(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: rt::EMPTY.as_ptr(),
                                __size_: 0,
                                _of: std::marker::PhantomData,
                            },
                            {
                                *t_5.p() = vector_string_view::new();
                                t_5.live()
                            },
                            {
                                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                    t_3.p(),
                                    initializer_list::<*mut Statement> {
                                        __begin_: {
                                            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                                t_4.p(),
                                                initializer_list::<*mut Node> {
                                                    __begin_: {
                                                        t_6 = [Prop(
                                                            t,
                                                            basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"done".as_ptr(),
                                                                __size_: 4,
                                                                _of: std::marker::PhantomData,
                                                            },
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
                    ) as *mut Node,
                );
            }
        }
        {
            rt::temp!(t_9, vector_string_view);
            rt::temp!(t_10, __Cr_vector_Node_ptr_bfb49);
            let mut t_11 = rt::room!([*mut Statement; 2]);
            rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
            Function(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    *t_9.p() = vector_string_view::new();
                    t_9.live()
                },
                {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_8.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_11 = [
                                    Let(t, counter, Num(t, count as f64) as *mut Expression) as *mut Statement,
                                    Return(
                                        t,
                                        Object(t, {
                                            *t_10.p() = __Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(iterator);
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
            )
        }
    };
    let iterable: *mut Expression = {
        let mut t_13 = rt::room!([*mut Node; 1]);
        rt::temp!(t_12, __Cr_vector_Node_ptr_bfb49);
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
            t_12.p(),
            initializer_list::<*mut Node> {
                __begin_: {
                    t_13 = [ComputedMethod(
                        t,
                        WellKnownSymbol(
                            t,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"iterator".as_ptr(),
                                __size_: 8,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        method,
                    ) as *mut Node];
                    &raw const t_13
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_12.live()) as *mut Expression
    };
    Push(
        out,
        CodeGen::Declare(
            cg,
            iterable,
            js_type::kObject,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"it".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

// --- DisposableDecl and AsyncDisposableDecl ---------------------------------

pub static kDisposableDeclClassChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclClassChance() {
    Tunable::ctor(
        kDisposableDeclClassChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableDecl.class_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the value is an instance of a new class instead of an object literal".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDisposableDeclEmptyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclEmptyChance() {
    Tunable::ctor(
        kDisposableDeclEmptyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableDecl.empty_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the dispose method has an empty body, as in the Fuzzilli prefix".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDisposableDeclStoreChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclStoreChance() {
    Tunable::ctor(
        kDisposableDeclStoreChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableDecl.store_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a dispose method with a body only stores a value into this".as_ptr(),
            __size_: 75,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDisposableDeclMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclMaxStatements() {
    Tunable::ctor(
        kDisposableDeclMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableDecl.max_statements".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in the dispose method".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDisposableDeclAsyncMethodChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableDeclAsyncMethodChance() {
    Tunable::ctor(
        kDisposableDeclAsyncMethodChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableDecl.async_method_chance".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the asyncDispose method is an async method".as_ptr(),
            __size_: 59,
            _of: std::marker::PhantomData,
        },
    );
}

/// The dispose method of a new value: empty, a store into `this`, or
/// generated statements. It runs only at the end of a `using` scope or in a
/// dispose() call, so its statements are not limited.
pub unsafe fn DisposeMethod(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    is_async: bool,
    in_class: bool,
) -> *mut FunctionExpression {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    if !Random::Chance(r, Tunable::call(kDisposableDeclEmptyChance.p())) {
        if Random::Chance(r, Tunable::call(kDisposableDeclStoreChance.p())) {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                CodeGen::Stmt(
                    cg,
                    Assign(
                        t,
                        Member(
                            t,
                            This(t) as *mut Expression,
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                                Random::Pick_87::<*const i8>(
                                    r,
                                    initializer_list::<*const i8> {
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
            rt::local!(nested, GenContext);
            GenContext::Nested(nested, ctx, true, false, is_async, false);
            let _nested = rt::guard(nested);
            (*nested).syntax.in_method = true;
            // Class bodies are strict code.
            (*nested).syntax.strict = (*nested).syntax.strict || in_class;
            let mut inner = CodeGen::new(nested);
            {
                rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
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
                __Cr_vector_Statement_ptr_35b77::__Cr_op_assign_T_3184f(&raw mut body, t_1.live());
            }
        }
    }
    Function(
        t,
        basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
        is_async,
        false,
    )
}

/// A value with [Symbol.dispose] (or [Symbol.asyncDispose]). It is an object
/// literal, after Fuzzilli's DisposableGenerator and AsyncDisposableGenerator
/// (CodeGenerators.swift:3574, :3583). Or it is an instance of a class with
/// that method, after DisposableClassVariableGenerator (:843).
pub unsafe fn GenDisposableValue(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    is_async: bool,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let symbol: basic_string_view<i8, char_traits_i8> = if is_async {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"asyncDispose".as_ptr(),
            __size_: 12,
            _of: std::marker::PhantomData,
        }
    } else {
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"dispose".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        }
    };
    let async_method = is_async && Random::Chance(r, Tunable::call(kDisposableDeclAsyncMethodChance.p()));
    let in_class = Random::Chance(r, Tunable::call(kDisposableDeclClassChance.p()));
    let method = DisposeMethod(ctx, cg, async_method, in_class);
    if in_class {
        let cls = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"D".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let member = ClassMethod_Expression_ptr(t, WellKnownSymbol(t, symbol), method, method_kind::kMethod, false);
        (*member).computed = true;
        {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_1, __Cr_vector_Node_ptr_bfb49);
            __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Node> {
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
                New(t, Id(t, cls) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
                    as *mut Expression,
                js_type::kObject,
                if is_async {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"ad".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"d".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    }
                },
            ),
        );
        return true;
    }
    let value: *mut Expression = {
        let mut t_4 = rt::room!([*mut Node; 1]);
        rt::temp!(t_3, __Cr_vector_Node_ptr_bfb49);
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
            t_3.p(),
            initializer_list::<*mut Node> {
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
            if is_async {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ad".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                }
            },
        ),
    );
    true
}

pub unsafe fn GenDisposableDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    GenDisposableValue(ctx, cg, out, false)
}

pub unsafe fn GenAsyncDisposableDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    GenDisposableValue(ctx, cg, out, true)
}

// --- ResizableBufferDecl ----------------------------------------------------

pub static kResizableBufferMaxLength: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMaxLength() {
    Tunable::ctor(
        kResizableBufferMaxLength.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBufferDecl.max_length".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        4096.0,
        0.0,
        (1i32 << 24) as f64,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest initial byte length of a resizable buffer".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferMaxByteLengthLog2: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMaxByteLengthLog2() {
    Tunable::ctor(
        kResizableBufferMaxByteLengthLog2.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBufferDecl.max_byte_length_log2".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
        32.0,
        0.0,
        52.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"log2 of the largest maxByteLength of a resizable buffer (Fuzzilli: randomSize(), at most 2^32)"
                .as_ptr(),
            __size_: 94,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferSharedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferSharedChance() {
    Tunable::ctor(
        kResizableBufferSharedChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBufferDecl.shared_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of a growable SharedArrayBuffer instead of a resizable ArrayBuffer".as_ptr(),
            __size_: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferTrackingChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferTrackingChance() {
    Tunable::ctor(
        kResizableBufferTrackingChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBufferDecl.tracking_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a view tracks the buffer length".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferFixedLengthChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferFixedLengthChance() {
    Tunable::ctor(
        kResizableBufferFixedLengthChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBufferDecl.fixed_length_chance".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a view with an offset has a fixed length".as_ptr(),
            __size_: 57,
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

pub unsafe fn RandomBufferPlan(ctx: *mut GenContext) -> BufferPlan {
    let r = GenContext::rng(ctx);
    let mut plan = BufferPlan::new();
    plan.shared = Random::Chance(r, Tunable::call(kResizableBufferSharedChance.p()));
    plan.length = RandomSize(r, (*ctx).env, Tunable::AsInt(kResizableBufferMaxLength.p()) as isize);
    // maxByteLength >= byteLength, with room to grow most of the time.
    let limit: isize = 1isize.wrapping_shl(Tunable::AsInt(kResizableBufferMaxByteLengthLog2.p()) as u32);
    plan.max_length = plan.length.wrapping_add(RandomSize(r, (*ctx).env, limit.wrapping_sub(plan.length).max(0)));
    plan
}

/// `new ArrayBuffer(n, {maxByteLength: m})`, or a SharedArrayBuffer.
pub unsafe fn NewResizableBuffer(t: *mut Tree, plan: *const BufferPlan) -> *mut Expression {
    let mut t_3 = rt::room!([*mut Node; 1]);
    rt::temp!(t_2, __Cr_vector_Node_ptr_bfb49);
    let mut t_4 = rt::room!([*mut Expression; 2]);
    rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
    New(
        t,
        Id(
            t,
            if (*plan).shared {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"SharedArrayBuffer".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ArrayBuffer".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                }
            },
        ) as *mut Expression,
        {
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_4 = [
                            Num(t, (*plan).length as f64) as *mut Expression,
                            Object(t, {
                                __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
                                    t_2.p(),
                                    initializer_list::<*mut Node> {
                                        __begin_: {
                                            t_3 = [Prop(
                                                t,
                                                basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"maxByteLength".as_ptr(),
                                                    __size_: 13,
                                                    _of: std::marker::PhantomData,
                                                },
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

/// A view of a buffer of `byte_length` bytes: a typed array of `kind`, or a
/// DataView if `kind` is nullptr. It tracks the buffer length, or it has an
/// offset and maybe a fixed length. The offset and the length fit the
/// current byte length, so the constructor cannot throw. Sets *offset and
/// *length (-1 for a view that tracks the length) if they are not null.
pub unsafe fn NewView(
    ctx: *mut GenContext,
    buffer: basic_string_view<i8, char_traits_i8>,
    byte_length: isize,
    kind: *const TypedArrayKind,
    offset_out: *mut isize,
    length_out: *mut isize,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let size = if !kind.is_null() { (*kind).element_size } else { 1i32 } as isize;
    rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
        args,
        initializer_list::<*mut Expression> {
            __begin_: &[Id(t, buffer) as *mut Expression] as *const [*mut Expression; 1] as *const *mut Expression,
            __size_: 1,
        },
    );
    let _args = rt::guard(args);
    let mut offset: isize = 0;
    let mut length: isize = -1;
    if !Random::Chance(r, Tunable::call(kResizableBufferTrackingChance.p())) {
        offset = size.wrapping_mul(Random::Range(r, 0, rt::div(byte_length, size)));
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(args, Num(t, offset as f64) as *mut Expression);
        if Random::Chance(r, Tunable::call(kResizableBufferFixedLengthChance.p())) {
            length = Random::Range(r, 0, rt::div(byte_length.wrapping_sub(offset), size));
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(args, Num(t, length as f64) as *mut Expression);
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
        Id(
            t,
            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(if !kind.is_null() {
                (*kind).name
            } else {
                c"DataView".as_ptr()
            }),
        ) as *mut Expression,
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
    ) as *mut Expression
}

/// A resizable ArrayBuffer or a growable SharedArrayBuffer with a typed
/// array view, after Fuzzilli's ResizableArrayBufferGenerator and
/// GrowableSharedArrayBufferGenerator (CodeGenerators.swift:3459, :3481).
pub unsafe fn GenResizableBufferDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let t = T(ctx);
    let plan = RandomBufferPlan(ctx);
    let buffer = NewResizableBuffer(t, &raw const plan);
    Push(
        out,
        CodeGen::Declare(
            cg,
            buffer,
            Builder::GuessType_Expression_ptr(buffer),
            if plan.shared {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"gsab".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"rab".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                }
            },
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
    Push(
        out,
        CodeGen::Declare(
            cg,
            view,
            js_type::kTypedArray,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ta".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

// --- special values (SpecialValueDecl, CodeGen::Value) ----------------------

pub static kSpecialValueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpecialValueChance() {
    Tunable::ctor(kSpecialValueChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"codegen.value.special_chance".as_ptr(), __size_: 28, _of: std::marker::PhantomData }, 0.004, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that CodeGen::Value() of a number, a string or an unknown type is a native call that makes a special value".as_ptr(), __size_: 118, _of: std::marker::PhantomData });
}

pub static kSpecialValueSliceMaxOffset: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpecialValueSliceMaxOffset() {
    Tunable::ctor(
        kSpecialValueSliceMaxOffset.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SpecialValueDecl.slice_max_offset".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        12.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest offset of %ConstructSlicedString (Fuzzilli: 1-5)".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

/// A string long enough for the string shape natives: they return
/// undefined for short strings. One-byte and two-byte, as in Fuzzilli.
pub unsafe fn LongString(ctx: *mut GenContext) -> *mut Expression {
    Str(
        T(ctx),
        if Random::Coin(GenContext::rng(ctx)) {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Long enough 1-byte string".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Long enoµgh 2-byte string".as_ptr(),
                __size_: 26,
                _of: std::marker::PhantomData,
            }
        },
    ) as *mut Expression
}

/// A string operand for %ConstructConsString and its relatives.
pub unsafe fn StringOperand(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    if Random::Coin(GenContext::rng(ctx)) {
        let id = VariableOfTypes(
            ctx,
            initializer_list::<u8> { __begin_: &[js_type::kString] as *const [JsType; 1] as *const JsType, __size_: 1 },
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    if Random::Coin(GenContext::rng(ctx)) { LongString(ctx) } else { CodeGen::String_(cg) }
}

/// A number made by a native: the hole NaN, the undefined NaN, or a heap
/// number that could be a Smi (V8CommonProfile.swift:308-321).
pub unsafe fn SpecialNumber(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let t = T(ctx);
    match Random::Index(GenContext::rng(ctx), 3) {
        0 => Native(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"GetHoleNaN".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ) as *mut Expression,
        1 => Native(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"GetUndefinedNaN".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ) as *mut Expression,
        _ => {
            let mut value = VariableOfTypes(
                ctx,
                initializer_list::<u8> {
                    __begin_: &[js_type::kNumber] as *const [JsType; 1] as *const JsType,
                    __size_: 1,
                },
            ) as *mut Expression;
            if value.is_null() {
                value = if Random::Coin(GenContext::rng(ctx)) { CodeGen::Integer(cg) } else { CodeGen::Number(cg) };
            }
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                Native(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"AllocateHeapNumberWithValue".as_ptr(),
                        __size_: 27,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [value];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression
            }
        }
    }
}

/// A string of a special shape: cons, sliced, internalized or thin, after
/// Fuzzilli's StringShapeGenerator (V8CommonProfile.swift:323).
pub unsafe fn SpecialString(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let t = T(ctx);
    match Random::Index(GenContext::rng(ctx), 4) {
        0 => {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            Native(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ConstructConsString".as_ptr(),
                    __size_: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [StringOperand(ctx, cg), LongString(ctx)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                },
            ) as *mut Expression
        }
        1 => {
            let mut t_4 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            Native(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ConstructSlicedString".as_ptr(),
                    __size_: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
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
                },
            ) as *mut Expression
        }
        2 => {
            let mut t_6 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
            Native(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ConstructInternalizedString".as_ptr(),
                    __size_: 27,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_6 = [StringOperand(ctx, cg)];
                                &raw const t_6
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                },
            ) as *mut Expression
        }
        _ => {
            let mut t_8 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
            Native(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ConstructThinString".as_ptr(),
                    __size_: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_7.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_8 = [LongString(ctx)];
                                &raw const t_8
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_7.live()
                },
            ) as *mut Expression
        }
    }
}

/// A Wasm GC object (V8CommonProfile.swift:290-296). It is opaque: loads
/// give undefined, and stores and conversions throw.
pub unsafe fn SpecialObject(ctx: *mut GenContext) -> *mut Expression {
    Native(
        T(ctx),
        if Random::Coin(GenContext::rng(ctx)) {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"WasmStruct".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"WasmArray".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            }
        },
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
    ) as *mut Expression
}

pub static kSpecialValueDeclObjectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpecialValueDeclObjectChance() {
    Tunable::ctor(
        kSpecialValueDeclObjectChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SpecialValueDecl.object_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that SpecialValueDecl makes a Wasm struct or array".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kSpecialValueDeclStringChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSpecialValueDeclStringChance() {
    Tunable::ctor(
        kSpecialValueDeclStringChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.SpecialValueDecl.string_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a special value that is not an object is a string rather than a number"
                .as_ptr(),
            __size_: 87,
            _of: std::marker::PhantomData,
        },
    );
}

/// `let v = %Native(...)` of a special value. These natives cannot throw
/// with --fuzzing.
pub unsafe fn GenSpecialValueDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let _safe = rt::scoped(CannotThrowScope::new(ctx));
    let r = GenContext::rng(ctx);
    if Random::Chance(r, Tunable::call(kSpecialValueDeclObjectChance.p())) {
        // Unknown type: generators that store into objects must not pick it.
        Push(
            out,
            CodeGen::Declare(
                cg,
                SpecialObject(ctx),
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"w".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else if Random::Chance(r, Tunable::call(kSpecialValueDeclStringChance.p())) {
        Push(
            out,
            CodeGen::Declare(
                cg,
                SpecialString(ctx, cg),
                js_type::kString,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"s".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(
            out,
            CodeGen::Declare(
                cg,
                SpecialNumber(ctx, cg),
                js_type::kNumber,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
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
pub unsafe fn MaybeSpecialValue(cg: *mut CodeGen, type_: JsType) -> *mut Expression {
    let ctx = CodeGen::ctx(cg);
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

// --- ResizableBuffer --------------------------------------------------------

pub static kResizableBufferReuseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferReuseChance() {
    Tunable::ctor(
        kResizableBufferReuseChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.reuse_chance".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability to act on a visible resizable buffer instead of a new one".as_ptr(),
            __size_: 69,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferMaxViews: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMaxViews() {
    Tunable::ctor(
        kResizableBufferMaxViews.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.max_views".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most views of the buffer".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferDataViewChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferDataViewChance() {
    Tunable::ctor(
        kResizableBufferDataViewChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.data_view_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a view is a DataView".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferMinOps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMinOps() {
    Tunable::ctor(
        kResizableBufferMinOps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.min_ops".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest operations on the views and the buffer".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferMaxOps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferMaxOps() {
    Tunable::ctor(
        kResizableBufferMaxOps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.max_ops".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        6.0,
        1.0,
        32.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most operations on the views and the buffer".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferResizeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferResizeChance() {
    Tunable::ctor(
        kResizableBufferResizeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.resize_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an operation resizes or grows the buffer".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferBuiltinChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferBuiltinChance() {
    Tunable::ctor(
        kResizableBufferBuiltinChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.builtin_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an operation calls a TypedArray builtin".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferJitChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferJitChance() {
    Tunable::ctor(
        kResizableBufferJitChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.jit_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that the element accesses are in a function that is optimized, then called after a resize"
                    .as_ptr(),
            __size_: 101,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferEdgeIndexChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferEdgeIndexChance() {
    Tunable::ctor(
        kResizableBufferEdgeIndexChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.edge_index_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that an element access uses length - 1 or length instead of an index inside the view"
                    .as_ptr(),
            __size_: 96,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferLittleEndianChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferLittleEndianChance() {
    Tunable::ctor(
        kResizableBufferLittleEndianChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.little_endian_chance".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a DataView access passes littleEndian".as_ptr(),
            __size_: 54,
            _of: std::marker::PhantomData,
        },
    );
}

/// A view that the generator made, and what it knows about it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ViewInfo {
    pub name: basic_string_view<i8, char_traits_i8>,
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
            name: basic_string_view::<i8, char_traits_i8>::new(),
            kind: std::ptr::null::<TypedArrayKind>(),
            offset: 0,
            length: -1,
        }
    }
}

pub unsafe fn ElementSize(view: *const ViewInfo) -> isize {
    (if !(*view).kind.is_null() { (*(*view).kind).element_size } else { 1i32 }) as isize
}

/// True if the view is inside a buffer of `byte_length` bytes. Methods of a
/// view that is out of bounds throw a TypeError.
pub unsafe fn InBounds(view: *const ViewInfo, byte_length: isize) -> bool {
    if (*view).offset > byte_length {
        return false;
    }
    (*view).length < 0 || (*view).offset.wrapping_add((*view).length.wrapping_mul(ElementSize(view))) <= byte_length
}

/// The current number of elements (or bytes of a DataView) of the view.
pub unsafe fn CurrentLength(view: *const ViewInfo, byte_length: isize) -> isize {
    if !InBounds(view, byte_length) {
        return 0;
    }
    if (*view).length >= 0 {
        return (*view).length;
    }
    rt::div(byte_length.wrapping_sub((*view).offset), ElementSize(view))
}

/// A value for an element of `view`: a BigInt for the BigInt arrays. Never
/// a symbol or an object, so the conversion of the value cannot throw.
pub unsafe fn ElementValue(ctx: *mut GenContext, cg: *mut CodeGen, view: *const ViewInfo) -> *mut Expression {
    let bigint = !(*view).kind.is_null() && (*(*view).kind).bigint;
    if Random::Coin(GenContext::rng(ctx)) {
        let id = VariableOfTypes(
            ctx,
            initializer_list::<u8> {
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

/// An index of `view`: inside the view, `length - 1` or `length`.
pub unsafe fn ElementIndex(ctx: *mut GenContext, view: *const ViewInfo, current: isize) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Chance(r, Tunable::call(kResizableBufferEdgeIndexChance.p())) {
        let length = Member(
            t,
            Id(t, (*view).name) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"length".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression;
        return if Random::Coin(r) {
            Binary(t, binary_op::kSub, length, Num(t, 1.0) as *mut Expression) as *mut Expression
        } else {
            length
        };
    }
    Num(t, Random::Range(r, 0, current.wrapping_sub(1).max(0)) as f64) as *mut Expression
}

/// The element types of the DataView get and set methods.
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

/// The state of the buffer that ResizableBuffer acts on.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BufferState {
    pub name: basic_string_view<i8, char_traits_i8>,
    pub shared: bool,
    /// the current byteLength, -1 if not known
    pub length: isize,
    pub max_length: isize,
}

impl BufferState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { name: basic_string_view::<i8, char_traits_i8>::new(), shared: false, length: -1, max_length: -1 }
    }
}

/// Appends `statements`, in `try { ... } catch (e) {}` if `guard`.
pub unsafe fn PushMaybeGuarded(
    ctx: *mut GenContext,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    statements: *mut __Cr_vector_Statement_ptr_35b77,
    guard: bool,
) {
    if !guard {
        for s in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin(statements).__i_,
            __Cr_vector_Statement_ptr_35b77::end(statements).__i_,
        ) {
            Push(out, s);
        }
        return;
    }
    Push(
        out,
        Try(
            T(ctx),
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(statements)).0,
            Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"e".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::new()).0,
            std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
        ) as *mut Statement,
    );
}

/// `buffer.resize(n)`, or `buffer.grow(n)` for a SharedArrayBuffer. If the
/// state is known, n is a length that the buffer accepts: shrink or grow
/// within maxByteLength, and only grow a SharedArrayBuffer. Fuzzilli:
/// ResizableBufferResizeGenerator and GrowableSharedBufferGrowGenerator
/// (CodeGenerators.swift:3637, :3653).
pub unsafe fn ResizeOp(ctx: *mut GenContext, buffer: *mut BufferState, out: *mut __Cr_vector_Statement_ptr_35b77) {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let known = (*buffer).length >= 0;
    let length: isize = if known {
        // At most max_length bytes more: a huge length is slow to fill.
        let low: isize = if (*buffer).shared { (*buffer).length } else { 0 };
        Random::Range(
            r,
            low,
            (*buffer)
                .max_length
                .min((*buffer).length.wrapping_add(Tunable::AsInt(kResizableBufferMaxLength.p()) as isize)),
        )
    } else {
        RandomSize(r, (*ctx).env, Tunable::AsInt(kResizableBufferMaxLength.p()) as isize)
    };
    let call: *mut Expression = {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        CallMethod(
            t,
            Id(t, (*buffer).name) as *mut Expression,
            if (*buffer).shared {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"grow".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"resize".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                }
            },
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Expression> {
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
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
            t_3.p(),
            initializer_list::<*mut Statement> {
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

/// `x = ta[i]` or `ta[i] = v`. Element accesses do not throw, also out of
/// bounds.
pub unsafe fn ElementOp(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *const BufferState,
    out: *mut __Cr_vector_Statement_ptr_35b77,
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
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        Push(
            out,
            CodeGen::Stmt(cg, Assign(t, element, ElementValue(ctx, cg, view), assign_op::kAssign) as *mut Expression),
        );
    }
}

/// `dv.getInt16(offset, le)` or `dv.setFloat64(offset, v, le)` with an
/// offset of the right type. Unguarded if the access is in bounds.
pub unsafe fn DataViewOp(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *const BufferState,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let type_ = (kDataViewTypes.p() as *const DataViewType)
        .add(Random::Index(r, size_of::<[DataViewType; 11]>() / size_of::<DataViewType>()));
    let current: isize = if (*buffer).length >= 0 { CurrentLength(view, (*buffer).length) } else { -1 };
    let in_bounds = current >= (*type_).size as isize;
    let offset: *mut Expression = if in_bounds && !Random::Chance(r, Tunable::call(kResizableBufferEdgeIndexChance.p()))
    {
        Num(t, Random::Range(r, 0, current.wrapping_sub((*type_).size as isize)) as f64) as *mut Expression
    } else {
        // The last element, or one byte past it.
        Binary(
            t,
            binary_op::kSub,
            Member(
                t,
                Id(t, (*view).name) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"byteLength".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            Num(t, (*type_).size.wrapping_sub(if Random::Coin(r) { 0 } else { 1 }) as f64) as *mut Expression,
        ) as *mut Expression
    };
    let guard = !in_bounds || !(*offset).base.Is::<{ NumericLiteral::kKind }>();
    rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
        args,
        initializer_list::<*mut Expression> {
            __begin_: &[offset] as *const [*mut Expression; 1] as *const *mut Expression,
            __size_: 1,
        },
    );
    let _args = rt::guard(args);
    let is_set = Random::Coin(r);
    if is_set {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
            args,
            if (*type_).bigint { CodeGen::BigInt(cg) } else { CodeGen::Number(cg) },
        );
    }
    if Random::Chance(r, Tunable::call(kResizableBufferLittleEndianChance.p())) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(args, CodeGen::Boolean(cg));
    }
    let call: *mut Expression = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
        CallMethod(
            t,
            Id(t, (*view).name) as *mut Expression,
            <basic_string<i8>>::to_string_view({
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_1.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            if is_set { c"set".as_ptr() as *const [i8; 4] } else { c"get".as_ptr() as *const [i8; 4] }
                                as *const i8,
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    (*type_).name,
                );
                t_1.live()
            }),
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(t_3.p(), args);
                t_3.live()
            },
        ) as *mut Expression
    };
    if is_set {
        {
            let mut t_5 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                t_4.p(),
                initializer_list::<*mut Statement> {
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
            rt::local!(range_1, __Cr_vector_Statement_ptr_35b77);
            CodeGen::DeclareGuarded(
                range_1,
                cg,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let _range_1 = rt::guard(range_1);
            for s in rt::values(
                __Cr_vector_Statement_ptr_35b77::begin(range_1).__i_,
                __Cr_vector_Statement_ptr_35b77::end(range_1).__i_,
            ) {
                Push(out, s);
            }
        }
    } else {
        Push(
            out,
            CodeGen::Declare(
                cg,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
}

/// A TypedArray builtin on `view`. It throws for a view that is out of
/// bounds, and set() and with() also throw for some indices and lengths:
/// these calls are guarded.
pub unsafe fn BuiltinOp(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *const BufferState,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let in_bounds = (*buffer).length >= 0 && InBounds(view, (*buffer).length);
    let v = Id(t, (*view).name);
    let method = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(Random::Pick_87::<*const i8>(
        r,
        initializer_list::<*const i8> {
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
    let mut args = __Cr_vector_Expression_ptr_1a37f::new();
    let _args = rt::guard(&raw mut args);
    let mut guard = !in_bounds;
    if op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fill".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"indexOf".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"includes".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"lastIndexOf".as_ptr(),
            __size_: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut args, ElementValue(ctx, cg, view));
    } else if op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> { __data_: c"set".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_2 = [ElementValue(ctx, cg, view)];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut args,
                Array(t, t_1.live()) as *mut Expression,
            );
        }
        guard = true;
    } else if op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"with".as_ptr(),
            __size_: 4,
            _of: std::marker::PhantomData,
        },
    ) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut args, CodeGen::Integer(cg));
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut args, ElementValue(ctx, cg, view));
        guard = true;
    } else if op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"subarray".as_ptr(),
            __size_: 8,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"slice".as_ptr(),
            __size_: 5,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"copyWithin".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
    ) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut args, CodeGen::Integer(cg));
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut args, CodeGen::Integer(cg));
    } else if op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> { __data_: c"at".as_ptr(), __size_: 2, _of: std::marker::PhantomData },
    ) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut args, Num(t, -1.0) as *mut Expression);
    }
    let mut call = CallMethod(
        t,
        v as *mut Expression,
        method,
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut args)).0,
    ) as *mut Expression;
    if op_eq_i8_char_traits_i8_1(
        method,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"entries".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                t_3.p(),
                initializer_list::<*mut Expression> {
                    __begin_: {
                        t_4 = [Spread(t, call) as *mut Expression];
                        &raw const t_4
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            call = Array(t, t_3.live()) as *mut Expression;
        } // run the iterator
    }
    if guard {
        {
            rt::local!(range_1, __Cr_vector_Statement_ptr_35b77);
            CodeGen::DeclareGuarded(
                range_1,
                cg,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let _range_1 = rt::guard(range_1);
            for s in rt::values(
                __Cr_vector_Statement_ptr_35b77::begin(range_1).__i_,
                __Cr_vector_Statement_ptr_35b77::end(range_1).__i_,
            ) {
                Push(out, s);
            }
        }
    } else {
        Push(
            out,
            CodeGen::Declare(
                cg,
                call,
                js_type::kUnknown,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"v".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
}

pub static kResizableBufferJitWarmupCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferJitWarmupCalls() {
    Tunable::ctor(
        kResizableBufferJitWarmupCalls.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ResizableBuffer.jit_warmup_calls".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"calls of the access function before it is optimized".as_ptr(),
            __size_: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kResizableBufferTurbofanChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kResizableBufferTurbofanChance() {
    Tunable::ctor(kResizableBufferTurbofanChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.ResizableBuffer.turbofan_chance".as_ptr(), __size_: 42, _of: std::marker::PhantomData }, 0.6, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability of %OptimizeFunctionOnNextCall rather than %OptimizeMaglevOnNextCall for the access function".as_ptr(), __size_: 104, _of: std::marker::PhantomData });
}

/// A function that loads and stores elements of its view argument. It is
/// warmed up on `view`, optimized and called. Then the buffer gets a new
/// length, and the optimized code runs again.
pub unsafe fn JitAccess(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    view: *const ViewInfo,
    buffer: *mut BufferState,
    mut out: *mut __Cr_vector_Statement_ptr_35b77,
) {
    let r = GenContext::rng(ctx);
    let mut t = T(ctx);
    let mut fn_ = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"f".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let v = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let i = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let x = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let mut last = Binary(
        t,
        binary_op::kSub,
        Member(
            t,
            Id(t, v) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"length".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        Num(t, 1.0) as *mut Expression,
    ) as *mut Expression;
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    if Random::Coin(r) {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            CodeGen::Stmt(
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
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            CodeGen::Stmt(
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
            Member(
                t,
                Id(t, v) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"length".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            Num(t, 1.0) as *mut Expression,
        ) as *mut Expression;
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut body,
        Return(
            t,
            if Random::Coin(r) {
                Index(t, Id(t, v) as *mut Expression, Id(t, i) as *mut Expression)
            } else {
                Index(t, Id(t, v) as *mut Expression, last)
            } as *mut Expression,
        ) as *mut Statement,
    );
    {
        let mut t_2 = rt::room!([basic_string_view<i8, char_traits_i8>; 3]);
        rt::temp!(t_1, vector_string_view);
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        Push(
            out,
            FunctionDecl(
                t,
                fn_,
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_2 = [v, i, x];
                                &raw const t_2
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 3,
                        },
                    );
                    t_1.live()
                },
                {
                    *t_3.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body);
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
        rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"PrepareFunctionForOptimization".as_ptr(),
                        __size_: 30,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_5 = [Id(t, fn_) as *mut Expression];
                                    &raw const t_5
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression,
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
        rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    if Random::Chance(r, Tunable::call(kResizableBufferTurbofanChance.p())) {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"OptimizeFunctionOnNextCall".as_ptr(),
                            __size_: 26,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"OptimizeMaglevOnNextCall".as_ptr(),
                            __size_: 24,
                            _of: std::marker::PhantomData,
                        }
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_6.p(),
                            initializer_list::<*mut Expression> {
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
    pub out: *mut *mut __Cr_vector_Statement_ptr_35b77,
    pub cg: *mut CodeGen,
    pub t: *mut *mut Tree,
    pub fn_: *mut basic_string_view<i8, char_traits_i8>,
    pub view: *const ViewInfo,
    pub ctx: *mut GenContext,
    pub current: *const isize,
}

impl JitAccess_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        {
            let mut t_2 = rt::room!([*mut Expression; 3]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            Push(
                *(*this).out,
                CodeGen::Stmt(
                    (*this).cg,
                    Call(*(*this).t, Id(*(*this).t, *(*this).fn_) as *mut Expression, {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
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

/// A resizable buffer (new, or visible) with 1-3 views of all typed array
/// kinds and DataView. Then element and DataView accesses, resizes, accesses
/// at the edges and TypedArray builtins (gap report, item 4). Fuzzilli acts
/// on such buffers with TypedArrayFromBufferGenerator,
/// DataViewFromBufferGenerator, TypedArrayLastIndexGenerator (:460-485) and
/// the resize generators (:3637, :3653).
pub unsafe fn GenResizableBuffer(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let mut buffer = BufferState::new();
    let mut shared = false;
    let mut visible = basic_string_view::<i8, char_traits_i8>::new();
    if Random::Chance(r, Tunable::call(kResizableBufferReuseChance.p())) {
        visible = VisibleResizableBuffer(ctx, &raw mut shared);
    }
    if !visible.empty() {
        buffer.name = visible;
        buffer.shared = shared;
    } else {
        let plan = RandomBufferPlan(ctx);
        let init = NewResizableBuffer(t, &raw const plan);
        Push(
            out,
            CodeGen::Declare(
                cg,
                init,
                Builder::GuessType_Expression_ptr(init),
                if plan.shared {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"gsab".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"rab".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    }
                },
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
        let init: *mut Expression = if buffer.length >= 0 {
            NewView(ctx, buffer.name, buffer.length, view.kind, &raw mut view.offset, &raw mut view.length)
        } else {
            // The length is not known: a view that tracks it is always valid.
            {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                New(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(if !view.kind.is_null() {
                            (*view.kind).name
                        } else {
                            c"DataView".as_ptr()
                        }),
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [Id(t, buffer.name) as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression
            }
        };
        Push(
            out,
            CodeGen::Declare(
                cg,
                init,
                Builder::GuessType_Expression_ptr(init),
                if !view.kind.is_null() {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"ta".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"dv".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    }
                },
            ),
        );
        view.name = LastDeclared(ctx);
        vector_ViewInfo::__Cr_push_back_T_e0fab(&raw mut views, &raw const view);
    }
    let mut typed = vector_const_ViewInfo_ptr::new();
    let _typed = rt::guard(&raw mut typed);
    for view in rt::each(vector_ViewInfo::begin(&raw mut views).__i_, vector_ViewInfo::end(&raw mut views).__i_) {
        if !(*view).kind.is_null() {
            vector_const_ViewInfo_ptr::__Cr_push_back_T_780bf(&raw mut typed, view);
        }
    }
    if !vector_const_ViewInfo_ptr::empty(&raw const typed)
        && Random::Chance(r, Tunable::call(kResizableBufferJitChance.p()))
    {
        JitAccess(ctx, cg, *Random::Pick_83::<*const ViewInfo>(r, &raw mut typed), &raw mut buffer, out);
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
        let mut view = Random::Pick_83::<ViewInfo>(r, &raw mut views) as *const ViewInfo;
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

// --- using, for-of with using, DisposableStack ------------------------------

pub static kUsingReuseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingReuseChance() {
    Tunable::ctor(
        kUsingReuseChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UsingDecl.reuse_chance".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that `using` binds a visible disposable value when one exists".as_ptr(),
            __size_: 73,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kUsingNullishChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingNullishChance() {
    Tunable::ctor(
        kUsingNullishChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UsingDecl.nullish_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that `using` binds null or undefined, which it accepts".as_ptr(),
            __size_: 66,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kUsingStackChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingStackChance() {
    Tunable::ctor(
        kUsingStackChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UsingDecl.stack_chance".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that `using` binds a new DisposableStack or AsyncDisposableStack".as_ptr(),
            __size_: 76,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kUsingMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingMaxStatements() {
    Tunable::ctor(
        kUsingMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.UsingDecl.max_statements".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in the block before the disposal".as_ptr(),
            __size_: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kUsingGuardChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kUsingGuardChance() {
    Tunable::ctor(kUsingGuardChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.UsingDecl.guard_chance".as_ptr(), __size_: 33, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that the block is in a try statement, so that an error of the dispose method does not end the program".as_ptr(), __size_: 113, _of: std::marker::PhantomData });
}

/// A value for `using` (or `await using`): a visible disposable, a new one,
/// a new DisposableStack, null or undefined.
pub unsafe fn UsingOperand(ctx: *mut GenContext, cg: *mut CodeGen, is_await: bool) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Chance(r, Tunable::call(kUsingNullishChance.p())) {
        return CodeGen::Nullish(cg);
    }
    if Random::Chance(r, Tunable::call(kUsingReuseChance.p())) {
        rt::local!(names, vector_string_view);
        VisibleDisposables(names, ctx, is_await);
        let _names = rt::guard(names);
        if !vector_string_view::empty(names) {
            return Id(t, *Random::Pick_83::<basic_string_view<i8, char_traits_i8>>(r, names)) as *mut Expression;
        }
    }
    if Random::Chance(r, Tunable::call(kUsingStackChance.p())) {
        return New(
            t,
            Id(
                t,
                if is_await && Random::Coin(r) {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"AsyncDisposableStack".as_ptr(),
                        __size_: 20,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"DisposableStack".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    }
                },
            ) as *mut Expression,
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ) as *mut Expression;
    }
    let async_symbol = is_await && Random::Coin(r);
    let method = DisposeMethod(ctx, cg, async_symbol && Random::Coin(r), /* in_class= */ false);
    {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_1, __Cr_vector_Node_ptr_bfb49);
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
            t_1.p(),
            initializer_list::<*mut Node> {
                __begin_: {
                    t_2 = [ComputedMethod(
                        t,
                        WellKnownSymbol(
                            t,
                            if async_symbol {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"asyncDispose".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"dispose".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                }
                            },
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

/// `{ using x = <disposable>; ... }`: code with x visible, then the disposal
/// at the end of the block. After Fuzzilli's DisposableObjVariableGenerator
/// and its relatives (CodeGenerators.swift:825-852), which use real
/// disposables.
pub unsafe fn UsingBlock(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    is_await: bool,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let init = UsingOperand(ctx, cg, is_await);
    let name = Builder::FreshName(
        (*ctx).builder,
        if is_await {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"await_using_var".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"using_var".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            }
        },
    );
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, false, false);
    let _inner = rt::guard(inner);
    GenContext::Declare(inner, name, js_type::kObject, /* is_constant= */ true);
    let mut icg = CodeGen::new(inner);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
        body,
        initializer_list::<*mut Statement> {
            __begin_: &[Declare(
                t,
                if is_await { variable_kind::kAwaitUsing } else { variable_kind::kUsing },
                name,
                init,
            ) as *mut Statement] as *const [*mut Statement; 1] as *const *mut Statement,
            __size_: 1,
        },
    );
    let _body = rt::guard(body);
    {
        rt::local!(range_1, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(
            range_1,
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kUsingMaxStatements.p()).wrapping_sub(1), 0.5)),
        );
        let _range_1 = rt::guard(range_1);
        for s in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin(range_1).__i_,
            __Cr_vector_Statement_ptr_35b77::end(range_1).__i_,
        ) {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(body, s);
        }
    }
    if Random::Chance(r, Tunable::call(kUsingGuardChance.p())) {
        Push(
            out,
            Try(
                t,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
                Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"e".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::new()).0,
                std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
            ) as *mut Statement,
        );
    } else {
        Push(
            out,
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement,
        );
    }
    true
}

pub static kForOfUsingMaxValues: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfUsingMaxValues() {
    Tunable::ctor(
        kForOfUsingMaxValues.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfUsing.max_values".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most disposable values that the loop iterates over".as_ptr(),
            __size_: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kForOfUsingGeneratorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfUsingGeneratorChance() {
    Tunable::ctor(kForOfUsingGeneratorChance.p(), basic_string_view::<i8, char_traits_i8> { __data_: c"generators.ForOfUsing.generator_chance".as_ptr(), __size_: 38, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, char_traits_i8> { __data_: c"probability that an async loop iterates over an async generator that yields the values instead of an array".as_ptr(), __size_: 106, _of: std::marker::PhantomData });
}

pub static kForOfUsingAwaitUsingChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kForOfUsingAwaitUsingChance() {
    Tunable::ctor(
        kForOfUsingAwaitUsingChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.ForOfUsing.await_using_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of `await using` in an async context".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

/// `for (using x of [d1, d2])`, `for (await using x of ...)` and
/// `for await (using x of g())` over an async generator that yields
/// disposables. Fuzzilli: ForOfWithUsingLoopGenerator and its three
/// relatives (CodeGenerators.swift:2912-2948), DisposableArrayGenerator and
/// AsyncIterableDisposableGenerator (:3794-3821).
pub unsafe fn GenForOfUsing(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let in_async = (*ctx).syntax.in_async && !(*ctx).syntax.in_static_block;
    let await_using = in_async && Random::Chance(r, Tunable::call(kForOfUsingAwaitUsingChance.p()));
    let for_await = in_async && Random::Coin(r);
    let count: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kForOfUsingMaxValues.p()).wrapping_sub(1), 0.5));
    let mut values = __Cr_vector_Expression_ptr_1a37f::new();
    let _values = rt::guard(&raw mut values);
    for _ in 0..count {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
            &raw mut values,
            UsingOperand(ctx, cg, await_using || for_await),
        );
    }
    let iterable: *mut Expression = if for_await && Random::Chance(r, Tunable::call(kForOfUsingGeneratorChance.p())) {
        let gen_ = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"g".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        let mut body = __Cr_vector_Statement_ptr_35b77::new();
        let _body = rt::guard(&raw mut body);
        for value in rt::values(
            __Cr_vector_Expression_ptr_1a37f::begin(&raw mut values).__i_,
            __Cr_vector_Expression_ptr_1a37f::end(&raw mut values).__i_,
        ) {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                CodeGen::Stmt(cg, Yield(t, value, false) as *mut Expression),
            );
        }
        Push(
            out,
            FunctionDecl(
                t,
                gen_,
                &mut rt::scoped(vector_string_view::new()).0,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
                /* is_async= */ true,
                /* is_generator= */ true,
            ) as *mut Statement,
        );
        GenContext::Declare(ctx, gen_, js_type::kFunction, false);
        Call(t, Id(t, gen_) as *mut Expression, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0)
            as *mut Expression
    } else {
        Array(t, &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut values)).0)
            as *mut Expression
    };
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"e".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(inner, GenContext);
    GenContext::Inner(inner, ctx, true, false);
    let _inner = rt::guard(inner);
    GenContext::Declare(inner, name, js_type::kObject, /* is_constant= */ true);
    let mut icg = CodeGen::new(inner);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(
        body,
        &raw mut icg,
        inner,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kUsingMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body_2 = rt::guard(body);
    let loop_ = ForOf(
        t,
        if await_using { variable_kind::kAwaitUsing } else { variable_kind::kUsing },
        name,
        iterable,
        Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0) as *mut Statement,
        for_await,
    ) as *mut Statement;
    if Random::Chance(r, Tunable::call(kUsingGuardChance.p())) {
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<*mut Statement> {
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
                    Builder::FreshName(
                        (*ctx).builder,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"e".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    {
                        *t_3.p() = __Cr_vector_Statement_ptr_35b77::new();
                        t_3.live()
                    },
                    std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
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
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableStackOps.min_ops".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        1.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fewest use, adopt and defer calls".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDisposableStackMaxOps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackMaxOps() {
    Tunable::ctor(
        kDisposableStackMaxOps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableStackOps.max_ops".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most use, adopt and defer calls".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDisposableStackThrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackThrowChance() {
    Tunable::ctor(
        kDisposableStackThrowChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableStackOps.throw_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a callback throws, so that the disposal makes SuppressedError chains".as_ptr(),
            __size_: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDisposableStackGeneratedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackGeneratedChance() {
    Tunable::ctor(
        kDisposableStackGeneratedChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableStackOps.generated_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a callback that does not throw has a generated body".as_ptr(),
            __size_: 68,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDisposableStackMoveChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackMoveChance() {
    Tunable::ctor(
        kDisposableStackMoveChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableStackOps.move_chance".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability of move() before the disposal".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDisposableStackDisposeChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDisposableStackDisposeChance() {
    Tunable::ctor(
        kDisposableStackDisposeChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.DisposableStackOps.dispose_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.9,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the stack is disposed at the end".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
    );
}

/// A callback for adopt() or defer(): it throws, runs generated code, or
/// stores a value. Sets *may_throw if it can throw.
pub unsafe fn StackCallback(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    is_async: bool,
    params: i32,
    may_throw: *mut bool,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, true, is_async, false);
    let _nested = rt::guard(nested);
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    for _ in 0..params {
        vector_string_view::__Cr_push_back_T_780bf(
            &raw mut names,
            Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"a".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        GenContext::Declare(nested, *vector_string_view::back(&raw mut names), js_type::kUnknown, false);
    }
    let mut inner = CodeGen::new(nested);
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    if Random::Chance(r, Tunable::call(kDisposableStackThrowChance.p())) {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            Throw(t, PlainValue(ctx, cg)) as *mut Statement,
        );
        *may_throw = true;
    } else if Random::Chance(r, Tunable::call(kDisposableStackGeneratedChance.p())) {
        {
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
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
            __Cr_vector_Statement_ptr_35b77::__Cr_op_assign_T_3184f(&raw mut body, t_1.live());
        }
        *may_throw = true;
    } else {
        let target = CodeGen::MutableVariable(&raw mut inner, js_type::kUnknown);
        if !target.is_null() {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                CodeGen::Stmt(
                    &raw mut inner,
                    Assign(t, target as *mut Expression, PlainValue(ctx, cg), assign_op::kAssign) as *mut Expression,
                ),
            );
        }
    }
    Arrow(
        t,
        &mut rt::scoped(vector_string_view::__Cr_new_T_8c437(&raw mut names)).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
        is_async,
    ) as *mut Expression
}

/// A DisposableStack (or an AsyncDisposableStack in async code) with use(),
/// adopt() and defer() calls, maybe move(), then dispose() or
/// disposeAsync(). Throwing callbacks make SuppressedError chains (gap
/// report, item 5).
pub unsafe fn GenDisposableStackOps(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    let is_async = (*ctx).syntax.in_async && !(*ctx).syntax.in_static_block && Random::Coin(r);
    Push(
        out,
        CodeGen::Declare(
            cg,
            New(
                t,
                Id(
                    t,
                    if is_async {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"AsyncDisposableStack".as_ptr(),
                            __size_: 20,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"DisposableStack".as_ptr(),
                            __size_: 15,
                            _of: std::marker::PhantomData,
                        }
                    },
                ) as *mut Expression,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
            ) as *mut Expression,
            js_type::kObject,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"st".as_ptr(),
                __size_: 2,
                _of: std::marker::PhantomData,
            },
        ),
    );
    let mut stack = LastDeclared(ctx);
    let mut may_throw = false;
    let ops = Random::Range(
        r,
        Tunable::AsInt(kDisposableStackMinOps.p()) as isize,
        Tunable::AsInt(kDisposableStackMinOps.p()).max(Tunable::AsInt(kDisposableStackMaxOps.p())) as isize,
    ) as i32;
    for _ in 0..ops {
        let call: *mut Expression;
        match Random::Index(r, 3) {
            0 => {
                // use() takes a disposable, null or undefined. It returns it.
                {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                    call = CallMethod(
                        t,
                        Id(t, stack) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"use".as_ptr(),
                            __size_: 3,
                            _of: std::marker::PhantomData,
                        },
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_1.p(),
                                initializer_list::<*mut Expression> {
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
                may_throw = true; // the dispose method may throw
            }
            1 => {
                let mut t_4 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                call = CallMethod(
                    t,
                    Id(t, stack) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"adopt".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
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
                rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                call = CallMethod(
                    t,
                    Id(t, stack) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"defer".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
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
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"move".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
                ) as *mut Expression,
                js_type::kObject,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"st".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        stack = LastDeclared(ctx);
    }
    if Random::Chance(r, Tunable::call(kDisposableStackDisposeChance.p())) {
        let mut dispose = CallMethod(
            t,
            Id(t, stack) as *mut Expression,
            if is_async {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"disposeAsync".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"dispose".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                }
            },
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ) as *mut Expression;
        if is_async {
            dispose = Await(t, dispose) as *mut Expression;
        }
        if may_throw {
            // The error is a SuppressedError when several callbacks threw.
            let error = Builder::FreshName(
                (*ctx).builder,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"e".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            );
            let suppressed = Member(
                t,
                Id(t, error) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"suppressed".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            );
            (*suppressed).optional = true; // the thrown value can be null
            {
                let mut t_9 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_7, __Cr_vector_Statement_ptr_35b77);
                let mut t_10 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_8, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                    t_7.p(),
                    initializer_list::<*mut Statement> {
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
                            __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                                t_8.p(),
                                initializer_list::<*mut Statement> {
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
                        std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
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
            Member(
                t,
                Id(t, stack) as *mut Expression,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"disposed".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            js_type::kBoolean,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"b".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    true
}

// --- GC and allocation natives ----------------------------------------------

/// The GC interval of %SetAllocationTimeout is a process-wide setting. It
/// stays for all later programs of the d8 process (REPRL). A GC after every
/// few hundred allocations makes these programs very slow. Fuzzilli uses 0.1.
pub static kAllocationTimeoutIntervalChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutIntervalChance() {
    Tunable::ctor(
        kAllocationTimeoutIntervalChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GcNative.allocation_interval_chance".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
        0.0,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that %SetAllocationTimeout sets a GC interval instead of -1".as_ptr(),
            __size_: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kAllocationTimeoutMinInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutMinInterval() {
    Tunable::ctor(
        kAllocationTimeoutMinInterval.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GcNative.allocation_min_interval".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        1e02,
        1.0,
        1e05,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"smallest allocation interval of %SetAllocationTimeout".as_ptr(),
            __size_: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kAllocationTimeoutMaxInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutMaxInterval() {
    Tunable::ctor(
        kAllocationTimeoutMaxInterval.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GcNative.allocation_max_interval".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        1e04,
        1.0,
        1e05,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest allocation interval of %SetAllocationTimeout".as_ptr(),
            __size_: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kAllocationTimeoutSmallMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutSmallMax() {
    Tunable::ctor(
        kAllocationTimeoutSmallMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GcNative.allocation_small_timeout".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        1e01,
        0.0,
        1e03,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest timeout of %SetAllocationTimeout half of the time".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kAllocationTimeoutMax: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAllocationTimeoutMax() {
    Tunable::ctor(
        kAllocationTimeoutMax.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GcNative.allocation_max_timeout".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        1e02,
        0.0,
        1e03,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest timeout of %SetAllocationTimeout".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
    );
}

/// %SetDispatchTableGCInterval(n) makes a full GC after every n new dispatch
/// handles. It is also a process-wide setting that stays for all later
/// programs of the d8 process. Fuzzilli uses 1-10, which makes these
/// programs very slow.
pub static kDispatchTableGcMinInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDispatchTableGcMinInterval() {
    Tunable::ctor(
        kDispatchTableGcMinInterval.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GcNative.dispatch_table_min_interval".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        1e02,
        1.0,
        1e05,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"smallest interval of %SetDispatchTableGCInterval".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kDispatchTableGcMaxInterval: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kDispatchTableGcMaxInterval() {
    Tunable::ctor(
        kDispatchTableGcMaxInterval.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GcNative.dispatch_table_max_interval".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        1e03,
        1.0,
        1e05,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"largest interval of %SetDispatchTableGCInterval".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kGcNativeInFunctionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kGcNativeInFunctionChance() {
    Tunable::ctor(
        kGcNativeInFunctionChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.GcNative.in_function_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that JitOptimize and LazyDeopt put a GC native into the function that they optimize"
                .as_ptr(),
            __size_: 95,
            _of: std::marker::PhantomData,
        },
    );
}

/// `%SetAllocationTimeout(interval, timeout)` with Fuzzilli's shapes
/// (V8CommonProfile.swift:117): interval -1 most of the time, small timeouts.
pub unsafe fn AllocationTimeoutArguments(ret: *mut __Cr_vector_Expression_ptr_1a37f, ctx: *mut GenContext) {
    let r = GenContext::rng(ctx);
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
    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
        ret,
        initializer_list::<*mut Expression> {
            __begin_: &[Num(t, interval as f64) as *mut Expression, Num(t, timeout as f64) as *mut Expression]
                as *const [*mut Expression; 2] as *const *mut Expression,
            __size_: 2,
        },
    );
}

/// One GC or allocation call (V8CommonProfile.swift:103-130):
/// %MajorGCForCompilerTesting(), %SetAllocationTimeout(i, t),
/// %SetDispatchTableGCInterval(n) or gc({type, execution}). This V8 has no
/// %PretenureAllocationSite (V8CommonProfile.swift:302).
pub unsafe fn GcNativeCall(ctx: *mut GenContext) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = T(ctx);
    match Random::Index(r, 4) {
        0 => Native(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"MajorGCForCompilerTesting".as_ptr(),
                __size_: 25,
                _of: std::marker::PhantomData,
            },
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ) as *mut Expression,
        1 => {
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            Native(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"SetAllocationTimeout".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    AllocationTimeoutArguments(t_1.p(), ctx);
                    t_1.live()
                },
            ) as *mut Expression
        }
        2 => {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
            Native(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"SetDispatchTableGCInterval".as_ptr(),
                    __size_: 26,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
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
                },
            ) as *mut Expression
        }
        _ => {
            let mut options = __Cr_vector_Node_ptr_bfb49::new();
            let _options = rt::guard(&raw mut options);
            if Random::Coin(r) {
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut options,
                    Prop(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"type".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                        Str(
                            t,
                            if Random::Coin(r) {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"major".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"minor".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        ) as *mut Expression,
                    ) as *mut Node,
                );
            }
            if Random::Coin(r) {
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut options,
                    Prop(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"execution".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                        Str(
                            t,
                            if Random::Coin(r) {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"sync".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"async".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        ) as *mut Expression,
                    ) as *mut Node,
                );
            }
            {
                rt::temp!(t_5, __Cr_vector_Node_ptr_bfb49);
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
                Call(
                    t,
                    Id(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"gc".as_ptr(),
                            __size_: 2,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    *t_5.p() = __Cr_vector_Node_ptr_bfb49::__Cr_new_T_8c437(&raw mut options);
                                    t_6 = [Object(t, t_5.live()) as *mut Expression];
                                    &raw const t_6
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression
            }
        }
    }
}

pub unsafe fn GenGcNative(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    Push(out, CodeGen::Stmt(cg, GcNativeCall(ctx)));
    true
}

/// `%VerifyType(v)` on a visible value, after Fuzzilli's
/// TurbofanVerifyTypeGenerator (V8CommonProfile.swift:232 at the comparison
/// commit). It checks the type that Turbofan inferred for v.
pub unsafe fn GenVerifyType(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let value = CodeGen::Variable(cg, js_type::kUnknown);
    if value.is_null() {
        return false;
    }
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    T(ctx),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"VerifyType".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [value as *mut Expression];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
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
pub unsafe fn NativeArgumentsFor(
    cg: *mut CodeGen,
    name: basic_string_view<i8, char_traits_i8>,
    args: *mut __Cr_vector_Expression_ptr_1a37f,
) -> bool {
    let ctx = CodeGen::ctx(cg);
    let t = T(ctx);
    if op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"ConstructConsString".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
    ) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
            args,
            initializer_list::<*mut Expression> {
                __begin_: &[StringOperand(ctx, cg), LongString(ctx)] as *const [*mut Expression; 2]
                    as *const *mut Expression,
                __size_: 2,
            },
        );
    } else if op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"ConstructSlicedString".as_ptr(),
            __size_: 21,
            _of: std::marker::PhantomData,
        },
    ) {
        // An integer offset into a string that is long enough to slice.
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
            args,
            initializer_list::<*mut Expression> {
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
    } else if op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"ConstructThinString".as_ptr(),
            __size_: 19,
            _of: std::marker::PhantomData,
        },
    ) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
            args,
            initializer_list::<*mut Expression> {
                __begin_: &[LongString(ctx)] as *const [*mut Expression; 1] as *const *mut Expression,
                __size_: 1,
            },
        );
    } else if op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"ConstructInternalizedString".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"InternalizeString".as_ptr(),
            __size_: 17,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"FlattenString".as_ptr(),
            __size_: 13,
            _of: std::marker::PhantomData,
        },
    ) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
            args,
            initializer_list::<*mut Expression> {
                __begin_: &[StringOperand(ctx, cg)] as *const [*mut Expression; 1] as *const *mut Expression,
                __size_: 1,
            },
        );
    } else if op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"AllocateHeapNumberWithValue".as_ptr(),
            __size_: 27,
            _of: std::marker::PhantomData,
        },
    ) {
        let value = VariableOfTypes(
            ctx,
            initializer_list::<u8> { __begin_: &[js_type::kNumber] as *const [JsType; 1] as *const JsType, __size_: 1 },
        ) as *mut Expression;
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
            args,
            initializer_list::<*mut Expression> {
                __begin_: &[if !value.is_null() { value } else { CodeGen::Number(cg) }] as *const [*mut Expression; 1]
                    as *const *mut Expression,
                __size_: 1,
            },
        );
    } else if op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"SetAllocationTimeout".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            AllocationTimeoutArguments(t_1.p(), ctx);
            __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(args, t_1.live());
        }
    } else if op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"SetDispatchTableGCInterval".as_ptr(),
            __size_: 26,
            _of: std::marker::PhantomData,
        },
    ) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_fb119(
            args,
            initializer_list::<*mut Expression> {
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

/// For JitOptimize and LazyDeopt: sometimes inserts a GC or allocation
/// native at a random position of the body of the function to optimize.
pub unsafe fn MaybeInsertGcNative(ctx: *mut GenContext, cg: *mut CodeGen, body: *mut __Cr_vector_Statement_ptr_35b77) {
    if !Random::Chance(GenContext::rng(ctx), Tunable::call(kGcNativeInFunctionChance.p())) {
        return;
    }
    // Before a final return, so that the call runs.
    let mut end = __Cr_vector_Statement_ptr_35b77::size(body);
    if end > 0 && (**__Cr_vector_Statement_ptr_35b77::back(body)).base.Is::<{ ReturnStatement::kKind }>() {
        end = end.wrapping_sub(1);
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_500a3(
        body,
        __wrap_iter::<*const *mut Statement>::new_T_56(
            __Cr_vector_Statement_ptr_35b77::begin(body)
                .__Cr_op_add_isize_const_972f5(Random::Index(GenContext::rng(ctx), end.wrapping_add(1)) as isize),
        ),
        &mut CodeGen::Stmt(cg, GcNativeCall(ctx)),
    );
}

/// The body of the UsingDecl and AwaitUsingDecl generators. It is a block
/// with a `using` (or `await using`) declaration and generated code. The
/// value is a disposable value, null or undefined.
pub unsafe fn GenUsingBlock(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    is_await: bool,
) -> bool {
    UsingBlock(ctx, cg, out, is_await)
}

/// The value declarations of values_generators.cc that cannot throw. The
/// Prefix mutator uses them in addition to its own list.
pub unsafe fn CannotThrowValueGenerators() -> *const vector_string {
    if CannotThrowValueGenerators_names_guard.begin() {
        *CannotThrowValueGenerators_names.p() = {
            rt::temp!(t_2, [basic_string<i8>; 7]);
            let p_1 = rt::operator_new(size_of::<vector_string>()) as *mut vector_string;
            let a_3 = t_2.p() as *mut basic_string<i8>;
            <basic_string<i8>>::ctor_0(a_3, c"BuiltinInstanceDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_3.add(1), c"ConstructorFunctionDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_3.add(2), c"IterableDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_3.add(3), c"DisposableDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_3.add(4), c"AsyncDisposableDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_3.add(5), c"ResizableBufferDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            <basic_string<i8>>::ctor_0(a_3.add(6), c"SpecialValueDecl".as_ptr(), rt::zeroed!(allocator<i8>));
            vector_string::__Cr_ctor_initializer_list_string_a6bf0(
                p_1,
                initializer_list::<basic_string<i8>> { __begin_: t_2.live() as *const basic_string<i8>, __size_: 7 },
            );
            p_1
        };
        CannotThrowValueGenerators_names_guard.end();
    }
    *CannotThrowValueGenerators_names.p()
}

pub static CannotThrowValueGenerators_names: rt::Global<*const vector_string> = rt::Global::zeroed();

pub static CannotThrowValueGenerators_names_guard: rt::StaticGuard = rt::StaticGuard::new();

/// Registers the generators of values_generators.cc.
pub unsafe fn AddValueGenerators(add: *const function_fn) {
    // Value declarations that cannot throw (Fuzzilli's useInPrefix
    // generators). The Prefix mutator uses them too.
    function_fn::call(
        add,
        c"BuiltinInstanceDecl".as_ptr(),
        c"let o = new Map() / new WeakSet() / new Array(n) / Promise.resolve(v) / new TypeError(m)".as_ptr(),
        2.0,
        kNoRequirement,
        Some(GenBuiltinInstanceDecl),
    );
    function_fn::call(
        add,
        c"ConstructorFunctionDecl".as_ptr(),
        c"function C(a) { this.x = a; ... } and 1-4 new C(...)".as_ptr(),
        2.0,
        kNoRequirement,
        Some(GenConstructorFunctionDecl),
    );
    function_fn::call(
        add,
        c"IterableDecl".as_ptr(),
        c"let it = { [Symbol.iterator]() {...} }".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenIterableDecl),
    );
    function_fn::call(
        add,
        c"DisposableDecl".as_ptr(),
        c"let d = { [Symbol.dispose]() {...} } or a class instance".as_ptr(),
        1.0,
        kRecursive,
        Some(GenDisposableDecl),
    );
    function_fn::call(
        add,
        c"AsyncDisposableDecl".as_ptr(),
        c"let ad = { [Symbol.asyncDispose]() {...} } or a class instance".as_ptr(),
        1.0,
        kRecursive,
        Some(GenAsyncDisposableDecl),
    );
    function_fn::call(
        add,
        c"ResizableBufferDecl".as_ptr(),
        c"let rab = new ArrayBuffer(n, {maxByteLength: m}) (or a growable SharedArrayBuffer) and a view".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenResizableBufferDecl),
    );
    // Operations on the new kinds of values.
    function_fn::call(add, c"ResizableBuffer".as_ptr(), c"resizable or growable buffer with typed array and DataView views, accesses at the edges, resize/grow, builtins, sometimes optimized".as_ptr(), 1.0, kNoRequirement, Some(GenResizableBuffer));
    function_fn::call(
        add,
        c"ForOfUsing".as_ptr(),
        c"for (using x of [d, ...]) / for (await using ...) / for await (using x of asyncGen())".as_ptr(),
        1.0,
        kRecursive,
        Some(GenForOfUsing),
    );
    function_fn::call(
        add,
        c"DisposableStackOps".as_ptr(),
        c"new DisposableStack(): use/adopt/defer, move, dispose (or the async variant)".as_ptr(),
        1.0,
        kRecursive,
        Some(GenDisposableStackOps),
    );
    function_fn::call(add, c"GcNative".as_ptr(), c"%MajorGCForCompilerTesting() / %SetAllocationTimeout(i, t) / %SetDispatchTableGCInterval(n) / gc({type, execution})".as_ptr(), 0.5, kNoRequirement, Some(GenGcNative));
    function_fn::call(
        add,
        c"VerifyType".as_ptr(),
        c"%VerifyType(v)".as_ptr(),
        0.3,
        kNoRequirement,
        Some(GenVerifyType),
    );
    function_fn::call(
        add,
        c"SpecialValueDecl".as_ptr(),
        c"let v = %GetHoleNaN() / %ConstructThinString(s) / %WasmStruct() ...".as_ptr(),
        1.0,
        kNoRequirement,
        Some(GenSpecialValueDecl),
    );
}
