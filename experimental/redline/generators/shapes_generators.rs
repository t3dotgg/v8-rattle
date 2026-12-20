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
use crate::experimental::redline::core_::builder::{Builder, JsType, Variable};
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
use crate::lib::algorithm::find_wrap_iter_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorStatement, vector};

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
    pub fn_: Option<
        unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
    >,
}

pub unsafe fn t(ctx: *mut GenContext) -> *mut Tree { GenContext::tree(ctx) }

pub unsafe fn push(out: *mut vector<*mut Statement, allocator<*mut Statement>>, s: *mut Statement) -> *mut Statement {
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(out, s);
    s
}

/// The name that the last cg.Declare() or ctx.Declare() registered.
pub unsafe fn last_declared(ctx: *mut GenContext) -> string_view {
    (*vector::<Variable, allocator<Variable>>::front_mut(&raw mut (*ctx).visible)).name
}

/// The type guess of the visible variable `name`.
pub unsafe fn type_of(ctx: *mut GenContext, name: string_view) -> JsType {
    for v in rt::each(
        vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
        vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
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
pub unsafe fn plain_name(cg: *mut CodeGen) -> string_view {
    let name = CodeGen::property_name(cg);
    if eq(name, string_view::of(c"__proto__")) || !is_identifier_name(name) { string_view::of(c"x") } else { name }
}

// --- Imitation -----------------------------------------------------------

pub static IMITATION_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_max_statements() {
    Tunable::construct(
        IMITATION_MAX_STATEMENTS.p(),
        string_view::of(c"generators.Imitation.max_statements"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements in the body of an imitation hook or class"),
    );
}

pub static IMITATION_TO_PRIMITIVE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_to_primitive_chance() {
    Tunable::construct(
        IMITATION_TO_PRIMITIVE_CHANCE.p(),
        string_view::of(c"generators.Imitation.to_primitive_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a primitive imitation uses Symbol.toPrimitive instead of valueOf"),
    );
}

pub static IMITATION_SUBCLASS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_subclass_chance() {
    Tunable::construct(IMITATION_SUBCLASS_CHANCE.p(), string_view::of(c"generators.Imitation.subclass_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that an object imitation is an instance of a class that extends the constructor of the original"));
}

pub static IMITATION_CLASS_EXPRESSION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_class_expression_chance() {
    Tunable::construct(
        IMITATION_CLASS_EXPRESSION_CHANCE.p(),
        string_view::of(c"generators.Imitation.class_expression_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the subclass is a class expression"),
    );
}

pub static IMITATION_MAX_MEMBERS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_max_members() {
    Tunable::construct(
        IMITATION_MAX_MEMBERS.p(),
        string_view::of(c"generators.Imitation.max_members"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most members of the subclass or properties of the literal beside __proto__"),
    );
}

pub static IMITATION_TRAP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_imitation_trap_chance() {
    Tunable::construct(
        IMITATION_TRAP_CHANCE.p(),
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
    Tunable::construct(
        IMITATION_USE_CHANCE.p(),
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

pub unsafe fn kind_of(type_: JsType, r: *mut Random) -> ImitationKind {
    match type_ {
        JsType::Number | JsType::String | JsType::Boolean | JsType::BigInt | JsType::Symbol | JsType::Nullish => {
            ImitationKind::Primitive
        }
        JsType::Function | JsType::Class => ImitationKind::Function,
        JsType::Unknown => Random::pick_initializer_list::<ImitationKind>(
            r,
            initializer_list::of(&[ImitationKind::Primitive, ImitationKind::Function, ImitationKind::Object]),
        ),
        _ => ImitationKind::Object,
    }
}

/// `{valueOf() {...; return v;}}` or `{[Symbol.toPrimitive](hint) {...}}`.
pub unsafe fn primitive_imitation(ctx: *mut GenContext, orig: string_view) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(GenContext, nested = method_context(ctx));
    let to_primitive = Random::chance(r, Tunable::call(IMITATION_TO_PRIMITIVE_CHANCE.p()));
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    if to_primitive {
        vector::<string_view, allocator<string_view>>::push_back_move(
            &raw mut params,
            Builder::fresh_name((*ctx).builder, string_view::of(c"hint")),
        );
        GenContext::declare(
            nested,
            *vector::<string_view, allocator<string_view>>::back_mut(&raw mut params),
            JsType::String,
            false,
        );
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(IMITATION_MAX_STATEMENTS.p()), 0.5)
        )
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        return_(t, id(t, orig) as *mut Expression) as *mut Statement,
    );
    let fn_ = function(
        t,
        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_copy(&raw const params)).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        false,
        false,
    );
    if !to_primitive {
        return object(
            t,
            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
                method(t, string_view::of(c"valueOf"), fn_) as *mut Node,
            ])))
            .0,
        ) as *mut Expression;
    }
    let hook = prop_expression(
        t,
        member(t, id(t, string_view::of(c"Symbol")) as *mut Expression, string_view::of(c"toPrimitive"))
            as *mut Expression,
        fn_ as *mut Expression,
        true,
    );
    (*hook).method = true;
    object(
        t,
        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
            hook as *mut Node,
        ])))
        .0,
    ) as *mut Expression
}

/// A handler trap that runs generated code and then forwards to Reflect.
pub unsafe fn forwarding_trap(ctx: *mut GenContext) -> *mut Property {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let trap = (FORWARDING_TRAP_TRAPS.p() as *const ForwardingTrapTrap)
        .add(Random::index(r, rt::len(FORWARDING_TRAP_TRAPS.p())));
    rt::object!(GenContext, nested = method_context(ctx));
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    let mut i: i32 = 0;
    while i < (*trap).params {
        vector::<string_view, allocator<string_view>>::push_back_move(
            &raw mut params,
            Builder::fresh_name(
                (*ctx).builder,
                if i == 0 { string_view::of(c"target") } else { string_view::of(c"a") },
            ),
        );
        GenContext::declare(
            nested,
            *vector::<string_view, allocator<string_view>>::back_mut(&raw mut params),
            if i == 0 { JsType::Function } else { JsType::Unknown },
            false,
        );
        i += 1;
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(IMITATION_MAX_STATEMENTS.p()), 0.5)
        )
    );
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    vector::<*mut Expression, allocator<*mut Expression>>::reserve(
        &raw mut args,
        vector::<string_view, allocator<string_view>>::size(&raw const params),
    );
    for p in rt::values(
        vector::<string_view, allocator<string_view>>::begin_mut(&raw mut params).__i,
        vector::<string_view, allocator<string_view>>::end_mut(&raw mut params).__i,
    ) {
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
            &raw mut args,
            id(t, p) as *mut Expression,
        );
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        return_(
            t,
            call_method(
                t,
                id(t, string_view::of(c"Reflect")) as *mut Expression,
                string_view::from_s((*trap).name),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
            ) as *mut Expression,
        ) as *mut Statement,
    );
    method(
        t,
        string_view::from_s((*trap).name),
        function(
            t,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_copy(&raw const params)).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            false,
            false,
        ),
    )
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
pub unsafe fn subclass_members(
    ret: *mut vector<*mut Node, allocator<*mut Node>>,
    ctx: *mut GenContext,
    cg: *mut CodeGen,
) {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    *ret = vector::<*mut Node, allocator<*mut Node>>::new();
    let _members = rt::guard(ret);
    let n = Random::small_count(r, Tunable::as_int(IMITATION_MAX_MEMBERS.p()), 0.5);
    for _ in 0..n {
        let mut name = plain_name(cg);
        if eq(name, string_view::of(c"constructor")) {
            // A class element with this name is the constructor or an error.
            name = string_view::of(c"x");
        }
        rt::object!(GenContext, nested = method_context(ctx));
        (*nested).syntax.strict = true;
        (*nested).syntax.has_super_class = true;
        let mut inner = CodeGen::new(nested);
        match Random::index(r, 3) {
            0 => {
                rt::object!(GenContext, field = field_context(ctx));
                let mut fcg = CodeGen::new(field);
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    ret,
                    class_field(t, name, CodeGen::value(&raw mut fcg, JsType::Unknown, 1), false) as *mut Node,
                );
            }
            1 => {
                rt::object!(
                    vector<*mut Statement, allocator<*mut Statement>>,
                    body = CodeGen::body(
                        &raw mut inner,
                        nested,
                        Random::small_count(r, Tunable::as_int(IMITATION_MAX_STATEMENTS.p()), 0.5)
                    )
                );
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    body,
                    return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
                );
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    ret,
                    class_method(
                        t,
                        name,
                        function(
                            t,
                            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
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
                    vector<*mut Expression, allocator<*mut Expression>>,
                    params = CodeGen::parameters(
                        cg,
                        nested,
                        1,
                        string_view::of(c"a"),
                        std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
                        std::ptr::null_mut::<vector<JsType, allocator<JsType>>>()
                    )
                );
                rt::object!(
                    vector<*mut Statement, allocator<*mut Statement>>,
                    body = CodeGen::body(
                        &raw mut inner,
                        nested,
                        Random::small_count(r, Tunable::as_int(IMITATION_MAX_STATEMENTS.p()), 0.5)
                    )
                );
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    body,
                    return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement,
                );
                let fn_ = function(
                    t,
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
                    false,
                    false,
                );
                vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
                    &raw mut (*fn_).base_function_data.params,
                    params,
                );
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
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
pub unsafe fn gen_imitation(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let id = CodeGen::variable(cg, JsType::Unknown);
    let orig: string_view = if !id.is_null() {
        (*id).name
    } else {
        // Missing data is normal: imitate a new value.
        let value = CodeGen::value(cg, JsType::Unknown, 0);
        push(out, CodeGen::declare(cg, value, Builder::guess_type(value), string_view::of(c"v")));
        last_declared(ctx)
    };
    let type_ = type_of(ctx, orig);
    match kind_of(type_, r) {
        ImitationKind::Primitive => {
            push(out, CodeGen::declare(cg, primitive_imitation(ctx, orig), JsType::Object, string_view::of(c"w")));
        }
        ImitationKind::Function => {
            rt::scoped!(
                vector<*mut Node, allocator<*mut Node>>,
                handler = vector::<*mut Node, allocator<*mut Node>>::new()
            );
            if Random::chance(r, Tunable::call(IMITATION_TRAP_CHANCE.p())) {
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut handler,
                    forwarding_trap(ctx) as *mut Node,
                );
            }
            let proxy = make(
                t,
                ast_builder::id(t, string_view::of(c"Proxy")) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[
                        ast_builder::id(t, orig) as *mut Expression,
                        object(
                            t,
                            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_copy(&raw const handler)).0,
                        ) as *mut Expression,
                    ]),
                ))
                .0,
            ) as *mut Expression;
            // A proxy of a primitive throws, and the type of a variable is a guess.
            CodeGen::declare_maybe_guarded(
                cg,
                out,
                proxy,
                JsType::Function,
                string_view::of(c"w"),
                if matches!(type_, JsType::Unknown) { 1.0 } else { 0.0 },
            );
        }
        ImitationKind::Object => {
            if Random::chance(r, Tunable::call(IMITATION_SUBCLASS_CHANCE.p())) {
                // class extends orig.constructor {...}, then new. The constructor can
                // be missing or reject the arguments, so both steps are guarded.
                let super_class =
                    member(t, ast_builder::id(t, orig) as *mut Expression, string_view::of(c"constructor"))
                        as *mut Expression;
                rt::object!(vector<*mut Node, allocator<*mut Node>>, members = subclass_members(ctx, cg));
                let cls: *mut Expression = if Random::chance(r, Tunable::call(IMITATION_CLASS_EXPRESSION_CHANCE.p())) {
                    class(
                        t,
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        super_class,
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(members)).0,
                    ) as *mut Expression
                } else {
                    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"C"));
                    rt::scoped!(
                        vector<*mut Statement, allocator<*mut Statement>>,
                        guarded = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                            initializer_list::of(&[class_decl(
                                t,
                                name,
                                super_class,
                                &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(members)).0
                            ) as *mut Statement])
                        )
                    );
                    let holder = Builder::fresh_name((*ctx).builder, string_view::of(c"C"));
                    push(out, let_(t, holder, std::ptr::null_mut::<Expression>()) as *mut Statement);
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                        &raw mut guarded,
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
                            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(
                                &raw mut guarded,
                            ))
                            .0,
                            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                        ) as *mut Statement,
                    );
                    GenContext::declare(ctx, holder, JsType::Class, false);
                    ast_builder::id(t, holder) as *mut Expression
                };
                {
                    rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                    CodeGen::declare_maybe_guarded(
                        cg,
                        out,
                        make(t, cls, {
                            CodeGen::arguments_i32(t_2.p(), cg, 0, 2);
                            t_2.live()
                        }) as *mut Expression,
                        JsType::Object,
                        string_view::of(c"w"),
                        1.0,
                    );
                }
            } else {
                rt::scoped!(
                    vector<*mut Node, allocator<*mut Node>>,
                    properties =
                        vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
                            prop(t, string_view::of(c"__proto__"), ast_builder::id(t, orig) as *mut Expression)
                                as *mut Node
                        ]))
                );
                let n = Random::small_count(r, Tunable::as_int(IMITATION_MAX_MEMBERS.p()), 0.5);
                for _ in 0..n {
                    vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                        &raw mut properties,
                        prop(t, plain_name(cg), CodeGen::value(cg, JsType::Unknown, 1)) as *mut Node,
                    );
                }
                push(
                    out,
                    CodeGen::declare(
                        cg,
                        object(
                            t,
                            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut properties)).0,
                        ) as *mut Expression,
                        JsType::Object,
                        string_view::of(c"w"),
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
            1 => template(
                t,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::of(&[
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    ]),
                ))
                .0,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[w]),
                ))
                .0,
            ) as *mut Expression,
            2 => CodeGen::property(cg, w),
            _ => binary(t, CodeGen::random_comparison_op(r), w, ast_builder::id(t, orig) as *mut Expression)
                as *mut Expression,
        };
        CodeGen::declare_maybe_guarded(cg, out, use_, JsType::Unknown, string_view::of(c"v"), 1.0);
    }
    true
}

// --- LiteralFactory ------------------------------------------------------

pub static LITERAL_FACTORY_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_params() {
    Tunable::construct(
        LITERAL_FACTORY_MAX_PARAMS.p(),
        string_view::of(c"generators.LiteralFactory.max_params"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"most parameters of the factory function"),
    );
}

pub static LITERAL_FACTORY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_statements() {
    Tunable::construct(
        LITERAL_FACTORY_MAX_STATEMENTS.p(),
        string_view::of(c"generators.LiteralFactory.max_statements"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements before the returned literal"),
    );
}

pub static LITERAL_FACTORY_MIN_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_min_calls() {
    Tunable::construct(
        LITERAL_FACTORY_MIN_CALLS.p(),
        string_view::of(c"generators.LiteralFactory.min_calls"),
        5.0,
        1.0,
        1e02,
        string_view::of(c"fewest calls of the factory"),
    );
}

pub static LITERAL_FACTORY_MAX_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_calls() {
    Tunable::construct(
        LITERAL_FACTORY_MAX_CALLS.p(),
        string_view::of(c"generators.LiteralFactory.max_calls"),
        1e01,
        1.0,
        1e02,
        string_view::of(c"most calls of the factory"),
    );
}

pub static LITERAL_FACTORY_ARRAY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_array_chance() {
    Tunable::construct(
        LITERAL_FACTORY_ARRAY_CHANCE.p(),
        string_view::of(c"generators.LiteralFactory.array_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that the factory returns an array literal instead of an object literal"),
    );
}

pub static LITERAL_FACTORY_PARAM_VALUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_param_value_chance() {
    Tunable::construct(
        LITERAL_FACTORY_PARAM_VALUE_CHANCE.p(),
        string_view::of(c"generators.LiteralFactory.param_value_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that a value of the literal is a parameter"),
    );
}

pub static LITERAL_FACTORY_MAX_FIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_max_fields() {
    Tunable::construct(
        LITERAL_FACTORY_MAX_FIELDS.p(),
        string_view::of(c"generators.LiteralFactory.max_fields"),
        5.0,
        1.0,
        32.0,
        string_view::of(c"most fields or elements of the returned literal"),
    );
}

pub static LITERAL_FACTORY_COLLECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_literal_factory_collect_chance() {
    Tunable::construct(
        LITERAL_FACTORY_COLLECT_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"mk"));
    rt::object!(nested = GenContext::nested(ctx, true, false, false, false));
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    let np = Random::range(r, 0, Tunable::as_int(LITERAL_FACTORY_MAX_PARAMS.p()) as isize) as i32;
    for _ in 0..np {
        vector::<string_view, allocator<string_view>>::push_back_move(
            &raw mut params,
            Builder::fresh_name((*ctx).builder, string_view::of(c"a")),
        );
        GenContext::declare(
            nested,
            *vector::<string_view, allocator<string_view>>::back_mut(&raw mut params),
            JsType::Unknown,
            false,
        );
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(LITERAL_FACTORY_MAX_STATEMENTS.p()), 0.5)
        )
    );
    // The values of the literal: mostly the parameters, so that each call
    // makes the same shape with other values.
    let value = {
        let params = &raw mut params;
        let inner = &raw mut inner;
        move || -> *mut Expression {
            if !vector::<string_view, allocator<string_view>>::empty(params)
                && Random::chance(r, Tunable::call(LITERAL_FACTORY_PARAM_VALUE_CHANCE.p()))
            {
                return id(t, *Random::pick_mut::<string_view>(r, params)) as *mut Expression;
            }
            CodeGen::value(inner, JsType::Unknown, 1)
        }
    };
    let fields: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(LITERAL_FACTORY_MAX_FIELDS.p()).wrapping_sub(1), 0.5));
    let literal: *mut Expression = if Random::chance(r, Tunable::call(LITERAL_FACTORY_ARRAY_CHANCE.p())) {
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            elements = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        for _ in 0..fields {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(&raw mut elements, value());
        }
        array(t, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut elements)).0)
            as *mut Expression
    } else {
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            properties = vector::<*mut Node, allocator<*mut Node>>::new()
        );
        rt::scoped!(vector<string_view, allocator<string_view>>, used = vector::<string_view, allocator<string_view>>::new());
        for _ in 0..fields {
            let key = plain_name(cg);
            if !eq_wrap_iter::<string_view>(
                find_wrap_iter_3::<*mut string_view, string_view>(
                    vector::<string_view, allocator<string_view>>::begin_mut(&raw mut used),
                    vector::<string_view, allocator<string_view>>::end_mut(&raw mut used),
                    &raw const key,
                ),
                vector::<string_view, allocator<string_view>>::end_mut(&raw mut used),
            ) {
                continue;
            }
            vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut used, key);
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut properties,
                prop(t, key, value()) as *mut Node,
            );
        }
        object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut properties)).0)
            as *mut Expression
    };
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(body, return_(t, literal) as *mut Statement);
    push(
        out,
        function_decl(
            t,
            name,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_copy(&raw const params)).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, name, JsType::Function, false);
    // The calls: a loop whose counter and the visible values are the
    // arguments.
    let min_calls = Tunable::as_int(LITERAL_FACTORY_MIN_CALLS.p());
    let calls =
        Random::range(r, min_calls as isize, min_calls.max(Tunable::as_int(LITERAL_FACTORY_MAX_CALLS.p())) as isize)
            as i32;
    let counter = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
    rt::object!(loop_ = GenContext::inner(ctx, true, false));
    GenContext::declare(loop_, counter, JsType::Number, /* is_constant= */ true);
    let mut lcg = CodeGen::new(loop_);
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    for _ in 0..np {
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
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
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
    ) as *mut Expression;
    let loop_body: *mut Statement;
    if Random::chance(r, Tunable::call(LITERAL_FACTORY_COLLECT_CHANCE.p())) {
        let results = Builder::fresh_name((*ctx).builder, string_view::of(c"objs"));
        push(
            out,
            const_(
                t,
                results,
                array(t, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0)
                    as *mut Expression,
            ) as *mut Statement,
        );
        loop_body = CodeGen::stmt(
            &raw mut lcg,
            call_method(
                t,
                id(t, results) as *mut Expression,
                string_view::of(c"push"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[call]),
                ))
                .0,
            ) as *mut Expression,
        );
        GenContext::declare(ctx, results, JsType::Array, true);
    } else {
        loop_body = CodeGen::stmt(&raw mut lcg, call);
    }
    push(
        out,
        counted_loop(
            t,
            counter,
            num(t, calls as f64) as *mut Expression,
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[loop_body]),
                ))
                .0,
            ) as *mut Statement,
        ) as *mut Statement,
    );
    true
}

// --- NumberChain ---------------------------------------------------------

pub static NUMBER_CHAIN_MIN_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_min_steps() {
    Tunable::construct(
        NUMBER_CHAIN_MIN_STEPS.p(),
        string_view::of(c"generators.NumberChain.min_steps"),
        3.0,
        1.0,
        32.0,
        string_view::of(c"fewest dependent computations"),
    );
}

pub static NUMBER_CHAIN_MAX_STEPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_max_steps() {
    Tunable::construct(
        NUMBER_CHAIN_MAX_STEPS.p(),
        string_view::of(c"generators.NumberChain.max_steps"),
        7.0,
        1.0,
        32.0,
        string_view::of(c"most dependent computations"),
    );
}

pub static NUMBER_CHAIN_MAX_VARIABLES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_max_variables() {
    Tunable::construct(
        NUMBER_CHAIN_MAX_VARIABLES.p(),
        string_view::of(c"generators.NumberChain.max_variables"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"most visible variables taken as inputs"),
    );
}

pub static NUMBER_CHAIN_UNKNOWN_INPUT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_unknown_input_chance() {
    Tunable::construct(
        NUMBER_CHAIN_UNKNOWN_INPUT_CHANCE.p(),
        string_view::of(c"generators.NumberChain.unknown_input_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an input variable can have any type, not only the number type"),
    );
}

pub static NUMBER_CHAIN_SPECIAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_special_chance() {
    Tunable::construct(
        NUMBER_CHAIN_SPECIAL_CHANCE.p(),
        string_view::of(c"generators.NumberChain.special_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a literal operand is -0, NaN or an infinity"),
    );
}

pub static NUMBER_CHAIN_LITERAL_OPERAND_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_literal_operand_chance() {
    Tunable::construct(
        NUMBER_CHAIN_LITERAL_OPERAND_CHANCE.p(),
        string_view::of(c"generators.NumberChain.literal_operand_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that an operand is a new literal instead of an earlier value of the chain"),
    );
}

pub static NUMBER_CHAIN_LOGICAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_logical_chance() {
    Tunable::construct(
        NUMBER_CHAIN_LOGICAL_CHANCE.p(),
        string_view::of(c"generators.NumberChain.logical_chance"),
        0.05,
        0.0,
        1.0,
        string_view::of(c"probability that a binary step uses &&, || or ??"),
    );
}

pub static NUMBER_CHAIN_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_update_chance() {
    Tunable::construct(
        NUMBER_CHAIN_UPDATE_CHANCE.p(),
        string_view::of(c"generators.NumberChain.update_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a unary step is ++ or -- on an earlier step"),
    );
}

pub static NUMBER_CHAIN_FUNCTION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_function_chance() {
    Tunable::construct(NUMBER_CHAIN_FUNCTION_CHANCE.p(), string_view::of(c"generators.NumberChain.function_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability that the chain is the body of a function whose parameters are inputs, warmed up and optimized"));
}

pub static NUMBER_CHAIN_WARMUP_CALLS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_number_chain_warmup_calls() {
    Tunable::construct(
        NUMBER_CHAIN_WARMUP_CALLS.p(),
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
            1 => return id(t, string_view::of(c"NaN")) as *mut Expression,
            2 => return id(t, string_view::of(c"Infinity")) as *mut Expression,
            _ => {
                return unary(t, UnaryOp::Minus, id(t, string_view::of(c"Infinity")) as *mut Expression)
                    as *mut Expression;
            }
        }
    }
    if Random::coin(r) { CodeGen::integer(cg) } else { CodeGen::number(cg) }
}

/// Fuzzilli's NumberComputationGenerator (CodeGenerators.swift:3349). It
/// makes 3-7 dependent `let` statements. Each one applies an operator or a
/// Math function to the inputs and to the earlier results.
pub unsafe fn gen_number_chain(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let in_function = Random::chance(r, Tunable::call(NUMBER_CHAIN_FUNCTION_CHANCE.p()));
    rt::object!(fctx = GenContext::nested(ctx, true, false, false, false));
    let chain_ctx: *mut GenContext = if in_function { fctx } else { ctx };
    let mut ccg = CodeGen::new(chain_ctx);
    // The inputs: visible variables, or parameters of the function.
    rt::scoped!(vector<string_view, allocator<string_view>>, inputs = vector::<string_view, allocator<string_view>>::new());
    rt::scoped!(vector<string_view, allocator<string_view>>, params = vector::<string_view, allocator<string_view>>::new());
    let max_variables = Tunable::as_int(NUMBER_CHAIN_MAX_VARIABLES.p());
    let variables: i32 =
        if max_variables > 0 { 1i32.wrapping_add(Random::index(r, max_variables as usize) as i32) } else { 0 };
    for _ in 0..variables {
        if in_function {
            vector::<string_view, allocator<string_view>>::push_back_move(
                &raw mut params,
                Builder::fresh_name((*ctx).builder, string_view::of(c"a")),
            );
            GenContext::declare(
                fctx,
                *vector::<string_view, allocator<string_view>>::back_mut(&raw mut params),
                JsType::Number,
                false,
            );
            vector::<string_view, allocator<string_view>>::push_back_copy(
                &raw mut inputs,
                *vector::<string_view, allocator<string_view>>::back_mut(&raw mut params),
            );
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
            && eq_wrap_iter::<string_view>(
                find_wrap_iter_3::<*mut string_view, string_view>(
                    vector::<string_view, allocator<string_view>>::begin_mut(&raw mut inputs),
                    vector::<string_view, allocator<string_view>>::end_mut(&raw mut inputs),
                    &raw const (*id).name,
                ),
                vector::<string_view, allocator<string_view>>::end_mut(&raw mut inputs),
            )
        {
            vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut inputs, (*id).name);
        }
    }
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        steps = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    // The results of the chain. Only these are mutable by ++ and --.
    rt::scoped!(vector<string_view, allocator<string_view>>, results = vector::<string_view, allocator<string_view>>::new());
    let operand = {
        let inputs = &raw mut inputs;
        let results = &raw mut results;
        let ccg = &raw mut ccg;
        move || -> *mut Expression {
            let known = vector::<string_view, allocator<string_view>>::size(inputs).wrapping_add(vector::<
                string_view,
                allocator<string_view>,
            >::size(
                results
            ));
            if known == 0 || Random::chance(r, Tunable::call(NUMBER_CHAIN_LITERAL_OPERAND_CHANCE.p())) {
                return number_literal(chain_ctx, ccg);
            }
            let index = Random::index(r, known);
            ast_builder::id(
                t,
                *if index < vector::<string_view, allocator<string_view>>::size(inputs) {
                    vector::<string_view, allocator<string_view>>::index_mut(inputs, index)
                } else {
                    vector::<string_view, allocator<string_view>>::index_mut(
                        results,
                        index.wrapping_sub(vector::<string_view, allocator<string_view>>::size(inputs)),
                    )
                },
            ) as *mut Expression
        }
    };
    let min_steps = Tunable::as_int(NUMBER_CHAIN_MIN_STEPS.p());
    let count =
        Random::range(r, min_steps as isize, min_steps.max(Tunable::as_int(NUMBER_CHAIN_MAX_STEPS.p())) as isize)
            as i32;
    for _ in 0..count {
        let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
        match Random::index(r, 3) {
            0 => 'switch: {
                let left: *mut Expression = operand();
                let right: *mut Expression = operand();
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
                if !vector::<string_view, allocator<string_view>>::empty(&raw const results)
                    && Random::chance(r, Tunable::call(NUMBER_CHAIN_UPDATE_CHANCE.p()))
                {
                    value = update(
                        t,
                        if Random::coin(r) { UpdateOp::Increment } else { UpdateOp::Decrement },
                        Random::coin(r),
                        ast_builder::id(t, *Random::pick_mut::<string_view>(r, &raw mut results)) as *mut Expression,
                    ) as *mut Expression;
                    break 'switch;
                }
                value = unary(
                    t,
                    Random::pick_initializer_list::<UnaryOp>(
                        r,
                        initializer_list::of(&[UnaryOp::Minus, UnaryOp::Plus, UnaryOp::BitNot, UnaryOp::Not]),
                    ),
                    operand(),
                ) as *mut Expression;
            }
            _ => {
                let f = (MATH_FUNCTIONS.p() as *const MathFunction).add(Random::index(r, rt::len(MATH_FUNCTIONS.p())));
                let n = Random::range(r, (*f).min_args as isize, (*f).max_args as isize) as i32;
                rt::scoped!(
                    vector<*mut Expression, allocator<*mut Expression>>,
                    args = vector::<*mut Expression, allocator<*mut Expression>>::new()
                );
                for _ in 0..n {
                    vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(&raw mut args, operand());
                }
                if eq(string_view::from_s((*f).name), string_view::of(c"sumPrecise")) {
                    // Math.sumPrecise takes an iterable of numbers.
                    rt::scoped!(
                        vector<*mut Expression, allocator<*mut Expression>>,
                        elements = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::<*mut Expression>::of(&[operand(), operand()])
                        )
                    );
                    vector::<*mut Expression, allocator<*mut Expression>>::assign_initializer_list(
                        &raw mut args,
                        initializer_list::of(&[array(
                            t,
                            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(
                                &raw mut elements,
                            ))
                            .0,
                        ) as *mut Expression]),
                    );
                }
                value = call_method(
                    t,
                    ast_builder::id(t, string_view::of(c"Math")) as *mut Expression,
                    string_view::from_s((*f).name),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
                ) as *mut Expression;
            }
        }
        let name = Builder::fresh_name((*ctx).builder, string_view::of(c"t"));
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut steps,
            let_(t, name, value) as *mut Statement,
        );
        GenContext::declare(chain_ctx, name, JsType::Number, false);
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut results, name);
    }
    if !in_function {
        for s in rt::values(
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut steps).__i,
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut steps).__i,
        ) {
            push(out, s);
        }
        return true;
    }
    // A function with the chain as body returns the last result. It is warmed
    // up, optimized and called with other inputs.
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut steps,
        return_(
            t,
            ast_builder::id(t, *vector::<string_view, allocator<string_view>>::back_mut(&raw mut results))
                as *mut Expression,
        ) as *mut Statement,
    );
    let fn_ = Builder::fresh_name((*ctx).builder, string_view::of(c"f"));
    push(
        out,
        function_decl(
            t,
            fn_,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_copy(&raw const params)).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut steps)).0,
            false,
            false,
        ) as *mut Statement,
    );
    GenContext::declare(ctx, fn_, JsType::Function, false);
    let params = &raw mut params;
    let call = move || -> *mut Expression {
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            args = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        let mut i: usize = 0;
        while i < vector::<string_view, allocator<string_view>>::size(params) {
            let id = CodeGen::variable(cg, JsType::Number);
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut args,
                if !id.is_null() && Random::coin(r) { id as *mut Expression } else { number_literal(ctx, cg) },
            );
            i += 1;
        }
        ast_builder::call(
            t,
            ast_builder::id(t, fn_) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
        ) as *mut Expression
    };
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                string_view::of(c"PrepareFunctionForOptimization"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[ast_builder::id(t, fn_) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    let mut i: i32 = 0;
    while i < Tunable::as_int(NUMBER_CHAIN_WARMUP_CALLS.p()) {
        push(out, CodeGen::stmt(cg, call()));
        i += 1;
    }
    push(
        out,
        CodeGen::stmt(
            cg,
            native(
                t,
                if Random::coin(r) {
                    string_view::of(c"OptimizeFunctionOnNextCall")
                } else {
                    string_view::of(c"OptimizeMaglevOnNextCall")
                },
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[ast_builder::id(t, fn_) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
    push(out, CodeGen::declare(cg, call(), JsType::Number, string_view::of(c"v")));
    true
}

// --- Control flow --------------------------------------------------------

pub static TRY_FINALLY_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_max_statements() {
    Tunable::construct(
        TRY_FINALLY_MAX_STATEMENTS.p(),
        string_view::of(c"generators.TryFinally.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in a try or finally block"),
    );
}

pub static TRY_FINALLY_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_throw_chance() {
    Tunable::construct(
        TRY_FINALLY_THROW_CHANCE.p(),
        string_view::of(c"generators.TryFinally.throw_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that the try block throws when a runtime condition holds"),
    );
}

pub static TRY_FINALLY_NESTED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_nested_chance() {
    Tunable::construct(
        TRY_FINALLY_NESTED_CHANCE.p(),
        string_view::of(c"generators.TryFinally.nested_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of a second catch-less try/finally around the first one"),
    );
}

pub static TRY_FINALLY_AFTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_after_chance() {
    Tunable::construct(
        TRY_FINALLY_AFTER_CHANCE.p(),
        string_view::of(c"generators.TryFinally.after_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of statements after the try/finally that run only on normal completion"),
    );
}

pub static TRY_FINALLY_HANDLER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_handler_chance() {
    Tunable::construct(
        TRY_FINALLY_HANDLER_CHANCE.p(),
        string_view::of(c"generators.TryFinally.handler_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the guarding catch block gets statements"),
    );
}

pub static TRY_FINALLY_RUNTIME_CONDITION_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_try_finally_runtime_condition_chance() {
    Tunable::construct(
        TRY_FINALLY_RUNTIME_CONDITION_CHANCE.p(),
        string_view::of(c"generators.TryFinally.runtime_condition_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the throw condition is a runtime value rather than true"),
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
    block: *mut vector<*mut Statement, allocator<*mut Statement>>,
    finalizer: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> *mut TryStatement {
    let s = Tree::make::<TryStatement>(t, -1, -1);
    (*s).block =
        ast_builder::block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(block)).0);
    (*s).finalizer = ast_builder::block(
        t,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(finalizer)).0,
    );
    s
}

/// Fuzzilli's TryFinallyGenerator (CodeGenerators.swift:3094) and
/// ConditionalThrowGenerator (:3123). An exception of the try block runs the
/// finally block and then propagates, so an outer try/catch guards it. Code
/// after the try/finally runs only on normal completion. The generated code
/// in both blocks can also contain break, continue and return.
pub unsafe fn gen_try_finally(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let max_statements = Tunable::as_int(TRY_FINALLY_MAX_STATEMENTS.p());
    let make_body = move |ret: *mut vector<*mut Statement, allocator<*mut Statement>>, block_ctx: *mut GenContext| {
        let mut bcg = CodeGen::new(block_ctx);
        CodeGen::body(
            ret,
            &raw mut bcg,
            block_ctx,
            1i32.wrapping_add(Random::small_count(r, max_statements.wrapping_sub(1), 0.5)),
        );
    };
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
    let mut block = rt::room!(vector<*mut Statement, allocator<*mut Statement>>);
    make_body(&raw mut block, try_ctx);
    let _block = rt::guard(&raw mut block);
    if !thrower.is_null() {
        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy(
            &raw mut block,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut block).add(Random::index(
                    r,
                    vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const block).wrapping_add(1),
                )
                    as isize),
            ),
            &raw const thrower,
        );
    }
    rt::object!(fin_ctx = GenContext::inner(ctx, false, false));
    let mut finalizer = rt::room!(vector<*mut Statement, allocator<*mut Statement>>);
    make_body(&raw mut finalizer, fin_ctx);
    let _finalizer = rt::guard(&raw mut finalizer);
    let mut statement = try_finally_statement(
        t,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut block)).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut finalizer)).0,
    ) as *mut Statement;
    if Random::chance(r, Tunable::call(TRY_FINALLY_NESTED_CHANCE.p())) {
        rt::object!(outer_fin_ctx = GenContext::inner(ctx, false, false));
        let mut outer_finalizer = rt::room!(vector<*mut Statement, allocator<*mut Statement>>);
        make_body(&raw mut outer_finalizer, outer_fin_ctx);
        let _outer_finalizer = rt::guard(&raw mut outer_finalizer);
        statement = try_finally_statement(
            t,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[statement]),
            ))
            .0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut outer_finalizer)).0,
        ) as *mut Statement;
    }
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        guarded = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::of(&[
            statement
        ]))
    );
    if Random::chance(r, Tunable::call(TRY_FINALLY_AFTER_CHANCE.p())) {
        rt::object!(after_ctx = GenContext::inner(ctx, false, false));
        let mut after = rt::room!(vector<*mut Statement, allocator<*mut Statement>>);
        make_body(&raw mut after, after_ctx);
        let _after = rt::guard(&raw mut after);
        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
            &raw mut guarded,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut guarded),
            ),
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut after),
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut after),
        );
    }
    let param = Builder::fresh_name((*ctx).builder, string_view::of(c"e"));
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        handler = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    if Random::chance(r, Tunable::call(TRY_FINALLY_HANDLER_CHANCE.p())) {
        rt::object!(catch_ctx = GenContext::inner(ctx, false, false));
        GenContext::declare(catch_ctx, param, JsType::Unknown, false);
        let mut ccg = CodeGen::new(catch_ctx);
        {
            rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::body(
                t_2.p(),
                &raw mut ccg,
                catch_ctx,
                1i32.wrapping_add(Random::small_count(r, max_statements.wrapping_sub(1), 0.5)),
            );
            vector::<*mut Statement, allocator<*mut Statement>>::assign_move(&raw mut handler, t_2.live());
        }
    }
    push(
        out,
        try_(
            t,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut guarded)).0,
            param,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut handler)).0,
            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
        ) as *mut Statement,
    );
    true
}

pub static COMPLEX_FOR_LOOP_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_max_statements() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_MAX_STATEMENTS.p(),
        string_view::of(c"generators.ComplexForLoop.max_statements"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in the loop body"),
    );
}

pub static COMPLEX_FOR_LOOP_MAX_VARIABLES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_max_variables() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_MAX_VARIABLES.p(),
        string_view::of(c"generators.ComplexForLoop.max_variables"),
        3.0,
        2.0,
        8.0,
        string_view::of(c"most loop variables in a header with several variables"),
    );
}

pub static COMPLEX_FOR_LOOP_NO_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_no_variable_chance() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_NO_VARIABLE_CHANCE.p(),
        string_view::of(c"generators.ComplexForLoop.no_variable_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability of a loop without loop variables, counted down by its test or its update"),
    );
}

pub static COMPLEX_FOR_LOOP_EMPTY_TEST_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_empty_test_chance() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_EMPTY_TEST_CHANCE.p(),
        string_view::of(c"generators.ComplexForLoop.empty_test_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that the test is empty and an if/break at the start of the body ends the loop"),
    );
}

pub static COMPLEX_FOR_LOOP_EMPTY_UPDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_empty_update_chance() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_EMPTY_UPDATE_CHANCE.p(),
        string_view::of(c"generators.ComplexForLoop.empty_update_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the update is empty and the body ends with the update"),
    );
}

pub static COMPLEX_FOR_LOOP_VAR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_var_chance() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_VAR_CHANCE.p(),
        string_view::of(c"generators.ComplexForLoop.var_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the loop variables are var instead of let"),
    );
}

pub static COMPLEX_FOR_LOOP_MAX_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_complex_for_loop_max_iterations() {
    Tunable::construct(
        COMPLEX_FOR_LOOP_MAX_ITERATIONS.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let iterations: i32 =
        1i32.wrapping_add(Random::index(r, Tunable::as_int(COMPLEX_FOR_LOOP_MAX_ITERATIONS.p()) as usize) as i32);
    rt::object!(inner = GenContext::inner(ctx, true, false));
    let mut init: *mut Node = std::ptr::null_mut::<Node>();
    let mut update: *mut Expression = std::ptr::null_mut::<Expression>();
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        prologue = vector::<*mut Statement, allocator<*mut Statement>>::new()
    ); // statements at the start of the body
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        epilogue = vector::<*mut Statement, allocator<*mut Statement>>::new()
    ); // statements at the end of the body
    let mut test: *mut Expression;
    if Random::chance(r, Tunable::call(COMPLEX_FOR_LOOP_NO_VARIABLE_CHANCE.p())) {
        // A counter before the loop, and `n--` as the test or the update.
        let counter = Builder::fresh_name((*ctx).builder, string_view::of(c"n"));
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
            Builder::fresh_name((*ctx).builder, string_view::of(c"i")),
            num(t, 0.0) as *mut Expression,
        );
        rt::scoped!(vector<string_view, allocator<string_view>>, vars = vector::<string_view, allocator<string_view>>::from_initializer_list(initializer_list::of(&[(*Node::cast_mut::<Identifier>((**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(&raw mut (*decl).declarations, 0)).target as *mut Node)).name])));
        for i in 1..nvars {
            let d = Tree::make::<VariableDeclarator>(t, -1, -1);
            let name =
                Builder::fresh_name((*ctx).builder, if i == 1 { string_view::of(c"j") } else { string_view::of(c"k") });
            (*d).target = id(t, name) as *mut Expression;
            // The second variable is the bound, the others are values that the
            // update changes too.
            (*d).init = if i == 1 {
                num(t, iterations as f64) as *mut Expression
            } else {
                CodeGen::value(cg, JsType::Number, 1)
            };
            vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::push_back_copy(
                &raw mut (*decl).declarations,
                d,
            );
            vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut vars, name);
        }
        init = &raw mut (*decl).base.base;
        test = binary(
            t,
            BinaryOp::LessThan,
            id(t, *vector::<string_view, allocator<string_view>>::index_mut(&raw mut vars, 0)) as *mut Expression,
            id(t, *vector::<string_view, allocator<string_view>>::index_mut(&raw mut vars, 1)) as *mut Expression,
        ) as *mut Expression;
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            updates =
                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(initializer_list::of(&[
                    ast_builder::update(
                        t,
                        UpdateOp::Increment,
                        false,
                        id(t, *vector::<string_view, allocator<string_view>>::index_mut(&raw mut vars, 0))
                            as *mut Expression
                    ) as *mut Expression
                ]))
        );
        if Random::coin(r) {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut updates,
                ast_builder::update(
                    t,
                    UpdateOp::Decrement,
                    false,
                    id(t, *vector::<string_view, allocator<string_view>>::index_mut(&raw mut vars, 1))
                        as *mut Expression,
                ) as *mut Expression,
            );
        }
        let mut i: usize = 2;
        while i < vector::<string_view, allocator<string_view>>::size(&raw const vars) {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut updates,
                assign(
                    t,
                    id(t, *vector::<string_view, allocator<string_view>>::index_mut(&raw mut vars, i))
                        as *mut Expression,
                    CodeGen::value(cg, JsType::Number, 1),
                    CodeGen::random_compound_assign_op(r),
                ) as *mut Expression,
            );
            i += 1;
        }
        {
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            update = if vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const updates) == 1 {
                *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(&raw mut updates, 0)
            } else {
                *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const updates);
                seq(t, t_2.live()) as *mut Expression
            };
        }
        for v in rt::values(
            vector::<string_view, allocator<string_view>>::begin_mut(&raw mut vars).__i,
            vector::<string_view, allocator<string_view>>::end_mut(&raw mut vars).__i,
        ) {
            GenContext::declare(inner, v, JsType::Number, /* is_constant= */ true);
        }
    }
    if Random::chance(r, Tunable::call(COMPLEX_FOR_LOOP_EMPTY_TEST_CHANCE.p())) && !test.is_null() {
        // An empty test: an if/break at the start of the body ends the loop.
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut prologue,
            if_(
                t,
                unary(t, UnaryOp::Not, test) as *mut Expression,
                break_(t, string_view::new()) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement,
        );
        test = std::ptr::null_mut::<Expression>();
    }
    if Random::chance(r, Tunable::call(COMPLEX_FOR_LOOP_EMPTY_UPDATE_CHANCE.p())) && !update.is_null() {
        // The update moves to the end of the body. A continue in the body skips
        // it, so the loop also counts its iterations in its test.
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut epilogue,
            CodeGen::stmt(cg, update),
        );
        update = std::ptr::null_mut::<Expression>();
        let guard = Builder::fresh_name((*ctx).builder, string_view::of(c"g"));
        push(out, let_(t, guard, num(t, 0.0) as *mut Expression) as *mut Statement);
        vector::<*mut Statement, allocator<*mut Statement>>::insert(
            &raw mut prologue,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut prologue),
            ),
            &mut (if_(
                t,
                binary(
                    t,
                    BinaryOp::GreaterThan,
                    ast_builder::update(t, UpdateOp::Increment, false, id(t, guard) as *mut Expression)
                        as *mut Expression,
                    num(t, iterations as f64) as *mut Expression,
                ) as *mut Expression,
                break_(t, string_view::new()) as *mut Statement,
                std::ptr::null_mut::<Statement>(),
            ) as *mut Statement),
        );
    }
    let mut icg = CodeGen::new(inner);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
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
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(
            body,
        )),
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut prologue),
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut prologue),
    );
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::end_mut(
            body,
        )),
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut epilogue),
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut epilogue),
    );
    push(
        out,
        for_(
            t,
            init,
            test,
            update,
            block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
    true
}

pub static LABELED_LOOPS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_max_statements() {
    Tunable::construct(
        LABELED_LOOPS_MAX_STATEMENTS.p(),
        string_view::of(c"generators.LabeledLoops.max_statements"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most generated statements in each loop body"),
    );
}

pub static LABELED_LOOPS_MAX_JUMPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_max_jumps() {
    Tunable::construct(
        LABELED_LOOPS_MAX_JUMPS.p(),
        string_view::of(c"generators.LabeledLoops.max_jumps"),
        3.0,
        1.0,
        8.0,
        string_view::of(c"most labeled break and continue statements"),
    );
}

pub static LABELED_LOOPS_MAX_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_max_iterations() {
    Tunable::construct(
        LABELED_LOOPS_MAX_ITERATIONS.p(),
        string_view::of(c"generators.LabeledLoops.max_iterations"),
        8.0,
        1.0,
        1e03,
        string_view::of(c"most iterations of each loop"),
    );
}

pub static LABELED_LOOPS_BLOCK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_block_chance() {
    Tunable::construct(LABELED_LOOPS_BLOCK_CHANCE.p(), string_view::of(c"generators.LabeledLoops.block_chance"), 0.3, 0.0, 1.0, string_view::of(c"probability of a labeled block left by break from nested if, switch and loop statements, instead of labeled loops"));
}

pub static LABELED_LOOPS_DEPTH3_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_depth3_chance() {
    Tunable::construct(
        LABELED_LOOPS_DEPTH3_CHANCE.p(),
        string_view::of(c"generators.LabeledLoops.depth3_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability of a third nested labeled loop"),
    );
}

pub static LABELED_LOOPS_TRY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_labeled_loops_try_chance() {
    Tunable::construct(
        LABELED_LOOPS_TRY_CHANCE.p(),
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
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    inner: *mut GenContext,
    iterations: i32,
) -> *mut Statement {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    match Random::index(r, 3) {
        0 => {
            let counter = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
            GenContext::declare(inner, counter, JsType::Number, /* is_constant= */ true);
            counted_loop(
                t,
                counter,
                num(t, iterations as f64) as *mut Expression,
                block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0)
                    as *mut Statement,
            ) as *mut Statement
        }
        1 => {
            let counter = Builder::fresh_name((*ctx).builder, string_view::of(c"n"));
            push(out, let_(t, counter, num(t, 0.0) as *mut Expression) as *mut Statement);
            GenContext::declare(inner, counter, JsType::Number, /* is_constant= */ true);
            let test = binary(
                t,
                BinaryOp::LessThan,
                update(t, UpdateOp::Increment, false, id(t, counter) as *mut Expression) as *mut Expression,
                num(t, iterations as f64) as *mut Expression,
            ) as *mut Expression;
            while_(
                t,
                test,
                block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0)
                    as *mut Statement,
            ) as *mut Statement
        }
        _ => {
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                elements = vector::<*mut Expression, allocator<*mut Expression>>::new()
            );
            for _ in 0..iterations {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut elements,
                    CodeGen::value(cg, JsType::Unknown, 1),
                );
            }
            let element = Builder::fresh_name((*ctx).builder, string_view::of(c"e"));
            GenContext::declare(inner, element, JsType::Unknown, /* is_constant= */ true);
            for_of(
                t,
                VariableKind::Const,
                element,
                array(
                    t,
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut elements))
                        .0,
                ) as *mut Expression,
                block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0)
                    as *mut Statement,
                false,
            ) as *mut Statement
        }
    }
}

/// The block of a loop made by BoundedLoop().
pub unsafe fn loop_block(loop_: *mut Statement) -> *mut BlockStatement {
    let s = Node::as_mut::<ForStatement, { ForStatement::KIND as u8 }>(loop_ as *mut Node);
    if !s.is_null() {
        return Node::cast_mut::<BlockStatement>((*s).body as *mut Node);
    }
    let s = Node::as_mut::<WhileStatement, { WhileStatement::KIND as u8 }>(loop_ as *mut Node);
    if !s.is_null() {
        return Node::cast_mut::<BlockStatement>((*s).body as *mut Node);
    }
    Node::cast_mut::<BlockStatement>((*Node::cast_mut::<ForOfStatement>(loop_ as *mut Node)).body as *mut Node)
}

/// `jump` directly, in an if block or in a switch case. Call this before the
/// generation of the body that gets the jump: the condition must not use the
/// variables that the body declares.
pub unsafe fn wrap_jump(ctx: *mut GenContext, cg: *mut CodeGen, jump: *mut Statement) -> *mut Statement {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    match Random::index(r, 3) {
        0 => if_(
            t,
            runtime_condition(ctx, cg),
            block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[jump]),
                ))
                .0,
            ) as *mut Statement,
            std::ptr::null_mut::<Statement>(),
        ) as *mut Statement,
        1 => {
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                consequent = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::stmt(cg, CodeGen::value(cg, JsType::Unknown, 1)), jump])
                )
            );
            if_(
                t,
                runtime_condition(ctx, cg),
                block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut consequent))
                        .0,
                ) as *mut Statement,
                block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0)
                    as *mut Statement,
            ) as *mut Statement
        }
        _ => {
            rt::scoped!(
                vector<*mut SwitchCase, allocator<*mut SwitchCase>>,
                cases = vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::from_initializer_list(
                    initializer_list::of(&[
                        case(
                            t,
                            CodeGen::integer(cg),
                            &mut rt::scoped(
                                vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                                    initializer_list::of(&[jump])
                                )
                            )
                            .0
                        ),
                        case(
                            t,
                            std::ptr::null_mut::<Expression>(),
                            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0
                        )
                    ])
                )
            );
            switch(
                t,
                CodeGen::value(cg, JsType::Number, 1),
                &mut rt::scoped(vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::new_move(&raw mut cases)).0,
            ) as *mut Statement
        }
    }
}

/// Inserts `statements` together at a random position of `body`.
pub unsafe fn insert_at_random(
    r: *mut Random,
    body: *mut vector<*mut Statement, allocator<*mut Statement>>,
    statements: *const vector<*mut Statement, allocator<*mut Statement>>,
) {
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last_wrap_iter_ptr(
        body,
        __wrap_iter::<*const *mut Statement>::from_ptr(
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body)
                .add(Random::index(r, vector::<*mut Statement, allocator<*mut Statement>>::size(body).wrapping_add(1))
                    as isize),
        ),
        vector::<*mut Statement, allocator<*mut Statement>>::begin(statements),
        vector::<*mut Statement, allocator<*mut Statement>>::end(statements),
    );
}

/// Fuzzilli's labeled LoopBreakGenerator and ContinueGenerator
/// (CodeGenerators.swift:3026, :3031) and BlockBreakGenerator (:3345).
/// Nested labeled loops with `break L` and `continue L` that leave the inner
/// loops, also from if and switch blocks, or a labeled block left by `break`
/// from nested statements. The generated bodies can use the labels too.
pub unsafe fn gen_labeled_loops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let max_statements = Tunable::as_int(LABELED_LOOPS_MAX_STATEMENTS.p());
    let max_iterations = Tunable::as_int(LABELED_LOOPS_MAX_ITERATIONS.p());
    if Random::chance(r, Tunable::call(LABELED_LOOPS_BLOCK_CHANCE.p())) {
        // A labeled block. Nested if, switch and loop statements leave it with
        // `break L`.
        let label = Builder::fresh_name((*ctx).builder, string_view::of(c"L"));
        rt::object!(inner = GenContext::inner(ctx, false, false));
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut (*inner).syntax.labels, label);
        let mut icg = CodeGen::new(inner);
        // The jumps come first, and the body after them.
        rt::scoped!(VectorStatement, units = VectorStatement::new());
        let mut jumps: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(LABELED_LOOPS_MAX_JUMPS.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..jumps {
            if Random::coin(r) {
                VectorStatement::push_back(
                    &raw mut units,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[wrap_jump(inner, &raw mut icg, break_(t, label) as *mut Statement)]),
                    ))
                    .0,
                );
                continue;
            }
            // A break of the block from a loop inside it.
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                unit = vector::<*mut Statement, allocator<*mut Statement>>::new()
            );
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
                vector<*mut Statement, allocator<*mut Statement>>,
                statements = CodeGen::body(&raw mut lcg, loop_ctx, Random::small_count(r, max_statements, 0.5))
            );
            insert_at_random(
                r,
                statements,
                &rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[jump]),
                ))
                .0,
            );
            vector::<*mut Statement, allocator<*mut Statement>>::assign_move(
                &raw mut (*loop_block(loop_)).body,
                statements,
            );
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut unit, loop_);
            VectorStatement::push_back(&raw mut units, &raw mut unit);
        }
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            body = CodeGen::body(
                &raw mut icg,
                inner,
                1i32.wrapping_add(Random::small_count(r, max_statements.wrapping_sub(1), 0.5))
            )
        );
        for unit in
            rt::each(VectorStatement::begin_mut(&raw mut units).__i, VectorStatement::end_mut(&raw mut units).__i)
        {
            insert_at_random(r, body, unit);
        }
        let labeled = ast_builder::labeled(
            t,
            label,
            ast_builder::block(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            ) as *mut Statement,
        ) as *mut Statement;
        {
            let mut t_4 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
            rt::temp!(t_3, vector<*mut Statement, allocator<*mut Statement>>);
            push(
                out,
                if Random::chance(r, Tunable::call(LABELED_LOOPS_TRY_CHANCE.p())) {
                    t_4 = [labeled];
                    *t_2.p() =
                        vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::<
                            *mut Statement,
                        >::of(
                            &raw const t_4
                        ));
                    try_(
                        t,
                        t_2.live(),
                        Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
                        {
                            *t_3.p() = vector::<*mut Statement, allocator<*mut Statement>>::new();
                            t_3.live()
                        },
                        std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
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
    rt::scoped!(vector<string_view, allocator<string_view>>, labels = vector::<string_view, allocator<string_view>>::new());
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        loops = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    rt::scoped!(vector<GenContext, allocator<GenContext>>, contexts = vector::<GenContext, allocator<GenContext>>::new());
    vector::<GenContext, allocator<GenContext>>::reserve_3(&raw mut contexts, depth as usize);
    let mut parent = ctx;
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        prelude = vector::<*mut Statement, allocator<*mut Statement>>::new()
    ); // counters of while loops, before the outer loop
    for level_ in 0..depth {
        let label = Builder::fresh_name((*ctx).builder, string_view::of(c"L"));
        {
            rt::temp!(t_4, GenContext);
            GenContext::inner(t_4.p(), parent, true, false);
            vector::<GenContext, allocator<GenContext>>::push_back_move_2(&raw mut contexts, t_4.live());
        }
        let loop_ctx = vector::<GenContext, allocator<GenContext>>::back_mut(&raw mut contexts);
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut (*loop_ctx).syntax.labels, label);
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut (*loop_ctx).syntax.loop_labels, label);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            resets = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        let loop_ = bounded_loop(
            parent,
            cg,
            if level_ == 0 { &raw mut prelude } else { &raw mut resets },
            loop_ctx,
            1i32.wrapping_add(Random::index(r, max_iterations as usize) as i32),
        );
        if level_ > 0 && !vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const resets) {
            // The counter of an inner while loop restarts with each iteration of
            // the outer loop.
            let outer_body =
                &raw mut (*loop_block(*vector::<*mut Statement, allocator<*mut Statement>>::back_mut(&raw mut loops)))
                    .body;
            vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
                outer_body,
                __wrap_iter::<*const *mut Statement>::from_ptr(
                    vector::<*mut Statement, allocator<*mut Statement>>::end_mut(outer_body),
                ),
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut resets),
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut resets),
            );
        }
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut labels, label);
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut loops, loop_);
        parent = loop_ctx;
    }
    // Bodies from the innermost loop outwards: each one ends with or contains
    // the next inner loop.
    let mut level_ = depth - 1;
    while level_ >= 0 {
        {
            let loop_ctx = vector::<GenContext, allocator<GenContext>>::index_mut(&raw mut contexts, level_ as usize);
            let mut lcg = CodeGen::new(loop_ctx);
            // The jumps of the innermost loop go to any label. They come before the
            // body, which can declare variables.
            rt::scoped!(
                vector<*mut Statement, allocator<*mut Statement>>,
                jumps = vector::<*mut Statement, allocator<*mut Statement>>::new()
            );
            if level_ == depth - 1 {
                let n: i32 = 1i32.wrapping_add(Random::small_count(
                    r,
                    Tunable::as_int(LABELED_LOOPS_MAX_JUMPS.p()).wrapping_sub(1),
                    0.5,
                ));
                for _ in 0..n {
                    let label = *Random::pick_mut::<string_view>(r, &raw mut labels);
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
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
                vector<*mut Statement, allocator<*mut Statement>>,
                body = CodeGen::body(&raw mut lcg, loop_ctx, Random::small_count(r, max_statements, 0.5))
            );
            for jump in rt::values(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut jumps).__i,
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut jumps).__i,
            ) {
                insert_at_random(
                    r,
                    body,
                    &rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[jump]),
                    ))
                    .0,
                );
            }
            if level_.wrapping_add(1) < depth {
                let inner_loop = ast_builder::labeled(
                    t,
                    *vector::<string_view, allocator<string_view>>::index_mut(
                        &raw mut labels,
                        level_.wrapping_add(1) as usize,
                    ),
                    *vector::<*mut Statement, allocator<*mut Statement>>::index_mut(
                        &raw mut loops,
                        level_.wrapping_add(1) as usize,
                    ),
                ) as *mut Statement;
                vector::<*mut Statement, allocator<*mut Statement>>::insert_copy(
                    body,
                    __wrap_iter::<*const *mut Statement>::from_ptr(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body).add(Random::index(
                            r,
                            vector::<*mut Statement, allocator<*mut Statement>>::size(body).wrapping_add(1),
                        )
                            as isize),
                    ),
                    &raw const inner_loop,
                );
            }
            let block = &raw mut (*loop_block(*vector::<*mut Statement, allocator<*mut Statement>>::index_mut(
                &raw mut loops,
                level_ as usize,
            )))
            .body;
            // Keep the counter resets that the loop setup put first.
            vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
                block,
                __wrap_iter::<*const *mut Statement>::from_ptr(
                    vector::<*mut Statement, allocator<*mut Statement>>::end_mut(block),
                ),
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body),
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(body),
            );
        }
        level_ -= 1;
    }
    let labeled = ast_builder::labeled(
        t,
        *vector::<string_view, allocator<string_view>>::index_mut(&raw mut labels, 0),
        *vector::<*mut Statement, allocator<*mut Statement>>::index_mut(&raw mut loops, 0),
    ) as *mut Statement;
    if Random::chance(r, Tunable::call(LABELED_LOOPS_TRY_CHANCE.p())) {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut prelude, labeled);
        push(
            out,
            try_(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut prelude)).0,
                Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
            ) as *mut Statement,
        );
        return true;
    }
    for s in rt::values(
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut prelude).__i,
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut prelude).__i,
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
        string_view::of(c"generators.SymbolHook.max_statements"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements in a hook function body"),
    );
}

pub static SYMBOL_HOOK_VISIBLE_RECEIVER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_visible_receiver_chance() {
    Tunable::construct(
        SYMBOL_HOOK_VISIBLE_RECEIVER_CHANCE.p(),
        string_view::of(c"generators.SymbolHook.visible_receiver_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the receiver is a visible variable"),
    );
}

pub static SYMBOL_HOOK_DEFINE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_define_chance() {
    Tunable::construct(
        SYMBOL_HOOK_DEFINE_CHANCE.p(),
        string_view::of(c"generators.SymbolHook.define_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that Object.defineProperty installs the hook"),
    );
}

pub static SYMBOL_HOOK_USE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_use_chance() {
    Tunable::construct(
        SYMBOL_HOOK_USE_CHANCE.p(),
        string_view::of(c"generators.SymbolHook.use_chance"),
        0.8,
        0.0,
        1.0,
        string_view::of(c"probability of an operation that reads the hook"),
    );
}

pub static SYMBOL_HOOK_MAX_UNSCOPABLES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_max_unscopables() {
    Tunable::construct(
        SYMBOL_HOOK_MAX_UNSCOPABLES.p(),
        string_view::of(c"generators.SymbolHook.max_unscopables"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most names in a Symbol.unscopables object"),
    );
}

pub static SYMBOL_HOOK_NULL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_null_chance() {
    Tunable::construct(
        SYMBOL_HOOK_NULL_CHANCE.p(),
        string_view::of(c"generators.SymbolHook.null_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that Symbol.unscopables is null instead of an object"),
    );
}

pub static SYMBOL_HOOK_ODD_SPECIES_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_symbol_hook_odd_species_chance() {
    Tunable::construct(
        SYMBOL_HOOK_ODD_SPECIES_CHANCE.p(),
        string_view::of(c"generators.SymbolHook.odd_species_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that the Symbol.species getter returns any value instead of a constructor"),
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
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..params {
        vector::<string_view, allocator<string_view>>::push_back_move(
            &raw mut names,
            Builder::fresh_name((*ctx).builder, string_view::of(c"a")),
        );
        GenContext::declare(
            nested,
            *vector::<string_view, allocator<string_view>>::back_mut(&raw mut names),
            JsType::Unknown,
            false,
        );
    }
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(SYMBOL_HOOK_MAX_STATEMENTS.p()), 0.5)
        )
    );
    if is_generator {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            body,
            CodeGen::stmt(
                &raw mut inner,
                yield_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1), false) as *mut Expression,
            ),
        );
        if Random::coin(r) {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                body,
                CodeGen::stmt(&raw mut inner, yield_(t, any_iterable(&raw mut inner), true) as *mut Expression),
            );
        }
    }
    if result.is_null() {
        result = CodeGen::value(&raw mut inner, JsType::Unknown, 1);
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(body, return_(t, result) as *mut Statement);
    function(
        t,
        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_copy(&raw const names)).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        is_async,
        is_generator,
    )
}

/// The value to install for the well-known symbol `name`. It is a function of
/// the right kind for the protocol, or a plain value if the protocol reads
/// one. The hook of species is a getter, so *getter becomes true for it.
pub unsafe fn hook_value(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    name: string_view,
    getter: *mut bool,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    *getter = false;
    if eq(name, string_view::of(c"iterator")) {
        if Random::coin(r) {
            return hook_function(ctx, 0, std::ptr::null_mut::<Expression>(), false, true) as *mut Expression;
        }
        return hook_function(
            ctx,
            0,
            call_method(
                t,
                CodeGen::array_literal(cg, 1),
                string_view::of(c"values"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
            false,
            false,
        ) as *mut Expression;
    }
    if eq(name, string_view::of(c"asyncIterator")) {
        return hook_function(ctx, 0, std::ptr::null_mut::<Expression>(), true, true) as *mut Expression;
    }
    if eq(name, string_view::of(c"match")) && Random::coin(r) {
        // IsRegExp() reads Symbol.match as a boolean.
        return CodeGen::boolean(cg);
    }
    if eq(name, string_view::of(c"isConcatSpreadable")) {
        return if Random::coin(r) { CodeGen::boolean(cg) } else { CodeGen::value(cg, JsType::Unknown, 1) };
    }
    if eq(name, string_view::of(c"unscopables")) {
        rt::scoped!(vector<*mut Node, allocator<*mut Node>>, props = vector::<*mut Node, allocator<*mut Node>>::new());
        let n: i32 = 1i32.wrapping_add(Random::small_count(
            r,
            Tunable::as_int(SYMBOL_HOOK_MAX_UNSCOPABLES.p()).wrapping_sub(1),
            0.5,
        ));
        for _ in 0..n {
            vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                &raw mut props,
                prop(t, plain_name(cg), CodeGen::boolean(cg)) as *mut Node,
            );
        }
        return if Random::chance(r, Tunable::call(SYMBOL_HOOK_NULL_CHANCE.p())) {
            null(t) as *mut Expression
        } else {
            object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut props)).0)
                as *mut Expression
        };
    }
    if eq(name, string_view::of(c"toStringTag")) {
        return CodeGen::string(cg);
    }
    if eq(name, string_view::of(c"species")) {
        *getter = true;
        let mut ctor = CodeGen::variable(cg, JsType::Class) as *mut Expression;
        if ctor.is_null() {
            ctor = id(
                t,
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[
                        c"Array".as_ptr(),
                        c"Object".as_ptr(),
                        c"Promise".as_ptr(),
                        c"Map".as_ptr(),
                        c"Uint8Array".as_ptr(),
                        c"RegExp".as_ptr(),
                    ]),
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
    if eq(name, string_view::of(c"split")) {
        return hook_function(ctx, 2, CodeGen::array_literal(cg, 1), false, false) as *mut Expression;
    }
    if eq(name, string_view::of(c"replace"))
        || eq(name, string_view::of(c"match"))
        || eq(name, string_view::of(c"search"))
    {
        return hook_function(ctx, 2, std::ptr::null_mut::<Expression>(), false, false) as *mut Expression;
    }
    if eq(name, string_view::of(c"matchAll")) {
        return hook_function(
            ctx,
            1,
            call_method(
                t,
                CodeGen::array_literal(cg, 1),
                string_view::of(c"values"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression,
            false,
            false,
        ) as *mut Expression;
    }
    if eq(name, string_view::of(c"hasInstance")) {
        return hook_function(ctx, 1, CodeGen::condition(cg, 1), false, false) as *mut Expression;
    }
    if eq(name, string_view::of(c"toPrimitive")) {
        return hook_function(ctx, 1, CodeGen::value(cg, JsType::Number, 1), false, false) as *mut Expression;
    }
    if eq(name, string_view::of(c"asyncDispose")) {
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
    name: string_view,
    receiver: string_view,
) -> *mut Statement {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let o = id(t, receiver) as *mut Expression;
    let use_: *mut Expression = if eq(name, string_view::of(c"iterator")) {
        {
            rt::temp!(t_3, vector<*mut Expression, allocator<*mut Expression>>);
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            if Random::coin(r) {
                *t_3.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[spread(t, o) as *mut Expression]),
                );
                array(t, t_3.live()) as *mut Expression
            } else {
                call_method(t, id(t, string_view::of(c"Array")) as *mut Expression, string_view::of(c"from"), {
                    *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[o]),
                    );
                    t_2.live()
                }) as *mut Expression
            }
        }
    } else if eq(name, string_view::of(c"asyncIterator")) {
        call_method(
            t,
            id(t, string_view::of(c"Array")) as *mut Expression,
            string_view::of(c"fromAsync"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[o]),
            ))
            .0,
        ) as *mut Expression
    } else if eq(name, string_view::of(c"match"))
        || eq(name, string_view::of(c"matchAll"))
        || eq(name, string_view::of(c"replace"))
        || eq(name, string_view::of(c"search"))
        || eq(name, string_view::of(c"split"))
    {
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            args =
                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(initializer_list::of(&[
                    o
                ]))
        );
        if eq(name, string_view::of(c"replace")) {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(&raw mut args, CodeGen::string(cg));
        }
        let method: *const i8 = if eq(name, string_view::of(c"match")) && Random::coin(r) {
            Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8>::of(&[
                    c"startsWith".as_ptr(),
                    c"includes".as_ptr(),
                    c"endsWith".as_ptr(),
                ]),
            )
        } else if eq(name, string_view::of(c"match")) {
            c"match".as_ptr()
        } else if eq(name, string_view::of(c"matchAll")) {
            c"matchAll".as_ptr()
        } else if eq(name, string_view::of(c"replace")) {
            c"replace".as_ptr()
        } else if eq(name, string_view::of(c"search")) {
            c"search".as_ptr()
        } else {
            c"split".as_ptr()
        };
        call_method(
            t,
            CodeGen::string(cg),
            string_view::from_s(method),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
        ) as *mut Expression
    } else if eq(name, string_view::of(c"hasInstance")) {
        binary(t, BinaryOp::Instanceof, CodeGen::value(cg, JsType::Unknown, 1), o) as *mut Expression
    } else if eq(name, string_view::of(c"isConcatSpreadable")) {
        call_method(
            t,
            CodeGen::array_literal(cg, 1),
            string_view::of(c"concat"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[o]),
            ))
            .0,
        ) as *mut Expression
    } else if eq(name, string_view::of(c"unscopables")) {
        if (*ctx).syntax.strict {
            return std::ptr::null_mut::<Statement>();
        }
        let w = Tree::make::<WithStatement>(t, -1, -1);
        (*w).object = o;
        (*w).body = block(
            t,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[CodeGen::stmt(cg, id(t, plain_name(cg)) as *mut Expression)]),
            ))
            .0,
        ) as *mut Statement;
        return w as *mut Statement;
    } else if eq(name, string_view::of(c"species")) {
        call_method(
            t,
            o,
            string_view::from_s(Random::pick_initializer_list::<*const i8>(
                r,
                initializer_list::<*const i8>::of(&[
                    c"map".as_ptr(),
                    c"filter".as_ptr(),
                    c"slice".as_ptr(),
                    c"concat".as_ptr(),
                ]),
            )),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
        ) as *mut Expression
    } else if eq(name, string_view::of(c"toPrimitive")) {
        {
            rt::temp!(t_3, vector<string_view, allocator<string_view>>);
            rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
            if Random::coin(r) {
                binary(t, BinaryOp::Add, o, CodeGen::number(cg)) as *mut Expression
            } else {
                *t_3.p() =
                    vector::<string_view, allocator<string_view>>::from_initializer_list(initializer_list::of(&[
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                    ]));
                template(t, t_3.live(), {
                    *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[o]),
                    );
                    t_2.live()
                }) as *mut Expression
            }
        }
    } else if eq(name, string_view::of(c"toStringTag")) {
        call(
            t,
            member(
                t,
                member(
                    t,
                    member(t, id(t, string_view::of(c"Object")) as *mut Expression, string_view::of(c"prototype"))
                        as *mut Expression,
                    string_view::of(c"toString"),
                ) as *mut Expression,
                string_view::of(c"call"),
            ) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[o]),
            ))
            .0,
        ) as *mut Expression
    } else if eq(name, string_view::of(c"dispose")) {
        let d = declare(t, VariableKind::Using, Builder::fresh_name((*ctx).builder, string_view::of(c"u")), o);
        return try_(
            t,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[d as *mut Statement]),
                    ))
                    .0,
                ) as *mut Statement]),
            ))
            .0,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
        ) as *mut Statement;
    } else {
        // asyncDispose
        if !(*ctx).syntax.in_async || (*ctx).syntax.in_static_block {
            return std::ptr::null_mut::<Statement>();
        }
        let d = declare(t, VariableKind::AwaitUsing, Builder::fresh_name((*ctx).builder, string_view::of(c"u")), o);
        return try_(
            t,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[block(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[d as *mut Statement]),
                    ))
                    .0,
                ) as *mut Statement]),
            ))
            .0,
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
            std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
        ) as *mut Statement;
    };
    // The hook can throw, and the receiver may not fit the protocol.
    try_(
        t,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
            initializer_list::of(&[CodeGen::stmt(cg, use_)]),
        ))
        .0,
        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
        std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
    ) as *mut Statement
}

/// Fuzzilli's WellKnownPropertyLoad/StoreGenerator (CodeGenerators.swift:3136,
/// :3145). It installs a hook for one of the 15 well-known symbols. The
/// receiver is an object, an array, a regexp, a function or a class
/// prototype. Then an operation reads the hook.
pub unsafe fn gen_symbol_hook(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let name = string_view::from_s(
        *(WELL_KNOWN_SYMBOLS.p() as *const *const i8).add(Random::index(r, rt::len(WELL_KNOWN_SYMBOLS.p()))),
    );
    // The receiver.
    let mut receiver = string_view::new();
    if Random::chance(r, Tunable::call(SYMBOL_HOOK_VISIBLE_RECEIVER_CHANCE.p())) {
        let id = CodeGen::variable(
            cg,
            *(GEN_SYMBOL_HOOK_TYPES.p() as *const JsType)
                .add(Random::index(r, rt::len(GEN_SYMBOL_HOOK_TYPES.p()) / size_of::<JsType>())),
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
                        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        std::ptr::null_mut::<Expression>(),
                        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new()).0,
                    ) as *mut Expression,
                    string_view::of(c"prototype"),
                ) as *mut Expression;
            }
        }
        push(out, CodeGen::declare(cg, value, type_, string_view::of(c"o")));
        receiver = last_declared(ctx);
    }
    let mut getter = false;
    let hook = hook_value(ctx, cg, name, &raw mut getter);
    let key = member(t, ast_builder::id(t, string_view::of(c"Symbol")) as *mut Expression, name) as *mut Expression;
    // Function.prototype[Symbol.hasInstance] is not writable, and a getter
    // needs a descriptor: both use Object.defineProperty.
    if getter
        || eq(name, string_view::of(c"hasInstance"))
        || Random::chance(r, Tunable::call(SYMBOL_HOOK_DEFINE_CHANCE.p()))
    {
        rt::scoped!(
            vector<*mut Node, allocator<*mut Node>>,
            descriptor = vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
                prop(t, if getter { string_view::of(c"get") } else { string_view::of(c"value") }, hook) as *mut Node,
                prop(t, string_view::of(c"configurable"), bool_(t, true) as *mut Expression) as *mut Node
            ]))
        );
        push(
            out,
            try_(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::stmt(
                        cg,
                        call_method(
                            t,
                            ast_builder::id(t, string_view::of(c"Object")) as *mut Expression,
                            string_view::of(c"defineProperty"),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[
                                        ast_builder::id(t, receiver) as *mut Expression,
                                        key,
                                        object(
                                            t,
                                            &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(
                                                &raw mut descriptor,
                                            ))
                                            .0,
                                        ) as *mut Expression,
                                    ]),
                                ),
                            )
                            .0,
                        ) as *mut Expression,
                    )]),
                ))
                .0,
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
            ) as *mut Statement,
        );
    } else {
        push(
            out,
            try_(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[CodeGen::stmt(
                        cg,
                        assign(
                            t,
                            index(t, ast_builder::id(t, receiver) as *mut Expression, key) as *mut Expression,
                            hook,
                            AssignOp::Assign,
                        ) as *mut Expression,
                    )]),
                ))
                .0,
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
            ) as *mut Statement,
        );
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
        string_view::of(c"generators.IteratorChain.max_steps"),
        3.0,
        0.0,
        8.0,
        string_view::of(c"most lazy helper calls between the source and the end"),
    );
}

pub static ITERATOR_CHAIN_ZIP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_zip_chance() {
    Tunable::construct(
        ITERATOR_CHAIN_ZIP_CHANCE.p(),
        string_view::of(c"generators.IteratorChain.zip_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that the source is Iterator.zip or Iterator.zipKeyed"),
    );
}

pub static ITERATOR_CHAIN_OPTIONS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_options_chance() {
    Tunable::construct(
        ITERATOR_CHAIN_OPTIONS_CHANCE.p(),
        string_view::of(c"generators.IteratorChain.options_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that a zip call gets an options object"),
    );
}

pub static ITERATOR_CHAIN_MAX_ZIPPED: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_max_zipped() {
    Tunable::construct(
        ITERATOR_CHAIN_MAX_ZIPPED.p(),
        string_view::of(c"generators.IteratorChain.max_zipped"),
        3.0,
        1.0,
        8.0,
        string_view::of(c"most iterables that a zip call combines"),
    );
}

pub static ITERATOR_CHAIN_MAX_COUNT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_iterator_chain_max_count() {
    Tunable::construct(
        ITERATOR_CHAIN_MAX_COUNT.p(),
        string_view::of(c"generators.IteratorChain.max_count"),
        5.0,
        0.0,
        1e03,
        string_view::of(c"largest count passed to take and drop"),
    );
}

/// A callback for an iterator helper: an arrow with a generated expression,
/// or a function with a generated body.
pub unsafe fn helper_callback(ctx: *mut GenContext, params: i32, returns_iterable: bool) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    rt::object!(nested = GenContext::nested(ctx, true, true, false, false));
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    for _ in 0..params {
        vector::<string_view, allocator<string_view>>::push_back_move(
            &raw mut names,
            Builder::fresh_name((*ctx).builder, string_view::of(c"x")),
        );
        GenContext::declare(
            nested,
            *vector::<string_view, allocator<string_view>>::back_mut(&raw mut names),
            JsType::Unknown,
            false,
        );
    }
    let mut inner = CodeGen::new(nested);
    let result: *mut Expression = if returns_iterable {
        any_iterable(&raw mut inner)
    } else {
        CodeGen::value(&raw mut inner, JsType::Unknown, 1)
    };
    if Random::coin(r) {
        return arrow_expr(
            t,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_copy(&raw const names)).0,
            result,
            false,
        ) as *mut Expression;
    }
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(
            &raw mut inner,
            nested,
            Random::small_count(r, Tunable::as_int(SYMBOL_HOOK_MAX_STATEMENTS.p()), 0.5)
        )
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(body, return_(t, result) as *mut Statement);
    arrow(
        t,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_copy(&raw const names)).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        false,
    ) as *mut Expression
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
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let t = self::t(ctx);
    let mut chain: *mut Expression = if Random::chance(r, Tunable::call(ITERATOR_CHAIN_ZIP_CHANCE.p())) {
        let n: i32 =
            1i32.wrapping_add(Random::index(r, Tunable::as_int(ITERATOR_CHAIN_MAX_ZIPPED.p()) as usize) as i32);
        let keyed = Random::coin(r);
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            iterables = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        rt::scoped!(vector<*mut Node, allocator<*mut Node>>, props = vector::<*mut Node, allocator<*mut Node>>::new());
        for _ in 0..n {
            if keyed {
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut props,
                    prop(t, Builder::fresh_name((*ctx).builder, string_view::of(c"k")), any_iterable(cg)) as *mut Node,
                );
            } else {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut iterables,
                    any_iterable(cg),
                );
            }
        }
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            args = {
                rt::temp!(t_3, vector<*mut Node, allocator<*mut Node>>);
                rt::temp!(t_2, vector<*mut Expression, allocator<*mut Expression>>);
                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(initializer_list::<
                    *mut Expression,
                >::of(&[
                    if keyed {
                        *t_3.p() = vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut props);
                        object(t, t_3.live()) as *mut Expression
                    } else {
                        *t_2.p() = vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut iterables);
                        array(t, t_2.live()) as *mut Expression
                    },
                ]))
            }
        );
        if Random::chance(r, Tunable::call(ITERATOR_CHAIN_OPTIONS_CHANCE.p())) {
            rt::scoped!(
                vector<*mut Node, allocator<*mut Node>>,
                options =
                    vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[prop(
                        t,
                        string_view::of(c"mode"),
                        str_(
                            t,
                            string_view::from_s(Random::pick_initializer_list::<*const i8>(
                                r,
                                initializer_list::<*const i8>::of(&[
                                    c"shortest".as_ptr(),
                                    c"longest".as_ptr(),
                                    c"strict".as_ptr()
                                ])
                            ))
                        ) as *mut Expression
                    )
                        as *mut Node]))
            );
            if Random::coin(r) {
                vector::<*mut Node, allocator<*mut Node>>::push_back_move(
                    &raw mut options,
                    prop(
                        t,
                        string_view::of(c"padding"),
                        if keyed { CodeGen::object_literal(cg, 1) } else { CodeGen::array_literal(cg, 1) },
                    ) as *mut Node,
                );
            }
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut args,
                object(t, &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::new_move(&raw mut options)).0)
                    as *mut Expression,
            );
        }
        call_method(
            t,
            id(t, string_view::of(c"Iterator")) as *mut Expression,
            if keyed { string_view::of(c"zipKeyed") } else { string_view::of(c"zip") },
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
        ) as *mut Expression
    } else {
        call_method(
            t,
            id(t, string_view::of(c"Iterator")) as *mut Expression,
            string_view::of(c"from"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[any_iterable(cg)]),
            ))
            .0,
        ) as *mut Expression
    };
    let steps = Random::small_count(r, Tunable::as_int(ITERATOR_CHAIN_MAX_STEPS.p()), 0.5);
    for _ in 0..steps {
        match Random::index(r, 5) {
            0 => {
                chain = call_method(
                    t,
                    chain,
                    string_view::of(c"map"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[helper_callback(ctx, 2, false)]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            1 => {
                chain = call_method(
                    t,
                    chain,
                    string_view::of(c"filter"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[helper_callback(ctx, 2, false)]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            2 => {
                chain = call_method(
                    t,
                    chain,
                    string_view::of(c"flatMap"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[helper_callback(ctx, 1, /* iterable= */ true)]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            _ => {
                chain = call_method(
                    t,
                    chain,
                    if Random::coin(r) { string_view::of(c"take") } else { string_view::of(c"drop") },
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[num(
                            t,
                            Random::range(r, 0, Tunable::as_int(ITERATOR_CHAIN_MAX_COUNT.p()) as isize) as f64,
                        ) as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression;
            }
        }
    }
    match Random::index(r, 6) {
        0 => {
            chain = call_method(
                t,
                chain,
                string_view::of(c"reduce"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[helper_callback(ctx, 2, false), CodeGen::value(cg, JsType::Unknown, 0)]),
                ))
                .0,
            ) as *mut Expression;
        }
        1 => {
            chain = call_method(
                t,
                chain,
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[c"some".as_ptr(), c"every".as_ptr(), c"find".as_ptr()]),
                )),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[helper_callback(ctx, 1, false)]),
                ))
                .0,
            ) as *mut Expression;
        }
        2 => {
            chain = call_method(
                t,
                chain,
                string_view::of(c"forEach"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[helper_callback(ctx, 1, false)]),
                ))
                .0,
            ) as *mut Expression;
        }
        3 => {
            chain = array(
                t,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[spread(t, chain) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression;
        }
        _ => {
            chain = call_method(
                t,
                chain,
                string_view::of(c"toArray"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression;
        }
    }
    // Iterator.zip with mode "strict" throws for iterables of other lengths,
    // and the callbacks can throw.
    CodeGen::declare_maybe_guarded(cg, out, chain, JsType::Array, string_view::of(c"r"), 1.0);
    true
}

pub static ANY_ITERABLE_VARIABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_any_iterable_variable_chance() {
    Tunable::construct(
        ANY_ITERABLE_VARIABLE_CHANCE.p(),
        string_view::of(c"codegen.any_iterable.variable_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an iterable is a visible variable of an iterable type"),
    );
}

pub static ANY_ITERABLE_MAX_PAIRS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_any_iterable_max_pairs() {
    Tunable::construct(
        ANY_ITERABLE_MAX_PAIRS.p(),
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
pub unsafe fn any_iterable(cg: *mut CodeGen) -> *mut Expression {
    let r = CodeGen::rng(cg);
    let t = CodeGen::tree(cg);
    if Random::chance(r, Tunable::call(ANY_ITERABLE_VARIABLE_CHANCE.p())) {
        let id = CodeGen::variable(
            cg,
            *(ANY_ITERABLE_TYPES.p() as *const JsType)
                .add(Random::index(r, rt::len(ANY_ITERABLE_TYPES.p()) / size_of::<JsType>())),
        );
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    match Random::index(r, 7) {
        0 => CodeGen::string(cg),
        1 => make(
            t,
            ast_builder::id(t, string_view::of(c"Set")) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::array_literal(cg, 1)]),
            ))
            .0,
        ) as *mut Expression,
        2 => {
            rt::scoped!(
                vector<*mut Expression, allocator<*mut Expression>>,
                pairs = vector::<*mut Expression, allocator<*mut Expression>>::new()
            );
            let n = Random::small_count(r, Tunable::as_int(ANY_ITERABLE_MAX_PAIRS.p()), 0.5);
            for _ in 0..n {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    &raw mut pairs,
                    array(
                        t,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                            initializer_list::of(&[
                                CodeGen::value(cg, JsType::Unknown, 1),
                                CodeGen::value(cg, JsType::Unknown, 1),
                            ]),
                        ))
                        .0,
                    ) as *mut Expression,
                );
            }
            make(
                t,
                ast_builder::id(t, string_view::of(c"Map")) as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[array(
                        t,
                        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(
                            &raw mut pairs,
                        ))
                        .0,
                    ) as *mut Expression]),
                ))
                .0,
            ) as *mut Expression
        }
        3 => {
            let mut base = CodeGen::variable(cg, JsType::Array) as *mut Expression;
            if base.is_null() {
                base = CodeGen::array_literal(cg, 1);
            }
            call_method(
                t,
                base,
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[c"keys".as_ptr(), c"values".as_ptr(), c"entries".as_ptr()]),
                )),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression
        }
        4 => {
            // A generator object of a new generator function.
            let fn_ = function(
                t,
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[
                        CodeGen::stmt(cg, yield_(t, CodeGen::value(cg, JsType::Unknown, 1), false) as *mut Expression),
                        CodeGen::stmt(cg, yield_(t, CodeGen::array_literal(cg, 1), true) as *mut Expression),
                    ]),
                ))
                .0,
                false,
                true,
            );
            call(
                t,
                fn_ as *mut Expression,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ) as *mut Expression
        }
        5 => make(
            t,
            ast_builder::id(
                t,
                string_view::from_s(Random::pick_initializer_list::<*const i8>(
                    r,
                    initializer_list::<*const i8>::of(&[
                        c"Uint8Array".as_ptr(),
                        c"Float64Array".as_ptr(),
                        c"Int16Array".as_ptr(),
                    ]),
                )),
            ) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::array_literal(cg, 1)]),
            ))
            .0,
        ) as *mut Expression,
        _ => CodeGen::array_literal(cg, 1),
    }
}

pub static ANY_ITERABLE_TYPES: rt::Const<[JsType; 5]> =
    rt::Const::new([JsType::Array, JsType::String, JsType::Map, JsType::Set, JsType::TypedArray]);

/// Generators for program shapes that Fuzzilli makes and the other generators
/// do not make. They make imitations of values, literal factories, number
/// chains, control flow shapes, well-known symbol hooks and iterator chains.
pub unsafe fn shapes_generators(ret: *mut vector<ShapesGenerator, allocator<ShapesGenerator>>) {
    *ret = vector::<ShapesGenerator, allocator<ShapesGenerator>>::from_initializer_list(initializer_list::of(&[
        ShapesGenerator {
            name: c"Imitation".as_ptr(),
            description:
                c"a stand-in for a value: valueOf/toPrimitive hook, proxy, subclass instance or __proto__ literal"
                    .as_ptr(),
            weight: 1.5,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_imitation),
        },
        ShapesGenerator {
            name: c"LiteralFactory".as_ptr(),
            description: c"function mk(a) { ...; return {x: a}; } called 5-10 times in a loop".as_ptr(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_literal_factory),
        },
        ShapesGenerator {
            name: c"NumberChain".as_ptr(),
            description: c"3-7 dependent let statements with arithmetic, bitwise, shift and Math operations".as_ptr(),
            weight: 2.0,
            requirements: GenRequirement::NoRequirement as u32,
            fn_: Some(gen_number_chain),
        },
        ShapesGenerator {
            name: c"TryFinally".as_ptr(),
            description: c"try { try {...} finally {...} } catch {}: a catch-less try/finally in a guard".as_ptr(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_try_finally),
        },
        ShapesGenerator {
            name: c"ComplexForLoop".as_ptr(),
            description: c"for (let i = 0, j = n; ; i++, j--) with several variables or an empty part".as_ptr(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_complex_for_loop),
        },
        ShapesGenerator {
            name: c"LabeledLoops".as_ptr(),
            description: c"L1: for (...) { L2: while (...) { if (c) continue L1; } } and break L from nested blocks"
                .as_ptr(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_labeled_loops),
        },
        ShapesGenerator {
            name: c"SymbolHook".as_ptr(),
            description: c"o[Symbol.split] = function(s, l) {...} for the 15 well-known symbols, then a use".as_ptr(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_symbol_hook),
        },
        ShapesGenerator {
            name: c"IteratorChain".as_ptr(),
            description: c"Iterator.from(x).map(f).take(n).toArray(), Iterator.zip([a, b], {mode})".as_ptr(),
            weight: 1.0,
            requirements: GenRequirement::Recursive as u32,
            fn_: Some(gen_iterator_chain),
        },
    ]));
}
