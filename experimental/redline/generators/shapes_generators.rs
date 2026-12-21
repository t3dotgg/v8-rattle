// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/shapes_generators.cc, experimental/redline/generators/shapes_generators.h

use std::marker::PhantomData;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, binary, block, bool_, break_, call, call_method, case, class, class_decl,
    class_field, class_method, const_, continue_, counted_loop, declare, for_, for_of, function, function_decl, id,
    if_, index, let_, logical, make, member, method, native, null, num, object, prop, prop_expression, return_, seq,
    spread, str_, switch, template, throw, try_, unary, update, while_, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, js_type};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    AssignOp, BinaryOp, BlockStatement, Expression, ForOfStatement, ForStatement, FunctionExpression, Identifier,
    MethodKind, Node, Property, Statement, SwitchCase, TryStatement, UnaryExpression, UnaryOp, UpdateOp, VariableKind,
    WhileStatement,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement};
use crate::lib::algorithm::find_ptr_wrap_iter_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorStatement, vector};
use rt::{Place as _, Ptr, Text as _};

/// One generator of shapes_generators.cc or template_generators.cc.
/// GeneratorSet::CreateDefault() registers these entries after the generators
/// of generators.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShapesGenerator {
    pub name: Ptr<i8>,
    pub description: Ptr<i8>,
    pub weight: f64,
    pub requirements: u32,
    pub fn_: Option<
        unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool,
    >,
}

pub unsafe fn t(ctx: Ptr<GenContext>) -> Ptr<Tree> { ctx.tree() }

pub unsafe fn push(out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, s: Ptr<Statement>) -> Ptr<Statement> {
    out.push_back_copy(s);
    s
}

/// The name that the last cg.Declare() or ctx.Declare() registered.
pub unsafe fn last_declared(ctx: Ptr<GenContext>) -> string_view { ctx.visible.front_mut().name }

/// The type guess of the visible variable `name`.
pub unsafe fn type_of(ctx: Ptr<GenContext>, name: string_view) -> JsType {
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if eq(v.name, name) {
            return v.type_;
        }
    }
    js_type::UNKNOWN
}

/// The context of the body of an object-literal method at this position.
pub unsafe fn method_context(ret: Ptr<GenContext>, ctx: Ptr<GenContext>) {
    ctx.nested(ret, true, false, false, false);
    let _nested = rt::guard(ret);
    ret.m().syntax.in_method = true;
    core::mem::forget(_nested);
}

/// The context of a class field initializer at this position: strict code
/// with `this`, but without `arguments`.
pub unsafe fn field_context(ret: Ptr<GenContext>, ctx: Ptr<GenContext>) {
    ctx.nested(ret, true, true, false, false);
    let _nested = rt::guard(ret);
    ret.m().syntax.strict = true;
    ret.m().syntax.in_class_field = true;
    ret.m().syntax.has_arguments = false;
    ret.m().syntax.in_method = true;
    ret.m().syntax.has_super_class = true;
    core::mem::forget(_nested);
}

/// A property name that is an identifier and not __proto__.
pub unsafe fn plain_name(cg: Ptr<CodeGen>) -> string_view {
    let name = cg.property_name();
    if eq(name, string_view::of(c"__proto__")) || !is_identifier_name(name) { string_view::of(c"x") } else { name }
}

// --- Imitation -----------------------------------------------------------

pub static IMITATION_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_max_statements() {
    IMITATION_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.Imitation.max_statements"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements in the body of an imitation hook or class"),
    );
}

pub static IMITATION_TO_PRIMITIVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_to_primitive_chance() {
    IMITATION_TO_PRIMITIVE_CHANCE.p().construct(
        string_view::of(c"generators.Imitation.to_primitive_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a primitive imitation uses Symbol.toPrimitive instead of valueOf"),
    );
}

pub static IMITATION_SUBCLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_subclass_chance() {
    IMITATION_SUBCLASS_CHANCE.p().construct(string_view::of(c"generators.Imitation.subclass_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that an object imitation is an instance of a class that extends the constructor of the original"));
}

pub static IMITATION_CLASS_EXPRESSION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_class_expression_chance() {
    IMITATION_CLASS_EXPRESSION_CHANCE.p().construct(
        string_view::of(c"generators.Imitation.class_expression_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the subclass is a class expression"),
    );
}

pub static IMITATION_MAX_MEMBERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_max_members() {
    IMITATION_MAX_MEMBERS.p().construct(
        string_view::of(c"generators.Imitation.max_members"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most members of the subclass or properties of the literal beside __proto__"),
    );
}

pub static IMITATION_TRAP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_trap_chance() {
    IMITATION_TRAP_CHANCE.p().construct(
        string_view::of(c"generators.Imitation.trap_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(
            c"probability that a function imitation proxy gets a forwarding trap instead of an empty handler",
        ),
    );
}

pub static IMITATION_USE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_use_chance() {
    IMITATION_USE_CHANCE.p().construct(
        string_view::of(c"generators.Imitation.use_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that the imitation replaces the original in one operation right away"),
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

pub unsafe fn kind_of(type_: JsType, r: Ptr<Random>) -> ImitationKind {
    match type_ {
        js_type::NUMBER | js_type::STRING | js_type::BOOLEAN | js_type::BIGINT | js_type::SYMBOL | js_type::NULLISH => {
            ImitationKind::Primitive
        }
        js_type::FUNCTION | js_type::CLASS => ImitationKind::Function,
        js_type::UNKNOWN => r.pick_initializer_list(initializer_list::of(&[
            ImitationKind::Primitive,
            ImitationKind::Function,
            ImitationKind::Object,
        ])),
        _ => ImitationKind::Object,
    }
}

/// `{valueOf() {...; return v;}}` or `{[Symbol.toPrimitive](hint) {...}}`.
pub unsafe fn primitive_imitation(ctx: Ptr<GenContext>, orig: string_view) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::object!(GenContext, nested = method_context(ctx));
    let to_primitive = r.chance(IMITATION_TO_PRIMITIVE_CHANCE.p().call());
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    if to_primitive {
        params.push_back_move(ctx.builder.fresh_name(string_view::of(c"hint")));
        nested.declare(*params.back_mut(), js_type::STRING, false);
    }
    let inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(nested, r.small_count(IMITATION_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    body.push_back_move(return_(t, id(t, orig).cast()).cast());
    let fn_ = function(
        t,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(&mut rt::scoped(vector::new_copy(params.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        false,
        false,
    );
    if !to_primitive {
        return object(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[method(
                    t,
                    string_view::of(c"valueOf"),
                    fn_,
                )
                .cast()])))
                .0,
            ),
        )
        .cast();
    }
    let hook = prop_expression(
        t,
        member(t, id(t, string_view::of(c"Symbol")).cast(), string_view::of(c"toPrimitive")).cast(),
        fn_.cast(),
        true,
    );
    hook.m().method = true;
    object(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[hook.cast()]))).0)).cast()
}

/// A handler trap that runs generated code and then forwards to Reflect.
pub unsafe fn forwarding_trap(ctx: Ptr<GenContext>) -> Ptr<Property> {
    let r = ctx.rng();
    let t = self::t(ctx);
    let trap = FORWARDING_TRAP_TRAPS.p().cast::<ForwardingTrapTrap>().add(r.index(rt::len(FORWARDING_TRAP_TRAPS.p())));
    rt::object!(GenContext, nested = method_context(ctx));
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    let mut i: i32 = 0;
    while i < trap.params {
        params.push_back_move(ctx.builder.fresh_name(if i == 0 {
            string_view::of(c"target")
        } else {
            string_view::of(c"a")
        }));
        nested.declare(*params.back_mut(), if i == 0 { js_type::FUNCTION } else { js_type::UNKNOWN }, false);
        i += 1;
    }
    let inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(nested, r.small_count(IMITATION_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    args.reserve(params.size());
    for p in rt::values(params.begin_mut().__i, params.end_mut().__i) {
        args.push_back_move(id(t, p).cast());
    }
    body.push_back_move(
        return_(
            t,
            call_method(
                t,
                id(t, string_view::of(c"Reflect")).cast(),
                string_view::from_value(trap.name),
                Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
            )
            .cast(),
        )
        .cast(),
    );
    method(
        t,
        string_view::from_value(trap.name),
        function(
            t,
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::new_copy(params.p())).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
            false,
            false,
        ),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForwardingTrapTrap {
    pub name: Ptr<i8>,
    pub params: i32,
}

pub static FORWARDING_TRAP_TRAPS: rt::Const<[ForwardingTrapTrap; 6]> = rt::Const::new([
    ForwardingTrapTrap { name: Ptr::new(c"apply".as_ptr()), params: 3 },
    ForwardingTrapTrap { name: Ptr::new(c"construct".as_ptr()), params: 3 },
    ForwardingTrapTrap { name: Ptr::new(c"get".as_ptr()), params: 3 },
    ForwardingTrapTrap { name: Ptr::new(c"has".as_ptr()), params: 2 },
    ForwardingTrapTrap { name: Ptr::new(c"set".as_ptr()), params: 4 },
    ForwardingTrapTrap { name: Ptr::new(c"ownKeys".as_ptr()), params: 1 },
]);

/// Members of a class that extends the constructor of the original. They are
/// fields, methods and getters with shared names. Thus they can shadow the
/// members of the original.
pub unsafe fn subclass_members(
    ret: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
) {
    let r = ctx.rng();
    let t = self::t(ctx);
    *ret.m() = vector::new();
    let _members = rt::guard(ret);
    let n = r.small_count(IMITATION_MAX_MEMBERS.p().as_int(), 0.5);
    for _ in 0..n {
        let mut name = plain_name(cg);
        if eq(name, string_view::of(c"constructor")) {
            // A class element with this name is the constructor or an error.
            name = string_view::of(c"x");
        }
        rt::object!(GenContext, nested = method_context(ctx));
        nested.m().syntax.strict = true;
        nested.m().syntax.has_super_class = true;
        let inner = CodeGen::new(nested);
        match r.index(3) {
            0 => {
                rt::object!(GenContext, field = field_context(ctx));
                let fcg = CodeGen::new(field);
                ret.push_back_move(class_field(t, name, fcg.value(js_type::UNKNOWN, 1), false).cast());
            }
            1 => {
                rt::object!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    body = inner.body(nested, r.small_count(IMITATION_MAX_STATEMENTS.p().as_int(), 0.5))
                );
                body.push_back_move(return_(t, inner.value(js_type::UNKNOWN, 1)).cast());
                ret.push_back_move(
                    class_method(
                        t,
                        name,
                        function(
                            t,
                            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
                            false,
                            false,
                        ),
                        MethodKind::Get,
                        false,
                    )
                    .cast(),
                );
            }
            _ => {
                rt::object!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    params = cg.parameters(nested, 1, string_view::of(c"a"), Ptr::null(), Ptr::null())
                );
                rt::object!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    body = inner.body(nested, r.small_count(IMITATION_MAX_STATEMENTS.p().as_int(), 0.5))
                );
                body.push_back_move(return_(t, inner.value(js_type::UNKNOWN, 1)).cast());
                let fn_ = function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
                    false,
                    false,
                );
                fn_.base_function_data.params.assign_move(params);
                ret.push_back_move(class_method(t, name, fn_, MethodKind::Method, false).cast());
            }
        }
    }
    core::mem::forget(_members);
}

/// Fuzzilli's ImitationGenerator (CodeGenerators.swift:3396). It builds a
/// stand-in for a value. A primitive gets an object with a valueOf or a
/// Symbol.toPrimitive hook. A function gets a proxy. An object gets a
/// subclass instance, or an object with the original as prototype.
pub unsafe fn gen_imitation(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let id = cg.variable(js_type::UNKNOWN);
    let orig: string_view = if !id.is_null() {
        id.name
    } else {
        // Missing data is normal: imitate a new value.
        let value = cg.value(js_type::UNKNOWN, 0);
        push(out, cg.declare(value, Builder::guess_type(value), string_view::of(c"v")));
        last_declared(ctx)
    };
    let type_ = type_of(ctx, orig);
    match kind_of(type_, r) {
        ImitationKind::Primitive => {
            push(out, cg.declare(primitive_imitation(ctx, orig), js_type::OBJECT, string_view::of(c"w")));
        }
        ImitationKind::Function => {
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                handler = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
            );
            if r.chance(IMITATION_TRAP_CHANCE.p().call()) {
                handler.push_back_move(forwarding_trap(ctx).cast());
            }
            let proxy = make(
                t,
                ast_builder::id(t, string_view::of(c"Proxy")).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        ast_builder::id(t, orig).cast(),
                        object(t, Ptr::to(&mut rt::scoped(vector::new_copy(handler.p())).0)).cast(),
                    ])))
                    .0,
                ),
            )
            .cast::<Expression>();
            // A proxy of a primitive throws, and the type of a variable is a guess.
            cg.declare_maybe_guarded(
                out,
                proxy,
                js_type::FUNCTION,
                string_view::of(c"w"),
                if type_ == js_type::UNKNOWN { 1.0 } else { 0.0 },
            );
        }
        ImitationKind::Object => {
            if r.chance(IMITATION_SUBCLASS_CHANCE.p().call()) {
                // class extends orig.constructor {...}, then new. The constructor can
                // be missing or reject the arguments, so both steps are guarded.
                let super_class =
                    member(t, ast_builder::id(t, orig).cast(), string_view::of(c"constructor")).cast::<Expression>();
                rt::object!(vector<Ptr<Node>, allocator<Ptr<Node>>>, members = subclass_members(ctx, cg));
                let cls: Ptr<Expression> = if r.chance(IMITATION_CLASS_EXPRESSION_CHANCE.p().call()) {
                    class(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        super_class,
                        Ptr::to(&mut rt::scoped(vector::new_move(members)).0),
                    )
                    .cast()
                } else {
                    let name = ctx.builder.fresh_name(string_view::of(c"C"));
                    rt::scoped!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        guarded = vector::from_initializer_list(initializer_list::of(&[class_decl(
                            t,
                            name,
                            super_class,
                            Ptr::to(&mut rt::scoped(vector::new_move(members)).0)
                        )
                        .cast()]))
                    );
                    let holder = ctx.builder.fresh_name(string_view::of(c"C"));
                    push(out, let_(t, holder, Ptr::null()).cast());
                    guarded.push_back_move(
                        cg.stmt(
                            assign(
                                t,
                                ast_builder::id(t, holder).cast(),
                                ast_builder::id(t, name).cast(),
                                AssignOp::Assign,
                            )
                            .cast(),
                        ),
                    );
                    push(
                        out,
                        try_(
                            t,
                            Ptr::to(&mut rt::scoped(vector::new_move(guarded.p())).0),
                            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                            Ptr::null(),
                        )
                        .cast(),
                    );
                    ctx.declare(holder, js_type::CLASS, false);
                    ast_builder::id(t, holder).cast()
                };
                rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, t_2 = cg.arguments_i32(0, 2));
                cg.declare_maybe_guarded(out, make(t, cls, t_2).cast(), js_type::OBJECT, string_view::of(c"w"), 1.0);
            } else {
                rt::scoped!(
                    vector<Ptr<Node>, allocator<Ptr<Node>>>,
                    properties = vector::from_initializer_list(initializer_list::of(&[prop(
                        t,
                        string_view::of(c"__proto__"),
                        ast_builder::id(t, orig).cast()
                    )
                    .cast()]))
                );
                let n = r.small_count(IMITATION_MAX_MEMBERS.p().as_int(), 0.5);
                for _ in 0..n {
                    properties.push_back_move(prop(t, plain_name(cg), cg.value(js_type::UNKNOWN, 1)).cast());
                }
                push(
                    out,
                    cg.declare(
                        object(t, Ptr::to(&mut rt::scoped(vector::new_move(properties.p())).0)).cast(),
                        js_type::OBJECT,
                        string_view::of(c"w"),
                    ),
                );
            }
        }
    }
    if r.chance(IMITATION_USE_CHANCE.p().call()) {
        // Use the imitation where the original fits: a conversion, a property
        // load, a comparison or a call.
        let w = ast_builder::id(t, last_declared(ctx)).cast::<Expression>();
        let use_: Ptr<Expression> = match r.index(4) {
            0 => binary(t, CodeGen::random_arithmetic_op(r), w, cg.value(js_type::NUMBER, 1)).cast(),
            1 => template(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    ])))
                    .0,
                ),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[w]))).0),
            )
            .cast(),
            2 => cg.property(w),
            _ => binary(t, CodeGen::random_comparison_op(r), w, ast_builder::id(t, orig).cast()).cast(),
        };
        cg.declare_maybe_guarded(out, use_, js_type::UNKNOWN, string_view::of(c"v"), 1.0);
    }
    true
}

pub unsafe fn gen_imitation_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_imitation(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- LiteralFactory ------------------------------------------------------

pub static LITERAL_FACTORY_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_params() {
    LITERAL_FACTORY_MAX_PARAMS.p().construct(
        string_view::of(c"generators.LiteralFactory.max_params"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"most parameters of the factory function"),
    );
}

pub static LITERAL_FACTORY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_statements() {
    LITERAL_FACTORY_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.LiteralFactory.max_statements"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements before the returned literal"),
    );
}

pub static LITERAL_FACTORY_MIN_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_min_calls() {
    LITERAL_FACTORY_MIN_CALLS.p().construct(
        string_view::of(c"generators.LiteralFactory.min_calls"),
        5.0,
        1.0,
        1e02,
        string_view::of(c"fewest calls of the factory"),
    );
}

pub static LITERAL_FACTORY_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_calls() {
    LITERAL_FACTORY_MAX_CALLS.p().construct(
        string_view::of(c"generators.LiteralFactory.max_calls"),
        1e01,
        1.0,
        1e02,
        string_view::of(c"most calls of the factory"),
    );
}

pub static LITERAL_FACTORY_ARRAY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_array_chance() {
    LITERAL_FACTORY_ARRAY_CHANCE.p().construct(
        string_view::of(c"generators.LiteralFactory.array_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that the factory returns an array literal instead of an object literal"),
    );
}

pub static LITERAL_FACTORY_PARAM_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_param_value_chance() {
    LITERAL_FACTORY_PARAM_VALUE_CHANCE.p().construct(
        string_view::of(c"generators.LiteralFactory.param_value_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that a value of the literal is a parameter"),
    );
}

pub static LITERAL_FACTORY_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_fields() {
    LITERAL_FACTORY_MAX_FIELDS.p().construct(
        string_view::of(c"generators.LiteralFactory.max_fields"),
        5.0,
        1.0,
        32.0,
        string_view::of(c"most fields or elements of the returned literal"),
    );
}

pub static LITERAL_FACTORY_COLLECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_collect_chance() {
    LITERAL_FACTORY_COLLECT_CHANCE.p().construct(
        string_view::of(c"generators.LiteralFactory.collect_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the loop collects the results in an array"),
    );
}

/// Fuzzilli's ObjectBuilderFunctionGenerator (CodeGenerators.swift:629). A
/// function returns a literal and runs 5-10 times, so that the literal's
/// allocation site and boilerplate get feedback from many calls.
pub unsafe fn gen_literal_factory(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let name = ctx.builder.fresh_name(string_view::of(c"mk"));
    rt::object!(GenContext, nested = ctx.nested(true, false, false, false));
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    let np = r.range(0, LITERAL_FACTORY_MAX_PARAMS.p().as_int() as isize) as i32;
    for _ in 0..np {
        params.push_back_move(ctx.builder.fresh_name(string_view::of(c"a")));
        nested.declare(*params.back_mut(), js_type::UNKNOWN, false);
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(nested, r.small_count(LITERAL_FACTORY_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    // The values of the literal: mostly the parameters, so that each call
    // makes the same shape with other values.
    let value = {
        let params = params.p();
        let inner = inner.p();
        move || -> Ptr<Expression> {
            if !params.empty() && r.chance(LITERAL_FACTORY_PARAM_VALUE_CHANCE.p().call()) {
                return id(t, *r.pick_mut(params)).cast();
            }
            inner.value(js_type::UNKNOWN, 1)
        }
    };
    let fields: i32 = 1i32.wrapping_add(r.small_count(LITERAL_FACTORY_MAX_FIELDS.p().as_int().wrapping_sub(1), 0.5));
    let literal: Ptr<Expression> = if r.chance(LITERAL_FACTORY_ARRAY_CHANCE.p().call()) {
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            elements = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        for _ in 0..fields {
            elements.push_back_move(value());
        }
        array(t, Ptr::to(&mut rt::scoped(vector::new_move(elements.p())).0)).cast()
    } else {
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            properties = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        rt::scoped!(vector<string_view, allocator<string_view>>, used = vector::<string_view, allocator<string_view>>::new());
        for _ in 0..fields {
            let key = plain_name(cg);
            if !eq_wrap_iter(find_ptr_wrap_iter_3(used.begin_mut(), used.end_mut(), key.p()), used.end_mut()) {
                continue;
            }
            used.push_back_copy(key);
            properties.push_back_move(prop(t, key, value()).cast());
        }
        object(t, Ptr::to(&mut rt::scoped(vector::new_move(properties.p())).0)).cast()
    };
    body.push_back_move(return_(t, literal).cast());
    push(
        out,
        function_decl(
            t,
            name,
            Ptr::to(&mut rt::scoped(vector::new_copy(params.p())).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
            false,
            false,
        )
        .cast(),
    );
    ctx.declare(name, js_type::FUNCTION, false);
    // The calls: a loop whose counter and the visible values are the
    // arguments.
    let min_calls = LITERAL_FACTORY_MIN_CALLS.p().as_int();
    let calls = r.range(min_calls as isize, min_calls.max(LITERAL_FACTORY_MAX_CALLS.p().as_int()) as isize) as i32;
    let counter = ctx.builder.fresh_name(string_view::of(c"i"));
    rt::object!(GenContext, loop_ = ctx.inner(true, false));
    loop_.declare(counter, js_type::NUMBER, /* is_constant= */ true);
    let lcg = CodeGen::new(loop_);
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    for _ in 0..np {
        args.push_back_move(if r.coin() { id(t, counter).cast() } else { lcg.value(js_type::UNKNOWN, 1) });
    }
    let call = ast_builder::call(t, id(t, name).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0))
        .cast::<Expression>();
    let loop_body: Ptr<Statement>;
    if r.chance(LITERAL_FACTORY_COLLECT_CHANCE.p().call()) {
        let results = ctx.builder.fresh_name(string_view::of(c"objs"));
        push(
            out,
            const_(
                t,
                results,
                array(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0))
                    .cast(),
            )
            .cast(),
        );
        loop_body = lcg.stmt(
            call_method(
                t,
                id(t, results).cast(),
                string_view::of(c"push"),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[call]))).0),
            )
            .cast(),
        );
        ctx.declare(results, js_type::ARRAY, true);
    } else {
        loop_body = lcg.stmt(call);
    }
    push(
        out,
        counted_loop(
            t,
            counter,
            num(t, calls as f64).cast(),
            block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[loop_body]))).0))
                .cast(),
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_literal_factory_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_literal_factory(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- NumberChain ---------------------------------------------------------

pub static NUMBER_CHAIN_MIN_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_min_steps() {
    NUMBER_CHAIN_MIN_STEPS.p().construct(
        string_view::of(c"generators.NumberChain.min_steps"),
        3.0,
        1.0,
        32.0,
        string_view::of(c"fewest dependent computations"),
    );
}

pub static NUMBER_CHAIN_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_max_steps() {
    NUMBER_CHAIN_MAX_STEPS.p().construct(
        string_view::of(c"generators.NumberChain.max_steps"),
        7.0,
        1.0,
        32.0,
        string_view::of(c"most dependent computations"),
    );
}

pub static NUMBER_CHAIN_MAX_VARIABLES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_max_variables() {
    NUMBER_CHAIN_MAX_VARIABLES.p().construct(
        string_view::of(c"generators.NumberChain.max_variables"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"most visible variables taken as inputs"),
    );
}

pub static NUMBER_CHAIN_UNKNOWN_INPUT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_unknown_input_chance() {
    NUMBER_CHAIN_UNKNOWN_INPUT_CHANCE.p().construct(
        string_view::of(c"generators.NumberChain.unknown_input_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an input variable can have any type, not only the number type"),
    );
}

pub static NUMBER_CHAIN_SPECIAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_special_chance() {
    NUMBER_CHAIN_SPECIAL_CHANCE.p().construct(
        string_view::of(c"generators.NumberChain.special_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a literal operand is -0, NaN or an infinity"),
    );
}

pub static NUMBER_CHAIN_LITERAL_OPERAND_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_literal_operand_chance() {
    NUMBER_CHAIN_LITERAL_OPERAND_CHANCE.p().construct(
        string_view::of(c"generators.NumberChain.literal_operand_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that an operand is a new literal instead of an earlier value of the chain"),
    );
}

pub static NUMBER_CHAIN_LOGICAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_logical_chance() {
    NUMBER_CHAIN_LOGICAL_CHANCE.p().construct(
        string_view::of(c"generators.NumberChain.logical_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that a binary step uses &&, || or ??"),
    );
}

pub static NUMBER_CHAIN_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_update_chance() {
    NUMBER_CHAIN_UPDATE_CHANCE.p().construct(
        string_view::of(c"generators.NumberChain.update_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a unary step is ++ or -- on an earlier step"),
    );
}

pub static NUMBER_CHAIN_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_function_chance() {
    NUMBER_CHAIN_FUNCTION_CHANCE.p().construct(string_view::of(c"generators.NumberChain.function_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that the chain is the body of a function whose parameters are inputs, warmed up and optimized"));
}

pub static NUMBER_CHAIN_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_warmup_calls() {
    NUMBER_CHAIN_WARMUP_CALLS.p().construct(
        string_view::of(c"generators.NumberChain.warmup_calls"),
        2.0,
        1.0,
        16.0,
        string_view::of(c"calls of the chain function before optimization"),
    );
}

/// The Math functions with their arity. Math.random is left out because its
/// results change between runs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MathFunction {
    pub name: Ptr<i8>,
    pub min_args: i32,
    pub max_args: i32,
}

pub static MATH_FUNCTIONS: rt::Const<[MathFunction; 36]> = rt::Const::new([
    MathFunction { name: Ptr::new(c"abs".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"acos".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"acosh".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"asin".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"asinh".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"atan".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"atanh".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"atan2".as_ptr()), min_args: 2, max_args: 2 },
    MathFunction { name: Ptr::new(c"cbrt".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"ceil".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"clz32".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"cos".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"cosh".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"exp".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"expm1".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"floor".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"fround".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"f16round".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"hypot".as_ptr()), min_args: 0, max_args: 4 },
    MathFunction { name: Ptr::new(c"imul".as_ptr()), min_args: 2, max_args: 2 },
    MathFunction { name: Ptr::new(c"log".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"log1p".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"log10".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"log2".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"max".as_ptr()), min_args: 0, max_args: 4 },
    MathFunction { name: Ptr::new(c"min".as_ptr()), min_args: 0, max_args: 4 },
    MathFunction { name: Ptr::new(c"pow".as_ptr()), min_args: 2, max_args: 2 },
    MathFunction { name: Ptr::new(c"round".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"sign".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"sin".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"sinh".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"sqrt".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"tan".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"tanh".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"trunc".as_ptr()), min_args: 1, max_args: 1 },
    MathFunction { name: Ptr::new(c"sumPrecise".as_ptr()), min_args: 1, max_args: 1 },
]);

/// A number literal: an interesting integer or double of the environment, a
/// small random one, or -0, NaN or an infinity.
pub unsafe fn number_literal(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    if r.chance(NUMBER_CHAIN_SPECIAL_CHANCE.p().call()) {
        match r.index(4) {
            0 => return unary(t, UnaryOp::Minus, num(t, 0.0).cast()).cast(),
            1 => return id(t, string_view::of(c"NaN")).cast(),
            2 => return id(t, string_view::of(c"Infinity")).cast(),
            _ => return unary(t, UnaryOp::Minus, id(t, string_view::of(c"Infinity")).cast()).cast(),
        }
    }
    if r.coin() { cg.integer() } else { cg.number() }
}

/// Fuzzilli's NumberComputationGenerator (CodeGenerators.swift:3349). It
/// makes 3-7 dependent `let` statements. Each one applies an operator or a
/// Math function to the inputs and to the earlier results.
pub unsafe fn gen_number_chain(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let in_function = r.chance(NUMBER_CHAIN_FUNCTION_CHANCE.p().call());
    rt::object!(GenContext, fctx = ctx.nested(true, false, false, false));
    let chain_ctx: Ptr<GenContext> = if in_function { fctx } else { ctx };
    let mut ccg = CodeGen::new(chain_ctx);
    // The inputs: visible variables, or parameters of the function.
    rt::scoped!(vector<string_view, allocator<string_view>>, inputs = vector::<string_view, allocator<string_view>>::new());
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    let max_variables = NUMBER_CHAIN_MAX_VARIABLES.p().as_int();
    let variables: i32 = if max_variables > 0 { 1i32.wrapping_add(r.index(max_variables as usize) as i32) } else { 0 };
    for _ in 0..variables {
        if in_function {
            params.push_back_move(ctx.builder.fresh_name(string_view::of(c"a")));
            fctx.declare(*params.back_mut(), js_type::NUMBER, false);
            inputs.push_back_copy(*params.back_mut());
            continue;
        }
        let id = cg.variable(if r.chance(NUMBER_CHAIN_UNKNOWN_INPUT_CHANCE.p().call()) {
            js_type::UNKNOWN
        } else {
            js_type::NUMBER
        });
        if !id.is_null()
            && eq_wrap_iter(find_ptr_wrap_iter_3(inputs.begin_mut(), inputs.end_mut(), id.name.p()), inputs.end_mut())
        {
            inputs.push_back_copy(id.name);
        }
    }
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        steps = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    // The results of the chain. Only these are mutable by ++ and --.
    rt::scoped!(vector<string_view, allocator<string_view>>, results = vector::<string_view, allocator<string_view>>::new());
    let operand = {
        let inputs = inputs.p();
        let results = results.p();
        let ccg = ccg.p();
        move || -> Ptr<Expression> {
            let known = inputs.size().wrapping_add(results.size());
            if known == 0 || r.chance(NUMBER_CHAIN_LITERAL_OPERAND_CHANCE.p().call()) {
                return number_literal(chain_ctx, ccg);
            }
            let index = r.index(known);
            ast_builder::id(
                t,
                *if index < inputs.size() {
                    inputs.index_mut(index)
                } else {
                    results.index_mut(index.wrapping_sub(inputs.size()))
                },
            )
            .cast()
        }
    };
    let min_steps = NUMBER_CHAIN_MIN_STEPS.p().as_int();
    let count = r.range(min_steps as isize, min_steps.max(NUMBER_CHAIN_MAX_STEPS.p().as_int()) as isize) as i32;
    for _ in 0..count {
        let mut value: Ptr<Expression> = Ptr::null();
        match r.index(3) {
            0 => 'switch: {
                let left: Ptr<Expression> = operand();
                let right: Ptr<Expression> = operand();
                if r.chance(NUMBER_CHAIN_LOGICAL_CHANCE.p().call()) {
                    value = logical(t, CodeGen::random_logical_op(r), left, right).cast();
                    break 'switch;
                }
                let mut op = CodeGen::random_arithmetic_op(r);
                if matches!(op, BinaryOp::Exp) && left.is::<{ UnaryExpression::KIND as u8 }>() {
                    // `-a ** b` is a syntax error.
                    op = BinaryOp::Mul;
                }
                value = binary(t, op, left, right).cast();
            }
            1 => 'switch: {
                if !results.empty() && r.chance(NUMBER_CHAIN_UPDATE_CHANCE.p().call()) {
                    value = update(
                        t,
                        if r.coin() { UpdateOp::Increment } else { UpdateOp::Decrement },
                        r.coin(),
                        ast_builder::id(t, *r.pick_mut(results.p())).cast(),
                    )
                    .cast();
                    break 'switch;
                }
                value = unary(
                    t,
                    r.pick_initializer_list(initializer_list::of(&[
                        UnaryOp::Minus,
                        UnaryOp::Plus,
                        UnaryOp::BitNot,
                        UnaryOp::Not,
                    ])),
                    operand(),
                )
                .cast();
            }
            _ => {
                let f = MATH_FUNCTIONS.p().cast::<MathFunction>().add(r.index(rt::len(MATH_FUNCTIONS.p())));
                let n = r.range(f.min_args as isize, f.max_args as isize) as i32;
                rt::scoped!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
                );
                for _ in 0..n {
                    args.push_back_move(operand());
                }
                if eq(string_view::from_value(f.name), string_view::of(c"sumPrecise")) {
                    // Math.sumPrecise takes an iterable of numbers.
                    rt::scoped!(
                        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                        elements = vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[
                            operand(),
                            operand()
                        ]))
                    );
                    args.assign_initializer_list(initializer_list::of(&[array(
                        t,
                        Ptr::to(&mut rt::scoped(vector::new_move(elements.p())).0),
                    )
                    .cast()]));
                }
                value = call_method(
                    t,
                    ast_builder::id(t, string_view::of(c"Math")).cast(),
                    string_view::from_value(f.name),
                    Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
                )
                .cast();
            }
        }
        let name = ctx.builder.fresh_name(string_view::of(c"t"));
        steps.push_back_move(let_(t, name, value).cast());
        chain_ctx.declare(name, js_type::NUMBER, false);
        results.push_back_copy(name);
    }
    if !in_function {
        for s in rt::values(steps.begin_mut().__i, steps.end_mut().__i) {
            push(out, s);
        }
        return true;
    }
    // A function with the chain as body returns the last result. It is warmed
    // up, optimized and called with other inputs.
    steps.push_back_move(return_(t, ast_builder::id(t, *results.back_mut()).cast()).cast());
    let fn_ = ctx.builder.fresh_name(string_view::of(c"f"));
    push(
        out,
        function_decl(
            t,
            fn_,
            Ptr::to(&mut rt::scoped(vector::new_copy(params.p())).0),
            Ptr::to(&mut rt::scoped(vector::new_move(steps.p())).0),
            false,
            false,
        )
        .cast(),
    );
    ctx.declare(fn_, js_type::FUNCTION, false);
    let params = params.p();
    let call = move || -> Ptr<Expression> {
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        let mut i: usize = 0;
        while i < params.size() {
            let id = cg.variable(js_type::NUMBER);
            args.push_back_move(if !id.is_null() && r.coin() { id.cast() } else { number_literal(ctx, cg) });
            i += 1;
        }
        ast_builder::call(t, ast_builder::id(t, fn_).cast(), Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0))
            .cast()
    };
    push(
        out,
        cg.stmt(
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        ast_builder::id(t, fn_).cast()
                    ])))
                    .0,
                ),
            )
            .cast(),
        ),
    );
    let mut i: i32 = 0;
    while i < NUMBER_CHAIN_WARMUP_CALLS.p().as_int() {
        push(out, cg.stmt(call()));
        i += 1;
    }
    push(
        out,
        cg.stmt(
            native(
                t,
                if r.coin() {
                    string_view::of(c"OptimizeFunctionOnNextCall")
                } else {
                    string_view::of(c"OptimizeMaglevOnNextCall")
                },
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        ast_builder::id(t, fn_).cast()
                    ])))
                    .0,
                ),
            )
            .cast(),
        ),
    );
    push(out, cg.declare(call(), js_type::NUMBER, string_view::of(c"v")));
    true
}

pub unsafe fn gen_number_chain_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_number_chain(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- Control flow --------------------------------------------------------

pub static TRY_FINALLY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_max_statements() {
    TRY_FINALLY_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.TryFinally.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in a try or finally block"),
    );
}

pub static TRY_FINALLY_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_throw_chance() {
    TRY_FINALLY_THROW_CHANCE.p().construct(
        string_view::of(c"generators.TryFinally.throw_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that the try block throws when a runtime condition holds"),
    );
}

pub static TRY_FINALLY_NESTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_nested_chance() {
    TRY_FINALLY_NESTED_CHANCE.p().construct(
        string_view::of(c"generators.TryFinally.nested_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of a second catch-less try/finally around the first one"),
    );
}

pub static TRY_FINALLY_AFTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_after_chance() {
    TRY_FINALLY_AFTER_CHANCE.p().construct(
        string_view::of(c"generators.TryFinally.after_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of statements after the try/finally that run only on normal completion"),
    );
}

pub static TRY_FINALLY_HANDLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_handler_chance() {
    TRY_FINALLY_HANDLER_CHANCE.p().construct(
        string_view::of(c"generators.TryFinally.handler_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the guarding catch block gets statements"),
    );
}

pub static TRY_FINALLY_RUNTIME_CONDITION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_runtime_condition_chance() {
    TRY_FINALLY_RUNTIME_CONDITION_CHANCE.p().construct(
        string_view::of(c"generators.TryFinally.runtime_condition_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the throw condition is a runtime value rather than true"),
    );
}

/// A condition whose value is known only at run time: a boolean variable or
/// a condition expression, negated half of the time.
pub unsafe fn runtime_condition(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = ctx.rng();
    let mut condition = cg.variable(js_type::BOOLEAN).cast::<Expression>();
    if condition.is_null() {
        condition = cg.condition(1);
    }
    if r.coin() {
        condition = unary(t(ctx), UnaryOp::Not, condition).cast();
    }
    condition
}

/// `try {...} finally {...}` without a catch clause.
pub unsafe fn try_finally_statement(
    t: Ptr<Tree>,
    block: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    finalizer: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> Ptr<TryStatement> {
    let s = t.make_try_statement(-1, -1);
    s.m().block = ast_builder::block(t, Ptr::to(&mut rt::scoped(vector::new_move(block)).0));
    s.m().finalizer = ast_builder::block(t, Ptr::to(&mut rt::scoped(vector::new_move(finalizer)).0));
    s
}

/// Fuzzilli's TryFinallyGenerator (CodeGenerators.swift:3094) and
/// ConditionalThrowGenerator (:3123). An exception of the try block runs the
/// finally block and then propagates, so an outer try/catch guards it. Code
/// after the try/finally runs only on normal completion. The generated code
/// in both blocks can also contain break, continue and return.
pub unsafe fn gen_try_finally(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let max_statements = TRY_FINALLY_MAX_STATEMENTS.p().as_int();
    let make_body = move |ret: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, block_ctx: Ptr<GenContext>| {
        let bcg = CodeGen::new(block_ctx);
        bcg.body(ret, block_ctx, 1i32.wrapping_add(r.small_count(max_statements.wrapping_sub(1), 0.5)));
    };
    rt::object!(GenContext, try_ctx = ctx.inner(false, false));
    let mut tcg = CodeGen::new(try_ctx);
    // The throw comes before the body: its condition must not use the
    // variables that the body declares.
    let mut thrower: Ptr<Statement> = Ptr::null();
    if r.chance(TRY_FINALLY_THROW_CHANCE.p().call()) {
        let condition: Ptr<Expression> = if r.chance(TRY_FINALLY_RUNTIME_CONDITION_CHANCE.p().call()) {
            runtime_condition(try_ctx, tcg.p())
        } else {
            bool_(t, true).cast()
        };
        thrower = if_(t, condition, throw(t, tcg.value(js_type::UNKNOWN, 1)).cast(), Ptr::null()).cast();
    }
    let mut block = rt::room!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
    make_body(block.p(), try_ctx);
    let _block = rt::guard(block.p());
    if !thrower.is_null() {
        block.insert_copy(
            __wrap_iter::from_ptr(block.begin_mut().add(r.index(block.size().wrapping_add(1)) as isize)),
            thrower.p(),
        );
    }
    rt::object!(GenContext, fin_ctx = ctx.inner(false, false));
    let mut finalizer = rt::room!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
    make_body(finalizer.p(), fin_ctx);
    let _finalizer = rt::guard(finalizer.p());
    let mut statement = try_finally_statement(
        t,
        Ptr::to(&mut rt::scoped(vector::new_move(block.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(finalizer.p())).0),
    )
    .cast::<Statement>();
    if r.chance(TRY_FINALLY_NESTED_CHANCE.p().call()) {
        rt::object!(GenContext, outer_fin_ctx = ctx.inner(false, false));
        let mut outer_finalizer = rt::room!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
        make_body(outer_finalizer.p(), outer_fin_ctx);
        let _outer_finalizer = rt::guard(outer_finalizer.p());
        statement = try_finally_statement(
            t,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[statement]))).0),
            Ptr::to(&mut rt::scoped(vector::new_move(outer_finalizer.p())).0),
        )
        .cast();
    }
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        guarded = vector::from_initializer_list(initializer_list::of(&[statement]))
    );
    if r.chance(TRY_FINALLY_AFTER_CHANCE.p().call()) {
        rt::object!(GenContext, after_ctx = ctx.inner(false, false));
        let mut after = rt::room!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
        make_body(after.p(), after_ctx);
        let _after = rt::guard(after.p());
        guarded.insert_copy_with_last(__wrap_iter::from_ptr(guarded.end_mut()), after.begin_mut(), after.end_mut());
    }
    let param = ctx.builder.fresh_name(string_view::of(c"e"));
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        handler = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    if r.chance(TRY_FINALLY_HANDLER_CHANCE.p().call()) {
        rt::object!(GenContext, catch_ctx = ctx.inner(false, false));
        catch_ctx.declare(param, js_type::UNKNOWN, false);
        let ccg = CodeGen::new(catch_ctx);
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_2 = ccg.body(catch_ctx, 1i32.wrapping_add(r.small_count(max_statements.wrapping_sub(1), 0.5)))
        );
        handler.assign_move(t_2);
    }
    push(
        out,
        try_(
            t,
            Ptr::to(&mut rt::scoped(vector::new_move(guarded.p())).0),
            param,
            Ptr::to(&mut rt::scoped(vector::new_move(handler.p())).0),
            Ptr::null(),
        )
        .cast(),
    );
    true
}

pub unsafe fn gen_try_finally_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_try_finally(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static COMPLEX_FOR_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_max_statements() {
    COMPLEX_FOR_LOOP_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.ComplexForLoop.max_statements"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the loop body"),
    );
}

pub static COMPLEX_FOR_LOOP_MAX_VARIABLES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_max_variables() {
    COMPLEX_FOR_LOOP_MAX_VARIABLES.p().construct(
        string_view::of(c"generators.ComplexForLoop.max_variables"),
        3.0,
        2.0,
        8.0,
        string_view::of(c"most loop variables in a header with several variables"),
    );
}

pub static COMPLEX_FOR_LOOP_NO_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_no_variable_chance() {
    COMPLEX_FOR_LOOP_NO_VARIABLE_CHANCE.p().construct(
        string_view::of(c"generators.ComplexForLoop.no_variable_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability of a loop without loop variables, counted down by its test or its update"),
    );
}

pub static COMPLEX_FOR_LOOP_EMPTY_TEST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_empty_test_chance() {
    COMPLEX_FOR_LOOP_EMPTY_TEST_CHANCE.p().construct(
        string_view::of(c"generators.ComplexForLoop.empty_test_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the test is empty and an if/break at the start of the body ends the loop"),
    );
}

pub static COMPLEX_FOR_LOOP_EMPTY_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_empty_update_chance() {
    COMPLEX_FOR_LOOP_EMPTY_UPDATE_CHANCE.p().construct(
        string_view::of(c"generators.ComplexForLoop.empty_update_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the update is empty and the body ends with the update"),
    );
}

pub static COMPLEX_FOR_LOOP_VAR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_var_chance() {
    COMPLEX_FOR_LOOP_VAR_CHANCE.p().construct(
        string_view::of(c"generators.ComplexForLoop.var_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the loop variables are var instead of let"),
    );
}

pub static COMPLEX_FOR_LOOP_MAX_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_max_iterations() {
    COMPLEX_FOR_LOOP_MAX_ITERATIONS.p().construct(
        string_view::of(c"generators.ComplexForLoop.max_iterations"),
        1e01,
        1.0,
        1e03,
        string_view::of(c"most iterations of the loop"),
    );
}

/// Fuzzilli's ComplexForLoopGenerator (CodeGenerators.swift:2872): `for`
/// headers with several variables, or with an empty init, test or update.
/// The loop variables are constant for the generated body, so that the loop
/// always ends.
pub unsafe fn gen_complex_for_loop(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let iterations: i32 = 1i32.wrapping_add(r.index(COMPLEX_FOR_LOOP_MAX_ITERATIONS.p().as_int() as usize) as i32);
    rt::object!(GenContext, inner = ctx.inner(true, false));
    let mut init: Ptr<Node> = Ptr::null();
    let mut update: Ptr<Expression> = Ptr::null();
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        prologue = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    ); // statements at the start of the body
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        epilogue = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    ); // statements at the end of the body
    let mut test: Ptr<Expression>;
    if r.chance(COMPLEX_FOR_LOOP_NO_VARIABLE_CHANCE.p().call()) {
        // A counter before the loop, and `n--` as the test or the update.
        let counter = ctx.builder.fresh_name(string_view::of(c"n"));
        push(out, let_(t, counter, num(t, iterations as f64).cast()).cast());
        let dec = ast_builder::update(t, UpdateOp::Decrement, false, id(t, counter).cast()).cast::<Expression>();
        if r.coin() {
            test = dec;
        } else {
            test = binary(t, BinaryOp::GreaterThan, id(t, counter).cast(), num(t, 0.0).cast()).cast();
            update = dec;
        }
        inner.declare(counter, js_type::NUMBER, /* is_constant= */ true);
    } else {
        // Several variables: `i` counts up to the bound `j`, and the update
        // changes all of them.
        let max_vars = COMPLEX_FOR_LOOP_MAX_VARIABLES.p().as_int().max(2);
        let nvars = r.range(2, max_vars as isize) as i32;
        let decl = declare(
            t,
            if r.chance(COMPLEX_FOR_LOOP_VAR_CHANCE.p().call()) { VariableKind::Var } else { VariableKind::Let },
            ctx.builder.fresh_name(string_view::of(c"i")),
            num(t, 0.0).cast(),
        );
        rt::scoped!(vector<string_view, allocator<string_view>>, vars = vector::from_initializer_list(initializer_list::of(&[(*(*decl.declarations.index_mut(0)).target).cast_mut::<Identifier>().name])));
        for i in 1..nvars {
            let d = t.make_variable_declarator(-1, -1);
            let name = ctx.builder.fresh_name(if i == 1 { string_view::of(c"j") } else { string_view::of(c"k") });
            d.m().target = id(t, name).cast();
            // The second variable is the bound, the others are values that the
            // update changes too.
            d.m().init = if i == 1 { num(t, iterations as f64).cast() } else { cg.value(js_type::NUMBER, 1) };
            decl.declarations.push_back_copy(d);
            vars.push_back_copy(name);
        }
        init = decl.base.base.p();
        test = binary(t, BinaryOp::LessThan, id(t, *vars.index_mut(0)).cast(), id(t, *vars.index_mut(1)).cast()).cast();
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            updates = vector::from_initializer_list(initializer_list::of(&[ast_builder::update(
                t,
                UpdateOp::Increment,
                false,
                id(t, *vars.index_mut(0)).cast()
            )
            .cast()]))
        );
        if r.coin() {
            updates.push_back_move(
                ast_builder::update(t, UpdateOp::Decrement, false, id(t, *vars.index_mut(1)).cast()).cast(),
            );
        }
        let mut i: usize = 2;
        while i < vars.size() {
            updates.push_back_move(
                assign(
                    t,
                    id(t, *vars.index_mut(i)).cast(),
                    cg.value(js_type::NUMBER, 1),
                    CodeGen::random_compound_assign_op(r),
                )
                .cast(),
            );
            i += 1;
        }
        {
            rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
            update = if updates.size() == 1 {
                *updates.index_mut(0)
            } else {
                *t_2.p().m() = vector::new_copy(updates.p());
                seq(t, t_2.live()).cast()
            };
        }
        for v in rt::values(vars.begin_mut().__i, vars.end_mut().__i) {
            inner.declare(v, js_type::NUMBER, /* is_constant= */ true);
        }
    }
    if r.chance(COMPLEX_FOR_LOOP_EMPTY_TEST_CHANCE.p().call()) && !test.is_null() {
        // An empty test: an if/break at the start of the body ends the loop.
        prologue.push_back_move(
            if_(t, unary(t, UnaryOp::Not, test).cast(), break_(t, string_view::new()).cast(), Ptr::null()).cast(),
        );
        test = Ptr::null();
    }
    if r.chance(COMPLEX_FOR_LOOP_EMPTY_UPDATE_CHANCE.p().call()) && !update.is_null() {
        // The update moves to the end of the body. A continue in the body skips
        // it, so the loop also counts its iterations in its test.
        epilogue.push_back_move(cg.stmt(update));
        update = Ptr::null();
        let guard = ctx.builder.fresh_name(string_view::of(c"g"));
        push(out, let_(t, guard, num(t, 0.0).cast()).cast());
        prologue.insert(
            __wrap_iter::from_ptr(prologue.begin_mut()),
            Ptr::to(
                &mut if_(
                    t,
                    binary(
                        t,
                        BinaryOp::GreaterThan,
                        ast_builder::update(t, UpdateOp::Increment, false, id(t, guard).cast()).cast(),
                        num(t, iterations as f64).cast(),
                    )
                    .cast(),
                    break_(t, string_view::new()).cast(),
                    Ptr::null(),
                )
                .cast(),
            ),
        );
    }
    let icg = CodeGen::new(inner);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = icg.body(
            inner,
            1i32.wrapping_add(r.small_count(COMPLEX_FOR_LOOP_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
        )
    );
    body.insert_copy_with_last(__wrap_iter::from_ptr(body.begin_mut()), prologue.begin_mut(), prologue.end_mut());
    body.insert_copy_with_last(__wrap_iter::from_ptr(body.end_mut()), epilogue.begin_mut(), epilogue.end_mut());
    push(out, for_(t, init, test, update, block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast()).cast());
    true
}

pub unsafe fn gen_complex_for_loop_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_complex_for_loop(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static LABELED_LOOPS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_max_statements() {
    LABELED_LOOPS_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.LabeledLoops.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in each loop body"),
    );
}

pub static LABELED_LOOPS_MAX_JUMPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_max_jumps() {
    LABELED_LOOPS_MAX_JUMPS.p().construct(
        string_view::of(c"generators.LabeledLoops.max_jumps"),
        3.0,
        1.0,
        8.0,
        string_view::of(c"most labeled break and continue statements"),
    );
}

pub static LABELED_LOOPS_MAX_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_max_iterations() {
    LABELED_LOOPS_MAX_ITERATIONS.p().construct(
        string_view::of(c"generators.LabeledLoops.max_iterations"),
        8.0,
        1.0,
        1e03,
        string_view::of(c"most iterations of each loop"),
    );
}

pub static LABELED_LOOPS_BLOCK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_block_chance() {
    LABELED_LOOPS_BLOCK_CHANCE.p().construct(string_view::of(c"generators.LabeledLoops.block_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability of a labeled block left by break from nested if, switch and loop statements, instead of labeled loops"));
}

pub static LABELED_LOOPS_DEPTH3_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_depth3_chance() {
    LABELED_LOOPS_DEPTH3_CHANCE.p().construct(
        string_view::of(c"generators.LabeledLoops.depth3_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of a third nested labeled loop"),
    );
}

pub static LABELED_LOOPS_TRY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_try_chance() {
    LABELED_LOOPS_TRY_CHANCE.p().construct(
        string_view::of(c"generators.LabeledLoops.try_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(
            c"probability that a try/catch encloses the labeled statement, so that the jumps also leave a try block",
        ),
    );
}

/// A loop of `iterations` iterations with an empty body. It is a counted for
/// loop, a while loop with a counter declared in `out`, or a for-of loop over
/// an array of values. `inner` gets the counter as a constant.
pub unsafe fn bounded_loop(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    inner: Ptr<GenContext>,
    iterations: i32,
) -> Ptr<Statement> {
    let r = ctx.rng();
    let t = self::t(ctx);
    match r.index(3) {
        0 => {
            let counter = ctx.builder.fresh_name(string_view::of(c"i"));
            inner.declare(counter, js_type::NUMBER, /* is_constant= */ true);
            counted_loop(
                t,
                counter,
                num(t, iterations as f64).cast(),
                block(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)).cast(),
            )
            .cast()
        }
        1 => {
            let counter = ctx.builder.fresh_name(string_view::of(c"n"));
            push(out, let_(t, counter, num(t, 0.0).cast()).cast());
            inner.declare(counter, js_type::NUMBER, /* is_constant= */ true);
            let test = binary(
                t,
                BinaryOp::LessThan,
                update(t, UpdateOp::Increment, false, id(t, counter).cast()).cast(),
                num(t, iterations as f64).cast(),
            )
            .cast::<Expression>();
            while_(
                t,
                test,
                block(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)).cast(),
            )
            .cast()
        }
        _ => {
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                elements = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            for _ in 0..iterations {
                elements.push_back_move(cg.value(js_type::UNKNOWN, 1));
            }
            let element = ctx.builder.fresh_name(string_view::of(c"e"));
            inner.declare(element, js_type::UNKNOWN, /* is_constant= */ true);
            for_of(
                t,
                VariableKind::Const,
                element,
                array(t, Ptr::to(&mut rt::scoped(vector::new_move(elements.p())).0)).cast(),
                block(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)).cast(),
                false,
            )
            .cast()
        }
    }
}

/// The block of a loop made by BoundedLoop().
pub unsafe fn loop_block(loop_: Ptr<Statement>) -> Ptr<BlockStatement> {
    let s = loop_.as_mut::<ForStatement, { ForStatement::KIND as u8 }>();
    if !s.is_null() {
        return (*s.body).cast_mut::<BlockStatement>();
    }
    let s = loop_.as_mut::<WhileStatement, { WhileStatement::KIND as u8 }>();
    if !s.is_null() {
        return (*s.body).cast_mut::<BlockStatement>();
    }
    (*(*loop_).cast_mut::<ForOfStatement>().body).cast_mut::<BlockStatement>()
}

/// `jump` directly, in an if block or in a switch case. Call this before the
/// generation of the body that gets the jump: the condition must not use the
/// variables that the body declares.
pub unsafe fn wrap_jump(ctx: Ptr<GenContext>, cg: Ptr<CodeGen>, jump: Ptr<Statement>) -> Ptr<Statement> {
    let r = ctx.rng();
    let t = self::t(ctx);
    match r.index(3) {
        0 => if_(
            t,
            runtime_condition(ctx, cg),
            block(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[jump]))).0)).cast(),
            Ptr::null(),
        )
        .cast(),
        1 => {
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                consequent = vector::from_initializer_list(initializer_list::of(&[
                    cg.stmt(cg.value(js_type::UNKNOWN, 1)),
                    jump
                ]))
            );
            if_(
                t,
                runtime_condition(ctx, cg),
                block(t, Ptr::to(&mut rt::scoped(vector::new_move(consequent.p())).0)).cast(),
                block(t, Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)).cast(),
            )
            .cast()
        }
        _ => {
            rt::scoped!(
                vector<Ptr<SwitchCase>, allocator<Ptr<SwitchCase>>>,
                cases = vector::from_initializer_list(initializer_list::of(&[
                    case(
                        t,
                        cg.integer(),
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[jump]))).0)
                    ),
                    case(
                        t,
                        Ptr::null(),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0)
                    )
                ]))
            );
            switch(t, cg.value(js_type::NUMBER, 1), Ptr::to(&mut rt::scoped(vector::new_move(cases.p())).0)).cast()
        }
    }
}

/// Inserts `statements` together at a random position of `body`.
pub unsafe fn insert_at_random(
    r: Ptr<Random>,
    body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    statements: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    body.insert_copy_with_last(
        __wrap_iter::from_ptr(body.begin_mut().add(r.index(body.size().wrapping_add(1)) as isize)),
        statements.begin(),
        statements.end(),
    );
}

/// Fuzzilli's labeled LoopBreakGenerator and ContinueGenerator
/// (CodeGenerators.swift:3026, :3031) and BlockBreakGenerator (:3345).
/// Nested labeled loops with `break L` and `continue L` that leave the inner
/// loops, also from if and switch blocks, or a labeled block left by `break`
/// from nested statements. The generated bodies can use the labels too.
pub unsafe fn gen_labeled_loops(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let max_statements = LABELED_LOOPS_MAX_STATEMENTS.p().as_int();
    let max_iterations = LABELED_LOOPS_MAX_ITERATIONS.p().as_int();
    if r.chance(LABELED_LOOPS_BLOCK_CHANCE.p().call()) {
        // A labeled block. Nested if, switch and loop statements leave it with
        // `break L`.
        let label = ctx.builder.fresh_name(string_view::of(c"L"));
        rt::object!(GenContext, inner = ctx.inner(false, false));
        inner.syntax.labels.push_back_copy(label);
        let mut icg = CodeGen::new(inner);
        // The jumps come first, and the body after them.
        rt::scoped!(VectorStatement, units = VectorStatement::new());
        let mut jumps: i32 =
            1i32.wrapping_add(r.small_count(LABELED_LOOPS_MAX_JUMPS.p().as_int().wrapping_sub(1), 0.5));
        for _ in 0..jumps {
            if r.coin() {
                units.push_back(Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[wrap_jump(
                        inner,
                        icg.p(),
                        break_(t, label).cast(),
                    )])))
                    .0,
                ));
                continue;
            }
            // A break of the block from a loop inside it.
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                unit = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
            );
            rt::object!(GenContext, loop_ctx = inner.inner(true, false));
            let loop_ = bounded_loop(
                inner,
                icg.p(),
                unit.p(),
                loop_ctx,
                1i32.wrapping_add(r.index(max_iterations as usize) as i32),
            );
            let mut lcg = CodeGen::new(loop_ctx);
            let jump = wrap_jump(loop_ctx, lcg.p(), break_(t, label).cast());
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                statements = lcg.body(loop_ctx, r.small_count(max_statements, 0.5))
            );
            insert_at_random(
                r,
                statements,
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[jump]))).0),
            );
            loop_block(loop_).body.assign_move(statements);
            unit.push_back_copy(loop_);
            units.push_back(unit.p());
        }
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = icg.body(inner, 1i32.wrapping_add(r.small_count(max_statements.wrapping_sub(1), 0.5)))
        );
        for unit in rt::each(units.begin_mut().__i, units.end_mut().__i) {
            insert_at_random(r, body, unit);
        }
        let labeled = ast_builder::labeled(
            t,
            label,
            ast_builder::block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast(),
        )
        .cast::<Statement>();
        {
            let mut t_4 = rt::room!([Ptr<Statement>; 1]);
            rt::temp!(t_2, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
            rt::temp!(t_3, vector<Ptr<Statement>, allocator<Ptr<Statement>>>);
            push(
                out,
                if r.chance(LABELED_LOOPS_TRY_CHANCE.p().call()) {
                    t_4 = [labeled];
                    *t_2.p().m() = vector::from_initializer_list(initializer_list::<Ptr<Statement>>::of(t_4.p().raw()));
                    let a = t_2.live();
                    let a_2 = ctx.builder.fresh_name(string_view::of(c"e"));
                    *t_3.p().m() = vector::new();
                    try_(t, a, a_2, t_3.live(), Ptr::null()).cast()
                } else {
                    labeled
                },
            );
        }
        return true;
    }
    // Nested labeled loops. The innermost loop has `break` and `continue`
    // statements with the labels of all loops.
    let depth: i32 = if r.chance(LABELED_LOOPS_DEPTH3_CHANCE.p().call()) { 3 } else { 2 };
    rt::scoped!(vector<string_view, allocator<string_view>>, labels = vector::<string_view, allocator<string_view>>::new());
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        loops = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    rt::scoped!(vector<GenContext, allocator<GenContext>>, contexts = vector::<GenContext, allocator<GenContext>>::new());
    contexts.reserve_2(depth as usize);
    let mut parent = ctx;
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        prelude = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    ); // counters of while loops, before the outer loop
    for level_ in 0..depth {
        let label = ctx.builder.fresh_name(string_view::of(c"L"));
        {
            rt::object!(GenContext, t_4 = parent.inner(true, false));
            contexts.push_back_move_2(t_4);
        }
        let loop_ctx = contexts.back_mut();
        loop_ctx.syntax.labels.push_back_copy(label);
        loop_ctx.syntax.loop_labels.push_back_copy(label);
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            resets = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        let loop_ = bounded_loop(
            parent,
            cg,
            if level_ == 0 { prelude.p() } else { resets.p() },
            loop_ctx,
            1i32.wrapping_add(r.index(max_iterations as usize) as i32),
        );
        if level_ > 0 && !resets.empty() {
            // The counter of an inner while loop restarts with each iteration of
            // the outer loop.
            let outer_body = loop_block(*loops.back_mut()).body.p();
            outer_body.insert_copy_with_last(
                __wrap_iter::from_ptr(outer_body.end_mut()),
                resets.begin_mut(),
                resets.end_mut(),
            );
        }
        labels.push_back_copy(label);
        loops.push_back_copy(loop_);
        parent = loop_ctx;
    }
    // Bodies from the innermost loop outwards: each one ends with or contains
    // the next inner loop.
    let mut level_ = depth - 1;
    while level_ >= 0 {
        {
            let loop_ctx = contexts.index_mut(level_ as usize);
            let mut lcg = CodeGen::new(loop_ctx);
            // The jumps of the innermost loop go to any label. They come before the
            // body, which can declare variables.
            rt::scoped!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                jumps = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
            );
            if level_ == depth - 1 {
                let n: i32 =
                    1i32.wrapping_add(r.small_count(LABELED_LOOPS_MAX_JUMPS.p().as_int().wrapping_sub(1), 0.5));
                for _ in 0..n {
                    let label = *r.pick_mut(labels.p());
                    jumps.push_back_move(wrap_jump(
                        loop_ctx,
                        lcg.p(),
                        if r.coin() { break_(t, label).cast() } else { continue_(t, label).cast() },
                    ));
                }
            }
            rt::object!(
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                body = lcg.body(loop_ctx, r.small_count(max_statements, 0.5))
            );
            for jump in rt::values(jumps.begin_mut().__i, jumps.end_mut().__i) {
                insert_at_random(
                    r,
                    body,
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[jump]))).0),
                );
            }
            if level_.wrapping_add(1) < depth {
                let inner_loop = ast_builder::labeled(
                    t,
                    *labels.index_mut(level_.wrapping_add(1) as usize),
                    *loops.index_mut(level_.wrapping_add(1) as usize),
                )
                .cast::<Statement>();
                body.insert_copy(
                    __wrap_iter::from_ptr(body.begin_mut().add(r.index(body.size().wrapping_add(1)) as isize)),
                    inner_loop.p(),
                );
            }
            let block = loop_block(*loops.index_mut(level_ as usize)).body.p();
            // Keep the counter resets that the loop setup put first.
            block.insert_copy_with_last(__wrap_iter::from_ptr(block.end_mut()), body.begin_mut(), body.end_mut());
        }
        level_ -= 1;
    }
    let labeled = ast_builder::labeled(t, *labels.index_mut(0), *loops.index_mut(0)).cast::<Statement>();
    if r.chance(LABELED_LOOPS_TRY_CHANCE.p().call()) {
        prelude.push_back_copy(labeled);
        push(
            out,
            try_(
                t,
                Ptr::to(&mut rt::scoped(vector::new_move(prelude.p())).0),
                ctx.builder.fresh_name(string_view::of(c"e")),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                Ptr::null(),
            )
            .cast(),
        );
        return true;
    }
    for s in rt::values(prelude.begin_mut().__i, prelude.end_mut().__i) {
        push(out, s);
    }
    push(out, labeled);
    true
}

pub unsafe fn gen_labeled_loops_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_labeled_loops(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- Symbols and iteration -----------------------------------------------

pub static SYMBOL_HOOK_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_max_statements() {
    SYMBOL_HOOK_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.SymbolHook.max_statements"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements in a hook function body"),
    );
}

pub static SYMBOL_HOOK_VISIBLE_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_visible_receiver_chance() {
    SYMBOL_HOOK_VISIBLE_RECEIVER_CHANCE.p().construct(
        string_view::of(c"generators.SymbolHook.visible_receiver_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the receiver is a visible variable"),
    );
}

pub static SYMBOL_HOOK_DEFINE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_define_chance() {
    SYMBOL_HOOK_DEFINE_CHANCE.p().construct(
        string_view::of(c"generators.SymbolHook.define_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that Object.defineProperty installs the hook"),
    );
}

pub static SYMBOL_HOOK_USE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_use_chance() {
    SYMBOL_HOOK_USE_CHANCE.p().construct(
        string_view::of(c"generators.SymbolHook.use_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of an operation that reads the hook"),
    );
}

pub static SYMBOL_HOOK_MAX_UNSCOPABLES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_max_unscopables() {
    SYMBOL_HOOK_MAX_UNSCOPABLES.p().construct(
        string_view::of(c"generators.SymbolHook.max_unscopables"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most names in a Symbol.unscopables object"),
    );
}

pub static SYMBOL_HOOK_NULL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_null_chance() {
    SYMBOL_HOOK_NULL_CHANCE.p().construct(
        string_view::of(c"generators.SymbolHook.null_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that Symbol.unscopables is null instead of an object"),
    );
}

pub static SYMBOL_HOOK_ODD_SPECIES_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_odd_species_chance() {
    SYMBOL_HOOK_ODD_SPECIES_CHANCE.p().construct(
        string_view::of(c"generators.SymbolHook.odd_species_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the Symbol.species getter returns any value instead of a constructor"),
    );
}

/// The well-known symbols of JavaScriptEnvironment.swift:55.
pub static WELL_KNOWN_SYMBOLS: rt::Const<[Ptr<i8>; 15]> = rt::Const::new([
    Ptr::new(c"iterator".as_ptr()),
    Ptr::new(c"asyncIterator".as_ptr()),
    Ptr::new(c"match".as_ptr()),
    Ptr::new(c"matchAll".as_ptr()),
    Ptr::new(c"replace".as_ptr()),
    Ptr::new(c"search".as_ptr()),
    Ptr::new(c"split".as_ptr()),
    Ptr::new(c"hasInstance".as_ptr()),
    Ptr::new(c"isConcatSpreadable".as_ptr()),
    Ptr::new(c"unscopables".as_ptr()),
    Ptr::new(c"species".as_ptr()),
    Ptr::new(c"toPrimitive".as_ptr()),
    Ptr::new(c"toStringTag".as_ptr()),
    Ptr::new(c"dispose".as_ptr()),
    Ptr::new(c"asyncDispose".as_ptr()),
]);

/// A function expression with `params` parameters and a generated body that
/// ends with `return <result>`. A null result gives a generated value.
pub unsafe fn hook_function(
    ctx: Ptr<GenContext>,
    params: i32,
    mut result: Ptr<Expression>,
    is_async: bool,
    is_generator: bool,
) -> Ptr<FunctionExpression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::object!(GenContext, nested = ctx.nested(true, false, is_async, is_generator));
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..params {
        names.push_back_move(ctx.builder.fresh_name(string_view::of(c"a")));
        nested.declare(*names.back_mut(), js_type::UNKNOWN, false);
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(nested, r.small_count(SYMBOL_HOOK_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    if is_generator {
        body.push_back_move(inner.stmt(yield_(t, inner.value(js_type::UNKNOWN, 1), false).cast()));
        if r.coin() {
            body.push_back_move(inner.stmt(yield_(t, any_iterable(inner.p()), true).cast()));
        }
    }
    if result.is_null() {
        result = inner.value(js_type::UNKNOWN, 1);
    }
    body.push_back_move(return_(t, result).cast());
    function(
        t,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(&mut rt::scoped(vector::new_copy(names.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        is_async,
        is_generator,
    )
}

/// The value to install for the well-known symbol `name`. It is a function of
/// the right kind for the protocol, or a plain value if the protocol reads
/// one. The hook of species is a getter, so *getter becomes true for it.
pub unsafe fn hook_value(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    name: string_view,
    getter: Ptr<bool>,
) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    *getter.m() = false;
    if eq(name, string_view::of(c"iterator")) {
        if r.coin() {
            return hook_function(ctx, 0, Ptr::null(), false, true).cast();
        }
        return hook_function(
            ctx,
            0,
            call_method(
                t,
                cg.array_literal(1),
                string_view::of(c"values"),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
            false,
            false,
        )
        .cast();
    }
    if eq(name, string_view::of(c"asyncIterator")) {
        return hook_function(ctx, 0, Ptr::null(), true, true).cast();
    }
    if eq(name, string_view::of(c"match")) && r.coin() {
        // IsRegExp() reads Symbol.match as a boolean.
        return cg.boolean();
    }
    if eq(name, string_view::of(c"isConcatSpreadable")) {
        return if r.coin() { cg.boolean() } else { cg.value(js_type::UNKNOWN, 1) };
    }
    if eq(name, string_view::of(c"unscopables")) {
        rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, props = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
        let n: i32 = 1i32.wrapping_add(r.small_count(SYMBOL_HOOK_MAX_UNSCOPABLES.p().as_int().wrapping_sub(1), 0.5));
        for _ in 0..n {
            props.push_back_move(prop(t, plain_name(cg), cg.boolean()).cast());
        }
        return if r.chance(SYMBOL_HOOK_NULL_CHANCE.p().call()) {
            null(t).cast()
        } else {
            object(t, Ptr::to(&mut rt::scoped(vector::new_move(props.p())).0)).cast()
        };
    }
    if eq(name, string_view::of(c"toStringTag")) {
        return cg.string();
    }
    if eq(name, string_view::of(c"species")) {
        *getter.m() = true;
        let mut ctor = cg.variable(js_type::CLASS).cast::<Expression>();
        if ctor.is_null() {
            ctor = id(
                t,
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"Array".p(),
                    c"Object".p(),
                    c"Promise".p(),
                    c"Map".p(),
                    c"Uint8Array".p(),
                    c"RegExp".p(),
                ]))),
            )
            .cast();
        }
        return hook_function(
            ctx,
            0,
            if r.chance(SYMBOL_HOOK_ODD_SPECIES_CHANCE.p().call()) { cg.value(js_type::UNKNOWN, 1) } else { ctor },
            false,
            false,
        )
        .cast();
    }
    if eq(name, string_view::of(c"split")) {
        return hook_function(ctx, 2, cg.array_literal(1), false, false).cast();
    }
    if eq(name, string_view::of(c"replace"))
        || eq(name, string_view::of(c"match"))
        || eq(name, string_view::of(c"search"))
    {
        return hook_function(ctx, 2, Ptr::null(), false, false).cast();
    }
    if eq(name, string_view::of(c"matchAll")) {
        return hook_function(
            ctx,
            1,
            call_method(
                t,
                cg.array_literal(1),
                string_view::of(c"values"),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast(),
            false,
            false,
        )
        .cast();
    }
    if eq(name, string_view::of(c"hasInstance")) {
        return hook_function(ctx, 1, cg.condition(1), false, false).cast();
    }
    if eq(name, string_view::of(c"toPrimitive")) {
        return hook_function(ctx, 1, cg.value(js_type::NUMBER, 1), false, false).cast();
    }
    if eq(name, string_view::of(c"asyncDispose")) {
        return hook_function(ctx, 0, Ptr::null(), true, false).cast();
    }
    // dispose
    hook_function(ctx, 0, Ptr::null(), false, false).cast()
}

/// An operation that reads the hook of `name` on `receiver`, or nullptr when
/// it needs a context that this position does not give.
pub unsafe fn hook_use(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    name: string_view,
    receiver: string_view,
) -> Ptr<Statement> {
    let r = ctx.rng();
    let t = self::t(ctx);
    let o = id(t, receiver).cast::<Expression>();
    let use_: Ptr<Expression> = if eq(name, string_view::of(c"iterator")) {
        rt::temp!(t_3, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        if r.coin() {
            *t_3.p().m() = vector::from_initializer_list(initializer_list::of(&[spread(t, o).cast()]));
            array(t, t_3.live()).cast()
        } else {
            let a = id(t, string_view::of(c"Array")).cast::<Expression>();
            let a_2 = string_view::of(c"from");
            *t_2.p().m() = vector::from_initializer_list(initializer_list::of(&[o]));
            call_method(t, a, a_2, t_2.live()).cast()
        }
    } else if eq(name, string_view::of(c"asyncIterator")) {
        call_method(
            t,
            id(t, string_view::of(c"Array")).cast(),
            string_view::of(c"fromAsync"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[o]))).0),
        )
        .cast()
    } else if eq(name, string_view::of(c"match"))
        || eq(name, string_view::of(c"matchAll"))
        || eq(name, string_view::of(c"replace"))
        || eq(name, string_view::of(c"search"))
        || eq(name, string_view::of(c"split"))
    {
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = vector::from_initializer_list(initializer_list::of(&[o]))
        );
        if eq(name, string_view::of(c"replace")) {
            args.push_back_move(cg.string());
        }
        let method: Ptr<i8> = if eq(name, string_view::of(c"match")) && r.coin() {
            r.pick_initializer_list(initializer_list::of(&[c"startsWith".p(), c"includes".p(), c"endsWith".p()]))
        } else if eq(name, string_view::of(c"match")) {
            c"match".p()
        } else if eq(name, string_view::of(c"matchAll")) {
            c"matchAll".p()
        } else if eq(name, string_view::of(c"replace")) {
            c"replace".p()
        } else if eq(name, string_view::of(c"search")) {
            c"search".p()
        } else {
            c"split".p()
        };
        call_method(
            t,
            cg.string(),
            string_view::from_value(method),
            Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
        )
        .cast()
    } else if eq(name, string_view::of(c"hasInstance")) {
        binary(t, BinaryOp::Instanceof, cg.value(js_type::UNKNOWN, 1), o).cast()
    } else if eq(name, string_view::of(c"isConcatSpreadable")) {
        call_method(
            t,
            cg.array_literal(1),
            string_view::of(c"concat"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[o]))).0),
        )
        .cast()
    } else if eq(name, string_view::of(c"unscopables")) {
        if ctx.syntax.strict {
            return Ptr::null();
        }
        let w = t.make_with_statement(-1, -1);
        w.m().object = o;
        w.m().body = block(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    cg.stmt(id(t, plain_name(cg)).cast())
                ])))
                .0,
            ),
        )
        .cast();
        return w.cast();
    } else if eq(name, string_view::of(c"species")) {
        call_method(
            t,
            o,
            string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                c"map".p(),
                c"filter".p(),
                c"slice".p(),
                c"concat".p(),
            ]))),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast()
    } else if eq(name, string_view::of(c"toPrimitive")) {
        rt::temp!(t_3, vector<string_view, allocator<string_view>>);
        rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
        if r.coin() {
            binary(t, BinaryOp::Add, o, cg.number()).cast()
        } else {
            *t_3.p().m() = vector::from_initializer_list(initializer_list::of(&[
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            ]));
            let a = t_3.live();
            *t_2.p().m() = vector::from_initializer_list(initializer_list::of(&[o]));
            template(t, a, t_2.live()).cast()
        }
    } else if eq(name, string_view::of(c"toStringTag")) {
        call(
            t,
            member(
                t,
                member(
                    t,
                    member(t, id(t, string_view::of(c"Object")).cast(), string_view::of(c"prototype")).cast(),
                    string_view::of(c"toString"),
                )
                .cast(),
                string_view::of(c"call"),
            )
            .cast(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[o]))).0),
        )
        .cast()
    } else if eq(name, string_view::of(c"dispose")) {
        let d = declare(t, VariableKind::Using, ctx.builder.fresh_name(string_view::of(c"u")), o);
        return try_(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[block(
                    t,
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[d.cast()]))).0),
                )
                .cast()])))
                .0,
            ),
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
            Ptr::null(),
        )
        .cast();
    } else {
        // asyncDispose
        if !ctx.syntax.in_async || ctx.syntax.in_static_block {
            return Ptr::null();
        }
        let d = declare(t, VariableKind::AwaitUsing, ctx.builder.fresh_name(string_view::of(c"u")), o);
        return try_(
            t,
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[block(
                    t,
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[d.cast()]))).0),
                )
                .cast()])))
                .0,
            ),
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
            Ptr::null(),
        )
        .cast();
    };
    // The hook can throw, and the receiver may not fit the protocol.
    try_(
        t,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.stmt(use_)]))).0),
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
        Ptr::null(),
    )
    .cast()
}

/// Fuzzilli's WellKnownPropertyLoad/StoreGenerator (CodeGenerators.swift:3136,
/// :3145). It installs a hook for one of the 15 well-known symbols. The
/// receiver is an object, an array, a regexp, a function or a class
/// prototype. Then an operation reads the hook.
pub unsafe fn gen_symbol_hook(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let name = string_view::from_value(
        *WELL_KNOWN_SYMBOLS.p().cast::<Ptr<i8>>().add(r.index(rt::len(WELL_KNOWN_SYMBOLS.p()))),
    );
    // The receiver.
    let mut receiver = string_view::new();
    if r.chance(SYMBOL_HOOK_VISIBLE_RECEIVER_CHANCE.p().call()) {
        let id = cg.variable(
            *GEN_SYMBOL_HOOK_TYPES
                .p()
                .cast::<JsType>()
                .add(r.index(rt::len(GEN_SYMBOL_HOOK_TYPES.p()) / size_of::<JsType>())),
        );
        if !id.is_null() {
            receiver = id.name;
        }
    }
    if receiver.empty() {
        let mut type_ = js_type::OBJECT;
        let value: Ptr<Expression>;
        match r.index(4) {
            0 => {
                value = cg.object_literal(1);
            }
            1 => {
                value = cg.array_literal(1);
                type_ = js_type::ARRAY;
            }
            2 => {
                value = cg.regexp();
                type_ = js_type::REGEXP;
            }
            _ => {
                value = member(
                    t,
                    class(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::null(),
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()).0),
                    )
                    .cast(),
                    string_view::of(c"prototype"),
                )
                .cast();
            }
        }
        push(out, cg.declare(value, type_, string_view::of(c"o")));
        receiver = last_declared(ctx);
    }
    let mut getter = false;
    let hook = hook_value(ctx, cg, name, getter.p());
    let key = member(t, ast_builder::id(t, string_view::of(c"Symbol")).cast(), name).cast::<Expression>();
    // Function.prototype[Symbol.hasInstance] is not writable, and a getter
    // needs a descriptor: both use Object.defineProperty.
    if getter || eq(name, string_view::of(c"hasInstance")) || r.chance(SYMBOL_HOOK_DEFINE_CHANCE.p().call()) {
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            descriptor = vector::from_initializer_list(initializer_list::of(&[
                prop(t, if getter { string_view::of(c"get") } else { string_view::of(c"value") }, hook).cast(),
                prop(t, string_view::of(c"configurable"), bool_(t, true).cast()).cast()
            ]))
        );
        push(
            out,
            try_(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.stmt(
                        call_method(
                            t,
                            ast_builder::id(t, string_view::of(c"Object")).cast(),
                            string_view::of(c"defineProperty"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    ast_builder::id(t, receiver).cast(),
                                    key,
                                    object(t, Ptr::to(&mut rt::scoped(vector::new_move(descriptor.p())).0)).cast(),
                                ])))
                                .0,
                            ),
                        )
                        .cast(),
                    )])))
                    .0,
                ),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                Ptr::null(),
            )
            .cast(),
        );
    } else {
        push(
            out,
            try_(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.stmt(
                        assign(t, index(t, ast_builder::id(t, receiver).cast(), key).cast(), hook, AssignOp::Assign)
                            .cast(),
                    )])))
                    .0,
                ),
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                Ptr::null(),
            )
            .cast(),
        );
    }
    if r.chance(SYMBOL_HOOK_USE_CHANCE.p().call()) {
        let use_ = hook_use(ctx, cg, name, receiver);
        if !use_.is_null() {
            push(out, use_);
        }
    }
    true
}

pub unsafe fn gen_symbol_hook_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_symbol_hook(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static GEN_SYMBOL_HOOK_TYPES: rt::Const<[JsType; 5]> =
    rt::Const::new([js_type::OBJECT, js_type::ARRAY, js_type::REGEXP, js_type::FUNCTION, js_type::CLASS]);

pub static ITERATOR_CHAIN_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_max_steps() {
    ITERATOR_CHAIN_MAX_STEPS.p().construct(
        string_view::of(c"generators.IteratorChain.max_steps"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"most lazy helper calls between the source and the end"),
    );
}

pub static ITERATOR_CHAIN_ZIP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_zip_chance() {
    ITERATOR_CHAIN_ZIP_CHANCE.p().construct(
        string_view::of(c"generators.IteratorChain.zip_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that the source is Iterator.zip or Iterator.zipKeyed"),
    );
}

pub static ITERATOR_CHAIN_OPTIONS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_options_chance() {
    ITERATOR_CHAIN_OPTIONS_CHANCE.p().construct(
        string_view::of(c"generators.IteratorChain.options_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a zip call gets an options object"),
    );
}

pub static ITERATOR_CHAIN_MAX_ZIPPED: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_max_zipped() {
    ITERATOR_CHAIN_MAX_ZIPPED.p().construct(
        string_view::of(c"generators.IteratorChain.max_zipped"),
        3.0,
        1.0,
        8.0,
        string_view::of(c"most iterables that a zip call combines"),
    );
}

pub static ITERATOR_CHAIN_MAX_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_max_count() {
    ITERATOR_CHAIN_MAX_COUNT.p().construct(
        string_view::of(c"generators.IteratorChain.max_count"),
        5.0,
        0.0,
        1e03,
        string_view::of(c"largest count passed to take and drop"),
    );
}

/// A callback for an iterator helper: an arrow with a generated expression,
/// or a function with a generated body.
pub unsafe fn helper_callback(ctx: Ptr<GenContext>, params: i32, returns_iterable: bool) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = self::t(ctx);
    rt::object!(GenContext, nested = ctx.nested(true, true, false, false));
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..params {
        names.push_back_move(ctx.builder.fresh_name(string_view::of(c"x")));
        nested.declare(*names.back_mut(), js_type::UNKNOWN, false);
    }
    let mut inner = CodeGen::new(nested);
    let result: Ptr<Expression> =
        if returns_iterable { any_iterable(inner.p()) } else { inner.value(js_type::UNKNOWN, 1) };
    if r.coin() {
        return arrow_expr(t, Ptr::to(&mut rt::scoped(vector::new_copy(names.p())).0), result, false).cast();
    }
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(nested, r.small_count(SYMBOL_HOOK_MAX_STATEMENTS.p().as_int(), 0.5))
    );
    body.push_back_move(return_(t, result).cast());
    arrow(
        t,
        Ptr::to(&mut rt::scoped(vector::new_copy(names.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        false,
    )
    .cast()
}

/// Fuzzilli's IteratorZipGenerator and IteratorZipKeyedGenerator
/// (CodeGenerators.swift:2199, :2232) and the typed Iterator helpers of
/// JavaScriptEnvironment.swift. The source is Iterator.from of any iterable,
/// or Iterator.zip or Iterator.zipKeyed with options. Lazy helpers follow
/// (map, filter, take, drop and flatMap). A consumer ends the chain (toArray,
/// reduce, some, every, find, forEach or a spread).
pub unsafe fn gen_iterator_chain(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let t = self::t(ctx);
    let mut chain: Ptr<Expression> = if r.chance(ITERATOR_CHAIN_ZIP_CHANCE.p().call()) {
        let n: i32 = 1i32.wrapping_add(r.index(ITERATOR_CHAIN_MAX_ZIPPED.p().as_int() as usize) as i32);
        let keyed = r.coin();
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            iterables = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, props = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
        for _ in 0..n {
            if keyed {
                props.push_back_move(prop(t, ctx.builder.fresh_name(string_view::of(c"k")), any_iterable(cg)).cast());
            } else {
                iterables.push_back_move(any_iterable(cg));
            }
        }
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            args = {
                rt::temp!(t_3, vector<Ptr<Node>, allocator<Ptr<Node>>>);
                rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
                vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(&[if keyed {
                    *t_3.p().m() = vector::new_move(props.p());
                    object(t, t_3.live()).cast()
                } else {
                    *t_2.p().m() = vector::new_move(iterables.p());
                    array(t, t_2.live()).cast()
                }]))
            }
        );
        if r.chance(ITERATOR_CHAIN_OPTIONS_CHANCE.p().call()) {
            rt::scoped!(
                vector<Ptr<Node>, allocator<Ptr<Node>>>,
                options = vector::from_initializer_list(initializer_list::of(&[prop(
                    t,
                    string_view::of(c"mode"),
                    str_(
                        t,
                        string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                            c"shortest".p(),
                            c"longest".p(),
                            c"strict".p()
                        ])))
                    )
                    .cast()
                )
                .cast()]))
            );
            if r.coin() {
                options.push_back_move(
                    prop(
                        t,
                        string_view::of(c"padding"),
                        if keyed { cg.object_literal(1) } else { cg.array_literal(1) },
                    )
                    .cast(),
                );
            }
            args.push_back_move(object(t, Ptr::to(&mut rt::scoped(vector::new_move(options.p())).0)).cast());
        }
        call_method(
            t,
            id(t, string_view::of(c"Iterator")).cast(),
            if keyed { string_view::of(c"zipKeyed") } else { string_view::of(c"zip") },
            Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
        )
        .cast()
    } else {
        call_method(
            t,
            id(t, string_view::of(c"Iterator")).cast(),
            string_view::of(c"from"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[any_iterable(cg)]))).0),
        )
        .cast()
    };
    let steps = r.small_count(ITERATOR_CHAIN_MAX_STEPS.p().as_int(), 0.5);
    for _ in 0..steps {
        match r.index(5) {
            0 => {
                chain = call_method(
                    t,
                    chain,
                    string_view::of(c"map"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[helper_callback(
                            ctx, 2, false,
                        )])))
                        .0,
                    ),
                )
                .cast();
            }
            1 => {
                chain = call_method(
                    t,
                    chain,
                    string_view::of(c"filter"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[helper_callback(
                            ctx, 2, false,
                        )])))
                        .0,
                    ),
                )
                .cast();
            }
            2 => {
                chain = call_method(
                    t,
                    chain,
                    string_view::of(c"flatMap"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[helper_callback(
                            ctx, 1, /* iterable= */ true,
                        )])))
                        .0,
                    ),
                )
                .cast();
            }
            _ => {
                chain = call_method(
                    t,
                    chain,
                    if r.coin() { string_view::of(c"take") } else { string_view::of(c"drop") },
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[num(
                            t,
                            r.range(0, ITERATOR_CHAIN_MAX_COUNT.p().as_int() as isize) as f64,
                        )
                        .cast()])))
                        .0,
                    ),
                )
                .cast();
            }
        }
    }
    match r.index(6) {
        0 => {
            chain = call_method(
                t,
                chain,
                string_view::of(c"reduce"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        helper_callback(ctx, 2, false),
                        cg.value(js_type::UNKNOWN, 0),
                    ])))
                    .0,
                ),
            )
            .cast();
        }
        1 => {
            chain = call_method(
                t,
                chain,
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"some".p(),
                    c"every".p(),
                    c"find".p(),
                ]))),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[helper_callback(
                        ctx, 1, false,
                    )])))
                    .0,
                ),
            )
            .cast();
        }
        2 => {
            chain = call_method(
                t,
                chain,
                string_view::of(c"forEach"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[helper_callback(
                        ctx, 1, false,
                    )])))
                    .0,
                ),
            )
            .cast();
        }
        3 => {
            chain = array(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[spread(t, chain).cast()]))).0,
                ),
            )
            .cast();
        }
        _ => {
            chain = call_method(
                t,
                chain,
                string_view::of(c"toArray"),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast();
        }
    }
    // Iterator.zip with mode "strict" throws for iterables of other lengths,
    // and the callbacks can throw.
    cg.declare_maybe_guarded(out, chain, js_type::ARRAY, string_view::of(c"r"), 1.0);
    true
}

pub unsafe fn gen_iterator_chain_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_iterator_chain(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

pub static ANY_ITERABLE_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_any_iterable_variable_chance() {
    ANY_ITERABLE_VARIABLE_CHANCE.p().construct(
        string_view::of(c"codegen.any_iterable.variable_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an iterable is a visible variable of an iterable type"),
    );
}

pub static ANY_ITERABLE_MAX_PAIRS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_any_iterable_max_pairs() {
    ANY_ITERABLE_MAX_PAIRS.p().construct(
        string_view::of(c"codegen.any_iterable.max_pairs"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most entries of a new Map"),
    );
}

/// An expression that evaluates to an iterable of any kind. It can be a
/// visible array, string, Map, Set or typed array, or a string literal. It
/// can also be a new Map or Set, an iterator of an array, or a generator
/// object. Spreads and `yield*` use it.
pub unsafe fn any_iterable(cg: Ptr<CodeGen>) -> Ptr<Expression> {
    let r = cg.rng();
    let t = cg.tree();
    if r.chance(ANY_ITERABLE_VARIABLE_CHANCE.p().call()) {
        let id = cg.variable(
            *ANY_ITERABLE_TYPES
                .p()
                .cast::<JsType>()
                .add(r.index(rt::len(ANY_ITERABLE_TYPES.p()) / size_of::<JsType>())),
        );
        if !id.is_null() {
            return id.cast();
        }
    }
    match r.index(7) {
        0 => cg.string(),
        1 => make(
            t,
            ast_builder::id(t, string_view::of(c"Set")).cast(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.array_literal(1)]))).0),
        )
        .cast(),
        2 => {
            rt::scoped!(
                vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                pairs = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
            );
            let n = r.small_count(ANY_ITERABLE_MAX_PAIRS.p().as_int(), 0.5);
            for _ in 0..n {
                pairs.push_back_move(
                    array(
                        t,
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                cg.value(js_type::UNKNOWN, 1),
                                cg.value(js_type::UNKNOWN, 1),
                            ])))
                            .0,
                        ),
                    )
                    .cast(),
                );
            }
            make(
                t,
                ast_builder::id(t, string_view::of(c"Map")).cast(),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[array(
                        t,
                        Ptr::to(&mut rt::scoped(vector::new_move(pairs.p())).0),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast()
        }
        3 => {
            let mut base = cg.variable(js_type::ARRAY).cast::<Expression>();
            if base.is_null() {
                base = cg.array_literal(1);
            }
            call_method(
                t,
                base,
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"keys".p(),
                    c"values".p(),
                    c"entries".p(),
                ]))),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast()
        }
        4 => {
            // A generator object of a new generator function.
            let fn_ = function(
                t,
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        cg.stmt(yield_(t, cg.value(js_type::UNKNOWN, 1), false).cast()),
                        cg.stmt(yield_(t, cg.array_literal(1), true).cast()),
                    ])))
                    .0,
                ),
                false,
                true,
            );
            call(
                t,
                fn_.cast(),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
            )
            .cast()
        }
        5 => make(
            t,
            ast_builder::id(
                t,
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"Uint8Array".p(),
                    c"Float64Array".p(),
                    c"Int16Array".p(),
                ]))),
            )
            .cast(),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.array_literal(1)]))).0),
        )
        .cast(),
        _ => cg.array_literal(1),
    }
}

pub static ANY_ITERABLE_TYPES: rt::Const<[JsType; 5]> =
    rt::Const::new([js_type::ARRAY, js_type::STRING, js_type::MAP, js_type::SET, js_type::TYPED_ARRAY]);

/// Generators for program shapes that Fuzzilli makes and the other generators
/// do not make. They make imitations of values, literal factories, number
/// chains, control flow shapes, well-known symbol hooks and iterator chains.
pub unsafe fn shapes_generators(ret: Ptr<vector<ShapesGenerator, allocator<ShapesGenerator>>>) {
    *ret.m() = vector::from_initializer_list(initializer_list::of(&[
        ShapesGenerator {
            name: c"Imitation".p(),
            description:
                c"a stand-in for a value: valueOf/toPrimitive hook, proxy, subclass instance or __proto__ literal".p(),
            weight: 1.5,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_imitation_plain),
        },
        ShapesGenerator {
            name: c"LiteralFactory".p(),
            description: c"function mk(a) { ...; return {x: a}; } called 5-10 times in a loop".p(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_literal_factory_plain),
        },
        ShapesGenerator {
            name: c"NumberChain".p(),
            description: c"3-7 dependent let statements with arithmetic, bitwise, shift and Math operations".p(),
            weight: 2.0,
            requirements: GenRequirement::NoRequirement as u32,
            fn_: Some(gen_number_chain_plain),
        },
        ShapesGenerator {
            name: c"TryFinally".p(),
            description: c"try { try {...} finally {...} } catch {}: a catch-less try/finally in a guard".p(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_try_finally_plain),
        },
        ShapesGenerator {
            name: c"ComplexForLoop".p(),
            description: c"for (let i = 0, j = n; ; i++, j--) with several variables or an empty part".p(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_complex_for_loop_plain),
        },
        ShapesGenerator {
            name: c"LabeledLoops".p(),
            description: c"L1: for (...) { L2: while (...) { if (c) continue L1; } } and break L from nested blocks"
                .p(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_labeled_loops_plain),
        },
        ShapesGenerator {
            name: c"SymbolHook".p(),
            description: c"o[Symbol.split] = function(s, l) {...} for the 15 well-known symbols, then a use".p(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_symbol_hook_plain),
        },
        ShapesGenerator {
            name: c"IteratorChain".p(),
            description: c"Iterator.from(x).map(f).take(n).toArray(), Iterator.zip([a, b], {mode})".p(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_iterator_chain_plain),
        },
    ]));
}
