// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/shapes_generators.cc, experimental/redline/generators/shapes_generators.h

use crate::experimental::redline::copies::lib::__algorithm::find::find_d83f;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Statement_ptr_ptr, op_eq___wrap_iter_string_view_ptr_ref,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Expression_ptr, vector_GenContext, vector_JsType, vector_Node_ptr, vector_ShapesGenerator,
    vector_Statement_ptr, vector_SwitchCase_ptr, vector_Variable, vector_VariableDeclarator_ptr,
    vector_vector_Statement_ptr,
};
use crate::experimental::redline::copies::lib::initializer_list::{
    initializer_list_Expression_ptr, initializer_list_ImitationKind, initializer_list_Node_ptr,
    initializer_list_ShapesGenerator, initializer_list_Statement_ptr, initializer_list_SwitchCase_ptr,
    initializer_list_UnaryOp,
};
use crate::experimental::redline::core_::ast_builder::{
    Array, Arrow, ArrowExpr, Assign, Binary, Block, Bool, Break, Call, CallMethod, Case, Class, ClassDecl, ClassField,
    ClassMethod, Const, Continue, CountedLoop, Declare, For, ForOf, Function, FunctionDecl, Id, If, Index, Labeled,
    Let, Logical, Member, Method, Native, New, Null, Num, Object, Prop, Prop_Expression_ptr, Return, Seq, Spread, Str,
    Switch, Template, Throw, Try, Unary, Update, While, Yield,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, js_type};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    BlockStatement, Expression, FunctionExpression, Node, Property, Statement, SwitchCase, TryStatement, UnaryOp,
    assign_op, binary_op, method_kind, unary_op, update_op, variable_kind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, IsIdentifierName};
use crate::experimental::redline::generators::generator::{GenContext, kNoRequirement, kRecursive};
use crate::lib::initializer_list::{initializer_list_const_i8_ptr, initializer_list_string_view};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::copies::lib::__vector::vector::vector_string_view;

pub unsafe fn T(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn Push(out: *mut vector_Statement_ptr, s: *mut Statement) -> *mut Statement {
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const s);
    s
}

// The name that the last cg.Declare() or ctx.Declare() registered.
pub unsafe fn LastDeclared(ctx: *mut GenContext) -> string_view {
    (*vector_Variable::front(&raw mut (*ctx).visible)).name
}

// The type guess of the visible variable `name`.
pub unsafe fn TypeOf(ctx: *mut GenContext, name: string_view) -> JsType {
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if op_eq_i8_char_traits_i8_1((*v).name, name) {
            return (*v).type_;
        }
    }
    js_type::kUnknown
}

// The context of the body of an object-literal method at this position.
pub unsafe fn MethodContext(ret: *mut GenContext, ctx: *const GenContext) {
    GenContext::Nested(ret, ctx, true, false, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.in_method = true;
    _nested.forget();
}

// The context of a class field initializer at this position: strict code
// with `this`, but without `arguments`.
pub unsafe fn FieldContext(ret: *mut GenContext, ctx: *const GenContext) {
    GenContext::Nested(ret, ctx, true, true, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_class_field = true;
    (*ret).syntax.has_arguments = false;
    (*ret).syntax.in_method = true;
    (*ret).syntax.has_super_class = true;
    _nested.forget();
}

// A property name that is an identifier and not __proto__.
pub unsafe fn PlainName(cg: *mut CodeGen) -> string_view {
    let name = CodeGen::PropertyName(cg);
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"__proto__".as_ptr(), __size_: 9 })
        || !IsIdentifierName(name)
    {
        string_view { __data_: c"x".as_ptr(), __size_: 1 }
    } else {
        name
    }
}

pub static kImitationMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kImitationMaxStatements() {
    Tunable::ctor(
        kImitationMaxStatements.p(),
        string_view { __data_: c"generators.Imitation.max_statements".as_ptr(), __size_: 35 },
        3.0,
        0.0,
        16.0,
        string_view {
            __data_: c"most generated statements in the body of an imitation hook or class".as_ptr(),
            __size_: 67,
        },
    );
}

pub static kImitationToPrimitiveChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kImitationToPrimitiveChance() {
    Tunable::ctor(
        kImitationToPrimitiveChance.p(),
        string_view { __data_: c"generators.Imitation.to_primitive_chance".as_ptr(), __size_: 40 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a primitive imitation uses Symbol.toPrimitive instead of valueOf".as_ptr(),
            __size_: 81,
        },
    );
}

pub static kImitationSubclassChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kImitationSubclassChance() {
    Tunable::ctor(kImitationSubclassChance.p(), string_view { __data_: c"generators.Imitation.subclass_chance".as_ptr(), __size_: 36 }, 0.5, 0.0, 1.0, string_view { __data_: c"probability that an object imitation is an instance of a class that extends the constructor of the original".as_ptr(), __size_: 107 });
}

pub static kImitationClassExpressionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kImitationClassExpressionChance() {
    Tunable::ctor(
        kImitationClassExpressionChance.p(),
        string_view { __data_: c"generators.Imitation.class_expression_chance".as_ptr(), __size_: 44 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability that the subclass is a class expression".as_ptr(), __size_: 51 },
    );
}

pub static kImitationMaxMembers: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kImitationMaxMembers() {
    Tunable::ctor(
        kImitationMaxMembers.p(),
        string_view { __data_: c"generators.Imitation.max_members".as_ptr(), __size_: 32 },
        2.0,
        0.0,
        16.0,
        string_view {
            __data_: c"most members of the subclass or properties of the literal beside __proto__".as_ptr(),
            __size_: 74,
        },
    );
}

pub static kImitationTrapChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kImitationTrapChance() {
    Tunable::ctor(
        kImitationTrapChance.p(),
        string_view { __data_: c"generators.Imitation.trap_chance".as_ptr(), __size_: 32 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that a function imitation proxy gets a forwarding trap instead of an empty handler"
                .as_ptr(),
            __size_: 94,
        },
    );
}

pub static kImitationUseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kImitationUseChance() {
    Tunable::ctor(
        kImitationUseChance.p(),
        string_view { __data_: c"generators.Imitation.use_chance".as_ptr(), __size_: 31 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the imitation replaces the original in one operation right away".as_ptr(),
            __size_: 80,
        },
    );
}

// The kind of stand-in that ImitationGenerator builds for a value.
pub type ImitationKind = i32;
pub mod imitation_kind {
    pub const kPrimitive: i32 = 0;
    pub const kFunction: i32 = 1;
    pub const kObject: i32 = 2;
}

pub unsafe fn KindOf(type_: JsType, r: *mut Random) -> ImitationKind {
    match type_ {
        js_type::kNumber
        | js_type::kString
        | js_type::kBoolean
        | js_type::kBigInt
        | js_type::kSymbol
        | js_type::kNullish => imitation_kind::kPrimitive,
        js_type::kFunction | js_type::kClass => imitation_kind::kFunction,
        js_type::kUnknown => Random::Pick_ImitationKind(
            r,
            initializer_list_ImitationKind {
                __begin_: &[imitation_kind::kPrimitive, imitation_kind::kFunction, imitation_kind::kObject]
                    as *const [ImitationKind; 3] as *const ImitationKind,
                __size_: 3,
            },
        ),
        _ => imitation_kind::kObject,
    }
}

// `{valueOf() {...; return v;}}` or `{[Symbol.toPrimitive](hint) {...}}`.
pub unsafe fn PrimitiveImitation(ctx: *mut GenContext, orig: string_view) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    rt::large!(nested, GenContext);
    MethodContext(nested, ctx);
    let _nested = rt::guard(nested);
    let to_primitive = Random::Chance(r, Tunable::call(kImitationToPrimitiveChance.p()));
    let mut params = vector_string_view::new();
    let _params = rt::guard(&raw mut params);
    if to_primitive {
        vector_string_view::__Cr_push_back_string_view_ref_3b6a1(
            &raw mut params,
            &mut Builder::FreshName((*ctx).builder, string_view { __data_: c"hint".as_ptr(), __size_: 4 }),
        );
        GenContext::Declare(nested, *vector_string_view::back(&raw mut params), js_type::kString, false);
    }
    let mut inner = CodeGen::new(nested);
    let mut body = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut body,
        &raw mut inner,
        nested,
        Random::SmallCount(r, Tunable::AsInt(kImitationMaxStatements.p()), 0.5),
    );
    let _body = rt::guard(&raw mut body);
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
        &raw mut body,
        &mut (Return(t, Id(t, orig) as *mut Expression) as *mut Statement),
    );
    let fn_: *mut FunctionExpression = {
        rt::temp!(t_1, vector_string_view);
        rt::temp!(t_2, vector_Statement_ptr);
        Function(
            t,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            {
                vector_string_view::ctor(t_1.p(), &raw const params);
                t_1.live()
            },
            {
                *t_2.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body);
                t_2.live()
            },
            false,
            false,
        )
    };
    if !to_primitive {
        return {
            let mut t_4 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, vector_Node_ptr);
            vector_Node_ptr::ctor_initializer_list_Node_ptr(
                t_3.p(),
                initializer_list_Node_ptr {
                    __begin_: {
                        t_4 = [Method(t, string_view { __data_: c"valueOf".as_ptr(), __size_: 7 }, fn_) as *mut Node];
                        &raw const t_4
                    } as *const *mut Node,
                    __size_: 1,
                },
            );
            Object(t, t_3.live()) as *mut Expression
        };
    }
    let hook = Prop_Expression_ptr(
        t,
        Member(
            t,
            Id(t, string_view { __data_: c"Symbol".as_ptr(), __size_: 6 }) as *mut Expression,
            string_view { __data_: c"toPrimitive".as_ptr(), __size_: 11 },
        ) as *mut Expression,
        fn_ as *mut Expression,
        true,
    );
    (*hook).method = true;
    {
        let mut t_6 = rt::room!([*mut Node; 1]);
        rt::temp!(t_5, vector_Node_ptr);
        vector_Node_ptr::ctor_initializer_list_Node_ptr(
            t_5.p(),
            initializer_list_Node_ptr {
                __begin_: {
                    t_6 = [hook as *mut Node];
                    &raw const t_6
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_5.live()) as *mut Expression
    }
}

// A handler trap that runs generated code and then forwards to Reflect.
pub unsafe fn ForwardingTrap(ctx: *mut GenContext) -> *mut Property {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let trap: *const ForwardingTrap_Trap = (ForwardingTrap_kTraps.p() as *const ForwardingTrap_Trap)
        .add(Random::Index(r, size_of::<[ForwardingTrap_Trap; 6]>() / size_of::<ForwardingTrap_Trap>()));
    rt::large!(nested, GenContext);
    MethodContext(nested, ctx);
    let _nested = rt::guard(nested);
    let mut params = vector_string_view::new();
    let _params = rt::guard(&raw mut params);
    let mut i: i32 = 0;
    while i < (*trap).params {
        vector_string_view::__Cr_push_back_string_view_ref_3b6a1(
            &raw mut params,
            &mut Builder::FreshName(
                (*ctx).builder,
                string_view::__Cr_new_i8_ptr_1bb49(if i == 0 { c"target".as_ptr() } else { c"a".as_ptr() }),
            ),
        );
        GenContext::Declare(
            nested,
            *vector_string_view::back(&raw mut params),
            if i == 0 { js_type::kFunction } else { js_type::kUnknown },
            false,
        );
        i = i.wrapping_add(1);
    }
    let mut inner = CodeGen::new(nested);
    let mut body = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut body,
        &raw mut inner,
        nested,
        Random::SmallCount(r, Tunable::AsInt(kImitationMaxStatements.p()), 0.5),
    );
    let _body = rt::guard(&raw mut body);
    let mut args = vector_Expression_ptr::new();
    let _args = rt::guard(&raw mut args);
    vector_Expression_ptr::reserve(&raw mut args, vector_string_view::size(&raw const params));
    for p in rt::values(vector_string_view::begin(&raw mut params).__i_, vector_string_view::end(&raw mut params).__i_)
    {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
            &raw mut args,
            &mut (Id(t, p) as *mut Expression),
        );
    }
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
        &raw mut body,
        &mut (Return(
            t,
            CallMethod(
                t,
                Id(t, string_view { __data_: c"Reflect".as_ptr(), __size_: 7 }) as *mut Expression,
                string_view::__Cr_new_i8_ptr_1bb49((*trap).name),
                &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
            ) as *mut Expression,
        ) as *mut Statement),
    );
    {
        rt::temp!(t_1, vector_string_view);
        rt::temp!(t_2, vector_Statement_ptr);
        Method(
            t,
            string_view::__Cr_new_i8_ptr_1bb49((*trap).name),
            Function(
                t,
                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                {
                    vector_string_view::ctor(t_1.p(), &raw const params);
                    t_1.live()
                },
                {
                    *t_2.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body);
                    t_2.live()
                },
                false,
                false,
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForwardingTrap_Trap {
    pub name: *const i8,
    pub params: i32,
}

pub static ForwardingTrap_kTraps: rt::Const<[ForwardingTrap_Trap; 6]> = rt::Const::new([
    ForwardingTrap_Trap { name: c"apply".as_ptr(), params: 3 },
    ForwardingTrap_Trap { name: c"construct".as_ptr(), params: 3 },
    ForwardingTrap_Trap { name: c"get".as_ptr(), params: 3 },
    ForwardingTrap_Trap { name: c"has".as_ptr(), params: 2 },
    ForwardingTrap_Trap { name: c"set".as_ptr(), params: 4 },
    ForwardingTrap_Trap { name: c"ownKeys".as_ptr(), params: 1 },
]);

// Members of a class that extends the constructor of the original. They are
// fields, methods and getters with shared names. Thus they can shadow the
// members of the original.
pub unsafe fn SubclassMembers(ret: *mut vector_Node_ptr, ctx: *mut GenContext, cg: *mut CodeGen) {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    *ret = vector_Node_ptr::new();
    let _members = rt::guard(ret);
    let n = Random::SmallCount(r, Tunable::AsInt(kImitationMaxMembers.p()), 0.5);
    for _ in 0..n {
        let mut name = PlainName(cg);
        if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"constructor".as_ptr(), __size_: 11 }) {
            // A class element with this name is the constructor or an error.
            name = string_view { __data_: c"x".as_ptr(), __size_: 1 };
        }
        rt::large!(nested, GenContext);
        MethodContext(nested, ctx);
        let _nested = rt::guard(nested);
        (*nested).syntax.strict = true;
        (*nested).syntax.has_super_class = true;
        let mut inner = CodeGen::new(nested);
        match Random::Index(r, 3) {
            0 => {
                rt::large!(field, GenContext);
                FieldContext(field, ctx);
                let _field = rt::guard(field);
                let mut fcg = CodeGen::new(field);
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    ret,
                    &mut (ClassField(t, name, CodeGen::Value(&raw mut fcg, js_type::kUnknown, 1), false) as *mut Node),
                );
            }
            1 => {
                let mut body = rt::room!(vector_Statement_ptr);
                CodeGen::Body(
                    &raw mut body,
                    &raw mut inner,
                    nested,
                    Random::SmallCount(r, Tunable::AsInt(kImitationMaxStatements.p()), 0.5),
                );
                let _body = rt::guard(&raw mut body);
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                    &raw mut body,
                    &mut (Return(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement),
                );
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    ret,
                    &mut (ClassMethod(
                        t,
                        name,
                        Function(
                            t,
                            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                            &mut rt::scoped(vector_string_view::new()).0,
                            &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
                            false,
                            false,
                        ),
                        method_kind::kGet,
                        false,
                    ) as *mut Node),
                );
            }
            _ => {
                let mut params = rt::room!(vector_Expression_ptr);
                CodeGen::Parameters(
                    &raw mut params,
                    cg,
                    nested,
                    1,
                    string_view { __data_: c"a".as_ptr(), __size_: 1 },
                    std::ptr::null_mut::<vector_string_view>(),
                    std::ptr::null_mut::<vector_JsType>(),
                );
                let _params = rt::guard(&raw mut params);
                let mut body = rt::room!(vector_Statement_ptr);
                CodeGen::Body(
                    &raw mut body,
                    &raw mut inner,
                    nested,
                    Random::SmallCount(r, Tunable::AsInt(kImitationMaxStatements.p()), 0.5),
                );
                let _body_2 = rt::guard(&raw mut body);
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                    &raw mut body,
                    &mut (Return(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement),
                );
                let fn_ = Function(
                    t,
                    string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                    &mut rt::scoped(vector_string_view::new()).0,
                    &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0,
                    false,
                    false,
                );
                vector_Expression_ptr::op_assign(&raw mut (*fn_).base_FunctionData.params, &raw mut params);
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    ret,
                    &mut (ClassMethod(t, name, fn_, method_kind::kMethod, false) as *mut Node),
                );
            }
        }
    }
    _members.forget();
}

pub unsafe fn GenImitation(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let mut orig = string_view::__Cr_new_41bb1();
    let id = CodeGen::Variable(cg, js_type::kUnknown);
    if !id.is_null() {
        orig = (*id).name;
    } else {
        // Missing data is normal: imitate a new value.
        let value = CodeGen::Value(cg, js_type::kUnknown, 0);
        Push(
            out,
            CodeGen::Declare(
                cg,
                value,
                Builder::GuessType_Expression_ptr(value),
                string_view { __data_: c"v".as_ptr(), __size_: 1 },
            ),
        );
        orig = LastDeclared(ctx);
    }
    let type_ = TypeOf(ctx, orig);
    match KindOf(type_, r) {
        imitation_kind::kPrimitive => {
            Push(
                out,
                CodeGen::Declare(
                    cg,
                    PrimitiveImitation(ctx, orig),
                    js_type::kObject,
                    string_view { __data_: c"w".as_ptr(), __size_: 1 },
                ),
            );
        }
        imitation_kind::kFunction => {
            let mut handler = vector_Node_ptr::new();
            let _handler = rt::guard(&raw mut handler);
            if Random::Chance(r, Tunable::call(kImitationTrapChance.p())) {
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    &raw mut handler,
                    &mut (ForwardingTrap(ctx) as *mut Node),
                );
            }
            let proxy: *mut Expression = {
                rt::temp!(t_2, vector_Node_ptr);
                let mut t_3 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_1, vector_Expression_ptr);
                New(t, Id(t, string_view { __data_: c"Proxy".as_ptr(), __size_: 5 }) as *mut Expression, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_1.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_3 = [
                                    Id(t, orig) as *mut Expression,
                                    Object(t, {
                                        vector_Node_ptr::ctor(t_2.p(), &raw const handler);
                                        t_2.live()
                                    }) as *mut Expression,
                                ];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                }) as *mut Expression
            };
            // A proxy of a primitive throws, and the type of a variable is a guess.
            CodeGen::DeclareMaybeGuarded(
                cg,
                out,
                proxy,
                js_type::kFunction,
                string_view { __data_: c"w".as_ptr(), __size_: 1 },
                if type_ == js_type::kUnknown { 1.0 } else { 0.0 },
            );
        }
        imitation_kind::kObject => {
            if Random::Chance(r, Tunable::call(kImitationSubclassChance.p())) {
                // class extends orig.constructor {...}, then new. The constructor can
                // be missing or reject the arguments, so both steps are guarded.
                let super_class = Member(
                    t,
                    Id(t, orig) as *mut Expression,
                    string_view { __data_: c"constructor".as_ptr(), __size_: 11 },
                ) as *mut Expression;
                let mut members = rt::room!(vector_Node_ptr);
                SubclassMembers(&raw mut members, ctx, cg);
                let _members = rt::guard(&raw mut members);
                let mut cls: *mut Expression = std::ptr::null_mut::<Expression>();
                if Random::Chance(r, Tunable::call(kImitationClassExpressionChance.p())) {
                    cls = Class(
                        t,
                        string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                        super_class,
                        &mut rt::scoped(vector_Node_ptr::new_vector_Node_ptr_ref(&raw mut members)).0,
                    ) as *mut Expression;
                } else {
                    let name = Builder::FreshName((*ctx).builder, string_view { __data_: c"C".as_ptr(), __size_: 1 });
                    let mut guarded = rt::room!(vector_Statement_ptr);
                    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                        &raw mut guarded,
                        initializer_list_Statement_ptr {
                            __begin_: &[ClassDecl(
                                t,
                                name,
                                super_class,
                                &mut rt::scoped(vector_Node_ptr::new_vector_Node_ptr_ref(&raw mut members)).0,
                            ) as *mut Statement] as *const [*mut Statement; 1]
                                as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    let _guarded = rt::guard(&raw mut guarded);
                    let holder = Builder::FreshName((*ctx).builder, string_view { __data_: c"C".as_ptr(), __size_: 1 });
                    Push(out, Let(t, holder, std::ptr::null_mut::<Expression>()) as *mut Statement);
                    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                        &raw mut guarded,
                        &mut CodeGen::Stmt(
                            cg,
                            Assign(
                                t,
                                Id(t, holder) as *mut Expression,
                                Id(t, name) as *mut Expression,
                                assign_op::kAssign,
                            ) as *mut Expression,
                        ),
                    );
                    Push(
                        out,
                        Try(
                            t,
                            &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut guarded)).0,
                            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                            &mut rt::scoped(vector_Statement_ptr::new()).0,
                            std::ptr::null_mut::<vector_Statement_ptr>(),
                        ) as *mut Statement,
                    );
                    GenContext::Declare(ctx, holder, js_type::kClass, false);
                    cls = Id(t, holder) as *mut Expression;
                }
                {
                    rt::temp!(t_4, vector_Expression_ptr);
                    CodeGen::DeclareMaybeGuarded(
                        cg,
                        out,
                        New(t, cls, {
                            CodeGen::Arguments_i32(t_4.p(), cg, 0, 2);
                            t_4.live()
                        }) as *mut Expression,
                        js_type::kObject,
                        string_view { __data_: c"w".as_ptr(), __size_: 1 },
                        1.0,
                    );
                }
            } else {
                let mut properties = rt::room!(vector_Node_ptr);
                vector_Node_ptr::ctor_initializer_list_Node_ptr(
                    &raw mut properties,
                    initializer_list_Node_ptr {
                        __begin_: &[Prop(
                            t,
                            string_view { __data_: c"__proto__".as_ptr(), __size_: 9 },
                            Id(t, orig) as *mut Expression,
                        ) as *mut Node] as *const [*mut Node; 1] as *const *mut Node,
                        __size_: 1,
                    },
                );
                let _properties = rt::guard(&raw mut properties);
                let n = Random::SmallCount(r, Tunable::AsInt(kImitationMaxMembers.p()), 0.5);
                for _ in 0..n {
                    vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                        &raw mut properties,
                        &mut (Prop(t, PlainName(cg), CodeGen::Value(cg, js_type::kUnknown, 1)) as *mut Node),
                    );
                }
                Push(
                    out,
                    CodeGen::Declare(
                        cg,
                        Object(t, &mut rt::scoped(vector_Node_ptr::new_vector_Node_ptr_ref(&raw mut properties)).0)
                            as *mut Expression,
                        js_type::kObject,
                        string_view { __data_: c"w".as_ptr(), __size_: 1 },
                    ),
                );
            }
        }
        _ => {}
    }
    if Random::Chance(r, Tunable::call(kImitationUseChance.p())) {
        // Use the imitation where the original fits: a conversion, a property
        // load, a comparison or a call.
        let w = Id(t, LastDeclared(ctx)) as *mut Expression;
        let mut use_: *mut Expression = std::ptr::null_mut::<Expression>();
        match Random::Index(r, 4) {
            0 => {
                use_ = Binary(t, CodeGen::RandomArithmeticOp(r), w, CodeGen::Value(cg, js_type::kNumber, 1))
                    as *mut Expression;
            }
            1 => {
                let mut t_7 = rt::room!([string_view; 2]);
                rt::temp!(t_5, vector_string_view);
                let mut t_8 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_6, vector_Expression_ptr);
                vector_string_view::ctor_initializer_list_string_view(
                    t_5.p(),
                    initializer_list_string_view {
                        __begin_: {
                            t_7 = [
                                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                            ];
                            &raw const t_7
                        } as *const string_view,
                        __size_: 2,
                    },
                );
                use_ = Template(t, t_5.live(), {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_6.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_8 = [w];
                                &raw const t_8
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_6.live()
                }) as *mut Expression;
            }
            2 => {
                use_ = CodeGen::Property(cg, w);
            }
            _ => {
                use_ = Binary(t, CodeGen::RandomComparisonOp(r), w, Id(t, orig) as *mut Expression) as *mut Expression;
            }
        }
        CodeGen::DeclareMaybeGuarded(
            cg,
            out,
            use_,
            js_type::kUnknown,
            string_view { __data_: c"v".as_ptr(), __size_: 1 },
            1.0,
        );
    }
    true
}

pub static kLiteralFactoryMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFactoryMaxParams() {
    Tunable::ctor(
        kLiteralFactoryMaxParams.p(),
        string_view { __data_: c"generators.LiteralFactory.max_params".as_ptr(), __size_: 36 },
        3.0,
        0.0,
        8.0,
        string_view { __data_: c"most parameters of the factory function".as_ptr(), __size_: 39 },
    );
}

pub static kLiteralFactoryMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFactoryMaxStatements() {
    Tunable::ctor(
        kLiteralFactoryMaxStatements.p(),
        string_view { __data_: c"generators.LiteralFactory.max_statements".as_ptr(), __size_: 40 },
        3.0,
        0.0,
        16.0,
        string_view { __data_: c"most generated statements before the returned literal".as_ptr(), __size_: 53 },
    );
}

pub static kLiteralFactoryMinCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFactoryMinCalls() {
    Tunable::ctor(
        kLiteralFactoryMinCalls.p(),
        string_view { __data_: c"generators.LiteralFactory.min_calls".as_ptr(), __size_: 35 },
        5.0,
        1.0,
        1e02,
        string_view { __data_: c"fewest calls of the factory".as_ptr(), __size_: 27 },
    );
}

pub static kLiteralFactoryMaxCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFactoryMaxCalls() {
    Tunable::ctor(
        kLiteralFactoryMaxCalls.p(),
        string_view { __data_: c"generators.LiteralFactory.max_calls".as_ptr(), __size_: 35 },
        1e01,
        1.0,
        1e02,
        string_view { __data_: c"most calls of the factory".as_ptr(), __size_: 25 },
    );
}

pub static kLiteralFactoryArrayChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFactoryArrayChance() {
    Tunable::ctor(
        kLiteralFactoryArrayChance.p(),
        string_view { __data_: c"generators.LiteralFactory.array_chance".as_ptr(), __size_: 38 },
        0.25,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the factory returns an array literal instead of an object literal".as_ptr(),
            __size_: 82,
        },
    );
}

pub static kLiteralFactoryParamValueChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFactoryParamValueChance() {
    Tunable::ctor(
        kLiteralFactoryParamValueChance.p(),
        string_view { __data_: c"generators.LiteralFactory.param_value_chance".as_ptr(), __size_: 44 },
        0.6,
        0.0,
        1.0,
        string_view { __data_: c"probability that a value of the literal is a parameter".as_ptr(), __size_: 54 },
    );
}

pub static kLiteralFactoryMaxFields: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFactoryMaxFields() {
    Tunable::ctor(
        kLiteralFactoryMaxFields.p(),
        string_view { __data_: c"generators.LiteralFactory.max_fields".as_ptr(), __size_: 36 },
        5.0,
        1.0,
        32.0,
        string_view { __data_: c"most fields or elements of the returned literal".as_ptr(), __size_: 47 },
    );
}

pub static kLiteralFactoryCollectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLiteralFactoryCollectChance() {
    Tunable::ctor(
        kLiteralFactoryCollectChance.p(),
        string_view { __data_: c"generators.LiteralFactory.collect_chance".as_ptr(), __size_: 40 },
        0.7,
        0.0,
        1.0,
        string_view { __data_: c"probability that the loop collects the results in an array".as_ptr(), __size_: 58 },
    );
}

pub unsafe fn GenLiteralFactory(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let mut t = T(ctx);
    let name = Builder::FreshName((*ctx).builder, string_view { __data_: c"mk".as_ptr(), __size_: 2 });
    rt::large!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, false, false);
    let _nested = rt::guard(nested);
    let mut params = vector_string_view::new();
    let _params = rt::guard(&raw mut params);
    let np = Random::Range(r, 0, Tunable::AsInt(kLiteralFactoryMaxParams.p()) as isize) as i32;
    for _ in 0..np {
        vector_string_view::__Cr_push_back_string_view_ref_3b6a1(
            &raw mut params,
            &mut Builder::FreshName((*ctx).builder, string_view { __data_: c"a".as_ptr(), __size_: 1 }),
        );
        GenContext::Declare(nested, *vector_string_view::back(&raw mut params), js_type::kUnknown, false);
    }
    let mut inner = CodeGen::new(nested);
    let mut body = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut body,
        &raw mut inner,
        nested,
        Random::SmallCount(r, Tunable::AsInt(kLiteralFactoryMaxStatements.p()), 0.5),
    );
    let _body = rt::guard(&raw mut body);
    // The values of the literal: mostly the parameters, so that each call
    // makes the same shape with other values.
    let value = GenLiteralFactory_Lambda { params: &raw mut params, r, t: &raw mut t, inner: &raw mut inner };
    let fields: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kLiteralFactoryMaxFields.p()).wrapping_sub(1), 0.5));
    let mut literal: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kLiteralFactoryArrayChance.p())) {
        let mut elements = vector_Expression_ptr::new();
        let _elements = rt::guard(&raw mut elements);
        for _ in 0..fields {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut elements,
                &mut GenLiteralFactory_Lambda::call(&raw const value),
            );
        }
        literal = Array(t, &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut elements)).0)
            as *mut Expression;
    } else {
        let mut properties = vector_Node_ptr::new();
        let _properties = rt::guard(&raw mut properties);
        let mut used = vector_string_view::new();
        let _used = rt::guard(&raw mut used);
        for _ in 0..fields {
            let key = PlainName(cg);
            if !op_eq___wrap_iter_string_view_ptr_ref(
                find_d83f(
                    vector_string_view::begin(&raw mut used),
                    vector_string_view::end(&raw mut used),
                    &raw const key,
                ),
                vector_string_view::end(&raw mut used),
            ) {
                continue;
            }
            vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut used, &raw const key);
            vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                &raw mut properties,
                &mut (Prop(t, key, GenLiteralFactory_Lambda::call(&raw const value)) as *mut Node),
            );
        }
        literal = Object(t, &mut rt::scoped(vector_Node_ptr::new_vector_Node_ptr_ref(&raw mut properties)).0)
            as *mut Expression;
    }
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
        &raw mut body,
        &mut (Return(t, literal) as *mut Statement),
    );
    {
        rt::temp!(t_1, vector_string_view);
        rt::temp!(t_2, vector_Statement_ptr);
        Push(
            out,
            FunctionDecl(
                t,
                name,
                {
                    vector_string_view::ctor(t_1.p(), &raw const params);
                    t_1.live()
                },
                {
                    *t_2.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body);
                    t_2.live()
                },
                false,
                false,
            ) as *mut Statement,
        )
    };
    GenContext::Declare(ctx, name, js_type::kFunction, false);
    // The calls: a loop whose counter and the visible values are the
    // arguments.
    let min_calls = Tunable::AsInt(kLiteralFactoryMinCalls.p());
    let calls =
        Random::Range(r, min_calls as isize, min_calls.max(Tunable::AsInt(kLiteralFactoryMaxCalls.p())) as isize)
            as i32;
    let counter = Builder::FreshName((*ctx).builder, string_view { __data_: c"i".as_ptr(), __size_: 1 });
    rt::large!(loop_, GenContext);
    GenContext::Inner(loop_, ctx, true, false);
    let _loop = rt::guard(loop_);
    GenContext::Declare(loop_, counter, js_type::kNumber, true);
    let mut lcg = CodeGen::new(loop_);
    let mut args = vector_Expression_ptr::new();
    let _args = rt::guard(&raw mut args);
    for _ in 0..np {
        vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
            &raw mut args,
            &mut if Random::Coin(r) {
                Id(t, counter) as *mut Expression
            } else {
                CodeGen::Value(&raw mut lcg, js_type::kUnknown, 1)
            },
        );
    }
    let call = Call(
        t,
        Id(t, name) as *mut Expression,
        &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
    ) as *mut Expression;
    let mut loop_body: *mut Statement = std::ptr::null_mut::<Statement>();
    if Random::Chance(r, Tunable::call(kLiteralFactoryCollectChance.p())) {
        let results = Builder::FreshName((*ctx).builder, string_view { __data_: c"objs".as_ptr(), __size_: 4 });
        Push(
            out,
            Const(t, results, Array(t, &mut rt::scoped(vector_Expression_ptr::new()).0) as *mut Expression)
                as *mut Statement,
        );
        {
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, vector_Expression_ptr);
            loop_body = CodeGen::Stmt(
                &raw mut lcg,
                CallMethod(
                    t,
                    Id(t, results) as *mut Expression,
                    string_view { __data_: c"push".as_ptr(), __size_: 4 },
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_3.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_4 = [call];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            );
        }
        GenContext::Declare(ctx, results, js_type::kArray, true);
    } else {
        loop_body = CodeGen::Stmt(&raw mut lcg, call);
    }
    {
        let mut t_6 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_5, vector_Statement_ptr);
        Push(
            out,
            CountedLoop(
                t,
                counter,
                Num(t, calls as f64) as *mut Expression,
                Block(t, {
                    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                        t_5.p(),
                        initializer_list_Statement_ptr {
                            __begin_: {
                                t_6 = [loop_body];
                                &raw const t_6
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                }) as *mut Statement,
            ) as *mut Statement,
        )
    };
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLiteralFactory_Lambda {
    pub params: *mut vector_string_view,
    pub r: *mut Random,
    pub t: *mut *mut Tree,
    pub inner: *mut CodeGen,
}

impl GenLiteralFactory_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        if !vector_string_view::empty((*this).params)
            && Random::Chance((*this).r, Tunable::call(kLiteralFactoryParamValueChance.p()))
        {
            return Id(*(*this).t, *Random::Pick_string_view_83((*this).r, (*this).params)) as *mut Expression;
        }
        CodeGen::Value((*this).inner, js_type::kUnknown, 1)
    }
}

pub static kNumberChainMinSteps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainMinSteps() {
    Tunable::ctor(
        kNumberChainMinSteps.p(),
        string_view { __data_: c"generators.NumberChain.min_steps".as_ptr(), __size_: 32 },
        3.0,
        1.0,
        32.0,
        string_view { __data_: c"fewest dependent computations".as_ptr(), __size_: 29 },
    );
}

pub static kNumberChainMaxSteps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainMaxSteps() {
    Tunable::ctor(
        kNumberChainMaxSteps.p(),
        string_view { __data_: c"generators.NumberChain.max_steps".as_ptr(), __size_: 32 },
        7.0,
        1.0,
        32.0,
        string_view { __data_: c"most dependent computations".as_ptr(), __size_: 27 },
    );
}

pub static kNumberChainMaxVariables: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainMaxVariables() {
    Tunable::ctor(
        kNumberChainMaxVariables.p(),
        string_view { __data_: c"generators.NumberChain.max_variables".as_ptr(), __size_: 36 },
        3.0,
        0.0,
        8.0,
        string_view { __data_: c"most visible variables taken as inputs".as_ptr(), __size_: 38 },
    );
}

pub static kNumberChainUnknownInputChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainUnknownInputChance() {
    Tunable::ctor(
        kNumberChainUnknownInputChance.p(),
        string_view { __data_: c"generators.NumberChain.unknown_input_chance".as_ptr(), __size_: 43 },
        0.2,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that an input variable can have any type, not only the number type".as_ptr(),
            __size_: 78,
        },
    );
}

pub static kNumberChainSpecialChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainSpecialChance() {
    Tunable::ctor(
        kNumberChainSpecialChance.p(),
        string_view { __data_: c"generators.NumberChain.special_chance".as_ptr(), __size_: 37 },
        0.15,
        0.0,
        1.0,
        string_view { __data_: c"probability that a literal operand is -0, NaN or an infinity".as_ptr(), __size_: 60 },
    );
}

pub static kNumberChainLiteralOperandChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainLiteralOperandChance() {
    Tunable::ctor(
        kNumberChainLiteralOperandChance.p(),
        string_view { __data_: c"generators.NumberChain.literal_operand_chance".as_ptr(), __size_: 45 },
        0.25,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that an operand is a new literal instead of an earlier value of the chain".as_ptr(),
            __size_: 85,
        },
    );
}

pub static kNumberChainLogicalChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainLogicalChance() {
    Tunable::ctor(
        kNumberChainLogicalChance.p(),
        string_view { __data_: c"generators.NumberChain.logical_chance".as_ptr(), __size_: 37 },
        0.05,
        0.0,
        1.0,
        string_view { __data_: c"probability that a binary step uses &&, || or ??".as_ptr(), __size_: 48 },
    );
}

pub static kNumberChainUpdateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainUpdateChance() {
    Tunable::ctor(
        kNumberChainUpdateChance.p(),
        string_view { __data_: c"generators.NumberChain.update_chance".as_ptr(), __size_: 36 },
        0.15,
        0.0,
        1.0,
        string_view { __data_: c"probability that a unary step is ++ or -- on an earlier step".as_ptr(), __size_: 60 },
    );
}

pub static kNumberChainFunctionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainFunctionChance() {
    Tunable::ctor(kNumberChainFunctionChance.p(), string_view { __data_: c"generators.NumberChain.function_chance".as_ptr(), __size_: 38 }, 0.3, 0.0, 1.0, string_view { __data_: c"probability that the chain is the body of a function whose parameters are inputs, warmed up and optimized".as_ptr(), __size_: 105 });
}

pub static kNumberChainWarmupCalls: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kNumberChainWarmupCalls() {
    Tunable::ctor(
        kNumberChainWarmupCalls.p(),
        string_view { __data_: c"generators.NumberChain.warmup_calls".as_ptr(), __size_: 35 },
        2.0,
        1.0,
        16.0,
        string_view { __data_: c"calls of the chain function before optimization".as_ptr(), __size_: 47 },
    );
}

// The Math functions with their arity. Math.random is left out because its
// results change between runs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathFunction {
    pub name: *const i8,
    pub min_args: i32,
    pub max_args: i32,
}

pub static kMathFunctions: rt::Const<[MathFunction; 36]> = rt::Const::new([
    MathFunction { name: c"abs".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"acos".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"acosh".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"asin".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"asinh".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"atan".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"atanh".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"atan2".as_ptr(), min_args: 2, max_args: 2 },
    MathFunction { name: c"cbrt".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"ceil".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"clz32".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"cos".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"cosh".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"exp".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"expm1".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"floor".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"fround".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"f16round".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"hypot".as_ptr(), min_args: 0, max_args: 4 },
    MathFunction { name: c"imul".as_ptr(), min_args: 2, max_args: 2 },
    MathFunction { name: c"log".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"log1p".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"log10".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"log2".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"max".as_ptr(), min_args: 0, max_args: 4 },
    MathFunction { name: c"min".as_ptr(), min_args: 0, max_args: 4 },
    MathFunction { name: c"pow".as_ptr(), min_args: 2, max_args: 2 },
    MathFunction { name: c"round".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"sign".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"sin".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"sinh".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"sqrt".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"tan".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"tanh".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"trunc".as_ptr(), min_args: 1, max_args: 1 },
    MathFunction { name: c"sumPrecise".as_ptr(), min_args: 1, max_args: 1 },
]);

// A number literal: an interesting integer or double of the environment, a
// small random one, or -0, NaN or an infinity.
pub unsafe fn NumberLiteral(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    if Random::Chance(r, Tunable::call(kNumberChainSpecialChance.p())) {
        match Random::Index(r, 4) {
            0 => return Unary(t, unary_op::kMinus, Num(t, 0.0) as *mut Expression) as *mut Expression,
            1 => return Id(t, string_view { __data_: c"NaN".as_ptr(), __size_: 3 }) as *mut Expression,
            2 => return Id(t, string_view { __data_: c"Infinity".as_ptr(), __size_: 8 }) as *mut Expression,
            _ => {
                return Unary(
                    t,
                    unary_op::kMinus,
                    Id(t, string_view { __data_: c"Infinity".as_ptr(), __size_: 8 }) as *mut Expression,
                ) as *mut Expression;
            }
        }
    }
    if Random::Coin(r) { CodeGen::Integer(cg) } else { CodeGen::Number(cg) }
}

pub unsafe fn GenNumberChain(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let mut t = T(ctx);
    let in_function = Random::Chance(r, Tunable::call(kNumberChainFunctionChance.p()));
    rt::large!(fctx, GenContext);
    GenContext::Nested(fctx, ctx, true, false, false, false);
    let _fctx = rt::guard(fctx);
    let chain_ctx: *mut GenContext = if in_function { fctx } else { ctx };
    let mut ccg = CodeGen::new(chain_ctx);
    // The inputs: visible variables, or parameters of the function.
    let mut inputs = vector_string_view::new();
    let _inputs = rt::guard(&raw mut inputs);
    let mut params = vector_string_view::new();
    let _params = rt::guard(&raw mut params);
    let max_variables = Tunable::AsInt(kNumberChainMaxVariables.p());
    let variables: i32 =
        if max_variables > 0 { 1i32.wrapping_add(Random::Index(r, max_variables as usize) as i32) } else { 0 };
    for _ in 0..variables {
        if in_function {
            vector_string_view::__Cr_push_back_string_view_ref_3b6a1(
                &raw mut params,
                &mut Builder::FreshName((*ctx).builder, string_view { __data_: c"a".as_ptr(), __size_: 1 }),
            );
            GenContext::Declare(fctx, *vector_string_view::back(&raw mut params), js_type::kNumber, false);
            vector_string_view::__Cr_push_back_string_view_ref_d2951(
                &raw mut inputs,
                vector_string_view::back(&raw mut params),
            );
            continue;
        }
        let id = CodeGen::Variable(
            cg,
            if Random::Chance(r, Tunable::call(kNumberChainUnknownInputChance.p())) {
                js_type::kUnknown
            } else {
                js_type::kNumber
            },
        );
        if !id.is_null()
            && op_eq___wrap_iter_string_view_ptr_ref(
                find_d83f(
                    vector_string_view::begin(&raw mut inputs),
                    vector_string_view::end(&raw mut inputs),
                    &raw const (*id).name,
                ),
                vector_string_view::end(&raw mut inputs),
            )
        {
            vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut inputs, &raw const (*id).name);
        }
    }
    let mut steps = vector_Statement_ptr::new();
    let _steps = rt::guard(&raw mut steps);
    // The results of the chain. Only these are mutable by ++ and --.
    let mut results = vector_string_view::new();
    let _results = rt::guard(&raw mut results);
    let operand = GenNumberChain_Lambda_544 {
        inputs: &raw mut inputs,
        results: &raw mut results,
        r,
        chain_ctx,
        ccg: &raw mut ccg,
        t: &raw mut t,
    };
    let min_steps = Tunable::AsInt(kNumberChainMinSteps.p());
    let count =
        Random::Range(r, min_steps as isize, min_steps.max(Tunable::AsInt(kNumberChainMaxSteps.p())) as isize) as i32;
    for _ in 0..count {
        let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
        match Random::Index(r, 3) {
            0 => 'switch: {
                let left = GenNumberChain_Lambda_544::call(&raw const operand);
                let right = GenNumberChain_Lambda_544::call(&raw const operand);
                if Random::Chance(r, Tunable::call(kNumberChainLogicalChance.p())) {
                    value = Logical(t, CodeGen::RandomLogicalOp(r), left, right) as *mut Expression;
                    break 'switch;
                }
                let mut op = CodeGen::RandomArithmeticOp(r);
                if op == binary_op::kExp && (*left).base.Is_UnaryExpression() {
                    // `-a ** b` is a syntax error.
                    op = binary_op::kMul;
                }
                value = Binary(t, op, left, right) as *mut Expression;
            }
            1 => 'switch: {
                if !vector_string_view::empty(&raw const results)
                    && Random::Chance(r, Tunable::call(kNumberChainUpdateChance.p()))
                {
                    value = Update(
                        t,
                        if Random::Coin(r) { update_op::kIncrement } else { update_op::kDecrement },
                        Random::Coin(r),
                        Id(t, *Random::Pick_string_view_83(r, &raw mut results)) as *mut Expression,
                    ) as *mut Expression;
                    break 'switch;
                }
                value = Unary(
                    t,
                    Random::Pick_UnaryOp(
                        r,
                        initializer_list_UnaryOp {
                            __begin_: &[unary_op::kMinus, unary_op::kPlus, unary_op::kBitNot, unary_op::kNot]
                                as *const [UnaryOp; 4] as *const UnaryOp,
                            __size_: 4,
                        },
                    ),
                    GenNumberChain_Lambda_544::call(&raw const operand),
                ) as *mut Expression;
            }
            _ => {
                let f: *const MathFunction = (kMathFunctions.p() as *const MathFunction)
                    .add(Random::Index(r, size_of::<[MathFunction; 36]>() / size_of::<MathFunction>()));
                let n = Random::Range(r, (*f).min_args as isize, (*f).max_args as isize) as i32;
                let mut args = vector_Expression_ptr::new();
                let _args = rt::guard(&raw mut args);
                for _ in 0..n {
                    vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                        &raw mut args,
                        &mut GenNumberChain_Lambda_544::call(&raw const operand),
                    );
                }
                if op_eq_i8_char_traits_i8_1(
                    string_view::__Cr_new_i8_ptr_1bb49((*f).name),
                    string_view { __data_: c"sumPrecise".as_ptr(), __size_: 10 },
                ) {
                    // Math.sumPrecise takes an iterable of numbers.
                    let mut elements = rt::room!(vector_Expression_ptr);
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        &raw mut elements,
                        initializer_list_Expression_ptr {
                            __begin_: &[
                                GenNumberChain_Lambda_544::call(&raw const operand),
                                GenNumberChain_Lambda_544::call(&raw const operand),
                            ] as *const [*mut Expression; 2]
                                as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    let _elements = rt::guard(&raw mut elements);
                    vector_Expression_ptr::op_assign_initializer_list_Expression_ptr(
                        &raw mut args,
                        initializer_list_Expression_ptr {
                            __begin_: &[Array(
                                t,
                                &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(
                                    &raw mut elements,
                                ))
                                .0,
                            ) as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                }
                value = CallMethod(
                    t,
                    Id(t, string_view { __data_: c"Math".as_ptr(), __size_: 4 }) as *mut Expression,
                    string_view::__Cr_new_i8_ptr_1bb49((*f).name),
                    &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
                ) as *mut Expression;
            }
        }
        let name = Builder::FreshName((*ctx).builder, string_view { __data_: c"t".as_ptr(), __size_: 1 });
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut steps,
            &mut (Let(t, name, value) as *mut Statement),
        );
        GenContext::Declare(chain_ctx, name, js_type::kNumber, false);
        vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut results, &raw const name);
    }
    if !in_function {
        for s in
            rt::values(vector_Statement_ptr::begin(&raw mut steps).__i_, vector_Statement_ptr::end(&raw mut steps).__i_)
        {
            Push(out, s);
        }
        return true;
    }
    // A function with the chain as body returns the last result. It is warmed
    // up, optimized and called with other inputs.
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
        &raw mut steps,
        &mut (Return(t, Id(t, *vector_string_view::back(&raw mut results)) as *mut Expression) as *mut Statement),
    );
    let mut fn_ = Builder::FreshName((*ctx).builder, string_view { __data_: c"f".as_ptr(), __size_: 1 });
    {
        rt::temp!(t_1, vector_string_view);
        rt::temp!(t_2, vector_Statement_ptr);
        Push(
            out,
            FunctionDecl(
                t,
                fn_,
                {
                    vector_string_view::ctor(t_1.p(), &raw const params);
                    t_1.live()
                },
                {
                    *t_2.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut steps);
                    t_2.live()
                },
                false,
                false,
            ) as *mut Statement,
        )
    };
    GenContext::Declare(ctx, fn_, js_type::kFunction, false);
    let call = GenNumberChain_Lambda_621 { params: &raw mut params, cg, r, ctx, t: &raw mut t, fn_: &raw mut fn_ };
    {
        let mut t_4 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, vector_Expression_ptr);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(t, string_view { __data_: c"PrepareFunctionForOptimization".as_ptr(), __size_: 30 }, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_3.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_4 = [Id(t, fn_) as *mut Expression];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Expression,
            ),
        )
    };
    let mut i: i32 = 0;
    while i < Tunable::AsInt(kNumberChainWarmupCalls.p()) {
        Push(out, CodeGen::Stmt(cg, GenNumberChain_Lambda_621::call(&raw const call)));
        i = i.wrapping_add(1);
    }
    {
        let mut t_6 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_5, vector_Expression_ptr);
        Push(
            out,
            CodeGen::Stmt(
                cg,
                Native(
                    t,
                    string_view::__Cr_new_i8_ptr_1bb49(if Random::Coin(r) {
                        c"OptimizeFunctionOnNextCall".as_ptr()
                    } else {
                        c"OptimizeMaglevOnNextCall".as_ptr()
                    }),
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_5.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_6 = [Id(t, fn_) as *mut Expression];
                                    &raw const t_6
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_5.live()
                    },
                ) as *mut Expression,
            ),
        )
    };
    Push(
        out,
        CodeGen::Declare(
            cg,
            GenNumberChain_Lambda_621::call(&raw const call),
            js_type::kNumber,
            string_view { __data_: c"v".as_ptr(), __size_: 1 },
        ),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenNumberChain_Lambda_544 {
    pub inputs: *mut vector_string_view,
    pub results: *mut vector_string_view,
    pub r: *mut Random,
    pub chain_ctx: *mut GenContext,
    pub ccg: *mut CodeGen,
    pub t: *mut *mut Tree,
}

impl GenNumberChain_Lambda_544 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let known: usize =
            vector_string_view::size((*this).inputs).wrapping_add(vector_string_view::size((*this).results));
        if known == 0 || Random::Chance((*this).r, Tunable::call(kNumberChainLiteralOperandChance.p())) {
            return NumberLiteral((*this).chain_ctx, (*this).ccg);
        }
        let index = Random::Index((*this).r, known);
        Id(
            *(*this).t,
            *if index < vector_string_view::size((*this).inputs) {
                vector_string_view::op_index((*this).inputs, index)
            } else {
                vector_string_view::op_index(
                    (*this).results,
                    index.wrapping_sub(vector_string_view::size((*this).inputs)),
                )
            },
        ) as *mut Expression
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenNumberChain_Lambda_621 {
    pub params: *mut vector_string_view,
    pub cg: *mut CodeGen,
    pub r: *mut Random,
    pub ctx: *mut GenContext,
    pub t: *mut *mut Tree,
    pub fn_: *mut string_view,
}

impl GenNumberChain_Lambda_621 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let mut args = vector_Expression_ptr::new();
        let _args = rt::guard(&raw mut args);
        let mut i: usize = 0;
        while i < vector_string_view::size((*this).params) {
            let id = CodeGen::Variable((*this).cg, js_type::kNumber);
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut args,
                &mut if !id.is_null() && Random::Coin((*this).r) {
                    id as *mut Expression
                } else {
                    NumberLiteral((*this).ctx, (*this).cg)
                },
            );
            i = i.wrapping_add(1);
        }
        Call(
            *(*this).t,
            Id(*(*this).t, *(*this).fn_) as *mut Expression,
            &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
        ) as *mut Expression
    }
}

pub static kTryFinallyMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryFinallyMaxStatements() {
    Tunable::ctor(
        kTryFinallyMaxStatements.p(),
        string_view { __data_: c"generators.TryFinally.max_statements".as_ptr(), __size_: 36 },
        3.0,
        1.0,
        16.0,
        string_view { __data_: c"most generated statements in a try or finally block".as_ptr(), __size_: 51 },
    );
}

pub static kTryFinallyThrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryFinallyThrowChance() {
    Tunable::ctor(
        kTryFinallyThrowChance.p(),
        string_view { __data_: c"generators.TryFinally.throw_chance".as_ptr(), __size_: 34 },
        0.4,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the try block throws when a runtime condition holds".as_ptr(),
            __size_: 68,
        },
    );
}

pub static kTryFinallyNestedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryFinallyNestedChance() {
    Tunable::ctor(
        kTryFinallyNestedChance.p(),
        string_view { __data_: c"generators.TryFinally.nested_chance".as_ptr(), __size_: 35 },
        0.25,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of a second catch-less try/finally around the first one".as_ptr(),
            __size_: 67,
        },
    );
}

pub static kTryFinallyAfterChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryFinallyAfterChance() {
    Tunable::ctor(
        kTryFinallyAfterChance.p(),
        string_view { __data_: c"generators.TryFinally.after_chance".as_ptr(), __size_: 34 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of statements after the try/finally that run only on normal completion".as_ptr(),
            __size_: 82,
        },
    );
}

pub static kTryFinallyHandlerChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryFinallyHandlerChance() {
    Tunable::ctor(
        kTryFinallyHandlerChance.p(),
        string_view { __data_: c"generators.TryFinally.handler_chance".as_ptr(), __size_: 36 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability that the guarding catch block gets statements".as_ptr(), __size_: 57 },
    );
}

pub static kTryFinallyRuntimeConditionChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kTryFinallyRuntimeConditionChance() {
    Tunable::ctor(
        kTryFinallyRuntimeConditionChance.p(),
        string_view { __data_: c"generators.TryFinally.runtime_condition_chance".as_ptr(), __size_: 46 },
        0.7,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the throw condition is a runtime value rather than true".as_ptr(),
            __size_: 72,
        },
    );
}

// A condition whose value is known only at run time: a boolean variable or
// a condition expression, negated half of the time.
pub unsafe fn RuntimeCondition(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let mut condition = CodeGen::Variable(cg, js_type::kBoolean) as *mut Expression;
    if condition.is_null() {
        condition = CodeGen::Condition(cg, 1);
    }
    if Random::Coin(r) {
        condition = Unary(T(ctx), unary_op::kNot, condition) as *mut Expression;
    }
    condition
}

// `try {...} finally {...}` without a catch clause.
pub unsafe fn TryFinallyStatement(
    t: *mut Tree,
    block: *mut vector_Statement_ptr,
    finalizer: *mut vector_Statement_ptr,
) -> *mut TryStatement {
    let s = Tree::New_TryStatement(t, -1, -1);
    (*s).block = Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(block)).0);
    (*s).finalizer = Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(finalizer)).0);
    s
}

pub unsafe fn GenTryFinally(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let max_statements = Tunable::AsInt(kTryFinallyMaxStatements.p());
    let make_body = GenTryFinally_Lambda { r, max_statements: &raw const max_statements };
    rt::large!(try_ctx, GenContext);
    GenContext::Inner(try_ctx, ctx, false, false);
    let _try_ctx = rt::guard(try_ctx);
    let mut tcg = CodeGen::new(try_ctx);
    // The throw comes before the body: its condition must not use the
    // variables that the body declares.
    let mut thrower: *mut Statement = std::ptr::null_mut::<Statement>();
    if Random::Chance(r, Tunable::call(kTryFinallyThrowChance.p())) {
        let condition: *mut Expression = if Random::Chance(r, Tunable::call(kTryFinallyRuntimeConditionChance.p())) {
            RuntimeCondition(try_ctx, &raw mut tcg)
        } else {
            Bool(t, true) as *mut Expression
        };
        thrower = If(
            t,
            condition,
            Throw(t, CodeGen::Value(&raw mut tcg, js_type::kUnknown, 1)) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement;
    }
    let mut block = rt::room!(vector_Statement_ptr);
    GenTryFinally_Lambda::call(&raw mut block, &raw const make_body, try_ctx);
    let _block = rt::guard(&raw mut block);
    if !thrower.is_null() {
        vector_Statement_ptr::__Cr_insert___wrap_iter_const_Statement_ptr_ptr_Statement_p_ce35f(
            &raw mut block,
            __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
                vector_Statement_ptr::begin(&raw mut block)
                    .op_add(Random::Index(r, vector_Statement_ptr::size(&raw const block).wrapping_add(1)) as isize),
            ),
            &raw const thrower,
        );
    }
    rt::large!(fin_ctx, GenContext);
    GenContext::Inner(fin_ctx, ctx, false, false);
    let _fin_ctx = rt::guard(fin_ctx);
    let mut finalizer = rt::room!(vector_Statement_ptr);
    GenTryFinally_Lambda::call(&raw mut finalizer, &raw const make_body, fin_ctx);
    let _finalizer = rt::guard(&raw mut finalizer);
    let mut statement = TryFinallyStatement(
        t,
        &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut block)).0,
        &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut finalizer)).0,
    ) as *mut Statement;
    if Random::Chance(r, Tunable::call(kTryFinallyNestedChance.p())) {
        rt::large!(outer_fin_ctx, GenContext);
        GenContext::Inner(outer_fin_ctx, ctx, false, false);
        let _outer_fin_ctx = rt::guard(outer_fin_ctx);
        let mut outer_finalizer = rt::room!(vector_Statement_ptr);
        GenTryFinally_Lambda::call(&raw mut outer_finalizer, &raw const make_body, outer_fin_ctx);
        let _outer_finalizer = rt::guard(&raw mut outer_finalizer);
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, vector_Statement_ptr);
            rt::temp!(t_3, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_1.p(),
                initializer_list_Statement_ptr {
                    __begin_: {
                        t_2 = [statement];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            statement = TryFinallyStatement(t, t_1.live(), {
                *t_3.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut outer_finalizer);
                t_3.live()
            }) as *mut Statement;
        }
    }
    let mut guarded = rt::room!(vector_Statement_ptr);
    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
        &raw mut guarded,
        initializer_list_Statement_ptr {
            __begin_: &[statement] as *const [*mut Statement; 1] as *const *mut Statement,
            __size_: 1,
        },
    );
    let _guarded = rt::guard(&raw mut guarded);
    if Random::Chance(r, Tunable::call(kTryFinallyAfterChance.p())) {
        rt::large!(after_ctx, GenContext);
        GenContext::Inner(after_ctx, ctx, false, false);
        let _after_ctx = rt::guard(after_ctx);
        let mut after = rt::room!(vector_Statement_ptr);
        GenTryFinally_Lambda::call(&raw mut after, &raw const make_body, after_ctx);
        let _after = rt::guard(&raw mut after);
        vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
            &raw mut guarded,
            __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::end(&raw mut guarded)),
            vector_Statement_ptr::begin(&raw mut after),
            vector_Statement_ptr::end(&raw mut after),
        );
    }
    let param = Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 });
    let mut handler = vector_Statement_ptr::new();
    let _handler = rt::guard(&raw mut handler);
    if Random::Chance(r, Tunable::call(kTryFinallyHandlerChance.p())) {
        rt::large!(catch_ctx, GenContext);
        GenContext::Inner(catch_ctx, ctx, false, false);
        let _catch_ctx = rt::guard(catch_ctx);
        GenContext::Declare(catch_ctx, param, js_type::kUnknown, false);
        let mut ccg = CodeGen::new(catch_ctx);
        {
            rt::temp!(t_4, vector_Statement_ptr);
            CodeGen::Body(
                t_4.p(),
                &raw mut ccg,
                catch_ctx,
                1i32.wrapping_add(Random::SmallCount(r, max_statements.wrapping_sub(1), 0.5)),
            );
            vector_Statement_ptr::op_assign(&raw mut handler, t_4.live())
        };
    }
    Push(
        out,
        Try(
            t,
            &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut guarded)).0,
            param,
            &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut handler)).0,
            std::ptr::null_mut::<vector_Statement_ptr>(),
        ) as *mut Statement,
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenTryFinally_Lambda {
    pub r: *mut Random,
    pub max_statements: *const i32,
}

impl GenTryFinally_Lambda {
    #[inline]
    pub unsafe fn call(ret: *mut vector_Statement_ptr, this: *const Self, block_ctx: *mut GenContext) {
        let mut bcg = CodeGen::new(block_ctx);
        CodeGen::Body(
            ret,
            &raw mut bcg,
            block_ctx,
            1i32.wrapping_add(Random::SmallCount((*this).r, (*(*this).max_statements).wrapping_sub(1), 0.5)),
        );
    }
}

pub static kComplexForLoopMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kComplexForLoopMaxStatements() {
    Tunable::ctor(
        kComplexForLoopMaxStatements.p(),
        string_view { __data_: c"generators.ComplexForLoop.max_statements".as_ptr(), __size_: 40 },
        4.0,
        1.0,
        16.0,
        string_view { __data_: c"most generated statements in the loop body".as_ptr(), __size_: 42 },
    );
}

pub static kComplexForLoopMaxVariables: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kComplexForLoopMaxVariables() {
    Tunable::ctor(
        kComplexForLoopMaxVariables.p(),
        string_view { __data_: c"generators.ComplexForLoop.max_variables".as_ptr(), __size_: 39 },
        3.0,
        2.0,
        8.0,
        string_view { __data_: c"most loop variables in a header with several variables".as_ptr(), __size_: 54 },
    );
}

pub static kComplexForLoopNoVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kComplexForLoopNoVariableChance() {
    Tunable::ctor(
        kComplexForLoopNoVariableChance.p(),
        string_view { __data_: c"generators.ComplexForLoop.no_variable_chance".as_ptr(), __size_: 44 },
        0.4,
        0.0,
        1.0,
        string_view {
            __data_: c"probability of a loop without loop variables, counted down by its test or its update".as_ptr(),
            __size_: 84,
        },
    );
}

pub static kComplexForLoopEmptyTestChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kComplexForLoopEmptyTestChance() {
    Tunable::ctor(
        kComplexForLoopEmptyTestChance.p(),
        string_view { __data_: c"generators.ComplexForLoop.empty_test_chance".as_ptr(), __size_: 43 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the test is empty and an if/break at the start of the body ends the loop"
                .as_ptr(),
            __size_: 89,
        },
    );
}

pub static kComplexForLoopEmptyUpdateChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kComplexForLoopEmptyUpdateChance() {
    Tunable::ctor(
        kComplexForLoopEmptyUpdateChance.p(),
        string_view { __data_: c"generators.ComplexForLoop.empty_update_chance".as_ptr(), __size_: 45 },
        0.2,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the update is empty and the body ends with the update".as_ptr(),
            __size_: 70,
        },
    );
}

pub static kComplexForLoopVarChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kComplexForLoopVarChance() {
    Tunable::ctor(
        kComplexForLoopVarChance.p(),
        string_view { __data_: c"generators.ComplexForLoop.var_chance".as_ptr(), __size_: 36 },
        0.2,
        0.0,
        1.0,
        string_view { __data_: c"probability that the loop variables are var instead of let".as_ptr(), __size_: 58 },
    );
}

pub static kComplexForLoopMaxIterations: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kComplexForLoopMaxIterations() {
    Tunable::ctor(
        kComplexForLoopMaxIterations.p(),
        string_view { __data_: c"generators.ComplexForLoop.max_iterations".as_ptr(), __size_: 40 },
        1e01,
        1.0,
        1e03,
        string_view { __data_: c"most iterations of the loop".as_ptr(), __size_: 27 },
    );
}

pub unsafe fn GenComplexForLoop(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let iterations: i32 =
        1i32.wrapping_add(Random::Index(r, Tunable::AsInt(kComplexForLoopMaxIterations.p()) as usize) as i32);
    rt::large!(inner, GenContext);
    GenContext::Inner(inner, ctx, true, false);
    let _inner = rt::guard(inner);
    let mut init: *mut Node = std::ptr::null_mut::<Node>();
    let mut test: *mut Expression = std::ptr::null_mut::<Expression>();
    let mut update: *mut Expression = std::ptr::null_mut::<Expression>();
    let mut prologue = vector_Statement_ptr::new();
    let _prologue = rt::guard(&raw mut prologue);
    let mut epilogue = vector_Statement_ptr::new();
    let _epilogue = rt::guard(&raw mut epilogue);
    if Random::Chance(r, Tunable::call(kComplexForLoopNoVariableChance.p())) {
        // A counter before the loop, and `n--` as the test or the update.
        let counter = Builder::FreshName((*ctx).builder, string_view { __data_: c"n".as_ptr(), __size_: 1 });
        Push(out, Let(t, counter, Num(t, iterations as f64) as *mut Expression) as *mut Statement);
        let dec = Update(t, update_op::kDecrement, false, Id(t, counter) as *mut Expression) as *mut Expression;
        if Random::Coin(r) {
            test = dec;
        } else {
            test = Binary(t, binary_op::kGreaterThan, Id(t, counter) as *mut Expression, Num(t, 0.0) as *mut Expression)
                as *mut Expression;
            update = dec;
        }
        GenContext::Declare(inner, counter, js_type::kNumber, true);
    } else {
        // Several variables: `i` counts up to the bound `j`, and the update
        // changes all of them.
        let max_vars: i32 = Tunable::AsInt(kComplexForLoopMaxVariables.p()).max(2);
        let nvars = Random::Range(r, 2, max_vars as isize) as i32;
        let decl = Declare(
            t,
            if Random::Chance(r, Tunable::call(kComplexForLoopVarChance.p())) {
                variable_kind::kVar
            } else {
                variable_kind::kLet
            },
            Builder::FreshName((*ctx).builder, string_view { __data_: c"i".as_ptr(), __size_: 1 }),
            Num(t, 0.0) as *mut Expression,
        );
        let mut vars = rt::room!(vector_string_view);
        vector_string_view::ctor_initializer_list_string_view(
            &raw mut vars,
            initializer_list_string_view {
                __begin_: &[(*Node::Cast_Identifier(
                    (**vector_VariableDeclarator_ptr::op_index(&raw mut (*decl).declarations, 0)).target as *mut Node,
                ))
                .name] as *const [string_view; 1] as *const string_view,
                __size_: 1,
            },
        );
        let _vars = rt::guard(&raw mut vars);
        for i in 1..nvars {
            let d = Tree::New_VariableDeclarator(t, -1, -1);
            let name = Builder::FreshName(
                (*ctx).builder,
                string_view::__Cr_new_i8_ptr_1bb49(if i == 1 {
                    c"j".as_ptr() as *const [i8; 2]
                } else {
                    c"k".as_ptr() as *const [i8; 2]
                } as *const i8),
            );
            (*d).target = Id(t, name) as *mut Expression;
            // The second variable is the bound, the others are values that the
            // update changes too.
            (*d).init = if i == 1 {
                Num(t, iterations as f64) as *mut Expression
            } else {
                CodeGen::Value(cg, js_type::kNumber, 1)
            };
            vector_VariableDeclarator_ptr::push_back(&raw mut (*decl).declarations, &raw const d);
            vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut vars, &raw const name);
        }
        init = &raw mut (*decl).base.base;
        test = Binary(
            t,
            binary_op::kLessThan,
            Id(t, *vector_string_view::op_index(&raw mut vars, 0)) as *mut Expression,
            Id(t, *vector_string_view::op_index(&raw mut vars, 1)) as *mut Expression,
        ) as *mut Expression;
        let mut updates = rt::room!(vector_Expression_ptr);
        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
            &raw mut updates,
            initializer_list_Expression_ptr {
                __begin_: &[Update(
                    t,
                    update_op::kIncrement,
                    false,
                    Id(t, *vector_string_view::op_index(&raw mut vars, 0)) as *mut Expression,
                ) as *mut Expression] as *const [*mut Expression; 1]
                    as *const *mut Expression,
                __size_: 1,
            },
        );
        let _updates = rt::guard(&raw mut updates);
        if Random::Coin(r) {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut updates,
                &mut (Update(
                    t,
                    update_op::kDecrement,
                    false,
                    Id(t, *vector_string_view::op_index(&raw mut vars, 1)) as *mut Expression,
                ) as *mut Expression),
            );
        }
        let mut i: usize = 2;
        while i < vector_string_view::size(&raw const vars) {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut updates,
                &mut (Assign(
                    t,
                    Id(t, *vector_string_view::op_index(&raw mut vars, i)) as *mut Expression,
                    CodeGen::Value(cg, js_type::kNumber, 1),
                    CodeGen::RandomCompoundAssignOp(r),
                ) as *mut Expression),
            );
            i = i.wrapping_add(1);
        }
        {
            rt::temp!(t_1, vector_Expression_ptr);
            update = if vector_Expression_ptr::size(&raw const updates) == 1 {
                *vector_Expression_ptr::op_index(&raw mut updates, 0)
            } else {
                vector_Expression_ptr::ctor(t_1.p(), &raw const updates);
                Seq(t, t_1.live()) as *mut Expression
            };
        }
        for v in rt::values(vector_string_view::begin(&raw mut vars).__i_, vector_string_view::end(&raw mut vars).__i_)
        {
            GenContext::Declare(inner, v, js_type::kNumber, true);
        }
    }
    if Random::Chance(r, Tunable::call(kComplexForLoopEmptyTestChance.p())) && !test.is_null() {
        // An empty test: an if/break at the start of the body ends the loop.
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut prologue,
            &mut (If(
                t,
                Unary(t, unary_op::kNot, test) as *mut Expression,
                Break(t, string_view::__Cr_new_41bb1()) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement),
        );
        test = std::ptr::null_mut::<Expression>();
    }
    if Random::Chance(r, Tunable::call(kComplexForLoopEmptyUpdateChance.p())) && !update.is_null() {
        // The update moves to the end of the body. A continue in the body skips
        // it, so the loop also counts its iterations in its test.
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(&raw mut epilogue, &mut CodeGen::Stmt(cg, update));
        update = std::ptr::null_mut::<Expression>();
        let guard = Builder::FreshName((*ctx).builder, string_view { __data_: c"g".as_ptr(), __size_: 1 });
        Push(out, Let(t, guard, Num(t, 0.0) as *mut Expression) as *mut Statement);
        vector_Statement_ptr::__Cr_insert___wrap_iter_const_Statement_ptr_ptr_Statement_p_657c0(
            &raw mut prologue,
            __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::begin(
                &raw mut prologue,
            )),
            &mut (If(
                t,
                Binary(
                    t,
                    binary_op::kGreaterThan,
                    Update(t, update_op::kIncrement, false, Id(t, guard) as *mut Expression) as *mut Expression,
                    Num(t, iterations as f64) as *mut Expression,
                ) as *mut Expression,
                Break(t, string_view::__Cr_new_41bb1()) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement),
        );
    }
    let mut icg = CodeGen::new(inner);
    let mut body = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut body,
        &raw mut icg,
        inner,
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kComplexForLoopMaxStatements.p()).wrapping_sub(1), 0.5)),
    );
    let _body = rt::guard(&raw mut body);
    vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
        &raw mut body,
        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::begin(&raw mut body)),
        vector_Statement_ptr::begin(&raw mut prologue),
        vector_Statement_ptr::end(&raw mut prologue),
    );
    vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
        &raw mut body,
        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::end(&raw mut body)),
        vector_Statement_ptr::begin(&raw mut epilogue),
        vector_Statement_ptr::end(&raw mut epilogue),
    );
    Push(
        out,
        For(
            t,
            init,
            test,
            update,
            Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static kLabeledLoopsMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLabeledLoopsMaxStatements() {
    Tunable::ctor(
        kLabeledLoopsMaxStatements.p(),
        string_view { __data_: c"generators.LabeledLoops.max_statements".as_ptr(), __size_: 38 },
        3.0,
        1.0,
        16.0,
        string_view { __data_: c"most generated statements in each loop body".as_ptr(), __size_: 43 },
    );
}

pub static kLabeledLoopsMaxJumps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLabeledLoopsMaxJumps() {
    Tunable::ctor(
        kLabeledLoopsMaxJumps.p(),
        string_view { __data_: c"generators.LabeledLoops.max_jumps".as_ptr(), __size_: 33 },
        3.0,
        1.0,
        8.0,
        string_view { __data_: c"most labeled break and continue statements".as_ptr(), __size_: 42 },
    );
}

pub static kLabeledLoopsMaxIterations: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLabeledLoopsMaxIterations() {
    Tunable::ctor(
        kLabeledLoopsMaxIterations.p(),
        string_view { __data_: c"generators.LabeledLoops.max_iterations".as_ptr(), __size_: 38 },
        8.0,
        1.0,
        1e03,
        string_view { __data_: c"most iterations of each loop".as_ptr(), __size_: 28 },
    );
}

pub static kLabeledLoopsBlockChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLabeledLoopsBlockChance() {
    Tunable::ctor(kLabeledLoopsBlockChance.p(), string_view { __data_: c"generators.LabeledLoops.block_chance".as_ptr(), __size_: 36 }, 0.3, 0.0, 1.0, string_view { __data_: c"probability of a labeled block left by break from nested if, switch and loop statements, instead of labeled loops".as_ptr(), __size_: 113 });
}

pub static kLabeledLoopsDepth3Chance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLabeledLoopsDepth3Chance() {
    Tunable::ctor(
        kLabeledLoopsDepth3Chance.p(),
        string_view { __data_: c"generators.LabeledLoops.depth3_chance".as_ptr(), __size_: 37 },
        0.25,
        0.0,
        1.0,
        string_view { __data_: c"probability of a third nested labeled loop".as_ptr(), __size_: 42 },
    );
}

pub static kLabeledLoopsTryChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kLabeledLoopsTryChance() {
    Tunable::ctor(
        kLabeledLoopsTryChance.p(),
        string_view { __data_: c"generators.LabeledLoops.try_chance".as_ptr(), __size_: 34 },
        0.3,
        0.0,
        1.0,
        string_view {
            __data_:
                c"probability that a try/catch encloses the labeled statement, so that the jumps also leave a try block"
                    .as_ptr(),
            __size_: 101,
        },
    );
}

// A loop of `iterations` iterations with an empty body. It is a counted for
// loop, a while loop with a counter declared in `out`, or a for-of loop over
// an array of values. `inner` gets the counter as a constant.
pub unsafe fn BoundedLoop(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector_Statement_ptr,
    inner: *mut GenContext,
    iterations: i32,
) -> *mut Statement {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    match Random::Index(r, 3) {
        0 => {
            let counter = Builder::FreshName((*ctx).builder, string_view { __data_: c"i".as_ptr(), __size_: 1 });
            GenContext::Declare(inner, counter, js_type::kNumber, true);
            CountedLoop(
                t,
                counter,
                Num(t, iterations as f64) as *mut Expression,
                Block(t, &mut rt::scoped(vector_Statement_ptr::new()).0) as *mut Statement,
            ) as *mut Statement
        }
        1 => {
            let counter = Builder::FreshName((*ctx).builder, string_view { __data_: c"n".as_ptr(), __size_: 1 });
            Push(out, Let(t, counter, Num(t, 0.0) as *mut Expression) as *mut Statement);
            GenContext::Declare(inner, counter, js_type::kNumber, true);
            let test = Binary(
                t,
                binary_op::kLessThan,
                Update(t, update_op::kIncrement, false, Id(t, counter) as *mut Expression) as *mut Expression,
                Num(t, iterations as f64) as *mut Expression,
            ) as *mut Expression;
            While(t, test, Block(t, &mut rt::scoped(vector_Statement_ptr::new()).0) as *mut Statement) as *mut Statement
        }
        _ => {
            let mut elements = vector_Expression_ptr::new();
            let _elements = rt::guard(&raw mut elements);
            for _ in 0..iterations {
                vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                    &raw mut elements,
                    &mut CodeGen::Value(cg, js_type::kUnknown, 1),
                );
            }
            let element = Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 });
            GenContext::Declare(inner, element, js_type::kUnknown, true);
            ForOf(
                t,
                variable_kind::kConst,
                element,
                Array(t, &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut elements)).0)
                    as *mut Expression,
                Block(t, &mut rt::scoped(vector_Statement_ptr::new()).0) as *mut Statement,
                false,
            ) as *mut Statement
        }
    }
}

// The block of a loop made by BoundedLoop().
pub unsafe fn LoopBlock(loop_: *mut Statement) -> *mut BlockStatement {
    let s = Node::As_ForStatement(loop_ as *mut Node);
    if !s.is_null() {
        return Node::Cast_BlockStatement((*s).body as *mut Node);
    }
    let s = Node::As_WhileStatement(loop_ as *mut Node);
    if !s.is_null() {
        return Node::Cast_BlockStatement((*s).body as *mut Node);
    }
    Node::Cast_BlockStatement((*Node::Cast_ForOfStatement(loop_ as *mut Node)).body as *mut Node)
}

// `jump` directly, in an if block or in a switch case. Call this before the
// generation of the body that gets the jump: the condition must not use the
// variables that the body declares.
pub unsafe fn WrapJump(ctx: *mut GenContext, cg: *mut CodeGen, jump: *mut Statement) -> *mut Statement {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    match Random::Index(r, 3) {
        0 => {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, vector_Statement_ptr);
            If(
                t,
                RuntimeCondition(ctx, cg),
                Block(t, {
                    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                        t_1.p(),
                        initializer_list_Statement_ptr {
                            __begin_: {
                                t_2 = [jump];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement
        }
        1 => {
            let mut consequent = rt::room!(vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                &raw mut consequent,
                initializer_list_Statement_ptr {
                    __begin_: &[CodeGen::Stmt(cg, CodeGen::Value(cg, js_type::kUnknown, 1)), jump]
                        as *const [*mut Statement; 2] as *const *mut Statement,
                    __size_: 2,
                },
            );
            let _consequent = rt::guard(&raw mut consequent);
            If(
                t,
                RuntimeCondition(ctx, cg),
                Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut consequent)).0)
                    as *mut Statement,
                Block(t, &mut rt::scoped(vector_Statement_ptr::new()).0) as *mut Statement,
            ) as *mut Statement
        }
        _ => {
            let mut cases = rt::room!(vector_SwitchCase_ptr);
            {
                let mut t_4 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, vector_Statement_ptr);
                rt::temp!(t_5, vector_Statement_ptr);
                vector_SwitchCase_ptr::ctor_initializer_list_SwitchCase_ptr(
                    &raw mut cases,
                    initializer_list_SwitchCase_ptr {
                        __begin_: &[
                            Case(t, CodeGen::Integer(cg), {
                                vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                                    t_3.p(),
                                    initializer_list_Statement_ptr {
                                        __begin_: {
                                            t_4 = [jump];
                                            &raw const t_4
                                        } as *const *mut Statement,
                                        __size_: 1,
                                    },
                                );
                                t_3.live()
                            }),
                            Case(t, std::ptr::null_mut::<Expression>(), {
                                *t_5.p() = vector_Statement_ptr::new();
                                t_5.live()
                            }),
                        ] as *const [*mut SwitchCase; 2] as *const *mut SwitchCase,
                        __size_: 2,
                    },
                );
            }
            let _cases = rt::guard(&raw mut cases);
            Switch(
                t,
                CodeGen::Value(cg, js_type::kNumber, 1),
                &mut rt::scoped(vector_SwitchCase_ptr::new_vector_SwitchCase_ptr_ref(&raw mut cases)).0,
            ) as *mut Statement
        }
    }
}

// Inserts `statements` together at a random position of `body`.
pub unsafe fn InsertAtRandom(r: *mut Random, body: *mut vector_Statement_ptr, statements: *const vector_Statement_ptr) {
    vector_Statement_ptr::insert_4efc(
        body,
        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
            vector_Statement_ptr::begin(body)
                .op_add(Random::Index(r, vector_Statement_ptr::size(body).wrapping_add(1)) as isize),
        ),
        vector_Statement_ptr::begin_const(statements),
        vector_Statement_ptr::end_const(statements),
    );
}

pub unsafe fn GenLabeledLoops(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let max_statements = Tunable::AsInt(kLabeledLoopsMaxStatements.p());
    let max_iterations = Tunable::AsInt(kLabeledLoopsMaxIterations.p());
    if Random::Chance(r, Tunable::call(kLabeledLoopsBlockChance.p())) {
        // A labeled block. Nested if, switch and loop statements leave it with
        // `break L`.
        let label = Builder::FreshName((*ctx).builder, string_view { __data_: c"L".as_ptr(), __size_: 1 });
        rt::large!(inner, GenContext);
        GenContext::Inner(inner, ctx, false, false);
        let _inner = rt::guard(inner);
        vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut (*inner).syntax.labels, &raw const label);
        let mut icg = CodeGen::new(inner);
        // The jumps come first, and the body after them.
        let mut units = vector_vector_Statement_ptr::new();
        let _units = rt::guard(&raw mut units);
        let mut jumps: i32 =
            1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kLabeledLoopsMaxJumps.p()).wrapping_sub(1), 0.5));
        for _ in 0..jumps {
            if Random::Coin(r) {
                {
                    let mut t_2 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_1, vector_Statement_ptr);
                    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                        t_1.p(),
                        initializer_list_Statement_ptr {
                            __begin_: {
                                t_2 = [WrapJump(inner, &raw mut icg, Break(t, label) as *mut Statement)];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    vector_vector_Statement_ptr::__Cr_push_back_vector_Statement_ptr_ref_49870(
                        &raw mut units,
                        t_1.live(),
                    );
                }
                continue;
            }
            // A break of the block from a loop inside it.
            let mut unit = vector_Statement_ptr::new();
            let _unit = rt::guard(&raw mut unit);
            rt::large!(loop_ctx, GenContext);
            GenContext::Inner(loop_ctx, inner, true, false);
            let _loop_ctx = rt::guard(loop_ctx);
            let loop_ = BoundedLoop(
                inner,
                &raw mut icg,
                &raw mut unit,
                loop_ctx,
                1i32.wrapping_add(Random::Index(r, max_iterations as usize) as i32),
            );
            let mut lcg = CodeGen::new(loop_ctx);
            let jump = WrapJump(loop_ctx, &raw mut lcg, Break(t, label) as *mut Statement);
            let mut statements = rt::room!(vector_Statement_ptr);
            CodeGen::Body(&raw mut statements, &raw mut lcg, loop_ctx, Random::SmallCount(r, max_statements, 0.5));
            let _statements = rt::guard(&raw mut statements);
            {
                let mut t_4 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, vector_Statement_ptr);
                vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                    t_3.p(),
                    initializer_list_Statement_ptr {
                        __begin_: {
                            t_4 = [jump];
                            &raw const t_4
                        } as *const *mut Statement,
                        __size_: 1,
                    },
                );
                InsertAtRandom(r, &raw mut statements, t_3.live());
            }
            vector_Statement_ptr::op_assign(&raw mut (*LoopBlock(loop_)).body, &raw mut statements);
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(&raw mut unit, &raw const loop_);
            vector_vector_Statement_ptr::__Cr_push_back_vector_Statement_ptr_ref_49870(&raw mut units, &raw mut unit);
        }
        let mut body = rt::room!(vector_Statement_ptr);
        CodeGen::Body(
            &raw mut body,
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::SmallCount(r, max_statements.wrapping_sub(1), 0.5)),
        );
        let _body = rt::guard(&raw mut body);
        for unit in rt::each(
            vector_vector_Statement_ptr::begin(&raw mut units).__i_,
            vector_vector_Statement_ptr::end(&raw mut units).__i_,
        ) {
            InsertAtRandom(r, &raw mut body, unit);
        }
        let labeled = Labeled(
            t,
            label,
            Block(t, &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body)).0)
                as *mut Statement,
        ) as *mut Statement;
        {
            let mut t_6 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_5, vector_Statement_ptr);
            rt::temp!(t_7, vector_Statement_ptr);
            Push(
                out,
                if Random::Chance(r, Tunable::call(kLabeledLoopsTryChance.p())) {
                    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                        t_5.p(),
                        initializer_list_Statement_ptr {
                            __begin_: {
                                t_6 = [labeled];
                                &raw const t_6
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    Try(
                        t,
                        t_5.live(),
                        Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 }),
                        {
                            *t_7.p() = vector_Statement_ptr::new();
                            t_7.live()
                        },
                        std::ptr::null_mut::<vector_Statement_ptr>(),
                    ) as *mut Statement
                } else {
                    labeled
                },
            )
        };
        return true;
    }
    // Nested labeled loops. The innermost loop has `break` and `continue`
    // statements with the labels of all loops.
    let depth: i32 = if Random::Chance(r, Tunable::call(kLabeledLoopsDepth3Chance.p())) { 3 } else { 2 };
    let mut labels = vector_string_view::new();
    let _labels = rt::guard(&raw mut labels);
    let mut loops = vector_Statement_ptr::new();
    let _loops = rt::guard(&raw mut loops);
    let mut contexts = vector_GenContext::new();
    let _contexts = rt::guard(&raw mut contexts);
    vector_GenContext::reserve(&raw mut contexts, depth as usize);
    let mut parent = ctx;
    let mut prelude = vector_Statement_ptr::new();
    let _prelude = rt::guard(&raw mut prelude);
    for level_ in 0..depth {
        let label = Builder::FreshName((*ctx).builder, string_view { __data_: c"L".as_ptr(), __size_: 1 });
        {
            rt::large_temp!(t_8, GenContext);
            GenContext::Inner(t_8.p(), parent, true, false);
            vector_GenContext::push_back(&raw mut contexts, t_8.live());
        }
        let loop_ctx: *mut GenContext = vector_GenContext::back(&raw mut contexts);
        vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut (*loop_ctx).syntax.labels, &raw const label);
        vector_string_view::__Cr_push_back_string_view_ref_d2951(
            &raw mut (*loop_ctx).syntax.loop_labels,
            &raw const label,
        );
        let mut resets = vector_Statement_ptr::new();
        let _resets = rt::guard(&raw mut resets);
        let loop_ = BoundedLoop(
            parent,
            cg,
            if level_ == 0 { &raw mut prelude } else { &raw mut resets },
            loop_ctx,
            1i32.wrapping_add(Random::Index(r, max_iterations as usize) as i32),
        );
        if level_ > 0 && !vector_Statement_ptr::empty(&raw const resets) {
            // The counter of an inner while loop restarts with each iteration of
            // the outer loop.
            let outer_body: *mut vector_Statement_ptr =
                &raw mut (*LoopBlock(*vector_Statement_ptr::back(&raw mut loops))).body;
            vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
                outer_body,
                __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::end(outer_body)),
                vector_Statement_ptr::begin(&raw mut resets),
                vector_Statement_ptr::end(&raw mut resets),
            );
        }
        vector_string_view::__Cr_push_back_string_view_ref_d2951(&raw mut labels, &raw const label);
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(&raw mut loops, &raw const loop_);
        parent = loop_ctx;
    }
    // Bodies from the innermost loop outwards: each one ends with or contains
    // the next inner loop.
    let mut level_: i32 = depth.wrapping_sub(1);
    while level_ >= 0 {
        {
            let loop_ctx: *mut GenContext = vector_GenContext::op_index(&raw mut contexts, level_ as usize);
            let mut lcg = CodeGen::new(loop_ctx);
            // The jumps of the innermost loop go to any label. They come before the
            // body, which can declare variables.
            let mut jumps = vector_Statement_ptr::new();
            let _jumps = rt::guard(&raw mut jumps);
            if level_ == depth.wrapping_sub(1) {
                let n: i32 = 1i32.wrapping_add(Random::SmallCount(
                    r,
                    Tunable::AsInt(kLabeledLoopsMaxJumps.p()).wrapping_sub(1),
                    0.5,
                ));
                for _ in 0..n {
                    let label = *Random::Pick_string_view_83(r, &raw mut labels);
                    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                        &raw mut jumps,
                        &mut WrapJump(
                            loop_ctx,
                            &raw mut lcg,
                            if Random::Coin(r) {
                                Break(t, label) as *mut Statement
                            } else {
                                Continue(t, label) as *mut Statement
                            },
                        ),
                    );
                }
            }
            let mut body = rt::room!(vector_Statement_ptr);
            CodeGen::Body(&raw mut body, &raw mut lcg, loop_ctx, Random::SmallCount(r, max_statements, 0.5));
            let _body_2 = rt::guard(&raw mut body);
            for jump in rt::values(
                vector_Statement_ptr::begin(&raw mut jumps).__i_,
                vector_Statement_ptr::end(&raw mut jumps).__i_,
            ) {
                {
                    let mut t_10 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_9, vector_Statement_ptr);
                    vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                        t_9.p(),
                        initializer_list_Statement_ptr {
                            __begin_: {
                                t_10 = [jump];
                                &raw const t_10
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    InsertAtRandom(r, &raw mut body, t_9.live());
                }
            }
            if level_.wrapping_add(1) < depth {
                let inner_loop = Labeled(
                    t,
                    *vector_string_view::op_index(&raw mut labels, level_.wrapping_add(1) as usize),
                    *vector_Statement_ptr::op_index(&raw mut loops, level_.wrapping_add(1) as usize),
                ) as *mut Statement;
                vector_Statement_ptr::__Cr_insert___wrap_iter_const_Statement_ptr_ptr_Statement_p_ce35f(
                    &raw mut body,
                    __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
                        vector_Statement_ptr::begin(&raw mut body)
                            .op_add(
                                Random::Index(r, vector_Statement_ptr::size(&raw const body).wrapping_add(1)) as isize
                            ),
                    ),
                    &raw const inner_loop,
                );
            }
            let block: *mut vector_Statement_ptr =
                &raw mut (*LoopBlock(*vector_Statement_ptr::op_index(&raw mut loops, level_ as usize))).body;
            // Keep the counter resets that the loop setup put first.
            vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
                block,
                __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::end(block)),
                vector_Statement_ptr::begin(&raw mut body),
                vector_Statement_ptr::end(&raw mut body),
            );
        }
        level_ = level_.wrapping_sub(1);
    }
    let labeled = Labeled(
        t,
        *vector_string_view::op_index(&raw mut labels, 0),
        *vector_Statement_ptr::op_index(&raw mut loops, 0),
    ) as *mut Statement;
    if Random::Chance(r, Tunable::call(kLabeledLoopsTryChance.p())) {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(&raw mut prelude, &raw const labeled);
        Push(
            out,
            Try(
                t,
                &mut rt::scoped(vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut prelude)).0,
                Builder::FreshName((*ctx).builder, string_view { __data_: c"e".as_ptr(), __size_: 1 }),
                &mut rt::scoped(vector_Statement_ptr::new()).0,
                std::ptr::null_mut::<vector_Statement_ptr>(),
            ) as *mut Statement,
        );
        return true;
    }
    for s in
        rt::values(vector_Statement_ptr::begin(&raw mut prelude).__i_, vector_Statement_ptr::end(&raw mut prelude).__i_)
    {
        Push(out, s);
    }
    Push(out, labeled);
    true
}

pub static kSymbolHookMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSymbolHookMaxStatements() {
    Tunable::ctor(
        kSymbolHookMaxStatements.p(),
        string_view { __data_: c"generators.SymbolHook.max_statements".as_ptr(), __size_: 36 },
        2.0,
        0.0,
        16.0,
        string_view { __data_: c"most generated statements in a hook function body".as_ptr(), __size_: 49 },
    );
}

pub static kSymbolHookVisibleReceiverChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSymbolHookVisibleReceiverChance() {
    Tunable::ctor(
        kSymbolHookVisibleReceiverChance.p(),
        string_view { __data_: c"generators.SymbolHook.visible_receiver_chance".as_ptr(), __size_: 45 },
        0.6,
        0.0,
        1.0,
        string_view { __data_: c"probability that the receiver is a visible variable".as_ptr(), __size_: 51 },
    );
}

pub static kSymbolHookDefineChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSymbolHookDefineChance() {
    Tunable::ctor(
        kSymbolHookDefineChance.p(),
        string_view { __data_: c"generators.SymbolHook.define_chance".as_ptr(), __size_: 35 },
        0.3,
        0.0,
        1.0,
        string_view { __data_: c"probability that Object.defineProperty installs the hook".as_ptr(), __size_: 56 },
    );
}

pub static kSymbolHookUseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSymbolHookUseChance() {
    Tunable::ctor(
        kSymbolHookUseChance.p(),
        string_view { __data_: c"generators.SymbolHook.use_chance".as_ptr(), __size_: 32 },
        0.8,
        0.0,
        1.0,
        string_view { __data_: c"probability of an operation that reads the hook".as_ptr(), __size_: 47 },
    );
}

pub static kSymbolHookMaxUnscopables: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSymbolHookMaxUnscopables() {
    Tunable::ctor(
        kSymbolHookMaxUnscopables.p(),
        string_view { __data_: c"generators.SymbolHook.max_unscopables".as_ptr(), __size_: 37 },
        3.0,
        1.0,
        16.0,
        string_view { __data_: c"most names in a Symbol.unscopables object".as_ptr(), __size_: 41 },
    );
}

pub static kSymbolHookNullChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSymbolHookNullChance() {
    Tunable::ctor(
        kSymbolHookNullChance.p(),
        string_view { __data_: c"generators.SymbolHook.null_chance".as_ptr(), __size_: 33 },
        0.1,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that Symbol.unscopables is null instead of an object".as_ptr(),
            __size_: 64,
        },
    );
}

pub static kSymbolHookOddSpeciesChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kSymbolHookOddSpeciesChance() {
    Tunable::ctor(
        kSymbolHookOddSpeciesChance.p(),
        string_view { __data_: c"generators.SymbolHook.odd_species_chance".as_ptr(), __size_: 40 },
        0.2,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the Symbol.species getter returns any value instead of a constructor".as_ptr(),
            __size_: 85,
        },
    );
}

// The well-known symbols of JavaScriptEnvironment.swift:55.
pub static kWellKnownSymbols: rt::Const<[*const i8; 15]> = rt::Const::new([
    c"iterator".as_ptr(),
    c"asyncIterator".as_ptr(),
    c"match".as_ptr(),
    c"matchAll".as_ptr(),
    c"replace".as_ptr(),
    c"search".as_ptr(),
    c"split".as_ptr(),
    c"hasInstance".as_ptr(),
    c"isConcatSpreadable".as_ptr(),
    c"unscopables".as_ptr(),
    c"species".as_ptr(),
    c"toPrimitive".as_ptr(),
    c"toStringTag".as_ptr(),
    c"dispose".as_ptr(),
    c"asyncDispose".as_ptr(),
]);

// A function expression with `params` parameters and a generated body that
// ends with `return <result>`. A null result gives a generated value.
pub unsafe fn HookFunction(
    ctx: *mut GenContext,
    params: i32,
    mut result: *mut Expression,
    is_async: bool,
    is_generator: bool,
) -> *mut FunctionExpression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    rt::large!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, is_async, is_generator);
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
    let mut body = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut body,
        &raw mut inner,
        nested,
        Random::SmallCount(r, Tunable::AsInt(kSymbolHookMaxStatements.p()), 0.5),
    );
    let _body = rt::guard(&raw mut body);
    if is_generator {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
            &raw mut body,
            &mut CodeGen::Stmt(
                &raw mut inner,
                Yield(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1), false) as *mut Expression,
            ),
        );
        if Random::Coin(r) {
            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                &raw mut body,
                &mut CodeGen::Stmt(&raw mut inner, Yield(t, AnyIterable(&raw mut inner), true) as *mut Expression),
            );
        }
    }
    if result.is_null() {
        result = CodeGen::Value(&raw mut inner, js_type::kUnknown, 1);
    }
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
        &raw mut body,
        &mut (Return(t, result) as *mut Statement),
    );
    {
        rt::temp!(t_1, vector_string_view);
        rt::temp!(t_2, vector_Statement_ptr);
        Function(
            t,
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            {
                vector_string_view::ctor(t_1.p(), &raw const names);
                t_1.live()
            },
            {
                *t_2.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body);
                t_2.live()
            },
            is_async,
            is_generator,
        )
    }
}

// The value to install for the well-known symbol `name`. It is a function of
// the right kind for the protocol, or a plain value if the protocol reads
// one. The hook of species is a getter, so *getter becomes true for it.
pub unsafe fn HookValue(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    name: string_view,
    getter: *mut bool,
) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    *getter = false;
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"iterator".as_ptr(), __size_: 8 }) {
        if Random::Coin(r) {
            return HookFunction(ctx, 0, std::ptr::null_mut::<Expression>(), false, true) as *mut Expression;
        }
        return HookFunction(
            ctx,
            0,
            CallMethod(
                t,
                CodeGen::ArrayLiteral(cg, 1),
                string_view { __data_: c"values".as_ptr(), __size_: 6 },
                &mut rt::scoped(vector_Expression_ptr::new()).0,
            ) as *mut Expression,
            false,
            false,
        ) as *mut Expression;
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"asyncIterator".as_ptr(), __size_: 13 }) {
        return HookFunction(ctx, 0, std::ptr::null_mut::<Expression>(), true, true) as *mut Expression;
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"match".as_ptr(), __size_: 5 }) && Random::Coin(r) {
        // IsRegExp() reads Symbol.match as a boolean.
        return CodeGen::Boolean(cg);
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"isConcatSpreadable".as_ptr(), __size_: 18 }) {
        return if Random::Coin(r) { CodeGen::Boolean(cg) } else { CodeGen::Value(cg, js_type::kUnknown, 1) };
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"unscopables".as_ptr(), __size_: 11 }) {
        let mut props = vector_Node_ptr::new();
        let _props = rt::guard(&raw mut props);
        let n: i32 = 1i32.wrapping_add(Random::SmallCount(
            r,
            Tunable::AsInt(kSymbolHookMaxUnscopables.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..n {
            vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                &raw mut props,
                &mut (Prop(t, PlainName(cg), CodeGen::Boolean(cg)) as *mut Node),
            );
        }
        return if Random::Chance(r, Tunable::call(kSymbolHookNullChance.p())) {
            Null(t) as *mut Expression
        } else {
            Object(t, &mut rt::scoped(vector_Node_ptr::new_vector_Node_ptr_ref(&raw mut props)).0) as *mut Expression
        };
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"toStringTag".as_ptr(), __size_: 11 }) {
        return CodeGen::String_(cg);
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"species".as_ptr(), __size_: 7 }) {
        *getter = true;
        let mut ctor = CodeGen::Variable(cg, js_type::kClass) as *mut Expression;
        if ctor.is_null() {
            ctor = Id(
                t,
                string_view::__Cr_new_i8_ptr_1bb49(Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
                    r,
                    initializer_list_const_i8_ptr {
                        __begin_: &[
                            c"Array".as_ptr(),
                            c"Object".as_ptr(),
                            c"Promise".as_ptr(),
                            c"Map".as_ptr(),
                            c"Uint8Array".as_ptr(),
                            c"RegExp".as_ptr(),
                        ] as *const [*const i8; 6] as *const *const i8,
                        __size_: 6,
                    },
                )),
            ) as *mut Expression;
        }
        return HookFunction(
            ctx,
            0,
            if Random::Chance(r, Tunable::call(kSymbolHookOddSpeciesChance.p())) {
                CodeGen::Value(cg, js_type::kUnknown, 1)
            } else {
                ctor
            },
            false,
            false,
        ) as *mut Expression;
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"split".as_ptr(), __size_: 5 }) {
        return HookFunction(ctx, 2, CodeGen::ArrayLiteral(cg, 1), false, false) as *mut Expression;
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"replace".as_ptr(), __size_: 7 })
        || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"match".as_ptr(), __size_: 5 })
        || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"search".as_ptr(), __size_: 6 })
    {
        return HookFunction(ctx, 2, std::ptr::null_mut::<Expression>(), false, false) as *mut Expression;
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"matchAll".as_ptr(), __size_: 8 }) {
        return HookFunction(
            ctx,
            1,
            CallMethod(
                t,
                CodeGen::ArrayLiteral(cg, 1),
                string_view { __data_: c"values".as_ptr(), __size_: 6 },
                &mut rt::scoped(vector_Expression_ptr::new()).0,
            ) as *mut Expression,
            false,
            false,
        ) as *mut Expression;
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"hasInstance".as_ptr(), __size_: 11 }) {
        return HookFunction(ctx, 1, CodeGen::Condition(cg, 1), false, false) as *mut Expression;
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"toPrimitive".as_ptr(), __size_: 11 }) {
        return HookFunction(ctx, 1, CodeGen::Value(cg, js_type::kNumber, 1), false, false) as *mut Expression;
    }
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"asyncDispose".as_ptr(), __size_: 12 }) {
        return HookFunction(ctx, 0, std::ptr::null_mut::<Expression>(), true, false) as *mut Expression;
    }
    // dispose
    HookFunction(ctx, 0, std::ptr::null_mut::<Expression>(), false, false) as *mut Expression
}

// An operation that reads the hook of `name` on `receiver`, or nullptr when
// it needs a context that this position does not give.
pub unsafe fn HookUse(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    name: string_view,
    receiver: string_view,
) -> *mut Statement {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let o = Id(t, receiver) as *mut Expression;
    let mut use_: *mut Expression = std::ptr::null_mut::<Expression>();
    if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"iterator".as_ptr(), __size_: 8 }) {
        {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, vector_Expression_ptr);
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, vector_Expression_ptr);
            use_ = if Random::Coin(r) {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_1.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_3 = [Spread(t, o) as *mut Expression];
                            &raw const t_3
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                Array(t, t_1.live()) as *mut Expression
            } else {
                CallMethod(
                    t,
                    Id(t, string_view { __data_: c"Array".as_ptr(), __size_: 5 }) as *mut Expression,
                    string_view { __data_: c"from".as_ptr(), __size_: 4 },
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_2.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_4 = [o];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression
            };
        }
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"asyncIterator".as_ptr(), __size_: 13 }) {
        {
            let mut t_6 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, vector_Expression_ptr);
            use_ = CallMethod(
                t,
                Id(t, string_view { __data_: c"Array".as_ptr(), __size_: 5 }) as *mut Expression,
                string_view { __data_: c"fromAsync".as_ptr(), __size_: 9 },
                {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_5.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_6 = [o];
                                &raw const t_6
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                },
            ) as *mut Expression;
        }
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"match".as_ptr(), __size_: 5 })
        || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"matchAll".as_ptr(), __size_: 8 })
        || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"replace".as_ptr(), __size_: 7 })
        || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"search".as_ptr(), __size_: 6 })
        || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"split".as_ptr(), __size_: 5 })
    {
        let mut args = rt::room!(vector_Expression_ptr);
        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
            &raw mut args,
            initializer_list_Expression_ptr {
                __begin_: &[o] as *const [*mut Expression; 1] as *const *mut Expression,
                __size_: 1,
            },
        );
        let _args = rt::guard(&raw mut args);
        if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"replace".as_ptr(), __size_: 7 }) {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(&raw mut args, &mut CodeGen::String_(cg));
        }
        let method: *const i8 =
            if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"match".as_ptr(), __size_: 5 })
                && Random::Coin(r)
            {
                Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
                    r,
                    initializer_list_const_i8_ptr {
                        __begin_: &[c"startsWith".as_ptr(), c"includes".as_ptr(), c"endsWith".as_ptr()]
                            as *const [*const i8; 3] as *const *const i8,
                        __size_: 3,
                    },
                )
            } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"match".as_ptr(), __size_: 5 }) {
                c"match".as_ptr()
            } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"matchAll".as_ptr(), __size_: 8 }) {
                c"matchAll".as_ptr()
            } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"replace".as_ptr(), __size_: 7 }) {
                c"replace".as_ptr()
            } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"search".as_ptr(), __size_: 6 }) {
                c"search".as_ptr()
            } else {
                c"split".as_ptr()
            };
        use_ = CallMethod(
            t,
            CodeGen::String_(cg),
            string_view::__Cr_new_i8_ptr_1bb49(method),
            &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
        ) as *mut Expression;
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"hasInstance".as_ptr(), __size_: 11 }) {
        use_ = Binary(t, binary_op::kInstanceof, CodeGen::Value(cg, js_type::kUnknown, 1), o) as *mut Expression;
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"isConcatSpreadable".as_ptr(), __size_: 18 }) {
        {
            let mut t_8 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_7, vector_Expression_ptr);
            use_ =
                CallMethod(t, CodeGen::ArrayLiteral(cg, 1), string_view { __data_: c"concat".as_ptr(), __size_: 6 }, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_7.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_8 = [o];
                                &raw const t_8
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_7.live()
                }) as *mut Expression;
        }
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"unscopables".as_ptr(), __size_: 11 }) {
        if (*ctx).syntax.strict {
            return std::ptr::null_mut::<Statement>();
        }
        let w = Tree::New_WithStatement(t, -1, -1);
        (*w).object = o;
        {
            let mut t_10 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_9, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_9.p(),
                initializer_list_Statement_ptr {
                    __begin_: {
                        t_10 = [CodeGen::Stmt(cg, Id(t, PlainName(cg)) as *mut Expression)];
                        &raw const t_10
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            (*w).body = Block(t, t_9.live()) as *mut Statement;
        }
        return w as *mut Statement;
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"species".as_ptr(), __size_: 7 }) {
        use_ = CallMethod(
            t,
            o,
            string_view::__Cr_new_i8_ptr_1bb49(Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
                r,
                initializer_list_const_i8_ptr {
                    __begin_: &[c"map".as_ptr(), c"filter".as_ptr(), c"slice".as_ptr(), c"concat".as_ptr()]
                        as *const [*const i8; 4] as *const *const i8,
                    __size_: 4,
                },
            )),
            &mut rt::scoped(vector_Expression_ptr::new()).0,
        ) as *mut Expression;
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"toPrimitive".as_ptr(), __size_: 11 }) {
        {
            let mut t_13 = rt::room!([string_view; 2]);
            rt::temp!(t_11, vector_string_view);
            let mut t_14 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_12, vector_Expression_ptr);
            use_ = if Random::Coin(r) {
                Binary(t, binary_op::kAdd, o, CodeGen::Number(cg)) as *mut Expression
            } else {
                vector_string_view::ctor_initializer_list_string_view(
                    t_11.p(),
                    initializer_list_string_view {
                        __begin_: {
                            t_13 = [
                                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                            ];
                            &raw const t_13
                        } as *const string_view,
                        __size_: 2,
                    },
                );
                Template(t, t_11.live(), {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_12.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_14 = [o];
                                &raw const t_14
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_12.live()
                }) as *mut Expression
            };
        }
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"toStringTag".as_ptr(), __size_: 11 }) {
        {
            let mut t_16 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_15, vector_Expression_ptr);
            use_ = Call(
                t,
                Member(
                    t,
                    Member(
                        t,
                        Member(
                            t,
                            Id(t, string_view { __data_: c"Object".as_ptr(), __size_: 6 }) as *mut Expression,
                            string_view { __data_: c"prototype".as_ptr(), __size_: 9 },
                        ) as *mut Expression,
                        string_view { __data_: c"toString".as_ptr(), __size_: 8 },
                    ) as *mut Expression,
                    string_view { __data_: c"call".as_ptr(), __size_: 4 },
                ) as *mut Expression,
                {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_15.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_16 = [o];
                                &raw const t_16
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_15.live()
                },
            ) as *mut Expression;
        }
    } else if op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"dispose".as_ptr(), __size_: 7 }) {
        let d = Declare(
            t,
            variable_kind::kUsing,
            Builder::FreshName((*ctx).builder, string_view { __data_: c"u".as_ptr(), __size_: 1 }),
            o,
        );
        return {
            let mut t_19 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_18, vector_Statement_ptr);
            let mut t_20 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_17, vector_Statement_ptr);
            rt::temp!(t_21, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_17.p(),
                initializer_list_Statement_ptr {
                    __begin_: {
                        vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                            t_18.p(),
                            initializer_list_Statement_ptr {
                                __begin_: {
                                    t_19 = [d as *mut Statement];
                                    &raw const t_19
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_20 = [Block(t, t_18.live()) as *mut Statement];
                        &raw const t_20
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            Try(
                t,
                t_17.live(),
                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                {
                    *t_21.p() = vector_Statement_ptr::new();
                    t_21.live()
                },
                std::ptr::null_mut::<vector_Statement_ptr>(),
            ) as *mut Statement
        };
    } else {
        // asyncDispose
        if !(*ctx).syntax.in_async || (*ctx).syntax.in_static_block {
            return std::ptr::null_mut::<Statement>();
        }
        let d = Declare(
            t,
            variable_kind::kAwaitUsing,
            Builder::FreshName((*ctx).builder, string_view { __data_: c"u".as_ptr(), __size_: 1 }),
            o,
        );
        return {
            let mut t_24 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_23, vector_Statement_ptr);
            let mut t_25 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_22, vector_Statement_ptr);
            rt::temp!(t_26, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_22.p(),
                initializer_list_Statement_ptr {
                    __begin_: {
                        vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                            t_23.p(),
                            initializer_list_Statement_ptr {
                                __begin_: {
                                    t_24 = [d as *mut Statement];
                                    &raw const t_24
                                } as *const *mut Statement,
                                __size_: 1,
                            },
                        );
                        t_25 = [Block(t, t_23.live()) as *mut Statement];
                        &raw const t_25
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            Try(
                t,
                t_22.live(),
                string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                {
                    *t_26.p() = vector_Statement_ptr::new();
                    t_26.live()
                },
                std::ptr::null_mut::<vector_Statement_ptr>(),
            ) as *mut Statement
        };
    }
    // The hook can throw, and the receiver may not fit the protocol.
    {
        let mut t_28 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_27, vector_Statement_ptr);
        rt::temp!(t_29, vector_Statement_ptr);
        vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
            t_27.p(),
            initializer_list_Statement_ptr {
                __begin_: {
                    t_28 = [CodeGen::Stmt(cg, use_)];
                    &raw const t_28
                } as *const *mut Statement,
                __size_: 1,
            },
        );
        Try(
            t,
            t_27.live(),
            string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
            {
                *t_29.p() = vector_Statement_ptr::new();
                t_29.live()
            },
            std::ptr::null_mut::<vector_Statement_ptr>(),
        ) as *mut Statement
    }
}

pub unsafe fn GenSymbolHook(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let name = string_view::__Cr_new_i8_ptr_1bb49(
        *(kWellKnownSymbols.p() as *const *const i8)
            .add(Random::Index(r, size_of::<[*const i8; 15]>() / size_of::<*const i8>())),
    );
    // The receiver.
    let mut receiver = string_view::__Cr_new_41bb1();
    if Random::Chance(r, Tunable::call(kSymbolHookVisibleReceiverChance.p())) {
        let id = CodeGen::Variable(
            cg,
            *(GenSymbolHook_kTypes.p() as *const JsType)
                .add(Random::Index(r, size_of::<[JsType; 5]>() / size_of::<JsType>())),
        );
        if !id.is_null() {
            receiver = (*id).name;
        }
    }
    if receiver.__Cr_empty_const_13357() {
        let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut type_: JsType = js_type::kObject;
        match Random::Index(r, 4) {
            0 => {
                value = CodeGen::ObjectLiteral(cg, 1);
            }
            1 => {
                value = CodeGen::ArrayLiteral(cg, 1);
                type_ = js_type::kArray;
            }
            2 => {
                value = CodeGen::RegExp(cg);
                type_ = js_type::kRegExp;
            }
            _ => {
                value = Member(
                    t,
                    Class(
                        t,
                        string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                        std::ptr::null_mut::<Expression>(),
                        &mut rt::scoped(vector_Node_ptr::new()).0,
                    ) as *mut Expression,
                    string_view { __data_: c"prototype".as_ptr(), __size_: 9 },
                ) as *mut Expression;
            }
        }
        Push(out, CodeGen::Declare(cg, value, type_, string_view { __data_: c"o".as_ptr(), __size_: 1 }));
        receiver = LastDeclared(ctx);
    }
    let mut getter: bool = false;
    let hook = HookValue(ctx, cg, name, &raw mut getter);
    let key = Member(t, Id(t, string_view { __data_: c"Symbol".as_ptr(), __size_: 6 }) as *mut Expression, name)
        as *mut Expression;
    // Function.prototype[Symbol.hasInstance] is not writable, and a getter
    // needs a descriptor: both use Object.defineProperty.
    if getter
        || op_eq_i8_char_traits_i8_1(name, string_view { __data_: c"hasInstance".as_ptr(), __size_: 11 })
        || Random::Chance(r, Tunable::call(kSymbolHookDefineChance.p()))
    {
        let mut descriptor = rt::room!(vector_Node_ptr);
        vector_Node_ptr::ctor_initializer_list_Node_ptr(
            &raw mut descriptor,
            initializer_list_Node_ptr {
                __begin_: &[
                    Prop(
                        t,
                        string_view::__Cr_new_i8_ptr_1bb49(if getter { c"get".as_ptr() } else { c"value".as_ptr() }),
                        hook,
                    ) as *mut Node,
                    Prop(
                        t,
                        string_view { __data_: c"configurable".as_ptr(), __size_: 12 },
                        Bool(t, true) as *mut Expression,
                    ) as *mut Node,
                ] as *const [*mut Node; 2] as *const *mut Node,
                __size_: 2,
            },
        );
        let _descriptor = rt::guard(&raw mut descriptor);
        {
            rt::temp!(t_3, vector_Node_ptr);
            let mut t_4 = rt::room!([*mut Expression; 3]);
            rt::temp!(t_2, vector_Expression_ptr);
            let mut t_5 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_1, vector_Statement_ptr);
            rt::temp!(t_6, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_1.p(),
                initializer_list_Statement_ptr {
                    __begin_: {
                        t_5 = [CodeGen::Stmt(
                            cg,
                            CallMethod(
                                t,
                                Id(t, string_view { __data_: c"Object".as_ptr(), __size_: 6 }) as *mut Expression,
                                string_view { __data_: c"defineProperty".as_ptr(), __size_: 14 },
                                {
                                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                                        t_2.p(),
                                        initializer_list_Expression_ptr {
                                            __begin_: {
                                                t_4 = [
                                                    Id(t, receiver) as *mut Expression,
                                                    key,
                                                    Object(t, {
                                                        *t_3.p() = vector_Node_ptr::new_vector_Node_ptr_ref(
                                                            &raw mut descriptor,
                                                        );
                                                        t_3.live()
                                                    })
                                                        as *mut Expression,
                                                ];
                                                &raw const t_4
                                            }
                                                as *const *mut Expression,
                                            __size_: 3,
                                        },
                                    );
                                    t_2.live()
                                },
                            ) as *mut Expression,
                        )];
                        &raw const t_5
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            Push(
                out,
                Try(
                    t,
                    t_1.live(),
                    string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                    {
                        *t_6.p() = vector_Statement_ptr::new();
                        t_6.live()
                    },
                    std::ptr::null_mut::<vector_Statement_ptr>(),
                ) as *mut Statement,
            )
        };
    } else {
        {
            let mut t_8 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_7, vector_Statement_ptr);
            rt::temp!(t_9, vector_Statement_ptr);
            vector_Statement_ptr::ctor_initializer_list_Statement_ptr(
                t_7.p(),
                initializer_list_Statement_ptr {
                    __begin_: {
                        t_8 = [CodeGen::Stmt(
                            cg,
                            Assign(
                                t,
                                Index(t, Id(t, receiver) as *mut Expression, key) as *mut Expression,
                                hook,
                                assign_op::kAssign,
                            ) as *mut Expression,
                        )];
                        &raw const t_8
                    } as *const *mut Statement,
                    __size_: 1,
                },
            );
            Push(
                out,
                Try(
                    t,
                    t_7.live(),
                    string_view { __data_: rt::EMPTY.as_ptr(), __size_: 0 },
                    {
                        *t_9.p() = vector_Statement_ptr::new();
                        t_9.live()
                    },
                    std::ptr::null_mut::<vector_Statement_ptr>(),
                ) as *mut Statement,
            )
        };
    }
    if Random::Chance(r, Tunable::call(kSymbolHookUseChance.p())) {
        let use_ = HookUse(ctx, cg, name, receiver);
        if !use_.is_null() {
            Push(out, use_);
        }
    }
    true
}

pub static GenSymbolHook_kTypes: rt::Const<[JsType; 5]> =
    rt::Const::new([js_type::kObject, js_type::kArray, js_type::kRegExp, js_type::kFunction, js_type::kClass]);

pub static kIteratorChainMaxSteps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIteratorChainMaxSteps() {
    Tunable::ctor(
        kIteratorChainMaxSteps.p(),
        string_view { __data_: c"generators.IteratorChain.max_steps".as_ptr(), __size_: 34 },
        3.0,
        0.0,
        8.0,
        string_view { __data_: c"most lazy helper calls between the source and the end".as_ptr(), __size_: 53 },
    );
}

pub static kIteratorChainZipChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIteratorChainZipChance() {
    Tunable::ctor(
        kIteratorChainZipChance.p(),
        string_view { __data_: c"generators.IteratorChain.zip_chance".as_ptr(), __size_: 35 },
        0.25,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that the source is Iterator.zip or Iterator.zipKeyed".as_ptr(),
            __size_: 64,
        },
    );
}

pub static kIteratorChainOptionsChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIteratorChainOptionsChance() {
    Tunable::ctor(
        kIteratorChainOptionsChance.p(),
        string_view { __data_: c"generators.IteratorChain.options_chance".as_ptr(), __size_: 39 },
        0.5,
        0.0,
        1.0,
        string_view { __data_: c"probability that a zip call gets an options object".as_ptr(), __size_: 50 },
    );
}

pub static kIteratorChainMaxZipped: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIteratorChainMaxZipped() {
    Tunable::ctor(
        kIteratorChainMaxZipped.p(),
        string_view { __data_: c"generators.IteratorChain.max_zipped".as_ptr(), __size_: 35 },
        3.0,
        1.0,
        8.0,
        string_view { __data_: c"most iterables that a zip call combines".as_ptr(), __size_: 39 },
    );
}

pub static kIteratorChainMaxCount: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kIteratorChainMaxCount() {
    Tunable::ctor(
        kIteratorChainMaxCount.p(),
        string_view { __data_: c"generators.IteratorChain.max_count".as_ptr(), __size_: 34 },
        5.0,
        0.0,
        1e03,
        string_view { __data_: c"largest count passed to take and drop".as_ptr(), __size_: 37 },
    );
}

// A callback for an iterator helper: an arrow with a generated expression,
// or a function with a generated body.
pub unsafe fn HelperCallback(ctx: *mut GenContext, params: i32, returns_iterable: bool) -> *mut Expression {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    rt::large!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, true, false, false);
    let _nested = rt::guard(nested);
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    for _ in 0..params {
        vector_string_view::__Cr_push_back_string_view_ref_3b6a1(
            &raw mut names,
            &mut Builder::FreshName((*ctx).builder, string_view { __data_: c"x".as_ptr(), __size_: 1 }),
        );
        GenContext::Declare(nested, *vector_string_view::back(&raw mut names), js_type::kUnknown, false);
    }
    let mut inner = CodeGen::new(nested);
    let result: *mut Expression = if returns_iterable {
        AnyIterable(&raw mut inner)
    } else {
        CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)
    };
    if Random::Coin(r) {
        return {
            rt::temp!(t_1, vector_string_view);
            vector_string_view::ctor(t_1.p(), &raw const names);
            ArrowExpr(t, t_1.live(), result, false) as *mut Expression
        };
    }
    let mut body = rt::room!(vector_Statement_ptr);
    CodeGen::Body(
        &raw mut body,
        &raw mut inner,
        nested,
        Random::SmallCount(r, Tunable::AsInt(kSymbolHookMaxStatements.p()), 0.5),
    );
    let _body = rt::guard(&raw mut body);
    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
        &raw mut body,
        &mut (Return(t, result) as *mut Statement),
    );
    {
        rt::temp!(t_2, vector_string_view);
        rt::temp!(t_3, vector_Statement_ptr);
        vector_string_view::ctor(t_2.p(), &raw const names);
        Arrow(
            t,
            t_2.live(),
            {
                *t_3.p() = vector_Statement_ptr::new_vector_Statement_ptr_ref(&raw mut body);
                t_3.live()
            },
            false,
        ) as *mut Expression
    }
}

pub unsafe fn GenIteratorChain(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut vector_Statement_ptr) -> bool {
    let r: *mut Random = GenContext::rng(ctx);
    let t = T(ctx);
    let mut chain: *mut Expression = std::ptr::null_mut::<Expression>();
    if Random::Chance(r, Tunable::call(kIteratorChainZipChance.p())) {
        let n: i32 = 1i32.wrapping_add(Random::Index(r, Tunable::AsInt(kIteratorChainMaxZipped.p()) as usize) as i32);
        let keyed = Random::Coin(r);
        let mut iterables = vector_Expression_ptr::new();
        let _iterables = rt::guard(&raw mut iterables);
        let mut props = vector_Node_ptr::new();
        let _props = rt::guard(&raw mut props);
        for _ in 0..n {
            if keyed {
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    &raw mut props,
                    &mut (Prop(
                        t,
                        Builder::FreshName((*ctx).builder, string_view { __data_: c"k".as_ptr(), __size_: 1 }),
                        AnyIterable(cg),
                    ) as *mut Node),
                );
            } else {
                vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                    &raw mut iterables,
                    &mut AnyIterable(cg),
                );
            }
        }
        let mut args = rt::room!(vector_Expression_ptr);
        {
            rt::temp!(t_1, vector_Node_ptr);
            rt::temp!(t_2, vector_Expression_ptr);
            vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                &raw mut args,
                initializer_list_Expression_ptr {
                    __begin_: &[if keyed {
                        *t_1.p() = vector_Node_ptr::new_vector_Node_ptr_ref(&raw mut props);
                        Object(t, t_1.live()) as *mut Expression
                    } else {
                        *t_2.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut iterables);
                        Array(t, t_2.live()) as *mut Expression
                    }] as *const [*mut Expression; 1] as *const *mut Expression,
                    __size_: 1,
                },
            );
        }
        let _args = rt::guard(&raw mut args);
        if Random::Chance(r, Tunable::call(kIteratorChainOptionsChance.p())) {
            let mut options = rt::room!(vector_Node_ptr);
            vector_Node_ptr::ctor_initializer_list_Node_ptr(
                &raw mut options,
                initializer_list_Node_ptr {
                    __begin_: &[Prop(
                        t,
                        string_view { __data_: c"mode".as_ptr(), __size_: 4 },
                        Str(
                            t,
                            string_view::__Cr_new_i8_ptr_1bb49(
                                Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
                                    r,
                                    initializer_list_const_i8_ptr {
                                        __begin_: &[c"shortest".as_ptr(), c"longest".as_ptr(), c"strict".as_ptr()]
                                            as *const [*const i8; 3]
                                            as *const *const i8,
                                        __size_: 3,
                                    },
                                ),
                            ),
                        ) as *mut Expression,
                    ) as *mut Node] as *const [*mut Node; 1] as *const *mut Node,
                    __size_: 1,
                },
            );
            let _options = rt::guard(&raw mut options);
            if Random::Coin(r) {
                vector_Node_ptr::__Cr_push_back_Node_ptr_ref_a33f8(
                    &raw mut options,
                    &mut (Prop(
                        t,
                        string_view { __data_: c"padding".as_ptr(), __size_: 7 },
                        if keyed { CodeGen::ObjectLiteral(cg, 1) } else { CodeGen::ArrayLiteral(cg, 1) },
                    ) as *mut Node),
                );
            }
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                &raw mut args,
                &mut (Object(t, &mut rt::scoped(vector_Node_ptr::new_vector_Node_ptr_ref(&raw mut options)).0)
                    as *mut Expression),
            );
        }
        chain = CallMethod(
            t,
            Id(t, string_view { __data_: c"Iterator".as_ptr(), __size_: 8 }) as *mut Expression,
            string_view::__Cr_new_i8_ptr_1bb49(if keyed { c"zipKeyed".as_ptr() } else { c"zip".as_ptr() }),
            &mut rt::scoped(vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut args)).0,
        ) as *mut Expression;
    } else {
        {
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, vector_Expression_ptr);
            chain = CallMethod(
                t,
                Id(t, string_view { __data_: c"Iterator".as_ptr(), __size_: 8 }) as *mut Expression,
                string_view { __data_: c"from".as_ptr(), __size_: 4 },
                {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_3.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_4 = [AnyIterable(cg)];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression;
        }
    }
    let steps = Random::SmallCount(r, Tunable::AsInt(kIteratorChainMaxSteps.p()), 0.5);
    for _ in 0..steps {
        match Random::Index(r, 5) {
            0 => {
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, vector_Expression_ptr);
                chain = CallMethod(t, chain, string_view { __data_: c"map".as_ptr(), __size_: 3 }, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_5.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_6 = [HelperCallback(ctx, 2, false)];
                                &raw const t_6
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                }) as *mut Expression;
            }
            1 => {
                let mut t_8 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_7, vector_Expression_ptr);
                chain = CallMethod(t, chain, string_view { __data_: c"filter".as_ptr(), __size_: 6 }, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_7.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_8 = [HelperCallback(ctx, 2, false)];
                                &raw const t_8
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_7.live()
                }) as *mut Expression;
            }
            2 => {
                let mut t_10 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_9, vector_Expression_ptr);
                chain = CallMethod(t, chain, string_view { __data_: c"flatMap".as_ptr(), __size_: 7 }, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_9.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_10 = [HelperCallback(ctx, 1, true)];
                                &raw const t_10
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_9.live()
                }) as *mut Expression;
            }
            _ => {
                let mut t_12 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_11, vector_Expression_ptr);
                chain = CallMethod(
                    t,
                    chain,
                    string_view::__Cr_new_i8_ptr_1bb49(if Random::Coin(r) {
                        c"take".as_ptr() as *const [i8; 5]
                    } else {
                        c"drop".as_ptr() as *const [i8; 5]
                    } as *const i8),
                    {
                        vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                            t_11.p(),
                            initializer_list_Expression_ptr {
                                __begin_: {
                                    t_12 = [Num(
                                        t,
                                        Random::Range(r, 0, Tunable::AsInt(kIteratorChainMaxCount.p()) as isize) as f64,
                                    ) as *mut Expression];
                                    &raw const t_12
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_11.live()
                    },
                ) as *mut Expression;
            }
        }
    }
    match Random::Index(r, 6) {
        0 => {
            let mut t_14 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_13, vector_Expression_ptr);
            chain = CallMethod(t, chain, string_view { __data_: c"reduce".as_ptr(), __size_: 6 }, {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_13.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_14 = [HelperCallback(ctx, 2, false), CodeGen::Value(cg, js_type::kUnknown, 0)];
                            &raw const t_14
                        } as *const *mut Expression,
                        __size_: 2,
                    },
                );
                t_13.live()
            }) as *mut Expression;
        }
        1 => {
            let mut t_16 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_15, vector_Expression_ptr);
            chain = CallMethod(
                t,
                chain,
                string_view::__Cr_new_i8_ptr_1bb49(Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
                    r,
                    initializer_list_const_i8_ptr {
                        __begin_: &[c"some".as_ptr(), c"every".as_ptr(), c"find".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size_: 3,
                    },
                )),
                {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_15.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_16 = [HelperCallback(ctx, 1, false)];
                                &raw const t_16
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_15.live()
                },
            ) as *mut Expression;
        }
        2 => {
            let mut t_18 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_17, vector_Expression_ptr);
            chain = CallMethod(t, chain, string_view { __data_: c"forEach".as_ptr(), __size_: 7 }, {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_17.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_18 = [HelperCallback(ctx, 1, false)];
                            &raw const t_18
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_17.live()
            }) as *mut Expression;
        }
        3 => {
            let mut t_20 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_19, vector_Expression_ptr);
            vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                t_19.p(),
                initializer_list_Expression_ptr {
                    __begin_: {
                        t_20 = [Spread(t, chain) as *mut Expression];
                        &raw const t_20
                    } as *const *mut Expression,
                    __size_: 1,
                },
            );
            chain = Array(t, t_19.live()) as *mut Expression;
        }
        _ => {
            chain = CallMethod(
                t,
                chain,
                string_view { __data_: c"toArray".as_ptr(), __size_: 7 },
                &mut rt::scoped(vector_Expression_ptr::new()).0,
            ) as *mut Expression;
        }
    }
    // Iterator.zip with mode "strict" throws for iterables of other lengths,
    // and the callbacks can throw.
    CodeGen::DeclareMaybeGuarded(
        cg,
        out,
        chain,
        js_type::kArray,
        string_view { __data_: c"r".as_ptr(), __size_: 1 },
        1.0,
    );
    true
}

pub static kAnyIterableVariableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAnyIterableVariableChance() {
    Tunable::ctor(
        kAnyIterableVariableChance.p(),
        string_view { __data_: c"codegen.any_iterable.variable_chance".as_ptr(), __size_: 36 },
        0.5,
        0.0,
        1.0,
        string_view {
            __data_: c"probability that an iterable is a visible variable of an iterable type".as_ptr(),
            __size_: 70,
        },
    );
}

pub static kAnyIterableMaxPairs: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kAnyIterableMaxPairs() {
    Tunable::ctor(
        kAnyIterableMaxPairs.p(),
        string_view { __data_: c"codegen.any_iterable.max_pairs".as_ptr(), __size_: 30 },
        3.0,
        0.0,
        16.0,
        string_view { __data_: c"most entries of a new Map".as_ptr(), __size_: 25 },
    );
}

pub unsafe fn AnyIterable(cg: *mut CodeGen) -> *mut Expression {
    let r: *mut Random = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    if Random::Chance(r, Tunable::call(kAnyIterableVariableChance.p())) {
        let id = CodeGen::Variable(
            cg,
            *(AnyIterable_kTypes.p() as *const JsType)
                .add(Random::Index(r, size_of::<[JsType; 5]>() / size_of::<JsType>())),
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    match Random::Index(r, 7) {
        0 => CodeGen::String_(cg),
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, vector_Expression_ptr);
            New(t, Id(t, string_view { __data_: c"Set".as_ptr(), __size_: 3 }) as *mut Expression, {
                vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                    t_1.p(),
                    initializer_list_Expression_ptr {
                        __begin_: {
                            t_2 = [CodeGen::ArrayLiteral(cg, 1)];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_1.live()
            }) as *mut Expression
        }
        2 => {
            let mut pairs = vector_Expression_ptr::new();
            let _pairs = rt::guard(&raw mut pairs);
            let n = Random::SmallCount(r, Tunable::AsInt(kAnyIterableMaxPairs.p()), 0.5);
            for _ in 0..n {
                {
                    let mut t_4 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_3, vector_Expression_ptr);
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_3.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_4 = [
                                    CodeGen::Value(cg, js_type::kUnknown, 1),
                                    CodeGen::Value(cg, js_type::kUnknown, 1),
                                ];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                        &raw mut pairs,
                        &mut (Array(t, t_3.live()) as *mut Expression),
                    );
                }
            }
            {
                rt::temp!(t_6, vector_Expression_ptr);
                let mut t_7 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, vector_Expression_ptr);
                New(t, Id(t, string_view { __data_: c"Map".as_ptr(), __size_: 3 }) as *mut Expression, {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_5.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                *t_6.p() = vector_Expression_ptr::new_vector_Expression_ptr_ref(&raw mut pairs);
                                t_7 = [Array(t, t_6.live()) as *mut Expression];
                                &raw const t_7
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_5.live()
                }) as *mut Expression
            }
        }
        3 => {
            let mut base = CodeGen::Variable(cg, js_type::kArray) as *mut Expression;
            if base.is_null() {
                base = CodeGen::ArrayLiteral(cg, 1);
            }
            CallMethod(
                t,
                base,
                string_view::__Cr_new_i8_ptr_1bb49(Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
                    r,
                    initializer_list_const_i8_ptr {
                        __begin_: &[c"keys".as_ptr(), c"values".as_ptr(), c"entries".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size_: 3,
                    },
                )),
                &mut rt::scoped(vector_Expression_ptr::new()).0,
            ) as *mut Expression
        }
        4 => {
            // A generator object of a new generator function.
            let fn_: *mut FunctionExpression = {
                rt::temp!(t_9, vector_string_view);
                let mut t_10 = rt::room!([*mut Statement; 2]);
                rt::temp!(t_8, vector_Statement_ptr);
                Function(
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
                                    t_10 = [
                                        CodeGen::Stmt(
                                            cg,
                                            Yield(t, CodeGen::Value(cg, js_type::kUnknown, 1), false)
                                                as *mut Expression,
                                        ),
                                        CodeGen::Stmt(
                                            cg,
                                            Yield(t, CodeGen::ArrayLiteral(cg, 1), true) as *mut Expression,
                                        ),
                                    ];
                                    &raw const t_10
                                } as *const *mut Statement,
                                __size_: 2,
                            },
                        );
                        t_8.live()
                    },
                    false,
                    true,
                )
            };
            Call(t, fn_ as *mut Expression, &mut rt::scoped(vector_Expression_ptr::new()).0) as *mut Expression
        }
        5 => {
            let mut t_12 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_11, vector_Expression_ptr);
            New(
                t,
                Id(
                    t,
                    string_view::__Cr_new_i8_ptr_1bb49(Random::Pick_const_i8_ptr_initializer_list_const_i8_ptr(
                        r,
                        initializer_list_const_i8_ptr {
                            __begin_: &[c"Uint8Array".as_ptr(), c"Float64Array".as_ptr(), c"Int16Array".as_ptr()]
                                as *const [*const i8; 3] as *const *const i8,
                            __size_: 3,
                        },
                    )),
                ) as *mut Expression,
                {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        t_11.p(),
                        initializer_list_Expression_ptr {
                            __begin_: {
                                t_12 = [CodeGen::ArrayLiteral(cg, 1)];
                                &raw const t_12
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_11.live()
                },
            ) as *mut Expression
        }
        _ => CodeGen::ArrayLiteral(cg, 1),
    }
}

pub static AnyIterable_kTypes: rt::Const<[JsType; 5]> =
    rt::Const::new([js_type::kArray, js_type::kString, js_type::kMap, js_type::kSet, js_type::kTypedArray]);

pub unsafe fn ShapesGenerators(ret: *mut vector_ShapesGenerator) {
    vector_ShapesGenerator::ctor(ret, initializer_list_ShapesGenerator { __begin_: &[ShapesGenerator { name: c"Imitation".as_ptr(), description: c"a stand-in for a value: valueOf/toPrimitive hook, proxy, subclass instance or __proto__ literal".as_ptr(), weight: 1.5, requirements: kRecursive, fn_: Some(GenImitation) }, ShapesGenerator { name: c"LiteralFactory".as_ptr(), description: c"function mk(a) { ...; return {x: a}; } called 5-10 times in a loop".as_ptr(), weight: 1.0, requirements: kRecursive, fn_: Some(GenLiteralFactory) }, ShapesGenerator { name: c"NumberChain".as_ptr(), description: c"3-7 dependent let statements with arithmetic, bitwise, shift and Math operations".as_ptr(), weight: 2.0, requirements: kNoRequirement, fn_: Some(GenNumberChain) }, ShapesGenerator { name: c"TryFinally".as_ptr(), description: c"try { try {...} finally {...} } catch {}: a catch-less try/finally in a guard".as_ptr(), weight: 1.0, requirements: kRecursive, fn_: Some(GenTryFinally) }, ShapesGenerator { name: c"ComplexForLoop".as_ptr(), description: c"for (let i = 0, j = n; ; i++, j--) with several variables or an empty part".as_ptr(), weight: 1.0, requirements: kRecursive, fn_: Some(GenComplexForLoop) }, ShapesGenerator { name: c"LabeledLoops".as_ptr(), description: c"L1: for (...) { L2: while (...) { if (c) continue L1; } } and break L from nested blocks".as_ptr(), weight: 1.0, requirements: kRecursive, fn_: Some(GenLabeledLoops) }, ShapesGenerator { name: c"SymbolHook".as_ptr(), description: c"o[Symbol.split] = function(s, l) {...} for the 15 well-known symbols, then a use".as_ptr(), weight: 1.0, requirements: kRecursive, fn_: Some(GenSymbolHook) }, ShapesGenerator { name: c"IteratorChain".as_ptr(), description: c"Iterator.from(x).map(f).take(n).toArray(), Iterator.zip([a, b], {mode})".as_ptr(), weight: 1.0, requirements: kRecursive, fn_: Some(GenIteratorChain) }] as *const [ShapesGenerator; 8] as *const ShapesGenerator, __size_: 8 });
}

// One generator of shapes_generators.cc or template_generators.cc.
// GeneratorSet::CreateDefault() registers these entries after the generators
// of generators.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShapesGenerator {
    pub name: *const i8,
    pub description: *const i8,
    pub weight: f64,
    pub requirements: u32,
    pub fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut vector_Statement_ptr) -> bool>,
}
