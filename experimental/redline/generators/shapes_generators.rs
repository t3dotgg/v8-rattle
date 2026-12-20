// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/shapes_generators.cc, experimental/redline/generators/shapes_generators.h

use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, binary, block, bool_, break_, call, call_method, case, class, class_decl,
    class_field, class_method, const_, continue_, counted_loop, declare, for_, for_of, function, function_decl, id,
    if_, index, let_, logical, make, member, method, native, null, num, object, prop, prop_expression, return_, seq,
    spread, str_, switch, template, throw, try_, unary, update, while_, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, JsType};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, BlockStatement, Expression, ForOfStatement, ForStatement, FunctionExpression, Identifier,
    MethodKind, Node, Property, Statement, SwitchCase, TryStatement, UnaryExpression, UnaryOp, UpdateOp,
    VariableDeclarator, VariableKind, WhileStatement, WithStatement,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement};
use crate::lib::algorithm::find_ptr___wrap_iter;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::{
    VectorExpressionPtrAllocator, VectorGenContext, VectorJsType, VectorNodePtrAllocator, VectorShapesGenerator,
    VectorStatementPtrAllocator, VectorStatementPtrVectorAllocator, VectorStringViewAllocator, VectorSwitchCase,
    VectorVariableAllocator, VectorVariableDeclarator,
};

/// One generator of shapes_generators.cc or template_generators.cc.
/// GeneratorSet::CreateDefault() registers these entries after the generators
/// of generators.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShapesGenerator {
    pub name: *const i8,
    pub description: *const i8,
    pub weight: f64,
    pub requirements: u32,
    pub fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
}

pub unsafe fn t(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn push(out: *mut VectorStatementPtrAllocator, s: *mut Statement) -> *mut Statement {
    VectorStatementPtrAllocator::push_back(out, s);
    s
}

/// The name that the last cg.Declare() or ctx.Declare() registered.
pub unsafe fn last_declared(ctx: *mut GenContext) -> basic_string_view<i8, CharTraitsI8> {
    (*VectorVariableAllocator::front(&raw mut (*ctx).visible)).name
}

/// The type guess of the visible variable `name`.
pub unsafe fn type_of(ctx: *mut GenContext, name: basic_string_view<i8, CharTraitsI8>) -> JsType {
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        if eq((*v).name, name) {
            return (*v).type_;
        }
    }
    JsType::Unknown
}

/// The context of the body of an object-literal method at this position.
pub unsafe fn method_context(ret: *mut GenContext, ctx: *const GenContext) {
    GenContext::nested(ret, ctx, true, false, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.in_method = true;
    core::mem::forget(_nested);
}

/// The context of a class field initializer at this position: strict code
/// with `this`, but without `arguments`.
pub unsafe fn field_context(ret: *mut GenContext, ctx: *const GenContext) {
    GenContext::nested(ret, ctx, true, true, false, false);
    let _nested = rt::guard(ret);
    (*ret).syntax.strict = true;
    (*ret).syntax.in_class_field = true;
    (*ret).syntax.has_arguments = false;
    (*ret).syntax.in_method = true;
    (*ret).syntax.has_super_class = true;
    core::mem::forget(_nested);
}

/// A property name that is an identifier and not __proto__.
pub unsafe fn plain_name(cg: *mut CodeGen) -> basic_string_view<i8, CharTraitsI8> {
    let name = CodeGen::property_name(cg);
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"__proto__".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || !is_identifier_name(name)
    {
        basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData }
    } else {
        name
    }
}

// --- Imitation -----------------------------------------------------------

pub static IMITATION_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_max_statements() {
    Tunable::construct(
        IMITATION_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Imitation.max_statements".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in the body of an imitation hook or class".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static IMITATION_TO_PRIMITIVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_to_primitive_chance() {
    Tunable::construct(
        IMITATION_TO_PRIMITIVE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Imitation.to_primitive_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a primitive imitation uses Symbol.toPrimitive instead of valueOf".as_ptr(),
            __size: 81,
            _of: std::marker::PhantomData,
        },
    );
}

pub static IMITATION_SUBCLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_subclass_chance() {
    Tunable::construct(IMITATION_SUBCLASS_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.Imitation.subclass_chance".as_ptr(), __size: 36, _of: std::marker::PhantomData }, 0.5, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that an object imitation is an instance of a class that extends the constructor of the original".as_ptr(), __size: 107, _of: std::marker::PhantomData });
}

pub static IMITATION_CLASS_EXPRESSION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_class_expression_chance() {
    Tunable::construct(
        IMITATION_CLASS_EXPRESSION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Imitation.class_expression_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the subclass is a class expression".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static IMITATION_MAX_MEMBERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_max_members() {
    Tunable::construct(
        IMITATION_MAX_MEMBERS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Imitation.max_members".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most members of the subclass or properties of the literal beside __proto__".as_ptr(),
            __size: 74,
            _of: std::marker::PhantomData,
        },
    );
}

pub static IMITATION_TRAP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_trap_chance() {
    Tunable::construct(
        IMITATION_TRAP_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Imitation.trap_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a function imitation proxy gets a forwarding trap instead of an empty handler"
                .as_ptr(),
            __size: 94,
            _of: std::marker::PhantomData,
        },
    );
}

pub static IMITATION_USE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_use_chance() {
    Tunable::construct(
        IMITATION_USE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.Imitation.use_chance".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the imitation replaces the original in one operation right away".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

/// The kind of stand-in that ImitationGenerator builds for a value.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImitationKind {
    Primitive,
    Function,
    Object,
}

pub unsafe fn kind_of(type_: JsType, r: *mut Random) -> ImitationKind {
    match type_ {
        JsType::Number | JsType::String | JsType::Boolean | JsType::BigInt | JsType::Symbol | JsType::Nullish => {
            ImitationKind::Primitive
        }
        JsType::Function | JsType::Class => ImitationKind::Function,
        JsType::Unknown => Random::pick_initializer_list::<ImitationKind>(
            r,
            initializer_list::<ImitationKind> {
                __begin: &[ImitationKind::Primitive, ImitationKind::Function, ImitationKind::Object]
                    as *const [ImitationKind; 3] as *const ImitationKind,
                __size: 3,
            },
        ),
        _ => ImitationKind::Object,
    }
}

/// `{valueOf() {...; return v;}}` or `{[Symbol.toPrimitive](hint) {...}}`.
pub unsafe fn primitive_imitation(ctx: *mut GenContext, orig: basic_string_view<i8, CharTraitsI8>) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(GenContext, nested = method_context(ctx));
    let to_primitive = Random::chance(r, Tunable::call(IMITATION_TO_PRIMITIVE_CHANCE.p()));
    rt::scoped!(VectorStringViewAllocator, params = VectorStringViewAllocator::new());
    if to_primitive {
        VectorStringViewAllocator::push_back_move_move(
            &raw mut params,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"hint".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        GenContext::declare(nested, *VectorStringViewAllocator::back(&raw mut params), JsType::String, false);
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(IMITATION_MAX_STATEMENTS.p()), 0.5)
        )
    );
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        return_(t, id(t, orig) as *mut Expression) as *mut Statement,
    );
    let fn_: *mut FunctionExpression = {
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            {
                VectorStringViewAllocator::construct_copy(t_3.p(), &raw const params);
                t_3.live()
            },
            {
                *t_2.p() = VectorStatementPtrAllocator::new_move(body);
                t_2.live()
            },
            false,
            false,
        )
    };
    if !to_primitive {
        return {
            let mut t_2 = rt::room!([*mut Node; 1]);
            rt::temp!(t_3, VectorNodePtrAllocator);
            VectorNodePtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Node> {
                    __begin: {
                        t_2 = [method(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"valueOf".as_ptr(),
                                __size: 7,
                                _of: std::marker::PhantomData,
                            },
                            fn_,
                        ) as *mut Node];
                        &raw const t_2
                    } as *const *mut Node,
                    __size: 1,
                },
            );
            object(t, t_3.live()) as *mut Expression
        };
    }
    let hook = prop_expression(
        t,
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
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"toPrimitive".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        fn_ as *mut Expression,
        true,
    );
    (*hook).method = true;
    {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_3, VectorNodePtrAllocator);
        VectorNodePtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Node> {
                __begin: {
                    t_2 = [hook as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size: 1,
            },
        );
        object(t, t_3.live()) as *mut Expression
    }
}

/// A handler trap that runs generated code and then forwards to Reflect.
pub unsafe fn forwarding_trap(ctx: *mut GenContext) -> *mut Property {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let trap = (FORWARDING_TRAP_TRAPS.p() as *const ForwardingTrapTrap)
        .add(Random::index(r, size_of::<[ForwardingTrapTrap; 6]>() / size_of::<ForwardingTrapTrap>()));
    rt::object!(GenContext, nested = method_context(ctx));
    rt::scoped!(VectorStringViewAllocator, params = VectorStringViewAllocator::new());
    let mut i: i32 = 0;
    while i < (*trap).params {
        VectorStringViewAllocator::push_back_move_move(
            &raw mut params,
            Builder::fresh_name(
                (*ctx).builder,
                if i == 0 {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"target".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"a".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    }
                },
            ),
        );
        GenContext::declare(
            nested,
            *VectorStringViewAllocator::back(&raw mut params),
            if i == 0 { JsType::Function } else { JsType::Unknown },
            false,
        );
        i += 1;
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(IMITATION_MAX_STATEMENTS.p()), 0.5)
        )
    );
    rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
    VectorExpressionPtrAllocator::reserve(&raw mut args, VectorStringViewAllocator::size(&raw const params));
    for p in rt::values(
        VectorStringViewAllocator::begin(&raw mut params).__i,
        VectorStringViewAllocator::end(&raw mut params).__i,
    ) {
        VectorExpressionPtrAllocator::push_back_move_move(&raw mut args, id(t, p) as *mut Expression);
    }
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        return_(
            t,
            call_method(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Reflect".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8>::from_s((*trap).name),
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
            ) as *mut Expression,
        ) as *mut Statement,
    );
    {
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        method(
            t,
            basic_string_view::<i8, CharTraitsI8>::from_s((*trap).name),
            function(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_copy(t_3.p(), &raw const params);
                    t_3.live()
                },
                {
                    *t_2.p() = VectorStatementPtrAllocator::new_move(body);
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
pub struct ForwardingTrapTrap {
    pub name: *const i8,
    pub params: i32,
}

pub static FORWARDING_TRAP_TRAPS: rt::Const<[ForwardingTrapTrap; 6]> = rt::Const::new([
    ForwardingTrapTrap { name: c"apply".as_ptr(), params: 3 },
    ForwardingTrapTrap { name: c"construct".as_ptr(), params: 3 },
    ForwardingTrapTrap { name: c"get".as_ptr(), params: 3 },
    ForwardingTrapTrap { name: c"has".as_ptr(), params: 2 },
    ForwardingTrapTrap { name: c"set".as_ptr(), params: 4 },
    ForwardingTrapTrap { name: c"ownKeys".as_ptr(), params: 1 },
]);

/// Members of a class that extends the constructor of the original. They are
/// fields, methods and getters with shared names. Thus they can shadow the
/// members of the original.
pub unsafe fn subclass_members(ret: *mut VectorNodePtrAllocator, ctx: *mut GenContext, cg: *mut CodeGen) {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    *ret = VectorNodePtrAllocator::new();
    let _members = rt::guard(ret);
    let n = Random::small_count(r, Tunable::as_int(IMITATION_MAX_MEMBERS.p()), 0.5);
    for _ in 0..n {
        let mut name = plain_name(cg);
        if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"constructor".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        ) {
            // A class element with this name is the constructor or an error.
            name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"x".as_ptr(),
                __size: 1,
                _of: std::marker::PhantomData,
            };
        }
        rt::object!(GenContext, nested = method_context(ctx));
        (*nested).syntax.strict = true;
        (*nested).syntax.has_super_class = true;
        let mut inner = CodeGen::new(nested);
        match Random::index(r, 3) {
            0 => {
                rt::object!(GenContext, field = field_context(ctx));
                let mut fcg = CodeGen::new(field);
                VectorNodePtrAllocator::push_back_move_move(
                    ret,
                    class_field(t, name, CodeGen::value(&raw mut fcg, JsType::Unknown, 1), false) as *mut Node,
                );
            }
            1 => {
                rt::object!(
                    VectorStatementPtrAllocator,
                    body = CodeGen::body(
                        &raw mut inner,
                        nested,
                        Random::small_count(r, Tunable::as_int(IMITATION_MAX_STATEMENTS.p()), 0.5)
                    )
                );
                VectorStatementPtrAllocator::push_back_move_move(
                    body,
                    return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
                );
                VectorNodePtrAllocator::push_back_move_move(
                    ret,
                    class_method(
                        t,
                        name,
                        function(
                            t,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: rt::EMPTY.as_ptr(),
                                __size: 0,
                                _of: std::marker::PhantomData,
                            },
                            &mut rt::scoped(VectorStringViewAllocator::new()).0,
                            &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
                            false,
                            false,
                        ),
                        MethodKind::Get,
                        false,
                    ) as *mut Node,
                );
            }
            _ => {
                rt::object!(
                    VectorExpressionPtrAllocator,
                    params = CodeGen::parameters(
                        cg,
                        nested,
                        1,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"a".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        },
                        std::ptr::null_mut::<VectorStringViewAllocator>(),
                        std::ptr::null_mut::<VectorJsType>()
                    )
                );
                rt::object!(
                    VectorStatementPtrAllocator,
                    body = CodeGen::body(
                        &raw mut inner,
                        nested,
                        Random::small_count(r, Tunable::as_int(IMITATION_MAX_STATEMENTS.p()), 0.5)
                    )
                );
                VectorStatementPtrAllocator::push_back_move_move(
                    body,
                    return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
                );
                let fn_ = function(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    &mut rt::scoped(VectorStringViewAllocator::new()).0,
                    &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
                    false,
                    false,
                );
                VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
                VectorNodePtrAllocator::push_back_move_move(
                    ret,
                    class_method(t, name, fn_, MethodKind::Method, false) as *mut Node,
                );
            }
        }
    }
    core::mem::forget(_members);
}

/// Fuzzilli's ImitationGenerator (CodeGenerators.swift:3396). It builds a
/// stand-in for a value. A primitive gets an object with a valueOf or a
/// Symbol.toPrimitive hook. A function gets a proxy. An object gets a
/// subclass instance, or an object with the original as prototype.
pub unsafe fn gen_imitation(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let id = CodeGen::variable(cg, JsType::Unknown);
    let orig: basic_string_view<i8, CharTraitsI8> = if !id.is_null() {
        (*id).name
    } else {
        // Missing data is normal: imitate a new value.
        let value = CodeGen::value(cg, JsType::Unknown, 0);
        push(
            out,
            CodeGen::declare(
                cg,
                value,
                Builder::guess_type(value),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"v".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        last_declared(ctx)
    };
    let type_ = type_of(ctx, orig);
    match kind_of(type_, r) {
        ImitationKind::Primitive => {
            push(
                out,
                CodeGen::declare(
                    cg,
                    primitive_imitation(ctx, orig),
                    JsType::Object,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"w".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
        }
        ImitationKind::Function => {
            rt::scoped!(VectorNodePtrAllocator, handler = VectorNodePtrAllocator::new());
            if Random::chance(r, Tunable::call(IMITATION_TRAP_CHANCE.p())) {
                VectorNodePtrAllocator::push_back_move_move(&raw mut handler, forwarding_trap(ctx) as *mut Node);
            }
            let proxy: *mut Expression = {
                rt::temp!(t_2, VectorNodePtrAllocator);
                let mut t_3 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_4, VectorExpressionPtrAllocator);
                make(
                    t,
                    ast_builder::id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Proxy".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_3 = [
                                        ast_builder::id(t, orig) as *mut Expression,
                                        object(t, {
                                            VectorNodePtrAllocator::construct_copy(t_2.p(), &raw const handler);
                                            t_2.live()
                                        }) as *mut Expression,
                                    ];
                                    &raw const t_3
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_4.live()
                    },
                ) as *mut Expression
            };
            // A proxy of a primitive throws, and the type of a variable is a guess.
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                proxy,
                JsType::Function,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"w".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                if matches!(type_, JsType::Unknown) { 1.0 } else { 0.0 },
            );
        }
        ImitationKind::Object => {
            if Random::chance(r, Tunable::call(IMITATION_SUBCLASS_CHANCE.p())) {
                // class extends orig.constructor {...}, then new. The constructor can
                // be missing or reject the arguments, so both steps are guarded.
                let super_class = member(
                    t,
                    ast_builder::id(t, orig) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"constructor".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression;
                rt::object!(VectorNodePtrAllocator, members = subclass_members(ctx, cg));
                let cls: *mut Expression = if Random::chance(r, Tunable::call(IMITATION_CLASS_EXPRESSION_CHANCE.p())) {
                    class(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        super_class,
                        &mut rt::scoped(VectorNodePtrAllocator::new_move(members)).0,
                    ) as *mut Expression
                } else {
                    let name = Builder::fresh_name(
                        (*ctx).builder,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"C".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    );
                    rt::object!(
                        guarded = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<
                            *mut Statement,
                        > {
                            __begin: &[class_decl(
                                t,
                                name,
                                super_class,
                                &mut rt::scoped(VectorNodePtrAllocator::new_move(members)).0
                            ) as *mut Statement] as *const [*mut Statement; 1]
                                as *const *mut Statement,
                            __size: 1
                        })
                    );
                    let holder = Builder::fresh_name(
                        (*ctx).builder,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"C".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    );
                    push(out, let_(t, holder, std::ptr::null_mut::<Expression>()) as *mut Statement);
                    VectorStatementPtrAllocator::push_back_move_move(
                        guarded,
                        CodeGen::stmt(
                            cg,
                            assign(
                                t,
                                ast_builder::id(t, holder) as *mut Expression,
                                ast_builder::id(t, name) as *mut Expression,
                                AssignOp::Assign,
                            ) as *mut Expression,
                        ),
                    );
                    push(
                        out,
                        try_(
                            t,
                            &mut rt::scoped(VectorStatementPtrAllocator::new_move(guarded)).0,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: rt::EMPTY.as_ptr(),
                                __size: 0,
                                _of: std::marker::PhantomData,
                            },
                            &mut rt::scoped(VectorStatementPtrAllocator::new()).0,
                            std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                        ) as *mut Statement,
                    );
                    GenContext::declare(ctx, holder, JsType::Class, false);
                    ast_builder::id(t, holder) as *mut Expression
                };
                {
                    rt::temp!(t_4, VectorExpressionPtrAllocator);
                    CodeGen::declare_maybe_guarded(
                        cg,
                        out,
                        make(t, cls, {
                            CodeGen::arguments_i32(t_4.p(), cg, 0, 2);
                            t_4.live()
                        }) as *mut Expression,
                        JsType::Object,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"w".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                        1.0,
                    );
                }
            } else {
                rt::object!(
                    properties =
                        VectorNodePtrAllocator::construct_from_initializer_list(initializer_list::<*mut Node> {
                            __begin: &[prop(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"__proto__".as_ptr(),
                                    __size: 9,
                                    _of: std::marker::PhantomData
                                },
                                ast_builder::id(t, orig) as *mut Expression
                            ) as *mut Node] as *const [*mut Node; 1]
                                as *const *mut Node,
                            __size: 1
                        })
                );
                let n = Random::small_count(r, Tunable::as_int(IMITATION_MAX_MEMBERS.p()), 0.5);
                for _ in 0..n {
                    VectorNodePtrAllocator::push_back_move_move(
                        properties,
                        prop(t, plain_name(cg), CodeGen::value(cg, JsType::Unknown, 1)) as *mut Node,
                    );
                }
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        object(t, &mut rt::scoped(VectorNodePtrAllocator::new_move(properties)).0) as *mut Expression,
                        JsType::Object,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"w".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                );
            }
        }
    }
    if Random::chance(r, Tunable::call(IMITATION_USE_CHANCE.p())) {
        // Use the imitation where the original fits: a conversion, a property
        // load, a comparison or a call.
        let w = ast_builder::id(t, last_declared(ctx)) as *mut Expression;
        let use_: *mut Expression = match Random::index(r, 4) {
            0 => {
                binary(t, CodeGen::random_arithmetic_op(r), w, CodeGen::value(cg, JsType::Number, 1)) as *mut Expression
            }
            1 => {
                let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
                rt::temp!(t_3, VectorStringViewAllocator);
                let mut t_4 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, VectorExpressionPtrAllocator);
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_3.p(),
                    InitializerListStringView {
                        __begin: {
                            t_2 = [
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: rt::EMPTY.as_ptr(),
                                    __size: 0,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: rt::EMPTY.as_ptr(),
                                    __size: 0,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_2
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 2,
                    },
                );
                template(t, t_3.live(), {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_4 = [w];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_5.live()
                }) as *mut Expression
            }
            2 => CodeGen::property(cg, w),
            _ => binary(t, CodeGen::random_comparison_op(r), w, ast_builder::id(t, orig) as *mut Expression)
                as *mut Expression,
        };
        CodeGen::declare_maybe_guarded(
            cg,
            out,
            use_,
            JsType::Unknown,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            1.0,
        );
    }
    true
}

// --- LiteralFactory ------------------------------------------------------

pub static LITERAL_FACTORY_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_params() {
    Tunable::construct(
        LITERAL_FACTORY_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralFactory.max_params".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of the factory function".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_FACTORY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_statements() {
    Tunable::construct(
        LITERAL_FACTORY_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralFactory.max_statements".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements before the returned literal".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_FACTORY_MIN_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_min_calls() {
    Tunable::construct(
        LITERAL_FACTORY_MIN_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralFactory.min_calls".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest calls of the factory".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_FACTORY_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_calls() {
    Tunable::construct(
        LITERAL_FACTORY_MAX_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralFactory.max_calls".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        1e01,
        1.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most calls of the factory".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_FACTORY_ARRAY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_array_chance() {
    Tunable::construct(
        LITERAL_FACTORY_ARRAY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralFactory.array_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the factory returns an array literal instead of an object literal".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_FACTORY_PARAM_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_param_value_chance() {
    Tunable::construct(
        LITERAL_FACTORY_PARAM_VALUE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralFactory.param_value_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a value of the literal is a parameter".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_FACTORY_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_fields() {
    Tunable::construct(
        LITERAL_FACTORY_MAX_FIELDS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralFactory.max_fields".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        5.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most fields or elements of the returned literal".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LITERAL_FACTORY_COLLECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_collect_chance() {
    Tunable::construct(
        LITERAL_FACTORY_COLLECT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LiteralFactory.collect_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the loop collects the results in an array".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's ObjectBuilderFunctionGenerator (CodeGenerators.swift:629). A
/// function returns a literal and runs 5-10 times, so that the literal's
/// allocation site and boilerplate get feedback from many calls.
pub unsafe fn gen_literal_factory(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"mk".as_ptr(), __size: 2, _of: std::marker::PhantomData },
    );
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    rt::scoped!(VectorStringViewAllocator, params = VectorStringViewAllocator::new());
    let np = Random::range(r, 0, Tunable::as_int(LITERAL_FACTORY_MAX_PARAMS.p()) as isize) as i32;
    for _ in 0..np {
        VectorStringViewAllocator::push_back_move_move(
            &raw mut params,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        GenContext::declare(nested, *VectorStringViewAllocator::back(&raw mut params), JsType::Unknown, false);
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(LITERAL_FACTORY_MAX_STATEMENTS.p()), 0.5)
        )
    );
    // The values of the literal: mostly the parameters, so that each call
    // makes the same shape with other values.
    let value = GenLiteralFactoryClosure { params: &raw mut params, r, t: &raw mut t, inner: &raw mut inner };
    let fields: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(LITERAL_FACTORY_MAX_FIELDS.p()).wrapping_sub(1), 0.5));
    let literal: *mut Expression = if Random::chance(r, Tunable::call(LITERAL_FACTORY_ARRAY_CHANCE.p())) {
        rt::scoped!(VectorExpressionPtrAllocator, elements = VectorExpressionPtrAllocator::new());
        for _ in 0..fields {
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut elements,
                GenLiteralFactoryClosure::call(&raw const value),
            );
        }
        array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut elements)).0) as *mut Expression
    } else {
        rt::scoped!(VectorNodePtrAllocator, properties = VectorNodePtrAllocator::new());
        rt::scoped!(VectorStringViewAllocator, used = VectorStringViewAllocator::new());
        for _ in 0..fields {
            let key = plain_name(cg);
            if !eq_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
                find_ptr___wrap_iter::<*mut basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                    VectorStringViewAllocator::begin(&raw mut used),
                    VectorStringViewAllocator::end(&raw mut used),
                    &raw const key,
                ),
                VectorStringViewAllocator::end(&raw mut used),
            ) {
                continue;
            }
            VectorStringViewAllocator::push_back(&raw mut used, key);
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut properties,
                prop(t, key, GenLiteralFactoryClosure::call(&raw const value)) as *mut Node,
            );
        }
        object(t, &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut properties)).0) as *mut Expression
    };
    VectorStatementPtrAllocator::push_back_move_move(body, return_(t, literal) as *mut Statement);
    {
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        push(
            out,
            function_decl(
                t,
                name,
                {
                    VectorStringViewAllocator::construct_copy(t_3.p(), &raw const params);
                    t_3.live()
                },
                {
                    *t_2.p() = VectorStatementPtrAllocator::new_move(body);
                    t_2.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, name, JsType::Function, false);
    // The calls: a loop whose counter and the visible values are the
    // arguments.
    let min_calls = Tunable::as_int(LITERAL_FACTORY_MIN_CALLS.p());
    let calls =
        Random::range(r, min_calls as isize, min_calls.max(Tunable::as_int(LITERAL_FACTORY_MAX_CALLS.p())) as isize)
            as i32;
    let counter = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(loop_ = GenContext::inner(ctx, true, false));
    GenContext::declare(loop_, counter, JsType::Number, /* is_constant= */ true);
    let mut lcg = CodeGen::new(loop_);
    rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
    for _ in 0..np {
        VectorExpressionPtrAllocator::push_back_move_move(
            &raw mut args,
            if Random::coin(r) {
                id(t, counter) as *mut Expression
            } else {
                CodeGen::value(&raw mut lcg, JsType::Unknown, 1)
            },
        );
    }
    let call = ast_builder::call(
        t,
        id(t, name) as *mut Expression,
        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
    ) as *mut Expression;
    let loop_body: *mut Statement;
    if Random::chance(r, Tunable::call(LITERAL_FACTORY_COLLECT_CHANCE.p())) {
        let results = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"objs".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        );
        push(
            out,
            const_(t, results, array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0) as *mut Expression)
                as *mut Statement,
        );
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            loop_body = CodeGen::stmt(
                &raw mut lcg,
                call_method(
                    t,
                    id(t, results) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"push".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [call];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression,
            );
        }
        GenContext::declare(ctx, results, JsType::Array, true);
    } else {
        loop_body = CodeGen::stmt(&raw mut lcg, call);
    }
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        push(
            out,
            counted_loop(
                t,
                counter,
                num(t, calls as f64) as *mut Expression,
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [loop_body];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Statement,
            ) as *mut Statement,
        );
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenLiteralFactoryClosure {
    pub params: *mut VectorStringViewAllocator,
    pub r: *mut Random,
    pub t: *mut *mut Tree,
    pub inner: *mut CodeGen,
}

impl GenLiteralFactoryClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        if !VectorStringViewAllocator::empty((*this).params)
            && Random::chance((*this).r, Tunable::call(LITERAL_FACTORY_PARAM_VALUE_CHANCE.p()))
        {
            return id(*(*this).t, *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>((*this).r, (*this).params))
                as *mut Expression;
        }
        CodeGen::value((*this).inner, JsType::Unknown, 1)
    }
}

// --- NumberChain ---------------------------------------------------------

pub static NUMBER_CHAIN_MIN_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_min_steps() {
    Tunable::construct(
        NUMBER_CHAIN_MIN_STEPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NumberChain.min_steps".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"fewest dependent computations".as_ptr(),
            __size: 29,
            _of: std::marker::PhantomData,
        },
    );
}

pub static NUMBER_CHAIN_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_max_steps() {
    Tunable::construct(
        NUMBER_CHAIN_MAX_STEPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NumberChain.max_steps".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        7.0,
        1.0,
        32.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most dependent computations".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    );
}

pub static NUMBER_CHAIN_MAX_VARIABLES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_max_variables() {
    Tunable::construct(
        NUMBER_CHAIN_MAX_VARIABLES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NumberChain.max_variables".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most visible variables taken as inputs".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
    );
}

pub static NUMBER_CHAIN_UNKNOWN_INPUT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_unknown_input_chance() {
    Tunable::construct(
        NUMBER_CHAIN_UNKNOWN_INPUT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NumberChain.unknown_input_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an input variable can have any type, not only the number type".as_ptr(),
            __size: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static NUMBER_CHAIN_SPECIAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_special_chance() {
    Tunable::construct(
        NUMBER_CHAIN_SPECIAL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NumberChain.special_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a literal operand is -0, NaN or an infinity".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static NUMBER_CHAIN_LITERAL_OPERAND_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_literal_operand_chance() {
    Tunable::construct(
        NUMBER_CHAIN_LITERAL_OPERAND_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NumberChain.literal_operand_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an operand is a new literal instead of an earlier value of the chain".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

pub static NUMBER_CHAIN_LOGICAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_logical_chance() {
    Tunable::construct(
        NUMBER_CHAIN_LOGICAL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NumberChain.logical_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.05,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a binary step uses &&, || or ??".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static NUMBER_CHAIN_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_update_chance() {
    Tunable::construct(
        NUMBER_CHAIN_UPDATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NumberChain.update_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a unary step is ++ or -- on an earlier step".as_ptr(),
            __size: 60,
            _of: std::marker::PhantomData,
        },
    );
}

pub static NUMBER_CHAIN_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_function_chance() {
    Tunable::construct(NUMBER_CHAIN_FUNCTION_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.NumberChain.function_chance".as_ptr(), __size: 38, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability that the chain is the body of a function whose parameters are inputs, warmed up and optimized".as_ptr(), __size: 105, _of: std::marker::PhantomData });
}

pub static NUMBER_CHAIN_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_warmup_calls() {
    Tunable::construct(
        NUMBER_CHAIN_WARMUP_CALLS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.NumberChain.warmup_calls".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"calls of the chain function before optimization".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

/// The Math functions with their arity. Math.random is left out because its
/// results change between runs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathFunction {
    pub name: *const i8,
    pub min_args: i32,
    pub max_args: i32,
}

pub static MATH_FUNCTIONS: rt::Const<[MathFunction; 36]> = rt::Const::new([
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

/// A number literal: an interesting integer or double of the environment, a
/// small random one, or -0, NaN or an infinity.
pub unsafe fn number_literal(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    if Random::chance(r, Tunable::call(NUMBER_CHAIN_SPECIAL_CHANCE.p())) {
        match Random::index(r, 4) {
            0 => return unary(t, UnaryOp::Minus, num(t, 0.0) as *mut Expression) as *mut Expression,
            1 => {
                return id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"NaN".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression;
            }
            2 => {
                return id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Infinity".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression;
            }
            _ => {
                return unary(
                    t,
                    UnaryOp::Minus,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Infinity".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                ) as *mut Expression;
            }
        }
    }
    if Random::coin(r) { CodeGen::integer(cg) } else { CodeGen::number(cg) }
}

/// Fuzzilli's NumberComputationGenerator (CodeGenerators.swift:3349). It
/// makes 3-7 dependent `let` statements. Each one applies an operator or a
/// Math function to the inputs and to the earlier results.
pub unsafe fn gen_number_chain(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let mut t = self::t(ctx);
    let in_function = Random::chance(r, Tunable::call(NUMBER_CHAIN_FUNCTION_CHANCE.p()));
    rt::object!(fctx = GenContext::nested(ctx, true, false, false, false));
    let chain_ctx: *mut GenContext = if in_function { fctx } else { ctx };
    let mut ccg = CodeGen::new(chain_ctx);
    // The inputs: visible variables, or parameters of the function.
    rt::scoped!(VectorStringViewAllocator, inputs = VectorStringViewAllocator::new());
    rt::scoped!(VectorStringViewAllocator, params = VectorStringViewAllocator::new());
    let max_variables = Tunable::as_int(NUMBER_CHAIN_MAX_VARIABLES.p());
    let variables: i32 =
        if max_variables > 0 { 1i32.wrapping_add(Random::index(r, max_variables as usize) as i32) } else { 0 };
    for _ in 0..variables {
        if in_function {
            VectorStringViewAllocator::push_back_move_move(
                &raw mut params,
                Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"a".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
            );
            GenContext::declare(fctx, *VectorStringViewAllocator::back(&raw mut params), JsType::Number, false);
            VectorStringViewAllocator::push_back(&raw mut inputs, *VectorStringViewAllocator::back(&raw mut params));
            continue;
        }
        let id = CodeGen::variable(
            cg,
            if Random::chance(r, Tunable::call(NUMBER_CHAIN_UNKNOWN_INPUT_CHANCE.p())) {
                JsType::Unknown
            } else {
                JsType::Number
            },
        );
        if !id.is_null()
            && eq_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
                find_ptr___wrap_iter::<*mut basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                    VectorStringViewAllocator::begin(&raw mut inputs),
                    VectorStringViewAllocator::end(&raw mut inputs),
                    &raw const (*id).name,
                ),
                VectorStringViewAllocator::end(&raw mut inputs),
            )
        {
            VectorStringViewAllocator::push_back(&raw mut inputs, (*id).name);
        }
    }
    rt::scoped!(VectorStatementPtrAllocator, steps = VectorStatementPtrAllocator::new());
    // The results of the chain. Only these are mutable by ++ and --.
    rt::scoped!(VectorStringViewAllocator, results = VectorStringViewAllocator::new());
    let operand = GenNumberChainClosure {
        inputs: &raw mut inputs,
        results: &raw mut results,
        r,
        chain_ctx,
        ccg: &raw mut ccg,
        t: &raw mut t,
    };
    let min_steps = Tunable::as_int(NUMBER_CHAIN_MIN_STEPS.p());
    let count =
        Random::range(r, min_steps as isize, min_steps.max(Tunable::as_int(NUMBER_CHAIN_MAX_STEPS.p())) as isize)
            as i32;
    for _ in 0..count {
        let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
        match Random::index(r, 3) {
            0 => 'switch: {
                let left = GenNumberChainClosure::call(&raw const operand);
                let right = GenNumberChainClosure::call(&raw const operand);
                if Random::chance(r, Tunable::call(NUMBER_CHAIN_LOGICAL_CHANCE.p())) {
                    value = logical(t, CodeGen::random_logical_op(r), left, right) as *mut Expression;
                    break 'switch;
                }
                let mut op = CodeGen::random_arithmetic_op(r);
                if matches!(op, BinaryOp::Exp) && (*left).base.is::<{ UnaryExpression::KIND as u8 }>() {
                    // `-a ** b` is a syntax error.
                    op = BinaryOp::Mul;
                }
                value = binary(t, op, left, right) as *mut Expression;
            }
            1 => 'switch: {
                if !VectorStringViewAllocator::empty(&raw const results)
                    && Random::chance(r, Tunable::call(NUMBER_CHAIN_UPDATE_CHANCE.p()))
                {
                    value = update(
                        t,
                        if Random::coin(r) { UpdateOp::Increment } else { UpdateOp::Decrement },
                        Random::coin(r),
                        ast_builder::id(
                            t,
                            *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut results),
                        ) as *mut Expression,
                    ) as *mut Expression;
                    break 'switch;
                }
                value = unary(
                    t,
                    Random::pick_initializer_list::<UnaryOp>(
                        r,
                        initializer_list::<UnaryOp> {
                            __begin: &[UnaryOp::Minus, UnaryOp::Plus, UnaryOp::BitNot, UnaryOp::Not]
                                as *const [UnaryOp; 4] as *const UnaryOp,
                            __size: 4,
                        },
                    ),
                    GenNumberChainClosure::call(&raw const operand),
                ) as *mut Expression;
            }
            _ => {
                let f = (MATH_FUNCTIONS.p() as *const MathFunction)
                    .add(Random::index(r, size_of::<[MathFunction; 36]>() / size_of::<MathFunction>()));
                let n = Random::range(r, (*f).min_args as isize, (*f).max_args as isize) as i32;
                rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
                for _ in 0..n {
                    VectorExpressionPtrAllocator::push_back_move_move(
                        &raw mut args,
                        GenNumberChainClosure::call(&raw const operand),
                    );
                }
                if eq(
                    basic_string_view::<i8, CharTraitsI8>::from_s((*f).name),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"sumPrecise".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    // Math.sumPrecise takes an iterable of numbers.
                    rt::object!(
                        elements = VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<
                            *mut Expression,
                        > {
                            __begin: &[
                                GenNumberChainClosure::call(&raw const operand),
                                GenNumberChainClosure::call(&raw const operand)
                            ] as *const [*mut Expression; 2]
                                as *const *mut Expression,
                            __size: 2
                        })
                    );
                    VectorExpressionPtrAllocator::assign_initializer_list(
                        &raw mut args,
                        initializer_list::<*mut Expression> {
                            __begin: &[array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(elements)).0)
                                as *mut Expression] as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size: 1,
                        },
                    );
                }
                value = call_method(
                    t,
                    ast_builder::id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Math".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8>::from_s((*f).name),
                    &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
                ) as *mut Expression;
            }
        }
        let name = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"t".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        VectorStatementPtrAllocator::push_back_move_move(&raw mut steps, let_(t, name, value) as *mut Statement);
        GenContext::declare(chain_ctx, name, JsType::Number, false);
        VectorStringViewAllocator::push_back(&raw mut results, name);
    }
    if !in_function {
        for s in rt::values(
            VectorStatementPtrAllocator::begin(&raw mut steps).__i,
            VectorStatementPtrAllocator::end(&raw mut steps).__i,
        ) {
            push(out, s);
        }
        return true;
    }
    // A function with the chain as body returns the last result. It is warmed
    // up, optimized and called with other inputs.
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut steps,
        return_(t, ast_builder::id(t, *VectorStringViewAllocator::back(&raw mut results)) as *mut Expression)
            as *mut Statement,
    );
    let mut fn_ = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"f".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    {
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        push(
            out,
            function_decl(
                t,
                fn_,
                {
                    VectorStringViewAllocator::construct_copy(t_3.p(), &raw const params);
                    t_3.live()
                },
                {
                    *t_2.p() = VectorStatementPtrAllocator::new_move(&raw mut steps);
                    t_2.live()
                },
                false,
                false,
            ) as *mut Statement,
        );
    }
    GenContext::declare(ctx, fn_, JsType::Function, false);
    let call = GenNumberChainClosure_2 { params: &raw mut params, cg, r, ctx, t: &raw mut t, fn_: &raw mut fn_ };
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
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
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [ast_builder::id(t, fn_) as *mut Expression];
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
    let mut i: i32 = 0;
    while i < Tunable::as_int(NUMBER_CHAIN_WARMUP_CALLS.p()) {
        push(out, CodeGen::stmt(cg, GenNumberChainClosure_2::call(&raw const call)));
        i += 1;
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
                    if Random::coin(r) {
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
                                    t_2 = [ast_builder::id(t, fn_) as *mut Expression];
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
    push(
        out,
        CodeGen::declare(
            cg,
            GenNumberChainClosure_2::call(&raw const call),
            JsType::Number,
            basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenNumberChainClosure {
    pub inputs: *mut VectorStringViewAllocator,
    pub results: *mut VectorStringViewAllocator,
    pub r: *mut Random,
    pub chain_ctx: *mut GenContext,
    pub ccg: *mut CodeGen,
    pub t: *mut *mut Tree,
}

impl GenNumberChainClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        let known = VectorStringViewAllocator::size((*this).inputs)
            .wrapping_add(VectorStringViewAllocator::size((*this).results));
        if known == 0 || Random::chance((*this).r, Tunable::call(NUMBER_CHAIN_LITERAL_OPERAND_CHANCE.p())) {
            return number_literal((*this).chain_ctx, (*this).ccg);
        }
        let index = Random::index((*this).r, known);
        id(
            *(*this).t,
            *if index < VectorStringViewAllocator::size((*this).inputs) {
                VectorStringViewAllocator::index((*this).inputs, index)
            } else {
                VectorStringViewAllocator::index(
                    (*this).results,
                    index.wrapping_sub(VectorStringViewAllocator::size((*this).inputs)),
                )
            },
        ) as *mut Expression
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenNumberChainClosure_2 {
    pub params: *mut VectorStringViewAllocator,
    pub cg: *mut CodeGen,
    pub r: *mut Random,
    pub ctx: *mut GenContext,
    pub t: *mut *mut Tree,
    pub fn_: *mut basic_string_view<i8, CharTraitsI8>,
}

impl GenNumberChainClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut Expression {
        rt::scoped!(VectorExpressionPtrAllocator, args = VectorExpressionPtrAllocator::new());
        let mut i: usize = 0;
        while i < VectorStringViewAllocator::size((*this).params) {
            let id = CodeGen::variable((*this).cg, JsType::Number);
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut args,
                if !id.is_null() && Random::coin((*this).r) {
                    id as *mut Expression
                } else {
                    number_literal((*this).ctx, (*this).cg)
                },
            );
            i += 1;
        }
        call(
            *(*this).t,
            ast_builder::id(*(*this).t, *(*this).fn_) as *mut Expression,
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut args)).0,
        ) as *mut Expression
    }
}

// --- Control flow --------------------------------------------------------

pub static TRY_FINALLY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_max_statements() {
    Tunable::construct(
        TRY_FINALLY_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryFinally.max_statements".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in a try or finally block".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_FINALLY_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_throw_chance() {
    Tunable::construct(
        TRY_FINALLY_THROW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryFinally.throw_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the try block throws when a runtime condition holds".as_ptr(),
            __size: 68,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_FINALLY_NESTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_nested_chance() {
    Tunable::construct(
        TRY_FINALLY_NESTED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryFinally.nested_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a second catch-less try/finally around the first one".as_ptr(),
            __size: 67,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_FINALLY_AFTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_after_chance() {
    Tunable::construct(
        TRY_FINALLY_AFTER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryFinally.after_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of statements after the try/finally that run only on normal completion".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_FINALLY_HANDLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_handler_chance() {
    Tunable::construct(
        TRY_FINALLY_HANDLER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryFinally.handler_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the guarding catch block gets statements".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static TRY_FINALLY_RUNTIME_CONDITION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_runtime_condition_chance() {
    Tunable::construct(
        TRY_FINALLY_RUNTIME_CONDITION_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.TryFinally.runtime_condition_chance".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the throw condition is a runtime value rather than true".as_ptr(),
            __size: 72,
            _of: std::marker::PhantomData,
        },
    );
}

/// A condition whose value is known only at run time: a boolean variable or
/// a condition expression, negated half of the time.
pub unsafe fn runtime_condition(ctx: *mut GenContext, cg: *mut CodeGen) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let mut condition = CodeGen::variable(cg, JsType::Boolean) as *mut Expression;
    if condition.is_null() {
        condition = CodeGen::condition(cg, 1);
    }
    if Random::coin(r) {
        condition = unary(t(ctx), UnaryOp::Not, condition) as *mut Expression;
    }
    condition
}

/// `try {...} finally {...}` without a catch clause.
pub unsafe fn try_finally_statement(
    t: *mut Tree,
    block: *mut VectorStatementPtrAllocator,
    finalizer: *mut VectorStatementPtrAllocator,
) -> *mut TryStatement {
    let s = Tree::make::<TryStatement>(t, -1, -1);
    (*s).block = ast_builder::block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(block)).0);
    (*s).finalizer = ast_builder::block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(finalizer)).0);
    s
}

/// Fuzzilli's TryFinallyGenerator (CodeGenerators.swift:3094) and
/// ConditionalThrowGenerator (:3123). An exception of the try block runs the
/// finally block and then propagates, so an outer try/catch guards it. Code
/// after the try/finally runs only on normal completion. The generated code
/// in both blocks can also contain break, continue and return.
pub unsafe fn gen_try_finally(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let max_statements = Tunable::as_int(TRY_FINALLY_MAX_STATEMENTS.p());
    let make_body = GenTryFinallyClosure { r, max_statements: &raw const max_statements };
    rt::object!(try_ctx = GenContext::inner(ctx, false, false));
    let mut tcg = CodeGen::new(try_ctx);
    // The throw comes before the body: its condition must not use the
    // variables that the body declares.
    let mut thrower: *mut Statement = std::ptr::null_mut::<Statement>();
    if Random::chance(r, Tunable::call(TRY_FINALLY_THROW_CHANCE.p())) {
        let condition: *mut Expression = if Random::chance(r, Tunable::call(TRY_FINALLY_RUNTIME_CONDITION_CHANCE.p())) {
            runtime_condition(try_ctx, &raw mut tcg)
        } else {
            bool_(t, true) as *mut Expression
        };
        thrower = if_(
            t,
            condition,
            throw(t, CodeGen::value(&raw mut tcg, JsType::Unknown, 1)) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement;
    }
    let mut block = rt::room!(VectorStatementPtrAllocator);
    GenTryFinallyClosure::call(&raw mut block, &raw const make_body, try_ctx);
    let _block = rt::guard(&raw mut block);
    if !thrower.is_null() {
        VectorStatementPtrAllocator::insert(&raw mut block, __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(&raw mut block).add(Random::index(r, VectorStatementPtrAllocator::size(&raw const block).wrapping_add(1)) as isize)), &raw const thrower);
    }
    rt::object!(fin_ctx = GenContext::inner(ctx, false, false));
    let mut finalizer = rt::room!(VectorStatementPtrAllocator);
    GenTryFinallyClosure::call(&raw mut finalizer, &raw const make_body, fin_ctx);
    let _finalizer = rt::guard(&raw mut finalizer);
    let mut statement = try_finally_statement(
        t,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut block)).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut finalizer)).0,
    ) as *mut Statement;
    if Random::chance(r, Tunable::call(TRY_FINALLY_NESTED_CHANCE.p())) {
        rt::object!(outer_fin_ctx = GenContext::inner(ctx, false, false));
        let mut outer_finalizer = rt::room!(VectorStatementPtrAllocator);
        GenTryFinallyClosure::call(&raw mut outer_finalizer, &raw const make_body, outer_fin_ctx);
        let _outer_finalizer = rt::guard(&raw mut outer_finalizer);
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_4.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_2 = [statement];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            statement = try_finally_statement(t, t_4.live(), {
                *t_3.p() = VectorStatementPtrAllocator::new_move(&raw mut outer_finalizer);
                t_3.live()
            }) as *mut Statement;
        }
    }
    rt::object!(
        guarded = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
            __begin: &[statement] as *const [*mut Statement; 1] as *const *mut Statement,
            __size: 1
        })
    );
    if Random::chance(r, Tunable::call(TRY_FINALLY_AFTER_CHANCE.p())) {
        rt::object!(after_ctx = GenContext::inner(ctx, false, false));
        let mut after = rt::room!(VectorStatementPtrAllocator);
        GenTryFinallyClosure::call(&raw mut after, &raw const make_body, after_ctx);
        let _after = rt::guard(&raw mut after);
        VectorStatementPtrAllocator::insert_with_last(
            guarded,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(guarded)),
            VectorStatementPtrAllocator::begin(&raw mut after),
            VectorStatementPtrAllocator::end(&raw mut after),
        );
    }
    let param = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::scoped!(VectorStatementPtrAllocator, handler = VectorStatementPtrAllocator::new());
    if Random::chance(r, Tunable::call(TRY_FINALLY_HANDLER_CHANCE.p())) {
        rt::object!(catch_ctx = GenContext::inner(ctx, false, false));
        GenContext::declare(catch_ctx, param, JsType::Unknown, false);
        let mut ccg = CodeGen::new(catch_ctx);
        {
            rt::temp!(t_4, VectorStatementPtrAllocator);
            CodeGen::body(
                t_4.p(),
                &raw mut ccg,
                catch_ctx,
                1i32.wrapping_add(Random::small_count(r, max_statements.wrapping_sub(1), 0.5)),
            );
            VectorStatementPtrAllocator::assign_move(&raw mut handler, t_4.live());
        }
    }
    push(
        out,
        try_(
            t,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(guarded)).0,
            param,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut handler)).0,
            std::ptr::null_mut::<VectorStatementPtrAllocator>(),
        ) as *mut Statement,
    );
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GenTryFinallyClosure {
    pub r: *mut Random,
    pub max_statements: *const i32,
}

impl GenTryFinallyClosure {
    #[inline]
    pub unsafe fn call(ret: *mut VectorStatementPtrAllocator, this: *const Self, block_ctx: *mut GenContext) {
        let mut bcg = CodeGen::new(block_ctx);
        CodeGen::body(
            ret,
            &raw mut bcg,
            block_ctx,
            1i32.wrapping_add(Random::small_count((*this).r, (*(*this).max_statements).wrapping_sub(1), 0.5)),
        );
    }
}

pub static COMPLEX_FOR_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_max_statements() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ComplexForLoop.max_statements".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in the loop body".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COMPLEX_FOR_LOOP_MAX_VARIABLES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_max_variables() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_MAX_VARIABLES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ComplexForLoop.max_variables".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        3.0,
        2.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most loop variables in a header with several variables".as_ptr(),
            __size: 54,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COMPLEX_FOR_LOOP_NO_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_no_variable_chance() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_NO_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ComplexForLoop.no_variable_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a loop without loop variables, counted down by its test or its update".as_ptr(),
            __size: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COMPLEX_FOR_LOOP_EMPTY_TEST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_empty_test_chance() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_EMPTY_TEST_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ComplexForLoop.empty_test_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the test is empty and an if/break at the start of the body ends the loop"
                .as_ptr(),
            __size: 89,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COMPLEX_FOR_LOOP_EMPTY_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_empty_update_chance() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_EMPTY_UPDATE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ComplexForLoop.empty_update_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the update is empty and the body ends with the update".as_ptr(),
            __size: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COMPLEX_FOR_LOOP_VAR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_var_chance() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_VAR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ComplexForLoop.var_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the loop variables are var instead of let".as_ptr(),
            __size: 58,
            _of: std::marker::PhantomData,
        },
    );
}

pub static COMPLEX_FOR_LOOP_MAX_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_max_iterations() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_MAX_ITERATIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.ComplexForLoop.max_iterations".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        1e01,
        1.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most iterations of the loop".as_ptr(),
            __size: 27,
            _of: std::marker::PhantomData,
        },
    );
}

/// Fuzzilli's ComplexForLoopGenerator (CodeGenerators.swift:2872): `for`
/// headers with several variables, or with an empty init, test or update.
/// The loop variables are constant for the generated body, so that the loop
/// always ends.
pub unsafe fn gen_complex_for_loop(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let iterations: i32 =
        1i32.wrapping_add(Random::index(r, Tunable::as_int(COMPLEX_FOR_LOOP_MAX_ITERATIONS.p()) as usize) as i32);
    rt::object!(inner = GenContext::inner(ctx, true, false));
    let mut init: *mut Node = std::ptr::null_mut::<Node>();
    let mut update: *mut Expression = std::ptr::null_mut::<Expression>();
    rt::scoped!(VectorStatementPtrAllocator, prologue = VectorStatementPtrAllocator::new()); // statements at the start of the body
    rt::scoped!(VectorStatementPtrAllocator, epilogue = VectorStatementPtrAllocator::new()); // statements at the end of the body
    let mut test: *mut Expression;
    if Random::chance(r, Tunable::call(COMPLEX_FOR_LOOP_NO_VARIABLE_CHANCE.p())) {
        // A counter before the loop, and `n--` as the test or the update.
        let counter = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"n".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        push(out, let_(t, counter, num(t, iterations as f64) as *mut Expression) as *mut Statement);
        let dec =
            ast_builder::update(t, UpdateOp::Decrement, false, id(t, counter) as *mut Expression) as *mut Expression;
        if Random::coin(r) {
            test = dec;
        } else {
            test = binary(t, BinaryOp::GreaterThan, id(t, counter) as *mut Expression, num(t, 0.0) as *mut Expression)
                as *mut Expression;
            update = dec;
        }
        GenContext::declare(inner, counter, JsType::Number, /* is_constant= */ true);
    } else {
        // Several variables: `i` counts up to the bound `j`, and the update
        // changes all of them.
        let max_vars = Tunable::as_int(COMPLEX_FOR_LOOP_MAX_VARIABLES.p()).max(2);
        let nvars = Random::range(r, 2, max_vars as isize) as i32;
        let decl = declare(
            t,
            if Random::chance(r, Tunable::call(COMPLEX_FOR_LOOP_VAR_CHANCE.p())) {
                VariableKind::Var
            } else {
                VariableKind::Let
            },
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"i".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            num(t, 0.0) as *mut Expression,
        );
        rt::object!(
            vars = VectorStringViewAllocator::construct_from_initializer_list(InitializerListStringView {
                __begin: &[(*Node::cast::<Identifier>(
                    (**VectorVariableDeclarator::index(&raw mut (*decl).declarations, 0)).target as *mut Node
                ))
                .name] as *const [basic_string_view<i8, CharTraitsI8>; 1]
                    as *const basic_string_view<i8, CharTraitsI8>,
                __size: 1
            })
        );
        for i in 1..nvars {
            let d = Tree::make::<VariableDeclarator>(t, -1, -1);
            let name = Builder::fresh_name(
                (*ctx).builder,
                if i == 1 {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"j".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    }
                } else {
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"k".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    }
                },
            );
            (*d).target = id(t, name) as *mut Expression;
            // The second variable is the bound, the others are values that the
            // update changes too.
            (*d).init = if i == 1 {
                num(t, iterations as f64) as *mut Expression
            } else {
                CodeGen::value(cg, JsType::Number, 1)
            };
            VectorVariableDeclarator::push_back(&raw mut (*decl).declarations, d);
            VectorStringViewAllocator::push_back(vars, name);
        }
        init = &raw mut (*decl).base.base;
        test = binary(
            t,
            BinaryOp::LessThan,
            id(t, *VectorStringViewAllocator::index(vars, 0)) as *mut Expression,
            id(t, *VectorStringViewAllocator::index(vars, 1)) as *mut Expression,
        ) as *mut Expression;
        rt::object!(
            updates = VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<
                *mut Expression,
            > {
                __begin: &[ast_builder::update(
                    t,
                    UpdateOp::Increment,
                    false,
                    id(t, *VectorStringViewAllocator::index(vars, 0)) as *mut Expression
                ) as *mut Expression] as *const [*mut Expression; 1] as *const *mut Expression,
                __size: 1
            })
        );
        if Random::coin(r) {
            VectorExpressionPtrAllocator::push_back_move_move(
                updates,
                ast_builder::update(
                    t,
                    UpdateOp::Decrement,
                    false,
                    id(t, *VectorStringViewAllocator::index(vars, 1)) as *mut Expression,
                ) as *mut Expression,
            );
        }
        let mut i: usize = 2;
        while i < VectorStringViewAllocator::size(vars) {
            VectorExpressionPtrAllocator::push_back_move_move(
                updates,
                assign(
                    t,
                    id(t, *VectorStringViewAllocator::index(vars, i)) as *mut Expression,
                    CodeGen::value(cg, JsType::Number, 1),
                    CodeGen::random_compound_assign_op(r),
                ) as *mut Expression,
            );
            i += 1;
        }
        {
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            update = if VectorExpressionPtrAllocator::size(updates) == 1 {
                *VectorExpressionPtrAllocator::index(updates, 0)
            } else {
                VectorExpressionPtrAllocator::construct_copy(t_2.p(), updates);
                seq(t, t_2.live()) as *mut Expression
            };
        }
        for v in rt::values(VectorStringViewAllocator::begin(vars).__i, VectorStringViewAllocator::end(vars).__i) {
            GenContext::declare(inner, v, JsType::Number, /* is_constant= */ true);
        }
    }
    if Random::chance(r, Tunable::call(COMPLEX_FOR_LOOP_EMPTY_TEST_CHANCE.p())) && !test.is_null() {
        // An empty test: an if/break at the start of the body ends the loop.
        VectorStatementPtrAllocator::push_back_move_move(
            &raw mut prologue,
            if_(
                t,
                unary(t, UnaryOp::Not, test) as *mut Expression,
                break_(t, basic_string_view::<i8, CharTraitsI8>::new()) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
        test = std::ptr::null_mut::<Expression>();
    }
    if Random::chance(r, Tunable::call(COMPLEX_FOR_LOOP_EMPTY_UPDATE_CHANCE.p())) && !update.is_null() {
        // The update moves to the end of the body. A continue in the body skips
        // it, so the loop also counts its iterations in its test.
        VectorStatementPtrAllocator::push_back_move_move(&raw mut epilogue, CodeGen::stmt(cg, update));
        update = std::ptr::null_mut::<Expression>();
        let guard = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"g".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        push(out, let_(t, guard, num(t, 0.0) as *mut Expression) as *mut Statement);
        VectorStatementPtrAllocator::insert_move(
            &raw mut prologue,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(&raw mut prologue)),
            &mut (if_(
                t,
                binary(
                    t,
                    BinaryOp::GreaterThan,
                    ast_builder::update(t, UpdateOp::Increment, false, id(t, guard) as *mut Expression)
                        as *mut Expression,
                    num(t, iterations as f64) as *mut Expression,
                ) as *mut Expression,
                break_(t, basic_string_view::<i8, CharTraitsI8>::new()) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement),
        );
    }
    let mut icg = CodeGen::new(inner);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut icg,
            inner,
            1i32.wrapping_add(Random::small_count(
                r,
                Tunable::as_int(COMPLEX_FOR_LOOP_MAX_STATEMENTS.p()).wrapping_sub(1),
                0.5
            ))
        )
    );
    VectorStatementPtrAllocator::insert_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(body)),
        VectorStatementPtrAllocator::begin(&raw mut prologue),
        VectorStatementPtrAllocator::end(&raw mut prologue),
    );
    VectorStatementPtrAllocator::insert_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(body)),
        VectorStatementPtrAllocator::begin(&raw mut epilogue),
        VectorStatementPtrAllocator::end(&raw mut epilogue),
    );
    push(
        out,
        for_(
            t,
            init,
            test,
            update,
            block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static LABELED_LOOPS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_max_statements() {
    Tunable::construct(
        LABELED_LOOPS_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LabeledLoops.max_statements".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in each loop body".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LABELED_LOOPS_MAX_JUMPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_max_jumps() {
    Tunable::construct(
        LABELED_LOOPS_MAX_JUMPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LabeledLoops.max_jumps".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most labeled break and continue statements".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LABELED_LOOPS_MAX_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_max_iterations() {
    Tunable::construct(
        LABELED_LOOPS_MAX_ITERATIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LabeledLoops.max_iterations".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        8.0,
        1.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most iterations of each loop".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LABELED_LOOPS_BLOCK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_block_chance() {
    Tunable::construct(LABELED_LOOPS_BLOCK_CHANCE.p(), basic_string_view::<i8, CharTraitsI8> { __data: c"generators.LabeledLoops.block_chance".as_ptr(), __size: 36, _of: std::marker::PhantomData }, 0.3, 0.0, 1.0, basic_string_view::<i8, CharTraitsI8> { __data: c"probability of a labeled block left by break from nested if, switch and loop statements, instead of labeled loops".as_ptr(), __size: 113, _of: std::marker::PhantomData });
}

pub static LABELED_LOOPS_DEPTH3_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_depth3_chance() {
    Tunable::construct(
        LABELED_LOOPS_DEPTH3_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LabeledLoops.depth3_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of a third nested labeled loop".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
    );
}

pub static LABELED_LOOPS_TRY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_try_chance() {
    Tunable::construct(
        LABELED_LOOPS_TRY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.LabeledLoops.try_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that a try/catch encloses the labeled statement, so that the jumps also leave a try block"
                    .as_ptr(),
            __size: 101,
            _of: std::marker::PhantomData,
        },
    );
}

/// A loop of `iterations` iterations with an empty body. It is a counted for
/// loop, a while loop with a counter declared in `out`, or a for-of loop over
/// an array of values. `inner` gets the counter as a constant.
pub unsafe fn bounded_loop(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    inner: *mut GenContext,
    iterations: i32,
) -> *mut Statement {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    match Random::index(r, 3) {
        0 => {
            let counter = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"i".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            GenContext::declare(inner, counter, JsType::Number, /* is_constant= */ true);
            counted_loop(
                t,
                counter,
                num(t, iterations as f64) as *mut Expression,
                block(t, &mut rt::scoped(VectorStatementPtrAllocator::new()).0) as *mut Statement,
            ) as *mut Statement
        }
        1 => {
            let counter = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"n".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            push(out, let_(t, counter, num(t, 0.0) as *mut Expression) as *mut Statement);
            GenContext::declare(inner, counter, JsType::Number, /* is_constant= */ true);
            let test = binary(
                t,
                BinaryOp::LessThan,
                update(t, UpdateOp::Increment, false, id(t, counter) as *mut Expression) as *mut Expression,
                num(t, iterations as f64) as *mut Expression,
            ) as *mut Expression;
            while_(t, test, block(t, &mut rt::scoped(VectorStatementPtrAllocator::new()).0) as *mut Statement)
                as *mut Statement
        }
        _ => {
            rt::scoped!(VectorExpressionPtrAllocator, elements = VectorExpressionPtrAllocator::new());
            for _ in 0..iterations {
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut elements,
                    CodeGen::value(cg, JsType::Unknown, 1),
                );
            }
            let element = Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"e".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            );
            GenContext::declare(inner, element, JsType::Unknown, /* is_constant= */ true);
            for_of(
                t,
                VariableKind::Const,
                element,
                array(t, &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut elements)).0)
                    as *mut Expression,
                block(t, &mut rt::scoped(VectorStatementPtrAllocator::new()).0) as *mut Statement,
                false,
            ) as *mut Statement
        }
    }
}

/// The block of a loop made by BoundedLoop().
pub unsafe fn loop_block(loop_: *mut Statement) -> *mut BlockStatement {
    let s = Node::as_::<ForStatement, { ForStatement::KIND as u8 }>(loop_ as *mut Node);
    if !s.is_null() {
        return Node::cast::<BlockStatement>((*s).body as *mut Node);
    }
    let s = Node::as_::<WhileStatement, { WhileStatement::KIND as u8 }>(loop_ as *mut Node);
    if !s.is_null() {
        return Node::cast::<BlockStatement>((*s).body as *mut Node);
    }
    Node::cast::<BlockStatement>((*Node::cast::<ForOfStatement>(loop_ as *mut Node)).body as *mut Node)
}

/// `jump` directly, in an if block or in a switch case. Call this before the
/// generation of the body that gets the jump: the condition must not use the
/// variables that the body declares.
pub unsafe fn wrap_jump(ctx: *mut GenContext, cg: *mut CodeGen, jump: *mut Statement) -> *mut Statement {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    match Random::index(r, 3) {
        0 => {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            if_(
                t,
                runtime_condition(ctx, cg),
                block(t, {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [jump];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_3.live()
                }) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement
        }
        1 => {
            rt::object!(
                consequent =
                    VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
                        __begin: &[CodeGen::stmt(cg, CodeGen::value(cg, JsType::Unknown, 1)), jump]
                            as *const [*mut Statement; 2] as *const *mut Statement,
                        __size: 2
                    })
            );
            if_(
                t,
                runtime_condition(ctx, cg),
                block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(consequent)).0) as *mut Statement,
                block(t, &mut rt::scoped(VectorStatementPtrAllocator::new()).0) as *mut Statement,
            ) as *mut Statement
        }
        _ => {
            rt::local!(cases, VectorSwitchCase);
            {
                let mut t_2 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                rt::temp!(t_4, VectorStatementPtrAllocator);
                VectorSwitchCase::construct_from_initializer_list(
                    cases,
                    initializer_list::<*mut SwitchCase> {
                        __begin: &[
                            case(t, CodeGen::integer(cg), {
                                VectorStatementPtrAllocator::construct_from_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Statement> {
                                        __begin: {
                                            t_2 = [jump];
                                            &raw const t_2
                                        } as *const *mut Statement,
                                        __size: 1,
                                    },
                                );
                                t_3.live()
                            }),
                            case(t, std::ptr::null_mut::<Expression>(), {
                                *t_4.p() = VectorStatementPtrAllocator::new();
                                t_4.live()
                            }),
                        ] as *const [*mut SwitchCase; 2] as *const *mut SwitchCase,
                        __size: 2,
                    },
                );
            }
            let _cases = rt::guard(cases);
            switch(t, CodeGen::value(cg, JsType::Number, 1), &mut rt::scoped(VectorSwitchCase::new_move(cases)).0)
                as *mut Statement
        }
    }
}

/// Inserts `statements` together at a random position of `body`.
pub unsafe fn insert_at_random(
    r: *mut Random,
    body: *mut VectorStatementPtrAllocator,
    statements: *const VectorStatementPtrAllocator,
) {
    VectorStatementPtrAllocator::insert_with_last_ptr___wrap_iter_ptr___wrap_iter(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::begin(body).add(Random::index(
            r,
            VectorStatementPtrAllocator::size(body).wrapping_add(1),
        )
            as isize)),
        VectorStatementPtrAllocator::begin_const(statements),
        VectorStatementPtrAllocator::end_const(statements),
    );
}

/// Fuzzilli's labeled LoopBreakGenerator and ContinueGenerator
/// (CodeGenerators.swift:3026, :3031) and BlockBreakGenerator (:3345).
/// Nested labeled loops with `break L` and `continue L` that leave the inner
/// loops, also from if and switch blocks, or a labeled block left by `break`
/// from nested statements. The generated bodies can use the labels too.
pub unsafe fn gen_labeled_loops(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let max_statements = Tunable::as_int(LABELED_LOOPS_MAX_STATEMENTS.p());
    let max_iterations = Tunable::as_int(LABELED_LOOPS_MAX_ITERATIONS.p());
    if Random::chance(r, Tunable::call(LABELED_LOOPS_BLOCK_CHANCE.p())) {
        // A labeled block. Nested if, switch and loop statements leave it with
        // `break L`.
        let label = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"L".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        rt::object!(inner = GenContext::inner(ctx, false, false));
        VectorStringViewAllocator::push_back(&raw mut (*inner).syntax.labels, label);
        let mut icg = CodeGen::new(inner);
        // The jumps come first, and the body after them.
        rt::scoped!(VectorStatementPtrVectorAllocator, units = VectorStatementPtrVectorAllocator::new());
        let mut jumps: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(LABELED_LOOPS_MAX_JUMPS.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..jumps {
            if Random::coin(r) {
                {
                    let mut t_2 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_3, VectorStatementPtrAllocator);
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [wrap_jump(inner, &raw mut icg, break_(t, label) as *mut Statement)];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    VectorStatementPtrVectorAllocator::push_back_move(&raw mut units, t_3.live());
                }
                continue;
            }
            // A break of the block from a loop inside it.
            rt::scoped!(VectorStatementPtrAllocator, unit = VectorStatementPtrAllocator::new());
            rt::object!(loop_ctx = GenContext::inner(inner, true, false));
            let loop_ = bounded_loop(
                inner,
                &raw mut icg,
                &raw mut unit,
                loop_ctx,
                1i32.wrapping_add(Random::index(r, max_iterations as usize) as i32),
            );
            let mut lcg = CodeGen::new(loop_ctx);
            let jump = wrap_jump(loop_ctx, &raw mut lcg, break_(t, label) as *mut Statement);
            rt::object!(
                VectorStatementPtrAllocator,
                statements = CodeGen::body(&raw mut lcg, loop_ctx, Random::small_count(r, max_statements, 0.5))
            );
            {
                let mut t_2 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_3, VectorStatementPtrAllocator);
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Statement> {
                        __begin: {
                            t_2 = [jump];
                            &raw const t_2
                        } as *const *mut Statement,
                        __size: 1,
                    },
                );
                insert_at_random(r, statements, t_3.live());
            }
            VectorStatementPtrAllocator::assign_move(&raw mut (*loop_block(loop_)).body, statements);
            VectorStatementPtrAllocator::push_back(&raw mut unit, loop_);
            VectorStatementPtrVectorAllocator::push_back_move(&raw mut units, &raw mut unit);
        }
        rt::object!(
            VectorStatementPtrAllocator,
            body = CodeGen::body(
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::small_count(r, max_statements.wrapping_sub(1), 0.5))
            )
        );
        for unit in rt::each(
            VectorStatementPtrVectorAllocator::begin(&raw mut units).__i,
            VectorStatementPtrVectorAllocator::end(&raw mut units).__i,
        ) {
            insert_at_random(r, body, unit);
        }
        let labeled = ast_builder::labeled(
            t,
            label,
            ast_builder::block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement,
        ) as *mut Statement;
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            rt::temp!(t_4, VectorStatementPtrAllocator);
            push(
                out,
                if Random::chance(r, Tunable::call(LABELED_LOOPS_TRY_CHANCE.p())) {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [labeled];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    try_(
                        t,
                        t_3.live(),
                        Builder::fresh_name(
                            (*ctx).builder,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"e".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        {
                            *t_4.p() = VectorStatementPtrAllocator::new();
                            t_4.live()
                        },
                        std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                    ) as *mut Statement
                } else {
                    labeled
                },
            );
        }
        return true;
    }
    // Nested labeled loops. The innermost loop has `break` and `continue`
    // statements with the labels of all loops.
    let depth: i32 = if Random::chance(r, Tunable::call(LABELED_LOOPS_DEPTH3_CHANCE.p())) { 3 } else { 2 };
    rt::scoped!(VectorStringViewAllocator, labels = VectorStringViewAllocator::new());
    rt::scoped!(VectorStatementPtrAllocator, loops = VectorStatementPtrAllocator::new());
    rt::scoped!(VectorGenContext, contexts = VectorGenContext::new());
    VectorGenContext::reserve_2(&raw mut contexts, depth as usize);
    let mut parent = ctx;
    rt::scoped!(VectorStatementPtrAllocator, prelude = VectorStatementPtrAllocator::new()); // counters of while loops, before the outer loop
    for level_ in 0..depth {
        let label = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"L".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        {
            rt::temp!(t_2, GenContext);
            GenContext::inner(t_2.p(), parent, true, false);
            VectorGenContext::push_back_move_move_3(&raw mut contexts, t_2.live());
        }
        let loop_ctx = VectorGenContext::back(&raw mut contexts);
        VectorStringViewAllocator::push_back(&raw mut (*loop_ctx).syntax.labels, label);
        VectorStringViewAllocator::push_back(&raw mut (*loop_ctx).syntax.loop_labels, label);
        rt::scoped!(VectorStatementPtrAllocator, resets = VectorStatementPtrAllocator::new());
        let loop_ = bounded_loop(
            parent,
            cg,
            if level_ == 0 { &raw mut prelude } else { &raw mut resets },
            loop_ctx,
            1i32.wrapping_add(Random::index(r, max_iterations as usize) as i32),
        );
        if level_ > 0 && !VectorStatementPtrAllocator::empty(&raw const resets) {
            // The counter of an inner while loop restarts with each iteration of
            // the outer loop.
            let outer_body = &raw mut (*loop_block(*VectorStatementPtrAllocator::back(&raw mut loops))).body;
            VectorStatementPtrAllocator::insert_with_last(
                outer_body,
                __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(outer_body)),
                VectorStatementPtrAllocator::begin(&raw mut resets),
                VectorStatementPtrAllocator::end(&raw mut resets),
            );
        }
        VectorStringViewAllocator::push_back(&raw mut labels, label);
        VectorStatementPtrAllocator::push_back(&raw mut loops, loop_);
        parent = loop_ctx;
    }
    // Bodies from the innermost loop outwards: each one ends with or contains
    // the next inner loop.
    let mut level_ = depth - 1;
    while level_ >= 0 {
        {
            let loop_ctx = VectorGenContext::index(&raw mut contexts, level_ as usize);
            let mut lcg = CodeGen::new(loop_ctx);
            // The jumps of the innermost loop go to any label. They come before the
            // body, which can declare variables.
            rt::scoped!(VectorStatementPtrAllocator, jumps = VectorStatementPtrAllocator::new());
            if level_ == depth - 1 {
                let n: i32 = 1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(LABELED_LOOPS_MAX_JUMPS.p()).wrapping_sub(1),
                    0.5,
                ));
                for _ in 0..n {
                    let label = *Random::pick_ref::<basic_string_view<i8, CharTraitsI8>>(r, &raw mut labels);
                    VectorStatementPtrAllocator::push_back_move_move(
                        &raw mut jumps,
                        wrap_jump(
                            loop_ctx,
                            &raw mut lcg,
                            if Random::coin(r) {
                                break_(t, label) as *mut Statement
                            } else {
                                continue_(t, label) as *mut Statement
                            },
                        ),
                    );
                }
            }
            rt::object!(
                VectorStatementPtrAllocator,
                body = CodeGen::body(&raw mut lcg, loop_ctx, Random::small_count(r, max_statements, 0.5))
            );
            for jump in rt::values(
                VectorStatementPtrAllocator::begin(&raw mut jumps).__i,
                VectorStatementPtrAllocator::end(&raw mut jumps).__i,
            ) {
                {
                    let mut t_2 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_3, VectorStatementPtrAllocator);
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_2 = [jump];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    insert_at_random(r, body, t_3.live());
                }
            }
            if level_.wrapping_add(1) < depth {
                let inner_loop = ast_builder::labeled(
                    t,
                    *VectorStringViewAllocator::index(&raw mut labels, level_.wrapping_add(1) as usize),
                    *VectorStatementPtrAllocator::index(&raw mut loops, level_.wrapping_add(1) as usize),
                ) as *mut Statement;
                VectorStatementPtrAllocator::insert(
                    body,
                    __wrap_iter::<*const *mut Statement>::from_ptr(
                        VectorStatementPtrAllocator::begin(body)
                            .add(Random::index(r, VectorStatementPtrAllocator::size(body).wrapping_add(1)) as isize),
                    ),
                    &raw const inner_loop,
                );
            }
            let block =
                &raw mut (*loop_block(*VectorStatementPtrAllocator::index(&raw mut loops, level_ as usize))).body;
            // Keep the counter resets that the loop setup put first.
            VectorStatementPtrAllocator::insert_with_last(
                block,
                __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(block)),
                VectorStatementPtrAllocator::begin(body),
                VectorStatementPtrAllocator::end(body),
            );
        }
        level_ -= 1;
    }
    let labeled = ast_builder::labeled(
        t,
        *VectorStringViewAllocator::index(&raw mut labels, 0),
        *VectorStatementPtrAllocator::index(&raw mut loops, 0),
    ) as *mut Statement;
    if Random::chance(r, Tunable::call(LABELED_LOOPS_TRY_CHANCE.p())) {
        VectorStatementPtrAllocator::push_back(&raw mut prelude, labeled);
        push(
            out,
            try_(
                t,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut prelude)).0,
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
        return true;
    }
    for s in rt::values(
        VectorStatementPtrAllocator::begin(&raw mut prelude).__i,
        VectorStatementPtrAllocator::end(&raw mut prelude).__i,
    ) {
        push(out, s);
    }
    push(out, labeled);
    true
}

// --- Symbols and iteration -----------------------------------------------

pub static SYMBOL_HOOK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_max_statements() {
    Tunable::construct(
        SYMBOL_HOOK_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SymbolHook.max_statements".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in a hook function body".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SYMBOL_HOOK_VISIBLE_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_visible_receiver_chance() {
    Tunable::construct(
        SYMBOL_HOOK_VISIBLE_RECEIVER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SymbolHook.visible_receiver_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the receiver is a visible variable".as_ptr(),
            __size: 51,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SYMBOL_HOOK_DEFINE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_define_chance() {
    Tunable::construct(
        SYMBOL_HOOK_DEFINE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SymbolHook.define_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that Object.defineProperty installs the hook".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SYMBOL_HOOK_USE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_use_chance() {
    Tunable::construct(
        SYMBOL_HOOK_USE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SymbolHook.use_chance".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        0.8,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability of an operation that reads the hook".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SYMBOL_HOOK_MAX_UNSCOPABLES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_max_unscopables() {
    Tunable::construct(
        SYMBOL_HOOK_MAX_UNSCOPABLES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SymbolHook.max_unscopables".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most names in a Symbol.unscopables object".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SYMBOL_HOOK_NULL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_null_chance() {
    Tunable::construct(
        SYMBOL_HOOK_NULL_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SymbolHook.null_chance".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that Symbol.unscopables is null instead of an object".as_ptr(),
            __size: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static SYMBOL_HOOK_ODD_SPECIES_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_odd_species_chance() {
    Tunable::construct(
        SYMBOL_HOOK_ODD_SPECIES_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.SymbolHook.odd_species_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the Symbol.species getter returns any value instead of a constructor".as_ptr(),
            __size: 85,
            _of: std::marker::PhantomData,
        },
    );
}

/// The well-known symbols of JavaScriptEnvironment.swift:55.
pub static WELL_KNOWN_SYMBOLS: rt::Const<[*const i8; 15]> = rt::Const::new([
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

/// A function expression with `params` parameters and a generated body that
/// ends with `return <result>`. A null result gives a generated value.
pub unsafe fn hook_function(
    ctx: *mut GenContext,
    params: i32,
    mut result: *mut Expression,
    is_async: bool,
    is_generator: bool,
) -> *mut FunctionExpression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(nested = GenContext::nested(ctx, true, false, is_async, is_generator));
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
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(SYMBOL_HOOK_MAX_STATEMENTS.p()), 0.5)
        )
    );
    if is_generator {
        VectorStatementPtrAllocator::push_back_move_move(
            body,
            CodeGen::stmt(
                &raw mut inner,
                yield_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1), false) as *mut Expression,
            ),
        );
        if Random::coin(r) {
            VectorStatementPtrAllocator::push_back_move_move(
                body,
                CodeGen::stmt(&raw mut inner, yield_(t, any_iterable(&raw mut inner), true) as *mut Expression),
            );
        }
    }
    if result.is_null() {
        result = CodeGen::value(&raw mut inner, JsType::Unknown, 1);
    }
    VectorStatementPtrAllocator::push_back_move_move(body, return_(t, result) as *mut Statement);
    {
        rt::temp!(t_3, VectorStringViewAllocator);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            {
                VectorStringViewAllocator::construct_copy(t_3.p(), &raw const names);
                t_3.live()
            },
            {
                *t_2.p() = VectorStatementPtrAllocator::new_move(body);
                t_2.live()
            },
            is_async,
            is_generator,
        )
    }
}

/// The value to install for the well-known symbol `name`. It is a function of
/// the right kind for the protocol, or a plain value if the protocol reads
/// one. The hook of species is a getter, so *getter becomes true for it.
pub unsafe fn hook_value(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    name: basic_string_view<i8, CharTraitsI8>,
    getter: *mut bool,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    *getter = false;
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"iterator".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        if Random::coin(r) {
            return hook_function(ctx, 0, std::ptr::null_mut::<Expression>(), false, true) as *mut Expression;
        }
        return hook_function(
            ctx,
            0,
            call_method(
                t,
                CodeGen::array_literal(cg, 1),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"values".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression,
            false,
            false,
        ) as *mut Expression;
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"asyncIterator".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
    ) {
        return hook_function(ctx, 0, std::ptr::null_mut::<Expression>(), true, true) as *mut Expression;
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"match".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) && Random::coin(r)
    {
        // IsRegExp() reads Symbol.match as a boolean.
        return CodeGen::boolean(cg);
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"isConcatSpreadable".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
    ) {
        return if Random::coin(r) { CodeGen::boolean(cg) } else { CodeGen::value(cg, JsType::Unknown, 1) };
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"unscopables".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        rt::scoped!(VectorNodePtrAllocator, props = VectorNodePtrAllocator::new());
        let n: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(SYMBOL_HOOK_MAX_UNSCOPABLES.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..n {
            VectorNodePtrAllocator::push_back_move_move(
                &raw mut props,
                prop(t, plain_name(cg), CodeGen::boolean(cg)) as *mut Node,
            );
        }
        return if Random::chance(r, Tunable::call(SYMBOL_HOOK_NULL_CHANCE.p())) {
            null(t) as *mut Expression
        } else {
            object(t, &mut rt::scoped(VectorNodePtrAllocator::new_move(&raw mut props)).0) as *mut Expression
        };
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"toStringTag".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        return CodeGen::string(cg);
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"species".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        *getter = true;
        let mut ctor = CodeGen::variable(cg, JsType::Class) as *mut Expression;
        if ctor.is_null() {
            ctor = id(
                t,
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[
                            c"Array".as_ptr(),
                            c"Object".as_ptr(),
                            c"Promise".as_ptr(),
                            c"Map".as_ptr(),
                            c"Uint8Array".as_ptr(),
                            c"RegExp".as_ptr(),
                        ] as *const [*const i8; 6] as *const *const i8,
                        __size: 6,
                    },
                )),
            ) as *mut Expression;
        }
        return hook_function(
            ctx,
            0,
            if Random::chance(r, Tunable::call(SYMBOL_HOOK_ODD_SPECIES_CHANCE.p())) {
                CodeGen::value(cg, JsType::Unknown, 1)
            } else {
                ctor
            },
            false,
            false,
        ) as *mut Expression;
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"split".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        return hook_function(ctx, 2, CodeGen::array_literal(cg, 1), false, false) as *mut Expression;
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"replace".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"match".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"search".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) {
        return hook_function(ctx, 2, std::ptr::null_mut::<Expression>(), false, false) as *mut Expression;
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"matchAll".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        return hook_function(
            ctx,
            1,
            call_method(
                t,
                CodeGen::array_literal(cg, 1),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"values".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression,
            false,
            false,
        ) as *mut Expression;
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"hasInstance".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        return hook_function(ctx, 1, CodeGen::condition(cg, 1), false, false) as *mut Expression;
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"toPrimitive".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        return hook_function(ctx, 1, CodeGen::value(cg, JsType::Number, 1), false, false) as *mut Expression;
    }
    if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"asyncDispose".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
    ) {
        return hook_function(ctx, 0, std::ptr::null_mut::<Expression>(), true, false) as *mut Expression;
    }
    // dispose
    hook_function(ctx, 0, std::ptr::null_mut::<Expression>(), false, false) as *mut Expression
}

/// An operation that reads the hook of `name` on `receiver`, or nullptr when
/// it needs a context that this position does not give.
pub unsafe fn hook_use(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    name: basic_string_view<i8, CharTraitsI8>,
    receiver: basic_string_view<i8, CharTraitsI8>,
) -> *mut Statement {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let o = id(t, receiver) as *mut Expression;
    let use_: *mut Expression = if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"iterator".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t_3 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, VectorExpressionPtrAllocator);
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            if Random::coin(r) {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_5.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_3 = [spread(t, o) as *mut Expression];
                            &raw const t_3
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                array(t, t_5.live()) as *mut Expression
            } else {
                call_method(
                    t,
                    id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Array".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"from".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_4 = [o];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                ) as *mut Expression
            }
        }
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"asyncIterator".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Array".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"fromAsync".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [o];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_5.live()
                },
            ) as *mut Expression
        }
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"match".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"matchAll".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"replace".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"search".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"split".as_ptr(), __size: 5, _of: std::marker::PhantomData },
    ) {
        rt::object!(
            args = VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Expression> {
                __begin: &[o] as *const [*mut Expression; 1] as *const *mut Expression,
                __size: 1
            })
        );
        if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"replace".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            VectorExpressionPtrAllocator::push_back_move_move(args, CodeGen::string(cg));
        }
        let method: *const i8 = if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"match".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) && Random::coin(r)
        {
            Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin: &[c"startsWith".as_ptr(), c"includes".as_ptr(), c"endsWith".as_ptr()]
                        as *const [*const i8; 3] as *const *const i8,
                    __size: 3,
                },
            )
        } else if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"match".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            c"match".as_ptr()
        } else if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"matchAll".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ) {
            c"matchAll".as_ptr()
        } else if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"replace".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            c"replace".as_ptr()
        } else if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"search".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) {
            c"search".as_ptr()
        } else {
            c"split".as_ptr()
        };
        call_method(
            t,
            CodeGen::string(cg),
            basic_string_view::<i8, CharTraitsI8>::from_s(method),
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
        ) as *mut Expression
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"hasInstance".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        binary(t, BinaryOp::Instanceof, CodeGen::value(cg, JsType::Unknown, 1), o) as *mut Expression
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"isConcatSpreadable".as_ptr(),
            __size: 18,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                CodeGen::array_literal(cg, 1),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"concat".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [o];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"unscopables".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        if (*ctx).syntax.strict {
            return std::ptr::null_mut::<Statement>();
        }
        let w = Tree::make::<WithStatement>(t, -1, -1);
        (*w).object = o;
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_2 = [CodeGen::stmt(cg, id(t, plain_name(cg)) as *mut Expression)];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            (*w).body = block(t, t_3.live()) as *mut Statement;
        }
        return w as *mut Statement;
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"species".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        call_method(
            t,
            o,
            basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8> {
                    __begin: &[c"map".as_ptr(), c"filter".as_ptr(), c"slice".as_ptr(), c"concat".as_ptr()]
                        as *const [*const i8; 4] as *const *const i8,
                    __size: 4,
                },
            )),
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ) as *mut Expression
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"toPrimitive".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_3, VectorStringViewAllocator);
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_5, VectorExpressionPtrAllocator);
            if Random::coin(r) {
                binary(t, BinaryOp::Add, o, CodeGen::number(cg)) as *mut Expression
            } else {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_3.p(),
                    InitializerListStringView {
                        __begin: {
                            t_2 = [
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: rt::EMPTY.as_ptr(),
                                    __size: 0,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: rt::EMPTY.as_ptr(),
                                    __size: 0,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_2
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 2,
                    },
                );
                template(t, t_3.live(), {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_5.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_4 = [o];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_5.live()
                }) as *mut Expression
            }
        }
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"toStringTag".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ) {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call(
                t,
                member(
                    t,
                    member(
                        t,
                        member(
                            t,
                            id(
                                t,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"Object".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                            ) as *mut Expression,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"prototype".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"toString".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"call".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [o];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
    } else if eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"dispose".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) {
        let d = declare(
            t,
            VariableKind::Using,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"u".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            o,
        );
        return {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_5, VectorStatementPtrAllocator);
            rt::temp!(t_6, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_5.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_2 = [d as *mut Statement];
                                    &raw const t_2
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_4 = [block(t, t_3.live()) as *mut Statement];
                        &raw const t_4
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            try_(
                t,
                t_5.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    *t_6.p() = VectorStatementPtrAllocator::new();
                    t_6.live()
                },
                std::ptr::null_mut::<VectorStatementPtrAllocator>(),
            ) as *mut Statement
        };
    } else {
        // asyncDispose
        if !(*ctx).syntax.in_async || (*ctx).syntax.in_static_block {
            return std::ptr::null_mut::<Statement>();
        }
        let d = declare(
            t,
            VariableKind::AwaitUsing,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"u".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
            o,
        );
        return {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_5, VectorStatementPtrAllocator);
            rt::temp!(t_6, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_5.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        VectorStatementPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_2 = [d as *mut Statement];
                                    &raw const t_2
                                } as *const *mut Statement,
                                __size: 1,
                            },
                        );
                        t_4 = [block(t, t_3.live()) as *mut Statement];
                        &raw const t_4
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            try_(
                t,
                t_5.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                {
                    *t_6.p() = VectorStatementPtrAllocator::new();
                    t_6.live()
                },
                std::ptr::null_mut::<VectorStatementPtrAllocator>(),
            ) as *mut Statement
        };
    };
    // The hook can throw, and the receiver may not fit the protocol.
    {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        rt::temp!(t_4, VectorStatementPtrAllocator);
        VectorStatementPtrAllocator::construct_from_initializer_list(
            t_3.p(),
            initializer_list::<*mut Statement> {
                __begin: {
                    t_2 = [CodeGen::stmt(cg, use_)];
                    &raw const t_2
                } as *const *mut Statement,
                __size: 1,
            },
        );
        try_(
            t,
            t_3.live(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            {
                *t_4.p() = VectorStatementPtrAllocator::new();
                t_4.live()
            },
            std::ptr::null_mut::<VectorStatementPtrAllocator>(),
        ) as *mut Statement
    }
}

/// Fuzzilli's WellKnownPropertyLoad/StoreGenerator (CodeGenerators.swift:3136,
/// :3145). It installs a hook for one of the 15 well-known symbols. The
/// receiver is an object, an array, a regexp, a function or a class
/// prototype. Then an operation reads the hook.
pub unsafe fn gen_symbol_hook(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = basic_string_view::<i8, CharTraitsI8>::from_s(
        *(WELL_KNOWN_SYMBOLS.p() as *const *const i8)
            .add(Random::index(r, size_of::<[*const i8; 15]>() / size_of::<*const i8>())),
    );
    // The receiver.
    let mut receiver = basic_string_view::<i8, CharTraitsI8>::new();
    if Random::chance(r, Tunable::call(SYMBOL_HOOK_VISIBLE_RECEIVER_CHANCE.p())) {
        let id = CodeGen::variable(
            cg,
            *(GEN_SYMBOL_HOOK_TYPES.p() as *const JsType)
                .add(Random::index(r, size_of::<[JsType; 5]>() / size_of::<JsType>())),
        );
        if !id.is_null() {
            receiver = (*id).name;
        }
    }
    if receiver.empty() {
        let mut type_ = JsType::Object;
        let value: *mut Expression;
        match Random::index(r, 4) {
            0 => {
                value = CodeGen::object_literal(cg, 1);
            }
            1 => {
                value = CodeGen::array_literal(cg, 1);
                type_ = JsType::Array;
            }
            2 => {
                value = CodeGen::regexp(cg);
                type_ = JsType::RegExp;
            }
            _ => {
                value = member(
                    t,
                    class(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        std::ptr::null_mut::<Expression>(),
                        &mut rt::scoped(VectorNodePtrAllocator::new()).0,
                    ) as *mut Expression,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"prototype".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression;
            }
        }
        push(
            out,
            CodeGen::declare(
                cg,
                value,
                type_,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"o".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        receiver = last_declared(ctx);
    }
    let mut getter = false;
    let hook = hook_value(ctx, cg, name, &raw mut getter);
    let key = member(
        t,
        ast_builder::id(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        name,
    ) as *mut Expression;
    // Function.prototype[Symbol.hasInstance] is not writable, and a getter
    // needs a descriptor: both use Object.defineProperty.
    if getter
        || eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"hasInstance".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            },
        )
        || Random::chance(r, Tunable::call(SYMBOL_HOOK_DEFINE_CHANCE.p()))
    {
        rt::object!(
            descriptor = VectorNodePtrAllocator::construct_from_initializer_list(initializer_list::<*mut Node> {
                __begin: &[
                    prop(
                        t,
                        if getter {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"get".as_ptr(),
                                __size: 3,
                                _of: std::marker::PhantomData,
                            }
                        } else {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"value".as_ptr(),
                                __size: 5,
                                _of: std::marker::PhantomData,
                            }
                        },
                        hook
                    ) as *mut Node,
                    prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"configurable".as_ptr(),
                            __size: 12,
                            _of: std::marker::PhantomData
                        },
                        bool_(t, true) as *mut Expression
                    ) as *mut Node
                ] as *const [*mut Node; 2] as *const *mut Node,
                __size: 2
            })
        );
        {
            rt::temp!(t_3, VectorNodePtrAllocator);
            let mut t_4 = rt::room!([*mut Expression; 3]);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            let mut t_5 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_7, VectorStatementPtrAllocator);
            rt::temp!(t_6, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_7.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_5 = [CodeGen::stmt(
                            cg,
                            call_method(
                                t,
                                ast_builder::id(
                                    t,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Object".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                ) as *mut Expression,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"defineProperty".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t_4 = [
                                                    ast_builder::id(t, receiver) as *mut Expression,
                                                    key,
                                                    object(t, {
                                                        *t_3.p() = VectorNodePtrAllocator::new_move(descriptor);
                                                        t_3.live()
                                                    })
                                                        as *mut Expression,
                                                ];
                                                &raw const t_4
                                            }
                                                as *const *mut Expression,
                                            __size: 3,
                                        },
                                    );
                                    t_2.live()
                                },
                            ) as *mut Expression,
                        )];
                        &raw const t_5
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            push(
                out,
                try_(
                    t,
                    t_7.live(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    {
                        *t_6.p() = VectorStatementPtrAllocator::new();
                        t_6.live()
                    },
                    std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                ) as *mut Statement,
            );
        }
    } else {
        {
            let mut t_2 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_7, VectorStatementPtrAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            VectorStatementPtrAllocator::construct_from_initializer_list(
                t_7.p(),
                initializer_list::<*mut Statement> {
                    __begin: {
                        t_2 = [CodeGen::stmt(
                            cg,
                            assign(
                                t,
                                index(t, ast_builder::id(t, receiver) as *mut Expression, key) as *mut Expression,
                                hook,
                                AssignOp::Assign,
                            ) as *mut Expression,
                        )];
                        &raw const t_2
                    } as *const *mut Statement,
                    __size: 1,
                },
            );
            push(
                out,
                try_(
                    t,
                    t_7.live(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    {
                        *t_3.p() = VectorStatementPtrAllocator::new();
                        t_3.live()
                    },
                    std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                ) as *mut Statement,
            );
        }
    }
    if Random::chance(r, Tunable::call(SYMBOL_HOOK_USE_CHANCE.p())) {
        let use_ = hook_use(ctx, cg, name, receiver);
        if !use_.is_null() {
            push(out, use_);
        }
    }
    true
}

pub static GEN_SYMBOL_HOOK_TYPES: rt::Const<[JsType; 5]> =
    rt::Const::new([JsType::Object, JsType::Array, JsType::RegExp, JsType::Function, JsType::Class]);

pub static ITERATOR_CHAIN_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_max_steps() {
    Tunable::construct(
        ITERATOR_CHAIN_MAX_STEPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IteratorChain.max_steps".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most lazy helper calls between the source and the end".as_ptr(),
            __size: 53,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ITERATOR_CHAIN_ZIP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_zip_chance() {
    Tunable::construct(
        ITERATOR_CHAIN_ZIP_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IteratorChain.zip_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the source is Iterator.zip or Iterator.zipKeyed".as_ptr(),
            __size: 64,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ITERATOR_CHAIN_OPTIONS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_options_chance() {
    Tunable::construct(
        ITERATOR_CHAIN_OPTIONS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IteratorChain.options_chance".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a zip call gets an options object".as_ptr(),
            __size: 50,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ITERATOR_CHAIN_MAX_ZIPPED: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_max_zipped() {
    Tunable::construct(
        ITERATOR_CHAIN_MAX_ZIPPED.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IteratorChain.max_zipped".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most iterables that a zip call combines".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ITERATOR_CHAIN_MAX_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_max_count() {
    Tunable::construct(
        ITERATOR_CHAIN_MAX_COUNT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.IteratorChain.max_count".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        5.0,
        0.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"largest count passed to take and drop".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

/// A callback for an iterator helper: an arrow with a generated expression,
/// or a function with a generated body.
pub unsafe fn helper_callback(ctx: *mut GenContext, params: i32, returns_iterable: bool) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(nested = GenContext::nested(ctx, true, true, false, false));
    rt::scoped!(VectorStringViewAllocator, names = VectorStringViewAllocator::new());
    for _ in 0..params {
        VectorStringViewAllocator::push_back_move_move(
            &raw mut names,
            Builder::fresh_name(
                (*ctx).builder,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"x".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
        GenContext::declare(nested, *VectorStringViewAllocator::back(&raw mut names), JsType::Unknown, false);
    }
    let mut inner = CodeGen::new(nested);
    let result: *mut Expression = if returns_iterable {
        any_iterable(&raw mut inner)
    } else {
        CodeGen::value(&raw mut inner, JsType::Unknown, 1)
    };
    if Random::coin(r) {
        return {
            rt::temp!(t_2, VectorStringViewAllocator);
            VectorStringViewAllocator::construct_copy(t_2.p(), &raw const names);
            arrow_expr(t, t_2.live(), result, false) as *mut Expression
        };
    }
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(SYMBOL_HOOK_MAX_STATEMENTS.p()), 0.5)
        )
    );
    VectorStatementPtrAllocator::push_back_move_move(body, return_(t, result) as *mut Statement);
    {
        rt::temp!(t_2, VectorStringViewAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        VectorStringViewAllocator::construct_copy(t_2.p(), &raw const names);
        arrow(
            t,
            t_2.live(),
            {
                *t_3.p() = VectorStatementPtrAllocator::new_move(body);
                t_3.live()
            },
            false,
        ) as *mut Expression
    }
}

/// Fuzzilli's IteratorZipGenerator and IteratorZipKeyedGenerator
/// (CodeGenerators.swift:2199, :2232) and the typed Iterator helpers of
/// JavaScriptEnvironment.swift. The source is Iterator.from of any iterable,
/// or Iterator.zip or Iterator.zipKeyed with options. Lazy helpers follow
/// (map, filter, take, drop and flatMap). A consumer ends the chain (toArray,
/// reduce, some, every, find, forEach or a spread).
pub unsafe fn gen_iterator_chain(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut chain: *mut Expression = if Random::chance(r, Tunable::call(ITERATOR_CHAIN_ZIP_CHANCE.p())) {
        let n: i32 =
            1i32.wrapping_add(Random::index(r, Tunable::as_int(ITERATOR_CHAIN_MAX_ZIPPED.p()) as usize) as i32);
        let keyed = Random::coin(r);
        rt::scoped!(VectorExpressionPtrAllocator, iterables = VectorExpressionPtrAllocator::new());
        rt::scoped!(VectorNodePtrAllocator, props = VectorNodePtrAllocator::new());
        for _ in 0..n {
            if keyed {
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut props,
                    prop(
                        t,
                        Builder::fresh_name(
                            (*ctx).builder,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"k".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        any_iterable(cg),
                    ) as *mut Node,
                );
            } else {
                VectorExpressionPtrAllocator::push_back_move_move(&raw mut iterables, any_iterable(cg));
            }
        }
        rt::local!(args, VectorExpressionPtrAllocator);
        {
            rt::temp!(t_3, VectorNodePtrAllocator);
            rt::temp!(t_2, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                args,
                initializer_list::<*mut Expression> {
                    __begin: &[if keyed {
                        *t_3.p() = VectorNodePtrAllocator::new_move(&raw mut props);
                        object(t, t_3.live()) as *mut Expression
                    } else {
                        *t_2.p() = VectorExpressionPtrAllocator::new_move(&raw mut iterables);
                        array(t, t_2.live()) as *mut Expression
                    }] as *const [*mut Expression; 1] as *const *mut Expression,
                    __size: 1,
                },
            );
        }
        let _args = rt::guard(args);
        if Random::chance(r, Tunable::call(ITERATOR_CHAIN_OPTIONS_CHANCE.p())) {
            rt::object!(
                options = VectorNodePtrAllocator::construct_from_initializer_list(initializer_list::<*mut Node> {
                    __begin: &[prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"mode".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData
                        },
                        str_(
                            t,
                            basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                                r,
                                initializer_list::<*const i8> {
                                    __begin: &[c"shortest".as_ptr(), c"longest".as_ptr(), c"strict".as_ptr()]
                                        as *const [*const i8; 3]
                                        as *const *const i8,
                                    __size: 3
                                }
                            ))
                        ) as *mut Expression
                    ) as *mut Node] as *const [*mut Node; 1] as *const *mut Node,
                    __size: 1
                })
            );
            if Random::coin(r) {
                VectorNodePtrAllocator::push_back_move_move(
                    options,
                    prop(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"padding".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                        if keyed { CodeGen::object_literal(cg, 1) } else { CodeGen::array_literal(cg, 1) },
                    ) as *mut Node,
                );
            }
            VectorExpressionPtrAllocator::push_back_move_move(
                args,
                object(t, &mut rt::scoped(VectorNodePtrAllocator::new_move(options)).0) as *mut Expression,
            );
        }
        call_method(
            t,
            id(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Iterator".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            if keyed {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"zipKeyed".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                }
            } else {
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"zip".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                }
            },
            &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
        ) as *mut Expression
    } else {
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Iterator".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"from".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [any_iterable(cg)];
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
    let steps = Random::small_count(r, Tunable::as_int(ITERATOR_CHAIN_MAX_STEPS.p()), 0.5);
    for _ in 0..steps {
        match Random::index(r, 5) {
            0 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                chain = call_method(
                    t,
                    chain,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"map".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [helper_callback(ctx, 2, false)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
            1 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                chain = call_method(
                    t,
                    chain,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"filter".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [helper_callback(ctx, 2, false)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
            2 => {
                {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    chain = call_method(
                        t,
                        chain,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"flatMap".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [helper_callback(ctx, 1, /* iterable= */ true)];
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
            _ => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                chain = call_method(
                    t,
                    chain,
                    if Random::coin(r) {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"take".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"drop".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        }
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [num(
                                        t,
                                        Random::range(r, 0, Tunable::as_int(ITERATOR_CHAIN_MAX_COUNT.p()) as isize)
                                            as f64,
                                    ) as *mut Expression];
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
    }
    match Random::index(r, 6) {
        0 => {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            chain = call_method(
                t,
                chain,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reduce".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [helper_callback(ctx, 2, false), CodeGen::value(cg, JsType::Unknown, 0)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression;
        }
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            chain = call_method(
                t,
                chain,
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[c"some".as_ptr(), c"every".as_ptr(), c"find".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size: 3,
                    },
                )),
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [helper_callback(ctx, 1, false)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression;
        }
        2 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            chain = call_method(
                t,
                chain,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"forEach".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [helper_callback(ctx, 1, false)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression;
        }
        3 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            VectorExpressionPtrAllocator::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<*mut Expression> {
                    __begin: {
                        t_2 = [spread(t, chain) as *mut Expression];
                        &raw const t_2
                    } as *const *mut Expression,
                    __size: 1,
                },
            );
            chain = array(t, t_3.live()) as *mut Expression;
        }
        _ => {
            chain = call_method(
                t,
                chain,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"toArray".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression;
        }
    }
    // Iterator.zip with mode "strict" throws for iterables of other lengths,
    // and the callbacks can throw.
    CodeGen::declare_maybe_guarded(
        cg,
        out,
        chain,
        JsType::Array,
        basic_string_view::<i8, CharTraitsI8> { __data: c"r".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        1.0,
    );
    true
}

pub static ANY_ITERABLE_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_any_iterable_variable_chance() {
    Tunable::construct(
        ANY_ITERABLE_VARIABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.any_iterable.variable_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an iterable is a visible variable of an iterable type".as_ptr(),
            __size: 70,
            _of: std::marker::PhantomData,
        },
    );
}

pub static ANY_ITERABLE_MAX_PAIRS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_any_iterable_max_pairs() {
    Tunable::construct(
        ANY_ITERABLE_MAX_PAIRS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"codegen.any_iterable.max_pairs".as_ptr(),
            __size: 30,
            _of: std::marker::PhantomData,
        },
        3.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most entries of a new Map".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    );
}

/// An expression that evaluates to an iterable of any kind. It can be a
/// visible array, string, Map, Set or typed array, or a string literal. It
/// can also be a new Map or Set, an iterator of an array, or a generator
/// object. Spreads and `yield*` use it.
pub unsafe fn any_iterable(cg: *mut CodeGen) -> *mut Expression {
    let r = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    if Random::chance(r, Tunable::call(ANY_ITERABLE_VARIABLE_CHANCE.p())) {
        let id = CodeGen::variable(
            cg,
            *(ANY_ITERABLE_TYPES.p() as *const JsType)
                .add(Random::index(r, size_of::<[JsType; 5]>() / size_of::<JsType>())),
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    match Random::index(r, 7) {
        0 => CodeGen::string(cg),
        1 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            make(
                t,
                ast_builder::id(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Set".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                ) as *mut Expression,
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::array_literal(cg, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        2 => {
            rt::scoped!(VectorExpressionPtrAllocator, pairs = VectorExpressionPtrAllocator::new());
            let n = Random::small_count(r, Tunable::as_int(ANY_ITERABLE_MAX_PAIRS.p()), 0.5);
            for _ in 0..n {
                {
                    let mut t_2 = rt::room!([*mut Expression; 2]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::value(cg, JsType::Unknown, 1), CodeGen::value(cg, JsType::Unknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    VectorExpressionPtrAllocator::push_back_move_move(
                        &raw mut pairs,
                        array(t, t_3.live()) as *mut Expression,
                    );
                }
            }
            {
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                let mut t_3 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_4, VectorExpressionPtrAllocator);
                make(
                    t,
                    ast_builder::id(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Map".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ) as *mut Expression,
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_4.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    *t_2.p() = VectorExpressionPtrAllocator::new_move(&raw mut pairs);
                                    t_3 = [array(t, t_2.live()) as *mut Expression];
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
        3 => {
            let mut base = CodeGen::variable(cg, JsType::Array) as *mut Expression;
            if base.is_null() {
                base = CodeGen::array_literal(cg, 1);
            }
            call_method(
                t,
                base,
                basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8> {
                        __begin: &[c"keys".as_ptr(), c"values".as_ptr(), c"entries".as_ptr()] as *const [*const i8; 3]
                            as *const *const i8,
                        __size: 3,
                    },
                )),
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ) as *mut Expression
        }
        4 => {
            // A generator object of a new generator function.
            let fn_: *mut FunctionExpression = {
                rt::temp!(t_2, VectorStringViewAllocator);
                let mut t_3 = rt::room!([*mut Statement; 2]);
                rt::temp!(t_4, VectorStatementPtrAllocator);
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
                            t_4.p(),
                            initializer_list::<*mut Statement> {
                                __begin: {
                                    t_3 = [
                                        CodeGen::stmt(
                                            cg,
                                            yield_(t, CodeGen::value(cg, JsType::Unknown, 1), false) as *mut Expression,
                                        ),
                                        CodeGen::stmt(
                                            cg,
                                            yield_(t, CodeGen::array_literal(cg, 1), true) as *mut Expression,
                                        ),
                                    ];
                                    &raw const t_3
                                } as *const *mut Statement,
                                __size: 2,
                            },
                        );
                        t_4.live()
                    },
                    false,
                    true,
                )
            };
            call(t, fn_ as *mut Expression, &mut rt::scoped(VectorExpressionPtrAllocator::new()).0) as *mut Expression
        }
        5 => {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            make(
                t,
                ast_builder::id(
                    t,
                    basic_string_view::<i8, CharTraitsI8>::from_s(Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin: &[c"Uint8Array".as_ptr(), c"Float64Array".as_ptr(), c"Int16Array".as_ptr()]
                                as *const [*const i8; 3] as *const *const i8,
                            __size: 3,
                        },
                    )),
                ) as *mut Expression,
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::array_literal(cg, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        }
        _ => CodeGen::array_literal(cg, 1),
    }
}

pub static ANY_ITERABLE_TYPES: rt::Const<[JsType; 5]> =
    rt::Const::new([JsType::Array, JsType::String, JsType::Map, JsType::Set, JsType::TypedArray]);

/// Generators for program shapes that Fuzzilli makes and the other generators
/// do not make. They make imitations of values, literal factories, number
/// chains, control flow shapes, well-known symbol hooks and iterator chains.
pub unsafe fn shapes_generators(ret: *mut VectorShapesGenerator) {
    VectorShapesGenerator::construct_from_initializer_list(ret, initializer_list::<ShapesGenerator> { __begin: &[ShapesGenerator { name: c"Imitation".as_ptr(), description: c"a stand-in for a value: valueOf/toPrimitive hook, proxy, subclass instance or __proto__ literal".as_ptr(), weight: 1.5, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_imitation) }, ShapesGenerator { name: c"LiteralFactory".as_ptr(), description: c"function mk(a) { ...; return {x: a}; } called 5-10 times in a loop".as_ptr(), weight: 1.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_literal_factory) }, ShapesGenerator { name: c"NumberChain".as_ptr(), description: c"3-7 dependent let statements with arithmetic, bitwise, shift and Math operations".as_ptr(), weight: 2.0, requirements: GenRequirement::NoRequirement as u32, fn_: Some(gen_number_chain) }, ShapesGenerator { name: c"TryFinally".as_ptr(), description: c"try { try {...} finally {...} } catch {}: a catch-less try/finally in a guard".as_ptr(), weight: 1.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_try_finally) }, ShapesGenerator { name: c"ComplexForLoop".as_ptr(), description: c"for (let i = 0, j = n; ; i++, j--) with several variables or an empty part".as_ptr(), weight: 1.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_complex_for_loop) }, ShapesGenerator { name: c"LabeledLoops".as_ptr(), description: c"L1: for (...) { L2: while (...) { if (c) continue L1; } } and break L from nested blocks".as_ptr(), weight: 1.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_labeled_loops) }, ShapesGenerator { name: c"SymbolHook".as_ptr(), description: c"o[Symbol.split] = function(s, l) {...} for the 15 well-known symbols, then a use".as_ptr(), weight: 1.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_symbol_hook) }, ShapesGenerator { name: c"IteratorChain".as_ptr(), description: c"Iterator.from(x).map(f).take(n).toArray(), Iterator.zip([a, b], {mode})".as_ptr(), weight: 1.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_iterator_chain) }] as *const [ShapesGenerator; 8] as *const ShapesGenerator, __size: 8 });
}
