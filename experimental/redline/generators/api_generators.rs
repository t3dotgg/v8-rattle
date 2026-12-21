// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/api_generators.cc, experimental/redline/generators/api_generators.h

use std::marker::PhantomData;
use crate::experimental::redline::copies::lib::vector::erase_if;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, binary, block, bool_, call, call_method, counted_loop, for_of, function,
    function_decl, id, if_, index, make, member, method, num, object, return_, str_, throw, try_, unary, yield_,
};
use crate::experimental::redline::core_::builder::{JsType, Variable, js_type};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ArrowFunctionExpression, AssignOp, AssignmentExpression, BinaryOp, CallExpression, Expression, FunctionData,
    FunctionDeclaration, FunctionExpression, Identifier, MemberExpression, Statement, UnaryOp, VariableDeclarator,
    VariableKind,
};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement};
use crate::lib::algorithm::find_ptr_wrap_iter;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorStringViewI32, vector};
use rt::{Place as _, Ptr, Text as _};

/// One generator of api_generators.cc. GeneratorSet::CreateDefault() registers
/// these entries after the generators of generators.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiGenerator {
    pub name: Ptr<i8>,
    pub description: Ptr<i8>,
    pub weight: f64,
    pub requirements: u32,
    pub fn_: Option<
        unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) -> bool,
    >,
}

pub unsafe fn push_all(
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    statements: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    out.insert_copy_with_last(__wrap_iter::from_ptr(out.end_mut()), statements.begin(), statements.end());
}

/// The name that the last cg.Declare() registered. Declare() puts the new
/// variable at the front of the visible list.
pub unsafe fn last_declared(ctx: Ptr<GenContext>) -> string_view { ctx.visible.front().name }

/// A parameter of a new function, with the type that its body sees.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Param {
    pub name: string_view,
    pub type_: JsType,
}

/// The context of the body of a new function at `at`. The body sees the
/// parameters.
pub unsafe fn function_context(
    ret: Ptr<GenContext>,
    at: Ptr<GenContext>,
    arrow: bool,
    is_async: bool,
    is_generator: bool,
    params: Ptr<vector<Param, allocator<Param>>>,
) {
    at.nested(ret, true, arrow, is_async, is_generator);
    let _nested = rt::guard(ret);
    for p in rt::each(params.begin().__i, params.end().__i) {
        ret.declare(p.name, p.type_, false);
    }
    core::mem::forget(_nested);
}

/// A function expression or an arrow function with `params` and `body`.
pub unsafe fn make_function(
    t: Ptr<Tree>,
    arrow: bool,
    is_async: bool,
    params: Ptr<vector<Param, allocator<Param>>>,
    body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> Ptr<Expression> {
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    names.reserve(params.size());
    for p in rt::each(params.begin().__i, params.end().__i) {
        names.push_back_copy(p.name);
    }
    if arrow {
        return ast_builder::arrow(
            t,
            Ptr::to(&mut rt::scoped(vector::new_move(names.p())).0),
            Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
            is_async,
        )
        .cast();
    }
    function(
        t,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(&mut rt::scoped(vector::new_move(names.p())).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        is_async,
        false,
    )
    .cast()
}

/// A number, string, boolean, null or undefined literal.
pub unsafe fn primitive_literal(c: Ptr<CodeGen>) -> Ptr<Expression> {
    c.literal(c.rng().pick_initializer_list(initializer_list::of(&[
        js_type::NUMBER,
        js_type::STRING,
        js_type::BOOLEAN,
        js_type::NULLISH,
    ])))
}

/// A visible variable or a primitive literal. This expression cannot throw.
pub unsafe fn plain_value(c: Ptr<CodeGen>) -> Ptr<Expression> {
    if c.rng().coin() {
        let id = c.variable(js_type::UNKNOWN);
        if !id.is_null() {
            return id.cast();
        }
    }
    primitive_literal(c)
}

/// The names of the program functions around the insertion point of `ctx`:
/// `function f() {}`, `let f = function() {}` and `f = () => {}`.
pub unsafe fn enclosing_function_names(ret: Ptr<vector<string_view, allocator<string_view>>>, ctx: Ptr<GenContext>) {
    *ret.m() = vector::new();
    let _names = rt::guard(ret);
    let mut node = ctx.slot.owner;
    while !node.is_null() {
        'next: {
            let mut function: Ptr<FunctionData> = Ptr::null();
            let declaration = node.as_mut::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>();
            if !declaration.is_null() {
                function = if declaration.is_null() {
                    Ptr::null()
                } else {
                    declaration.cast::<u8>().add(size_of::<Statement>()).cast()
                };
            } else {
                let expression = node.as_mut::<FunctionExpression, { FunctionExpression::KIND as u8 }>();
                if !expression.is_null() {
                    function = if expression.is_null() {
                        Ptr::null()
                    } else {
                        expression.cast::<u8>().add(size_of::<Expression>()).cast()
                    };
                } else {
                    let arrow = node.as_mut::<ArrowFunctionExpression, { ArrowFunctionExpression::KIND as u8 }>();
                    if !arrow.is_null() {
                        function = if arrow.is_null() {
                            Ptr::null()
                        } else {
                            arrow.cast::<u8>().add(size_of::<Expression>()).cast()
                        };
                    }
                }
            }
            if function.is_null() {
                break 'next;
            }
            if !function.name.is_null() {
                ret.push_back_copy(function.name.name);
            }
            let parent = ctx.builder.parent_of(node);
            if parent.is_null() {
                break 'next;
            }
            let declarator = parent.as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>();
            if !declarator.is_null() {
                let id = declarator.target.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                if !id.is_null() {
                    ret.push_back_copy(id.name);
                }
            } else {
                let assignment = parent.as_mut::<AssignmentExpression, { AssignmentExpression::KIND as u8 }>();
                if !assignment.is_null() {
                    let id = assignment.left.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                    if !id.is_null() {
                        ret.push_back_copy(id.name);
                    }
                }
            }
        }
        node = ctx.builder.parent_of(node);
    }
    core::mem::forget(_names);
}

/// Makes the program functions around the insertion point invisible in
/// `later`, a context for code that runs in a later job. A call of such a
/// function there can start the same job again, without end, and the program
/// then times out.
pub unsafe fn hide_enclosing_functions(later: Ptr<GenContext>) {
    rt::object!(vector<string_view, allocator<string_view>>, names = enclosing_function_names(later));
    if names.empty() {
        return;
    }
    erase_if(later.visible.p(), move |v: Ptr<Variable>| {
        !eq_wrap_iter(find_ptr_wrap_iter(names.begin(), names.end(), v.name.p()), names.end())
    });
}

// --- PromiseOps
// ------------------------------------------------------------------

pub static PROMISE_OPS_MAX_SHAPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_shapes() {
    PROMISE_OPS_MAX_SHAPES.p().construct(
        string_view::of(c"generators.PromiseOps.max_shapes"),
        2.0,
        1.0,
        16.0,
        string_view::of(c"most promise shapes in one invocation"),
    );
}

pub static PROMISE_OPS_EXECUTOR_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_executor_weight() {
    PROMISE_OPS_EXECUTOR_WEIGHT.p().construct(
        string_view::of(c"generators.PromiseOps.executor_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of new Promise(executor) with a generated executor"),
    );
}

pub static PROMISE_OPS_COMBINATOR_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_combinator_weight() {
    PROMISE_OPS_COMBINATOR_WEIGHT.p().construct(
        string_view::of(c"generators.PromiseOps.combinator_weight"),
        1.5,
        0.0,
        1e02,
        string_view::of(c"weight of Promise.all, allSettled, any, race and withResolvers"),
    );
}

pub static PROMISE_OPS_CHAIN_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_chain_weight() {
    PROMISE_OPS_CHAIN_WEIGHT.p().construct(
        string_view::of(c"generators.PromiseOps.chain_weight"),
        1.5,
        0.0,
        1e02,
        string_view::of(c"weight of then, catch and finally chains"),
    );
}

pub static PROMISE_OPS_FROM_ASYNC_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_from_async_weight() {
    PROMISE_OPS_FROM_ASYNC_WEIGHT.p().construct(
        string_view::of(c"generators.PromiseOps.from_async_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of Array.fromAsync"),
    );
}

pub static PROMISE_OPS_FOR_AWAIT_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_for_await_weight() {
    PROMISE_OPS_FOR_AWAIT_WEIGHT.p().construct(
        string_view::of(c"generators.PromiseOps.for_await_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of for await loops"),
    );
}

pub static PROMISE_OPS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_statements() {
    PROMISE_OPS_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.PromiseOps.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most generated statements in an executor, a callback, a then method or a loop body"),
    );
}

pub static PROMISE_OPS_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_arrow_chance() {
    PROMISE_OPS_ARROW_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.arrow_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an executor or a callback is an arrow function"),
    );
}

pub static PROMISE_OPS_ASYNC_CALLBACK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_async_callback_chance() {
    PROMISE_OPS_ASYNC_CALLBACK_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.async_callback_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a callback is an async function"),
    );
}

pub static PROMISE_OPS_REJECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_reject_chance() {
    PROMISE_OPS_REJECT_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.reject_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an executor, a thenable or a new promise rejects instead of resolving"),
    );
}

pub static PROMISE_OPS_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_throw_chance() {
    PROMISE_OPS_THROW_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.throw_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that an executor, a thenable or a callback throws"),
    );
}

pub static PROMISE_OPS_SILENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_silent_chance() {
    PROMISE_OPS_SILENT_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.silent_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a thenable never calls back"),
    );
}

pub static PROMISE_OPS_VISIBLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_visible_chance() {
    PROMISE_OPS_VISIBLE_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.visible_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability to use a visible promise, if there is one, instead of a new promise"),
    );
}

pub static PROMISE_OPS_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_elements() {
    PROMISE_OPS_MAX_ELEMENTS.p().construct(
        string_view::of(c"generators.PromiseOps.max_elements"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most elements in an array of promises, thenables and values"),
    );
}

pub static PROMISE_OPS_PROMISE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_promise_element_chance() {
    PROMISE_OPS_PROMISE_ELEMENT_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.promise_element_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that an element of such an array is a promise"),
    );
}

pub static PROMISE_OPS_THENABLE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_thenable_element_chance() {
    PROMISE_OPS_THENABLE_ELEMENT_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.thenable_element_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that an element of such an array that is not a promise is a thenable"),
    );
}

pub static PROMISE_OPS_WITH_RESOLVERS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_with_resolvers_chance() {
    PROMISE_OPS_WITH_RESOLVERS_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.with_resolvers_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(
            c"probability of Promise.withResolvers() and a later resolve or reject call instead of a combinator",
        ),
    );
}

pub static PROMISE_OPS_MAX_LINKS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_links() {
    PROMISE_OPS_MAX_LINKS.p().construct(
        string_view::of(c"generators.PromiseOps.max_links"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most then, catch and finally links in a chain"),
    );
}

pub static PROMISE_OPS_RETURN_THENABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_return_thenable_chance() {
    PROMISE_OPS_RETURN_THENABLE_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.return_thenable_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a callback returns a thenable"),
    );
}

pub static PROMISE_OPS_RETURN_PROMISE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_return_promise_chance() {
    PROMISE_OPS_RETURN_PROMISE_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.return_promise_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a callback returns a promise"),
    );
}

pub static PROMISE_OPS_HANDLED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_handled_chance() {
    PROMISE_OPS_HANDLED_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.handled_chance"),
        0.95,
        0.0,
        1.0,
        string_view::of(c"probability that a promise gets a last handler that cannot throw: .catch(f) or .then(f, g)"),
    );
}

pub static PROMISE_OPS_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_declare_chance() {
    PROMISE_OPS_DECLARE_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.declare_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the resulting promise is declared for later generators"),
    );
}

pub static PROMISE_OPS_MAX_YIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_yields() {
    PROMISE_OPS_MAX_YIELDS.p().construct(
        string_view::of(c"generators.PromiseOps.max_yields"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most yields in a new async generator"),
    );
}

pub static PROMISE_OPS_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_params() {
    PROMISE_OPS_MAX_PARAMS.p().construct(
        string_view::of(c"generators.PromiseOps.max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of a new async generator"),
    );
}

pub static PROMISE_OPS_MAPPER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_mapper_chance() {
    PROMISE_OPS_MAPPER_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.mapper_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that Array.fromAsync gets a mapping function"),
    );
}

pub static PROMISE_OPS_ARRAY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_array_chance() {
    PROMISE_OPS_ARRAY_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.array_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(
            c"probability that Array.fromAsync or for await iterates an array instead of an async generator",
        ),
    );
}

pub static PROMISE_OPS_DIRECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_direct_chance() {
    PROMISE_OPS_DIRECT_CHANCE.p().construct(
        string_view::of(c"generators.PromiseOps.direct_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that for await in an async function is not in a new async arrow function"),
    );
}

pub unsafe fn promise_body_count(r: Ptr<Random>) -> i32 {
    1i32.wrapping_add(r.small_count(PROMISE_OPS_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5))
}

/// `Promise.name(args)`.
pub unsafe fn promise_call(
    t: Ptr<Tree>,
    name: string_view,
    args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<Expression> {
    call_method(t, id(t, string_view::of(c"Promise")).cast(), name, Ptr::to(&mut rt::scoped(vector::new_move(args)).0))
        .cast()
}

/// The last statement of an executor or of a then method: a call of `resolve`
/// or `reject`, or a throw. It is nullptr for a then method that never calls
/// back.
pub unsafe fn settle(
    nested: Ptr<GenContext>,
    mut resolve: string_view,
    mut reject: string_view,
    may_be_silent: bool,
) -> Ptr<Statement> {
    let r = nested.rng();
    let t = nested.tree();
    let inner = CodeGen::new(nested);
    if may_be_silent && r.chance(PROMISE_OPS_SILENT_CHANCE.p().call()) {
        return Ptr::null();
    }
    if r.chance(PROMISE_OPS_THROW_CHANCE.p().call()) {
        return throw(t, inner.value(js_type::UNKNOWN, 1)).cast();
    }
    let callee = *if r.chance(PROMISE_OPS_REJECT_CHANCE.p().call()) { reject.p() } else { resolve.p() };
    inner.stmt(
        call(
            t,
            id(t, callee).cast(),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    inner.value(js_type::UNKNOWN, 1)
                ])))
                .0,
            ),
        )
        .cast(),
    )
}

/// `new Promise((resolve, reject) => {...})` with a generated body, then a
/// resolve or reject call or a throw.
pub unsafe fn new_promise(at: Ptr<GenContext>) -> Ptr<Expression> {
    let r = at.rng();
    let t = at.tree();
    let arrow = r.chance(PROMISE_OPS_ARROW_CHANCE.p().call());
    rt::scoped!(vector<Param, allocator<Param>>, params = vector::<Param, allocator<Param>>::from_initializer_list_param(initializer_list::of(&[Param { name: at.builder.fresh_name(string_view::of(c"resolve")), type_: js_type::FUNCTION }, Param { name: at.builder.fresh_name(string_view::of(c"reject")), type_: js_type::FUNCTION }])));
    rt::object!(GenContext, nested = function_context(at, arrow, false, false, params.p()));
    let inner = CodeGen::new(nested);
    rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, body = inner.body(nested, promise_body_count(r)));
    body.push_back_move(settle(nested, params.index(0).name, params.index(1).name, false));
    make(
        t,
        id(t, string_view::of(c"Promise")).cast(),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[make_function(
                t,
                arrow,
                false,
                params.p(),
                Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
            )])))
            .0,
        ),
    )
    .cast()
}

/// `{ then(resolve, reject) {...} }` with a generated body, then a resolve or
/// reject call, a throw or nothing.
pub unsafe fn thenable(at: Ptr<GenContext>) -> Ptr<Expression> {
    let t = at.tree();
    rt::scoped!(vector<Param, allocator<Param>>, params = vector::<Param, allocator<Param>>::from_initializer_list_param(initializer_list::of(&[Param { name: at.builder.fresh_name(string_view::of(c"r")), type_: js_type::FUNCTION }, Param { name: at.builder.fresh_name(string_view::of(c"j")), type_: js_type::FUNCTION }])));
    rt::object!(GenContext, nested = function_context(at, false, false, false, params.p()));
    nested.m().syntax.in_method = true;
    hide_enclosing_functions(nested);
    let inner = CodeGen::new(nested);
    rt::object!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = inner.body(nested, promise_body_count(at.rng()))
    );
    let end = settle(nested, params.index(0).name, params.index(1).name, true);
    if !end.is_null() {
        body.push_back_copy(end);
    }
    let then = function(
        t,
        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                params.index(0).name,
                params.index(1).name,
            ])))
            .0,
        ),
        Ptr::to(&mut rt::scoped(vector::new_move(body)).0),
        false,
        false,
    );
    object(
        t,
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[method(
                t,
                string_view::of(c"then"),
                then,
            )
            .cast()])))
            .0,
        ),
    )
    .cast()
}

/// A promise for code at `at`: a visible promise, Promise.resolve(v),
/// Promise.reject(e) or a new promise. With `may_reject` false, it is only a
/// visible promise or Promise.resolve(v). A loop over an array stops at the
/// first rejection, and the next rejections then stay unhandled.
pub unsafe fn some_promise(at: Ptr<GenContext>, may_reject: bool) -> Ptr<Expression> {
    let r = at.rng();
    let t = at.tree();
    let c = CodeGen::new(at);
    if r.chance(PROMISE_OPS_VISIBLE_CHANCE.p().call()) {
        let p = c.variable(js_type::PROMISE);
        if !p.is_null() {
            return p.cast();
        }
    }
    if !may_reject || r.coin() {
        return promise_call(
            t,
            string_view::of(c"resolve"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[c.value(js_type::UNKNOWN, 1)]))).0,
            ),
        );
    }
    if r.chance(PROMISE_OPS_REJECT_CHANCE.p().call()) {
        return promise_call(
            t,
            string_view::of(c"reject"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[c.value(js_type::UNKNOWN, 1)]))).0,
            ),
        );
    }
    new_promise(at)
}

/// An array of promises, thenables and values.
pub unsafe fn promise_array(at: Ptr<GenContext>, may_reject: bool) -> Ptr<Expression> {
    let r = at.rng();
    let c = CodeGen::new(at);
    let count: i32 = 1i32.wrapping_add(r.small_count(PROMISE_OPS_MAX_ELEMENTS.p().as_int().wrapping_sub(1), 0.5));
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        elements = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
    );
    for _ in 0..count {
        if r.chance(PROMISE_OPS_PROMISE_ELEMENT_CHANCE.p().call()) {
            elements.push_back_move(some_promise(at, may_reject));
        } else if r.chance(PROMISE_OPS_THENABLE_ELEMENT_CHANCE.p().call()) {
            elements.push_back_move(thenable(at));
        } else {
            elements.push_back_move(c.value(js_type::UNKNOWN, 1));
        }
    }
    array(at.tree(), Ptr::to(&mut rt::scoped(vector::new_move(elements.p())).0)).cast()
}

/// The last statement of a callback: it returns a value, a thenable or a
/// promise, or it throws.
pub unsafe fn callback_end(nested: Ptr<GenContext>) -> Ptr<Statement> {
    let r = nested.rng();
    let t = nested.tree();
    let inner = CodeGen::new(nested);
    if r.chance(PROMISE_OPS_THROW_CHANCE.p().call()) {
        return throw(t, inner.value(js_type::UNKNOWN, 1)).cast();
    }
    if r.chance(PROMISE_OPS_RETURN_THENABLE_CHANCE.p().call()) {
        return return_(t, thenable(nested)).cast();
    }
    if r.chance(PROMISE_OPS_RETURN_PROMISE_CHANCE.p().call()) {
        return return_(t, some_promise(nested, true)).cast();
    }
    return_(t, inner.value(js_type::UNKNOWN, 1)).cast()
}

/// A callback of a then, catch or finally link, or a mapping function: a
/// generated body and callback_end().
pub unsafe fn callback(at: Ptr<GenContext>, param_count: i32) -> Ptr<Expression> {
    let r = at.rng();
    let arrow = r.chance(PROMISE_OPS_ARROW_CHANCE.p().call());
    let is_async = r.chance(PROMISE_OPS_ASYNC_CALLBACK_CHANCE.p().call());
    rt::scoped!(vector<Param, allocator<Param>>, params = vector::<Param, allocator<Param>>::new());
    for _ in 0..param_count {
        params.push_back(Ptr::to(&mut Param {
            name: at.builder.fresh_name(string_view::of(c"x")),
            type_: js_type::UNKNOWN,
        }));
    }
    rt::object!(GenContext, nested = function_context(at, arrow, is_async, false, params.p()));
    hide_enclosing_functions(nested);
    let inner = CodeGen::new(nested);
    rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, body = inner.body(nested, promise_body_count(r)));
    body.push_back_move(callback_end(nested));
    make_function(at.tree(), arrow, is_async, params.p(), Ptr::to(&mut rt::scoped(vector::new_move(body)).0))
}

/// `promise.then(f).catch(g).finally(h)`: 1-3 links with generated callbacks.
pub unsafe fn chain(at: Ptr<GenContext>, mut promise: Ptr<Expression>) -> Ptr<Expression> {
    let r = at.rng();
    let t = at.tree();
    let links: i32 = 1i32.wrapping_add(r.small_count(PROMISE_OPS_MAX_LINKS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..links {
        match r.index(4) {
            0 => {
                promise = call_method(
                    t,
                    promise,
                    string_view::of(c"then"),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[callback(at, 1)]))).0),
                )
                .cast();
            }
            1 => {
                promise = call_method(
                    t,
                    promise,
                    string_view::of(c"then"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            callback(at, 1),
                            callback(at, 1),
                        ])))
                        .0,
                    ),
                )
                .cast();
            }
            2 => {
                promise = call_method(
                    t,
                    promise,
                    string_view::of(c"catch"),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[callback(at, 1)]))).0),
                )
                .cast();
            }
            _ => {
                promise = call_method(
                    t,
                    promise,
                    string_view::of(c"finally"),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[callback(at, 0)]))).0),
                )
                .cast();
            }
        }
    }
    promise
}

/// `promise.catch(e => e)` or `promise.then(v => v, e => e)`. These handlers
/// cannot throw, thus the result does not reject.
pub unsafe fn handled(at: Ptr<GenContext>, promise: Ptr<Expression>) -> Ptr<Expression> {
    let r = at.rng();
    let t = at.tree();
    let mut c = CodeGen::new(at);
    let e = at.builder.fresh_name(string_view::of(c"e"));
    let result: Ptr<Expression> = if r.coin() { id(t, e).cast() } else { plain_value(c.p()) };
    let on_rejected = arrow_expr(
        t,
        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[e]))).0),
        result,
        false,
    )
    .cast::<Expression>();
    if r.coin() {
        return call_method(
            t,
            promise,
            string_view::of(c"catch"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[on_rejected]))).0),
        )
        .cast();
    }
    let v = at.builder.fresh_name(string_view::of(c"v"));
    call_method(
        t,
        promise,
        string_view::of(c"then"),
        Ptr::to(
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                arrow_expr(
                    t,
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[v]))).0),
                    id(t, v).cast(),
                    false,
                )
                .cast(),
                on_rejected,
            ])))
            .0,
        ),
    )
    .cast()
}

/// Appends `promise` as a declaration or as a statement. Most of the time, the
/// promise first gets a last handler.
pub unsafe fn emit_promise(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    mut promise: Ptr<Expression>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    if r.chance(PROMISE_OPS_HANDLED_CHANCE.p().call()) {
        promise = handled(ctx, promise);
    }
    if r.chance(PROMISE_OPS_DECLARE_CHANCE.p().call()) {
        out.push_back_move(cg.declare(promise, js_type::PROMISE, string_view::of(c"p")));
    } else {
        out.push_back_move(cg.stmt(promise));
    }
}

/// `const w = Promise.withResolvers()` and a chain on w.promise. The call of
/// w.resolve(v) or w.reject(e) goes to `deferred`, after the other shapes.
pub unsafe fn with_resolvers(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    deferred: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    let t = ctx.tree();
    out.push_back_move(cg.declare(
        promise_call(
            t,
            string_view::of(c"withResolvers"),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        ),
        js_type::OBJECT,
        string_view::of(c"w"),
    ));
    let w = last_declared(ctx);
    let mut promise = member(t, id(t, w).cast(), string_view::of(c"promise")).cast::<Expression>();
    if r.coin() {
        promise = chain(ctx, promise);
    }
    emit_promise(ctx, cg, promise, out);
    let settle: Ptr<i8> = if r.chance(PROMISE_OPS_REJECT_CHANCE.p().call()) { c"reject".p() } else { c"resolve".p() };
    let value = cg.value(js_type::UNKNOWN, 1);
    deferred.push_back_move(
        cg.stmt(
            call_method(
                t,
                id(t, w).cast(),
                string_view::from_value(settle),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[value]))).0),
            )
            .cast(),
        ),
    );
}

/// `async function* g(a) {...}` with generated statements and 1-3 yields of
/// generated values. Declares g at `ctx`, and returns its name and its number
/// of parameters.
pub unsafe fn async_generator(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    param_count: Ptr<i32>,
) -> string_view {
    let r = ctx.rng();
    let t = ctx.tree();
    let name = ctx.builder.fresh_name(string_view::of(c"g"));
    rt::object!(GenContext, nested = ctx.nested(true, false, true, true));
    hide_enclosing_functions(nested);
    let np = r.range(0, PROMISE_OPS_MAX_PARAMS.p().as_int() as isize) as i32;
    rt::object!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        params = cg.parameters(nested, np, string_view::of(c"a"), Ptr::null(), Ptr::null())
    );
    let inner = CodeGen::new(nested);
    // The statements and the yields come in program order. Thus a yield can
    // use the variables of the statements before it.
    let mut statements = r.small_count(PROMISE_OPS_MAX_STATEMENTS.p().as_int(), 0.5);
    let mut yields: i32 = 1i32.wrapping_add(r.small_count(PROMISE_OPS_MAX_YIELDS.p().as_int().wrapping_sub(1), 0.5));
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    while statements.wrapping_add(yields) > 0 {
        if r.index(statements.wrapping_add(yields) as usize) < statements as usize {
            {
                rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, t_2 = inner.body(nested, 1));
                push_all(body.p(), t_2);
            }
            statements = statements.wrapping_sub(1);
        } else {
            body.push_back_move(inner.stmt(yield_(t, inner.value(js_type::UNKNOWN, 1), false).cast()));
            yields = yields.wrapping_sub(1);
        }
    }
    let fn_ = function_decl(
        t,
        name,
        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
        Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
        true,
        true,
    );
    fn_.base_function_data.params.assign_move(params);
    out.push_back_move(fn_.cast());
    ctx.declare(name, js_type::FUNCTION, false);
    *param_count.m() = np;
    name
}

/// The iterable of Array.fromAsync or of for await: a call of a new async
/// generator, or an array of promises, thenables and values.
pub unsafe fn async_source(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> Ptr<Expression> {
    if ctx.rng().chance(PROMISE_OPS_ARRAY_CHANCE.p().call()) {
        return promise_array(ctx, false);
    }
    let mut param_count: i32 = 0;
    let g = async_generator(ctx, cg, out, param_count.p());
    cg.call_with_arguments(id(ctx.tree(), g).cast(), param_count).cast()
}

/// `Array.fromAsync(source)`, sometimes with a mapping function.
pub unsafe fn from_async(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> Ptr<Expression> {
    let t = ctx.tree();
    rt::scoped!(
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        args = vector::from_initializer_list(initializer_list::of(&[async_source(ctx, cg, out)]))
    );
    if ctx.rng().chance(PROMISE_OPS_MAPPER_CHANCE.p().call()) {
        args.push_back_move(callback(ctx, 2));
    }
    call_method(
        t,
        id(t, string_view::of(c"Array")).cast(),
        string_view::of(c"fromAsync"),
        Ptr::to(&mut rt::scoped(vector::new_move(args.p())).0),
    )
    .cast()
}

/// `for await (const x of source) {...}` with a generated body. In an async
/// function, the loop can stay bare. Elsewhere it goes into a new async arrow
/// function that is called at once.
pub unsafe fn for_await(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    let t = ctx.tree();
    let source = async_source(ctx, cg, out);
    let loop_ = move |at: Ptr<GenContext>| -> Ptr<Statement> {
        let x = ctx.builder.fresh_name(string_view::of(c"x"));
        rt::object!(GenContext, body_ctx = at.inner(true, false));
        hide_enclosing_functions(body_ctx);
        body_ctx.declare(x, js_type::UNKNOWN, false);
        let body_cg = CodeGen::new(body_ctx);
        rt::object!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            body = body_cg.body(body_ctx, promise_body_count(r))
        );
        let kind: VariableKind = if r.coin() { VariableKind::Const } else { VariableKind::Let };
        for_of(
            t,
            kind,
            x,
            source,
            block(t, Ptr::to(&mut rt::scoped(vector::new_move(body)).0)).cast(),
            /* is_await= */ true,
        )
        .cast()
    };
    if ctx.syntax.in_async && !ctx.syntax.in_static_block && r.chance(PROMISE_OPS_DIRECT_CHANCE.p().call()) {
        out.push_back_move(loop_(ctx));
        return;
    }
    rt::object!(GenContext, async_ctx = ctx.nested(true, true, true, false));
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::from_initializer_list(initializer_list::<Ptr<Statement>>::of(&[loop_(async_ctx)]))
    );
    emit_promise(
        ctx,
        cg,
        call(
            t,
            arrow(
                t,
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                true,
            )
            .cast(),
            Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
        )
        .cast(),
        out,
    );
}

/// Fuzzilli: PromiseGenerator (CodeGen/CodeGenerators.swift:3243) and
/// ForAwaitOfLoopGenerator (CodeGen/CodeGenerators.swift:2931). Fuzzilli gets
/// the combinators, the chains and Array.fromAsync from its typed builtins.
pub unsafe fn gen_promise_ops(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        deferred = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    let shapes: i32 = 1i32.wrapping_add(r.small_count(PROMISE_OPS_MAX_SHAPES.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..shapes {
        match {
            r.weighted(Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    PROMISE_OPS_EXECUTOR_WEIGHT.p().call(),
                    PROMISE_OPS_COMBINATOR_WEIGHT.p().call(),
                    PROMISE_OPS_CHAIN_WEIGHT.p().call(),
                    PROMISE_OPS_FROM_ASYNC_WEIGHT.p().call(),
                    PROMISE_OPS_FOR_AWAIT_WEIGHT.p().call(),
                ])))
                .0,
            ))
        } {
            0 => {
                emit_promise(ctx, cg, new_promise(ctx), out);
            }
            1 => {
                if r.chance(PROMISE_OPS_WITH_RESOLVERS_CHANCE.p().call()) {
                    with_resolvers(ctx, cg, out, deferred.p());
                } else {
                    let method = r.pick_initializer_list(initializer_list::of(&[
                        c"all".p(),
                        c"allSettled".p(),
                        c"any".p(),
                        c"race".p(),
                    ]));
                    emit_promise(
                        ctx,
                        cg,
                        promise_call(
                            ctx.tree(),
                            string_view::from_value(method),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[promise_array(
                                    ctx, true,
                                )])))
                                .0,
                            ),
                        ),
                        out,
                    );
                }
            }
            2 => {
                emit_promise(ctx, cg, chain(ctx, some_promise(ctx, true)), out);
            }
            3 => {
                emit_promise(ctx, cg, from_async(ctx, cg, out), out);
            }
            _ => {
                for_await(ctx, cg, out);
            }
        }
    }
    push_all(out, deferred.p());
    true
}

pub unsafe fn gen_promise_ops_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_promise_ops(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

// --- HostObjectDecl
// --------------------------------------------------------------

/// One shape by default. An interceptor object and an access-checked object
/// in the same program make every later execution slower (6 ms to about
/// 250 ms each). This continues until the d8 process respawns.
pub static HOST_OBJECT_DECL_MAX_SHAPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_shapes() {
    HOST_OBJECT_DECL_MAX_SHAPES.p().construct(
        string_view::of(c"generators.HostObjectDecl.max_shapes"),
        1.0,
        1.0,
        16.0,
        string_view::of(c"most host object shapes in one invocation"),
    );
}

pub static HOST_OBJECT_DECL_INTERCEPTOR_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_interceptor_weight() {
    HOST_OBJECT_DECL_INTERCEPTOR_WEIGHT.p().construct(
        string_view::of(c"generators.HostObjectDecl.interceptor_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of d8.test.createInterceptorObject"),
    );
}

pub static HOST_OBJECT_DECL_ACCESS_CHECKED_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_access_checked_weight() {
    HOST_OBJECT_DECL_ACCESS_CHECKED_WEIGHT.p().construct(
        string_view::of(c"generators.HostObjectDecl.access_checked_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of d8.test.createAccessCheckedObject and createAccessCheckedInterceptorObject"),
    );
}

pub static HOST_OBJECT_DECL_SET_POLICY_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_set_policy_weight() {
    HOST_OBJECT_DECL_SET_POLICY_WEIGHT.p().construct(
        string_view::of(c"generators.HostObjectDecl.set_policy_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of d8.test.setAccessPolicy"),
    );
}

pub static HOST_OBJECT_DECL_WITH_INTERCEPTOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_with_interceptor_chance() {
    HOST_OBJECT_DECL_WITH_INTERCEPTOR_CHANCE.p().construct(
        string_view::of(c"generators.HostObjectDecl.with_interceptor_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an access-checked object also has an interceptor"),
    );
}

pub static HOST_OBJECT_DECL_BOOLEAN_POLICY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_boolean_policy_chance() {
    HOST_OBJECT_DECL_BOOLEAN_POLICY_CHANCE.p().construct(
        string_view::of(c"generators.HostObjectDecl.boolean_policy_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an access policy is a boolean instead of a policy name"),
    );
}

pub static HOST_OBJECT_DECL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_statements() {
    HOST_OBJECT_DECL_MAX_STATEMENTS.p().construct(
        string_view::of(c"generators.HostObjectDecl.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most generated statements in an interceptor callback"),
    );
}

pub static HOST_OBJECT_DECL_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_arrow_chance() {
    HOST_OBJECT_DECL_ARROW_CHANCE.p().construct(
        string_view::of(c"generators.HostObjectDecl.arrow_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an interceptor callback is an arrow function"),
    );
}

pub static HOST_OBJECT_DECL_KEY_CHECK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_key_check_chance() {
    HOST_OBJECT_DECL_KEY_CHECK_CHANCE.p().construct(
        string_view::of(c"generators.HostObjectDecl.key_check_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an interceptor callback returns a special value for one property name"),
    );
}

pub static HOST_OBJECT_DECL_GUARD_BODY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_guard_body_chance() {
    HOST_OBJECT_DECL_GUARD_BODY_CHANCE.p().construct(
        string_view::of(c"generators.HostObjectDecl.guard_body_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the generated statements of an interceptor callback are in a try statement"),
    );
}

pub static HOST_OBJECT_DECL_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_ops() {
    HOST_OBJECT_DECL_MAX_OPS.p().construct(
        string_view::of(c"generators.HostObjectDecl.max_ops"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most property operations on a host object"),
    );
}

pub static HOST_OBJECT_DECL_UNGUARDED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_unguarded_chance() {
    HOST_OBJECT_DECL_UNGUARDED_CHANCE.p().construct(
        string_view::of(c"generators.HostObjectDecl.unguarded_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an operation on a host object that cannot throw is not in a try statement"),
    );
}

pub static HOST_OBJECT_DECL_LOOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_loop_chance() {
    HOST_OBJECT_DECL_LOOP_CHANCE.p().construct(
        string_view::of(c"generators.HostObjectDecl.loop_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that the operations on a host object are in a loop"),
    );
}

pub static HOST_OBJECT_DECL_MAX_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_iterations() {
    HOST_OBJECT_DECL_MAX_ITERATIONS.p().construct(
        string_view::of(c"generators.HostObjectDecl.max_iterations"),
        1e01,
        1.0,
        1e03,
        string_view::of(c"most iterations of that loop"),
    );
}

pub static HOST_OBJECT_DECL_VISIBLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_visible_chance() {
    HOST_OBJECT_DECL_VISIBLE_CHANCE.p().construct(
        string_view::of(c"generators.HostObjectDecl.visible_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that setAccessPolicy gets any visible variable, in a try statement"),
    );
}

pub static HOST_OBJECT_DECL_KNOWN_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_known_key_chance() {
    HOST_OBJECT_DECL_KNOWN_KEY_CHANCE.p().construct(
        string_view::of(c"generators.HostObjectDecl.known_key_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(
            c"probability that a load or an in check uses the special property name of the interceptor callback",
        ),
    );
}

/// A host object that this invocation made.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HostObject {
    pub name: string_view,
    /// True if setAccessPolicy accepts the object.
    pub access_checked: bool,
    /// True if a property operation on the object can throw.
    pub may_throw: bool,
    /// The property name that the interceptor callback checks, or empty.
    pub key: string_view,
}

impl HostObject {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { name: string_view::new(), access_checked: false, may_throw: false, key: string_view::new() }
    }
}

/// `d8.test.name(args)`.
pub unsafe fn d8_test_call(
    t: Ptr<Tree>,
    name: string_view,
    args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
) -> Ptr<Expression> {
    call_method(
        t,
        member(t, id(t, string_view::of(c"d8")).cast(), string_view::of(c"test")).cast(),
        name,
        Ptr::to(&mut rt::scoped(vector::new_move(args)).0),
    )
    .cast()
}

/// The interceptor callback of a host object: a function of the property name
/// with generated statements. It returns a visible value or a literal.
/// Sets *may_throw if the callback can throw, and *key to the property name
/// that it checks. Fuzzilli: buildInterceptorCallback
/// (Profiles/V8CommonProfile.swift:360).
pub unsafe fn interceptor_callback(
    ctx: Ptr<GenContext>,
    may_throw: Ptr<bool>,
    key: Ptr<string_view>,
) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = ctx.tree();
    let arrow = r.chance(HOST_OBJECT_DECL_ARROW_CHANCE.p().call());
    rt::scoped!(vector<Param, allocator<Param>>, params = vector::<Param, allocator<Param>>::from_initializer_list_param(initializer_list::of(&[Param { name: ctx.builder.fresh_name(string_view::of(c"k")), type_: js_type::UNKNOWN }])));
    rt::object!(GenContext, nested = function_context(ctx, arrow, false, false, params.p()));
    // The receiver of a plain callback is the host object. A load of this.p
    // in the callback calls the callback again, without end.
    nested.m().syntax.has_this = false;
    // Property operations call the callback later, also in other jobs.
    hide_enclosing_functions(nested);
    let mut inner = CodeGen::new(nested);
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    *key.m() = string_view::new();
    if r.chance(HOST_OBJECT_DECL_KEY_CHECK_CHANCE.p().call()) {
        *key.m() = inner.property_name();
        let test = binary(t, BinaryOp::StrictEq, id(t, params.index(0).name).cast(), str_(t, *key).cast())
            .cast::<Expression>();
        body.push_back_move(if_(t, test, return_(t, plain_value(inner.p())).cast(), Ptr::null()).cast());
    }
    let count: i32 =
        1i32.wrapping_add(r.small_count(HOST_OBJECT_DECL_MAX_STATEMENTS.p().as_int().wrapping_sub(1), 0.5));
    *may_throw.m() = !r.chance(HOST_OBJECT_DECL_GUARD_BODY_CHANCE.p().call());
    if *may_throw {
        rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, t_2 = inner.body(nested, count));
        push_all(body.p(), t_2);
    } else {
        // The return statement must not see the variables of the try block.
        rt::object!(block = GenContext::construct_copy(nested));
        let block_cg = CodeGen::new(block);
        rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, t_2 = block_cg.body(block, count));
        let a = ctx.builder.fresh_name(string_view::of(c"e"));
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            t_3 = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        body.push_back_move(try_(t, t_2, a, t_3.p(), Ptr::null()).cast());
    }
    body.push_back_move(return_(t, plain_value(inner.p())).cast());
    make_function(t, arrow, false, params.p(), Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0))
}

/// An access policy that d8 accepts: true, false, "same-context" or
/// "security-token". Sets *denies for false, which stops all access.
/// Fuzzilli: buildAccessCheck (Profiles/V8CommonProfile.swift:353).
pub unsafe fn access_policy(ctx: Ptr<GenContext>, denies: Ptr<bool>) -> Ptr<Expression> {
    let r = ctx.rng();
    let t = ctx.tree();
    if r.chance(HOST_OBJECT_DECL_BOOLEAN_POLICY_CHANCE.p().call()) {
        let allow = r.coin();
        *denies.m() = !allow;
        return bool_(t, allow).cast();
    }
    *denies.m() = false;
    str_(t, if r.coin() { string_view::of(c"same-context") } else { string_view::of(c"security-token") }).cast()
}

/// A key for a load or an `in` check on `object`.
pub unsafe fn host_object_key(c: Ptr<CodeGen>, object: Ptr<HostObject>) -> Ptr<Expression> {
    if !object.key.empty() && c.rng().chance(HOST_OBJECT_DECL_KNOWN_KEY_CHANCE.p().call()) {
        return str_(c.tree(), object.key).cast();
    }
    if c.rng().coin() { str_(c.tree(), c.property_name()).cast() } else { c.key() }
}

/// 1-3 property loads, stores, `in` checks, removes or key lists on `object`,
/// sometimes in a loop. An operation that can throw is in a try statement.
pub unsafe fn host_object_ops(
    ctx: Ptr<GenContext>,
    object: Ptr<HostObject>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) {
    let r = ctx.rng();
    let t = ctx.tree();
    let loop_ = r.chance(HOST_OBJECT_DECL_LOOP_CHANCE.p().call());
    rt::object!(GenContext, loop_ctx = ctx.inner(true, false));
    let mut counter = string_view::new();
    if loop_ {
        counter = ctx.builder.fresh_name(string_view::of(c"i"));
        loop_ctx.declare(counter, js_type::NUMBER, false);
    }
    // Without a loop, later generators can use the new variables.
    let at: Ptr<GenContext> = if loop_ { loop_ctx } else { ctx };
    let mut c = CodeGen::new(at);
    let guard = object.may_throw || !r.chance(HOST_OBJECT_DECL_UNGUARDED_CHANCE.p().call());
    // A statement that can throw goes into a try statement.
    let guarded = move |s: Ptr<Statement>| {
        if guard {
            try_(
                t,
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[s]))).0),
                ctx.builder.fresh_name(string_view::of(c"e")),
                Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                Ptr::null(),
            )
            .cast::<Statement>()
        } else {
            s
        }
    };
    rt::scoped!(
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        ops = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
    );
    let count: i32 = 1i32.wrapping_add(r.small_count(HOST_OBJECT_DECL_MAX_OPS.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..count {
        let o = id(t, object.name);
        match r.index(5) {
            0 => {
                let load: Ptr<Expression> = if r.coin() {
                    c.property(o.cast())
                } else {
                    index(t, o.cast(), host_object_key(c.p(), object)).cast()
                };
                if guard {
                    rt::object!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        t_2 = c.declare_guarded(load, js_type::UNKNOWN, string_view::of(c"v"))
                    );
                    push_all(ops.p(), t_2);
                } else {
                    ops.push_back_move(c.declare(load, js_type::UNKNOWN, string_view::of(c"v")));
                }
            }
            1 => {
                // An unguarded store gets a primitive value. Then a store to
                // __proto__ cannot make a cycle, which throws.
                let value: Ptr<Expression> =
                    if guard { c.value(js_type::UNKNOWN, 1) } else { primitive_literal(c.p()) };
                ops.push_back_move(guarded(c.stmt(assign(t, c.property(o.cast()), value, AssignOp::Assign).cast())));
            }
            2 => {
                let in_ = binary(t, BinaryOp::In, host_object_key(c.p(), object), o.cast()).cast::<Expression>();
                if guard {
                    rt::object!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        t_2 = c.declare_guarded(in_, js_type::BOOLEAN, string_view::of(c"v"))
                    );
                    push_all(ops.p(), t_2);
                } else {
                    ops.push_back_move(c.declare(in_, js_type::BOOLEAN, string_view::of(c"v")));
                }
            }
            3 => {
                ops.push_back_move(guarded(c.stmt(unary(t, UnaryOp::Delete, c.property(o.cast())).cast())));
            }
            _ => {
                let reflect = r.coin();
                let method: Ptr<i8> = if reflect {
                    c"ownKeys".p()
                } else {
                    r.pick_initializer_list(initializer_list::of(&[
                        c"keys".p(),
                        c"getOwnPropertyNames".p(),
                        c"entries".p(),
                    ]))
                };
                let keys = call_method(
                    t,
                    id(t, if reflect { string_view::of(c"Reflect") } else { string_view::of(c"Object") }).cast(),
                    string_view::from_value(method),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[o.cast()]))).0),
                )
                .cast::<Expression>();
                if guard {
                    rt::object!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        t_2 = c.declare_guarded(keys, js_type::ARRAY, string_view::of(c"v"))
                    );
                    push_all(ops.p(), t_2);
                } else {
                    ops.push_back_move(c.declare(keys, js_type::ARRAY, string_view::of(c"v")));
                }
            }
        }
    }
    if !loop_ {
        push_all(out, ops.p());
        return;
    }
    let iterations = r.range(1, HOST_OBJECT_DECL_MAX_ITERATIONS.p().as_int() as isize) as f64;
    out.push_back_move(
        counted_loop(
            t,
            counter,
            num(t, iterations).cast(),
            block(t, Ptr::to(&mut rt::scoped(vector::new_move(ops.p())).0)).cast(),
        )
        .cast(),
    );
}

/// `d8.test.createInterceptorObject(function(k) {...})` and operations on it.
/// Fuzzilli: V8InterceptorObjectGenerator (Profiles/V8CommonProfile.swift:367).
pub unsafe fn interceptor_object(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    made: Ptr<vector<HostObject, allocator<HostObject>>>,
) {
    let t = ctx.tree();
    let mut object = HostObject::new();
    // The callback comes first, as in Fuzzilli. Its generated statements can
    // then not change the new object.
    let callback = interceptor_callback(ctx, object.may_throw.p(), object.key.p());
    out.push_back_move(cg.declare(
        d8_test_call(
            t,
            string_view::of(c"createInterceptorObject"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[callback]))).0),
        ),
        js_type::OBJECT,
        string_view::of(c"io"),
    ));
    object.name = last_declared(ctx);
    host_object_ops(ctx, object.p(), out);
    made.push_back_copy_3(object.p());
}

/// `d8.test.createAccessCheckedObject(policy)`, or
/// `d8.test.createAccessCheckedInterceptorObject(policy, function(k) {...})`,
/// and operations on it. Fuzzilli: V8AccessCheckedObjectGenerator
/// (Profiles/V8CommonProfile.swift:383).
pub unsafe fn access_checked_object(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    made: Ptr<vector<HostObject, allocator<HostObject>>>,
) {
    let r = ctx.rng();
    let t = ctx.tree();
    let mut object = HostObject::new();
    object.access_checked = true;
    let mut denies = false;
    let create: Ptr<Expression> = if r.chance(HOST_OBJECT_DECL_WITH_INTERCEPTOR_CHANCE.p().call()) {
        // The callback runs only when the access check fails.
        let mut callback_may_throw = false;
        let callback = interceptor_callback(ctx, callback_may_throw.p(), object.key.p());
        let policy = access_policy(ctx, denies.p());
        d8_test_call(
            t,
            string_view::of(c"createAccessCheckedInterceptorObject"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[policy, callback]))).0),
        )
    } else {
        let policy = access_policy(ctx, denies.p());
        d8_test_call(
            t,
            string_view::of(c"createAccessCheckedObject"),
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[policy]))).0),
        )
    };
    // A failed access check throws, except for loads with an interceptor.
    object.may_throw = denies;
    out.push_back_move(cg.declare(create, js_type::OBJECT, string_view::of(c"aco")));
    object.name = last_declared(ctx);
    host_object_ops(ctx, object.p(), out);
    made.push_back_copy_3(object.p());
}

/// The method name of the call that initializes `v`
/// (`createAccessCheckedObject` for `let v = d8.test.createAccessCheckedObject(
/// p)`), or empty if `v` has another initializer or if an assignment changes
/// it.
pub unsafe fn initializer_method(v: Ptr<Variable>) -> string_view {
    let binding = v.binding;
    if binding.is_null() || binding.assigned || binding.declaration.is_null() {
        return string_view::new();
    }
    let declarator = binding.declaration.as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>();
    if declarator.is_null() || declarator.target != binding.identifier.cast() || declarator.init.is_null() {
        return string_view::new();
    }
    let call = declarator.init.as_mut::<CallExpression, { CallExpression::KIND as u8 }>();
    if call.is_null() {
        return string_view::new();
    }
    let member = call.callee.as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>();
    if member.is_null() || member.computed {
        return string_view::new();
    }
    let property = member.property.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    if !property.is_null() { property.name } else { string_view::new() }
}

/// True if `v` holds an access-checked object of the program: its initializer
/// calls d8.test.createAccessCheckedObject or
/// createAccessCheckedInterceptorObject, and no assignment changes it.
pub unsafe fn is_access_checked_variable(v: Ptr<Variable>) -> bool {
    initializer_method(v).starts_with_str_2(c"createAccessChecked".p())
}

/// True if `v` holds an interceptor object of the program.
pub unsafe fn is_interceptor_variable(v: Ptr<Variable>) -> bool {
    eq(initializer_method(v), string_view::of(c"createInterceptorObject"))
}

/// `d8.test.setAccessPolicy(object, policy)` on an access-checked object of
/// this invocation or of the program, then operations on it. Sometimes the
/// object is any visible variable, and the call is in a try statement.
/// Without an access-checked object, it makes one first. Fuzzilli:
/// V8SetAccessPolicyGenerator (Profiles/V8CommonProfile.swift:407).
pub unsafe fn set_access_policy(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    made: Ptr<vector<HostObject, allocator<HostObject>>>,
) {
    let r = ctx.rng();
    let t = ctx.tree();
    let mut denies = false;
    if r.chance(HOST_OBJECT_DECL_VISIBLE_CHANCE.p().call()) {
        let any = cg.variable(js_type::UNKNOWN);
        if !any.is_null() {
            let policy = access_policy(ctx, denies.p());
            out.push_back_move(
                try_(
                    t,
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[cg.stmt(d8_test_call(
                            t,
                            string_view::of(c"setAccessPolicy"),
                            Ptr::to(
                                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                                    any.cast(),
                                    policy,
                                ])))
                                .0,
                            ),
                        ))])))
                        .0,
                    ),
                    ctx.builder.fresh_name(string_view::of(c"e")),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                    Ptr::null(),
                )
                .cast(),
            );
            return;
        }
    }
    // Index into `made`, or -1 for a variable of the program.
    rt::scoped!(VectorStringViewI32, candidates = VectorStringViewI32::new());
    let mut i: usize = 0;
    while i < made.size() {
        if made.index_mut(i).access_checked {
            candidates.emplace_back_with_2_args::<Ptr<string_view>, i32, _, _>(made.index_mut(i).name, i as i32);
        }
        i += 1;
    }
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        if is_access_checked_variable(v) {
            candidates.emplace_back_with_2_args::<Ptr<string_view>, i32, _, _>(v.name, -1);
        }
    }
    if candidates.empty() {
        access_checked_object(ctx, cg, out, made);
        candidates.emplace_back_with_2_args::<Ptr<string_view>, i32, _, _>(
            made.back_mut().name,
            made.size().wrapping_sub(1) as i32,
        );
    }
    let target = *r.pick_mut(candidates.p());
    let policy = access_policy(ctx, denies.p());
    out.push_back_move(
        cg.stmt(d8_test_call(
            t,
            string_view::of(c"setAccessPolicy"),
            Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    id(t, target.first).cast(),
                    policy,
                ])))
                .0,
            ),
        )),
    );
    let mut object = HostObject::new();
    if target.second >= 0 {
        let own = made.index_mut(target.second as usize);
        own.m().may_throw = denies;
        object = *own;
    } else {
        // The program can have given it an interceptor that throws.
        object.name = target.first;
        object.access_checked = true;
        object.may_throw = true;
    }
    host_object_ops(ctx, object.p(), out);
}

/// Fuzzilli: V8InterceptorObjectGenerator, V8AccessCheckedObjectGenerator and
/// V8SetAccessPolicyGenerator (Profiles/V8CommonProfile.swift:367-412).
/// A program gets either interceptor objects or access-checked objects, not
/// both. With both, every later execution in the same d8 process is slower,
/// until the process respawns.
pub unsafe fn gen_host_object_decl(
    ctx: Ptr<GenContext>,
    cg: Ptr<CodeGen>,
    out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
) -> bool {
    let r = ctx.rng();
    let mut has_interceptor = false;
    let mut has_access_checked = false;
    for v in rt::each(ctx.visible.begin_mut().__i, ctx.visible.end_mut().__i) {
        has_access_checked = has_access_checked || is_access_checked_variable(v);
        has_interceptor = has_interceptor || is_interceptor_variable(v);
    }
    if has_access_checked && has_interceptor {
        return false;
    }
    rt::scoped!(vector<HostObject, allocator<HostObject>>, made = vector::<HostObject, allocator<HostObject>>::new());
    let shapes: i32 = 1i32.wrapping_add(r.small_count(HOST_OBJECT_DECL_MAX_SHAPES.p().as_int().wrapping_sub(1), 0.5));
    for _ in 0..shapes {
        match {
            r.weighted(Ptr::to(
                &mut rt::scoped(vector::from_initializer_list(initializer_list::<f64>::of(&[
                    if has_access_checked { 0.0 } else { HOST_OBJECT_DECL_INTERCEPTOR_WEIGHT.p().call() },
                    if has_interceptor { 0.0 } else { HOST_OBJECT_DECL_ACCESS_CHECKED_WEIGHT.p().call() },
                    if has_interceptor { 0.0 } else { HOST_OBJECT_DECL_SET_POLICY_WEIGHT.p().call() },
                ])))
                .0,
            ))
        } {
            0 => {
                if has_access_checked {
                    // the weights of all shapes are 0
                    return false;
                }
                interceptor_object(ctx, cg, out, made.p());
                has_interceptor = true;
            }
            1 => {
                access_checked_object(ctx, cg, out, made.p());
                has_access_checked = true;
            }
            _ => {
                set_access_policy(ctx, cg, out, made.p());
                has_access_checked = true;
            }
        }
    }
    true
}

pub unsafe fn gen_host_object_decl_plain(
    p0: *mut GenContext,
    p1: *mut CodeGen,
    p2: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
) -> bool {
    gen_host_object_decl(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2))
}

/// Generators for builtin APIs that need more than one typed call: promise
/// combinators and async iteration, and the host objects of d8.test.
pub unsafe fn api_generators(ret: Ptr<vector<ApiGenerator, allocator<ApiGenerator>>>) {
    *ret.m() = vector::from_initializer_list(initializer_list::of(&[ApiGenerator { name: c"PromiseOps".p(), description: c"new Promise(executor), Promise.all/allSettled/any/race/withResolvers, then/catch/finally chains, Array.fromAsync, for await".p(), weight: 2.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_promise_ops_plain) }, ApiGenerator { name: c"HostObjectDecl".p(), description: c"d8.test interceptor and access-checked objects, setAccessPolicy, property operations on them".p(), weight: 1.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_host_object_decl_plain) }]));
}
