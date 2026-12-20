// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/api_generators.cc, experimental/redline/generators/api_generators.h

use crate::experimental::redline::copies::lib::vector::erase_if_variable;
use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::{
    array, arrow, arrow_expr, assign, binary, block, bool_, call, call_method, counted_loop, for_of, function,
    function_decl, id, if_, index, make, member, method, num, object, return_, str_, throw, try_, unary, yield_,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, Variable};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ArrowFunctionExpression, AssignOp, AssignmentExpression, BinaryOp, CallExpression, Expression, FunctionData,
    FunctionDeclaration, FunctionExpression, Identifier, MemberExpression, Node, Statement, UnaryOp,
    VariableDeclarator, VariableKind,
};
use crate::experimental::redline::fast::scope::Binding;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, GenRequirement};
use crate::lib::algorithm::find_wrap_iter_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringViewI32, vector};

/// One generator of api_generators.cc. GeneratorSet::CreateDefault() registers
/// these entries after the generators of generators.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiGenerator {
    pub name: *const i8,
    pub description: *const i8,
    pub weight: f64,
    pub requirements: u32,
    pub fn_: Option<
        unsafe fn(*mut GenContext, *mut CodeGen, *mut vector<*mut Statement, allocator<*mut Statement>>) -> bool,
    >,
}

pub unsafe fn push_all(
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    statements: *const vector<*mut Statement, allocator<*mut Statement>>,
) {
    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last_wrap_iter_ptr(
        out,
        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::end_mut(
            out,
        )),
        vector::<*mut Statement, allocator<*mut Statement>>::begin(statements),
        vector::<*mut Statement, allocator<*mut Statement>>::end(statements),
    );
}

/// The name that the last cg.Declare() registered. Declare() puts the new
/// variable at the front of the visible list.
pub unsafe fn last_declared(ctx: *const GenContext) -> string_view {
    (*vector::<Variable, allocator<Variable>>::front(&raw const (*ctx).visible)).name
}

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
    ret: *mut GenContext,
    at: *const GenContext,
    arrow: bool,
    is_async: bool,
    is_generator: bool,
    params: *const vector<Param, allocator<Param>>,
) {
    GenContext::nested(ret, at, true, arrow, is_async, is_generator);
    let _nested = rt::guard(ret);
    for p in rt::each(
        vector::<Param, allocator<Param>>::begin(params).__i,
        vector::<Param, allocator<Param>>::end(params).__i,
    ) {
        GenContext::declare(ret, (*p).name, (*p).type_, false);
    }
    core::mem::forget(_nested);
}

/// A function expression or an arrow function with `params` and `body`.
pub unsafe fn make_function(
    t: *mut Tree,
    arrow: bool,
    is_async: bool,
    params: *const vector<Param, allocator<Param>>,
    body: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> *mut Expression {
    rt::scoped!(vector<string_view, allocator<string_view>>, names = vector::<string_view, allocator<string_view>>::new());
    vector::<string_view, allocator<string_view>>::reserve(
        &raw mut names,
        vector::<Param, allocator<Param>>::size(params),
    );
    for p in rt::each(
        vector::<Param, allocator<Param>>::begin(params).__i,
        vector::<Param, allocator<Param>>::end(params).__i,
    ) {
        vector::<string_view, allocator<string_view>>::push_back_copy(&raw mut names, (*p).name);
    }
    if arrow {
        return ast_builder::arrow(
            t,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_move(&raw mut names)).0,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            is_async,
        ) as *mut Expression;
    }
    function(
        t,
        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new_move(&raw mut names)).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        is_async,
        false,
    ) as *mut Expression
}

/// A number, string, boolean, null or undefined literal.
pub unsafe fn primitive_literal(c: *mut CodeGen) -> *mut Expression {
    CodeGen::literal(
        c,
        Random::pick_initializer_list::<JsType>(
            CodeGen::rng(c),
            initializer_list::of(&[JsType::Number, JsType::String, JsType::Boolean, JsType::Nullish]),
        ),
    )
}

/// A visible variable or a primitive literal. This expression cannot throw.
pub unsafe fn plain_value(c: *mut CodeGen) -> *mut Expression {
    if Random::coin(CodeGen::rng(c)) {
        let id = CodeGen::variable(c, JsType::Unknown);
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    primitive_literal(c)
}

/// The names of the program functions around the insertion point of `ctx`:
/// `function f() {}`, `let f = function() {}` and `f = () => {}`.
pub unsafe fn enclosing_function_names(ret: *mut vector<string_view, allocator<string_view>>, ctx: *mut GenContext) {
    *ret = vector::<string_view, allocator<string_view>>::new();
    let _names = rt::guard(ret);
    let mut node = (*ctx).slot.owner;
    while !node.is_null() {
        'next: {
            let mut function: *const FunctionData = std::ptr::null::<FunctionData>();
            let declaration = Node::as_mut::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>(node);
            if !declaration.is_null() {
                function = if declaration.is_null() {
                    std::ptr::null_mut::<FunctionData>()
                } else {
                    rt::base_after::<Statement, _, _>(declaration)
                };
            } else {
                let expression = Node::as_mut::<FunctionExpression, { FunctionExpression::KIND as u8 }>(node);
                if !expression.is_null() {
                    function = if expression.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        rt::base_after::<Expression, _, _>(expression)
                    };
                } else {
                    let arrow = Node::as_mut::<ArrowFunctionExpression, { ArrowFunctionExpression::KIND as u8 }>(node);
                    if !arrow.is_null() {
                        function = if arrow.is_null() {
                            std::ptr::null_mut::<FunctionData>()
                        } else {
                            rt::base_after::<Expression, _, _>(arrow)
                        };
                    }
                }
            }
            if function.is_null() {
                break 'next;
            }
            if !(*function).name.is_null() {
                vector::<string_view, allocator<string_view>>::push_back_copy(ret, (*(*function).name).name);
            }
            let parent = Builder::parent_of((*ctx).builder, node);
            if parent.is_null() {
                break 'next;
            }
            let declarator = Node::as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>(parent);
            if !declarator.is_null() {
                let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*declarator).target as *mut Node);
                if !id.is_null() {
                    vector::<string_view, allocator<string_view>>::push_back_copy(ret, (*id).name);
                }
            } else {
                let assignment = Node::as_mut::<AssignmentExpression, { AssignmentExpression::KIND as u8 }>(parent);
                if !assignment.is_null() {
                    let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*assignment).left as *mut Node);
                    if !id.is_null() {
                        vector::<string_view, allocator<string_view>>::push_back_copy(ret, (*id).name);
                    }
                }
            }
        }
        node = Builder::parent_of((*ctx).builder, node);
    }
    core::mem::forget(_names);
}

/// Makes the program functions around the insertion point invisible in
/// `later`, a context for code that runs in a later job. A call of such a
/// function there can start the same job again, without end, and the program
/// then times out.
pub unsafe fn hide_enclosing_functions(later: *mut GenContext) {
    rt::object!(vector<string_view, allocator<string_view>>, names = enclosing_function_names(later));
    if vector::<string_view, allocator<string_view>>::empty(names) {
        return;
    }
    erase_if_variable(&raw mut (*later).visible, move |v: *const Variable| {
        !eq_wrap_iter_wrap_iter::<string_view>(
            find_wrap_iter_3::<*const string_view, string_view>(
                vector::<string_view, allocator<string_view>>::begin(names),
                vector::<string_view, allocator<string_view>>::end(names),
                &raw const (*v).name,
            ),
            vector::<string_view, allocator<string_view>>::end(names),
        )
    });
}

// --- PromiseOps
// ------------------------------------------------------------------

pub static PROMISE_OPS_MAX_SHAPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_shapes() {
    Tunable::construct(
        PROMISE_OPS_MAX_SHAPES.p(),
        string_view::of(c"generators.PromiseOps.max_shapes"),
        2.0,
        1.0,
        16.0,
        string_view::of(c"most promise shapes in one invocation"),
    );
}

pub static PROMISE_OPS_EXECUTOR_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_executor_weight() {
    Tunable::construct(
        PROMISE_OPS_EXECUTOR_WEIGHT.p(),
        string_view::of(c"generators.PromiseOps.executor_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of new Promise(executor) with a generated executor"),
    );
}

pub static PROMISE_OPS_COMBINATOR_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_combinator_weight() {
    Tunable::construct(
        PROMISE_OPS_COMBINATOR_WEIGHT.p(),
        string_view::of(c"generators.PromiseOps.combinator_weight"),
        1.5,
        0.0,
        1e02,
        string_view::of(c"weight of Promise.all, allSettled, any, race and withResolvers"),
    );
}

pub static PROMISE_OPS_CHAIN_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_chain_weight() {
    Tunable::construct(
        PROMISE_OPS_CHAIN_WEIGHT.p(),
        string_view::of(c"generators.PromiseOps.chain_weight"),
        1.5,
        0.0,
        1e02,
        string_view::of(c"weight of then, catch and finally chains"),
    );
}

pub static PROMISE_OPS_FROM_ASYNC_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_from_async_weight() {
    Tunable::construct(
        PROMISE_OPS_FROM_ASYNC_WEIGHT.p(),
        string_view::of(c"generators.PromiseOps.from_async_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of Array.fromAsync"),
    );
}

pub static PROMISE_OPS_FOR_AWAIT_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_for_await_weight() {
    Tunable::construct(
        PROMISE_OPS_FOR_AWAIT_WEIGHT.p(),
        string_view::of(c"generators.PromiseOps.for_await_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of for await loops"),
    );
}

pub static PROMISE_OPS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_statements() {
    Tunable::construct(
        PROMISE_OPS_MAX_STATEMENTS.p(),
        string_view::of(c"generators.PromiseOps.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most generated statements in an executor, a callback, a then method or a loop body"),
    );
}

pub static PROMISE_OPS_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_arrow_chance() {
    Tunable::construct(
        PROMISE_OPS_ARROW_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.arrow_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an executor or a callback is an arrow function"),
    );
}

pub static PROMISE_OPS_ASYNC_CALLBACK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_async_callback_chance() {
    Tunable::construct(
        PROMISE_OPS_ASYNC_CALLBACK_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.async_callback_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a callback is an async function"),
    );
}

pub static PROMISE_OPS_REJECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_reject_chance() {
    Tunable::construct(
        PROMISE_OPS_REJECT_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.reject_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an executor, a thenable or a new promise rejects instead of resolving"),
    );
}

pub static PROMISE_OPS_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_throw_chance() {
    Tunable::construct(
        PROMISE_OPS_THROW_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.throw_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that an executor, a thenable or a callback throws"),
    );
}

pub static PROMISE_OPS_SILENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_silent_chance() {
    Tunable::construct(
        PROMISE_OPS_SILENT_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.silent_chance"),
        0.1,
        0.0,
        1.0,
        string_view::of(c"probability that a thenable never calls back"),
    );
}

pub static PROMISE_OPS_VISIBLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_visible_chance() {
    Tunable::construct(
        PROMISE_OPS_VISIBLE_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.visible_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability to use a visible promise, if there is one, instead of a new promise"),
    );
}

pub static PROMISE_OPS_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_elements() {
    Tunable::construct(
        PROMISE_OPS_MAX_ELEMENTS.p(),
        string_view::of(c"generators.PromiseOps.max_elements"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"most elements in an array of promises, thenables and values"),
    );
}

pub static PROMISE_OPS_PROMISE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_promise_element_chance() {
    Tunable::construct(
        PROMISE_OPS_PROMISE_ELEMENT_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.promise_element_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that an element of such an array is a promise"),
    );
}

pub static PROMISE_OPS_THENABLE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_thenable_element_chance() {
    Tunable::construct(
        PROMISE_OPS_THENABLE_ELEMENT_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.thenable_element_chance"),
        0.4,
        0.0,
        1.0,
        string_view::of(c"probability that an element of such an array that is not a promise is a thenable"),
    );
}

pub static PROMISE_OPS_WITH_RESOLVERS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_with_resolvers_chance() {
    Tunable::construct(
        PROMISE_OPS_WITH_RESOLVERS_CHANCE.p(),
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
    Tunable::construct(
        PROMISE_OPS_MAX_LINKS.p(),
        string_view::of(c"generators.PromiseOps.max_links"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most then, catch and finally links in a chain"),
    );
}

pub static PROMISE_OPS_RETURN_THENABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_return_thenable_chance() {
    Tunable::construct(
        PROMISE_OPS_RETURN_THENABLE_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.return_thenable_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a callback returns a thenable"),
    );
}

pub static PROMISE_OPS_RETURN_PROMISE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_return_promise_chance() {
    Tunable::construct(
        PROMISE_OPS_RETURN_PROMISE_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.return_promise_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a callback returns a promise"),
    );
}

pub static PROMISE_OPS_HANDLED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_handled_chance() {
    Tunable::construct(
        PROMISE_OPS_HANDLED_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.handled_chance"),
        0.95,
        0.0,
        1.0,
        string_view::of(c"probability that a promise gets a last handler that cannot throw: .catch(f) or .then(f, g)"),
    );
}

pub static PROMISE_OPS_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_declare_chance() {
    Tunable::construct(
        PROMISE_OPS_DECLARE_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.declare_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the resulting promise is declared for later generators"),
    );
}

pub static PROMISE_OPS_MAX_YIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_yields() {
    Tunable::construct(
        PROMISE_OPS_MAX_YIELDS.p(),
        string_view::of(c"generators.PromiseOps.max_yields"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most yields in a new async generator"),
    );
}

pub static PROMISE_OPS_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_params() {
    Tunable::construct(
        PROMISE_OPS_MAX_PARAMS.p(),
        string_view::of(c"generators.PromiseOps.max_params"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most parameters of a new async generator"),
    );
}

pub static PROMISE_OPS_MAPPER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_mapper_chance() {
    Tunable::construct(
        PROMISE_OPS_MAPPER_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.mapper_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that Array.fromAsync gets a mapping function"),
    );
}

pub static PROMISE_OPS_ARRAY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_array_chance() {
    Tunable::construct(
        PROMISE_OPS_ARRAY_CHANCE.p(),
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
    Tunable::construct(
        PROMISE_OPS_DIRECT_CHANCE.p(),
        string_view::of(c"generators.PromiseOps.direct_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that for await in an async function is not in a new async arrow function"),
    );
}

pub unsafe fn promise_body_count(r: *mut Random) -> i32 {
    1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_STATEMENTS.p()).wrapping_sub(1), 0.5))
}

/// `Promise.name(args)`.
pub unsafe fn promise_call(
    t: *mut Tree,
    name: string_view,
    args: *mut vector<*mut Expression, allocator<*mut Expression>>,
) -> *mut Expression {
    call_method(
        t,
        id(t, string_view::of(c"Promise")) as *mut Expression,
        name,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(args)).0,
    ) as *mut Expression
}

/// The last statement of an executor or of a then method: a call of `resolve`
/// or `reject`, or a throw. It is nullptr for a then method that never calls
/// back.
pub unsafe fn settle(
    nested: *mut GenContext,
    mut resolve: string_view,
    mut reject: string_view,
    may_be_silent: bool,
) -> *mut Statement {
    let r = GenContext::rng(nested);
    let t = GenContext::tree(nested);
    let mut inner = CodeGen::new(nested);
    if may_be_silent && Random::chance(r, Tunable::call(PROMISE_OPS_SILENT_CHANCE.p())) {
        return std::ptr::null_mut::<Statement>();
    }
    if Random::chance(r, Tunable::call(PROMISE_OPS_THROW_CHANCE.p())) {
        return throw(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement;
    }
    let callee = *if Random::chance(r, Tunable::call(PROMISE_OPS_REJECT_CHANCE.p())) {
        &raw mut reject
    } else {
        &raw mut resolve
    };
    CodeGen::stmt(
        &raw mut inner,
        call(
            t,
            id(t, callee) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::value(&raw mut inner, JsType::Unknown, 1)]),
            ))
            .0,
        ) as *mut Expression,
    )
}

/// `new Promise((resolve, reject) => {...})` with a generated body, then a
/// resolve or reject call or a throw.
pub unsafe fn new_promise(at: *mut GenContext) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let arrow = Random::chance(r, Tunable::call(PROMISE_OPS_ARROW_CHANCE.p()));
    rt::scoped!(vector<Param, allocator<Param>>, params = vector::<Param, allocator<Param>>::from_initializer_list_param(initializer_list::of(&[Param { name: Builder::fresh_name((*at).builder, string_view::of(c"resolve")), type_: JsType::Function }, Param { name: Builder::fresh_name((*at).builder, string_view::of(c"reject")), type_: JsType::Function }])));
    rt::object!(GenContext, nested = function_context(at, arrow, false, false, &raw const params));
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(&raw mut inner, nested, promise_body_count(r))
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        body,
        settle(
            nested,
            (*vector::<Param, allocator<Param>>::index(&raw const params, 0)).name,
            (*vector::<Param, allocator<Param>>::index(&raw const params, 1)).name,
            false,
        ),
    );
    make(
        t,
        id(t, string_view::of(c"Promise")) as *mut Expression,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
            initializer_list::of(&[make_function(
                t,
                arrow,
                false,
                &raw const params,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
            )]),
        ))
        .0,
    ) as *mut Expression
}

/// `{ then(resolve, reject) {...} }` with a generated body, then a resolve or
/// reject call, a throw or nothing.
pub unsafe fn thenable(at: *mut GenContext) -> *mut Expression {
    let t = GenContext::tree(at);
    rt::scoped!(vector<Param, allocator<Param>>, params = vector::<Param, allocator<Param>>::from_initializer_list_param(initializer_list::of(&[Param { name: Builder::fresh_name((*at).builder, string_view::of(c"r")), type_: JsType::Function }, Param { name: Builder::fresh_name((*at).builder, string_view::of(c"j")), type_: JsType::Function }])));
    rt::object!(GenContext, nested = function_context(at, false, false, false, &raw const params));
    (*nested).syntax.in_method = true;
    hide_enclosing_functions(nested);
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(&raw mut inner, nested, promise_body_count(GenContext::rng(at)))
    );
    let end = settle(
        nested,
        (*vector::<Param, allocator<Param>>::index(&raw const params, 0)).name,
        (*vector::<Param, allocator<Param>>::index(&raw const params, 1)).name,
        true,
    );
    if !end.is_null() {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(body, end);
    }
    let then = function(
        t,
        string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(initializer_list::of(&[
            (*vector::<Param, allocator<Param>>::index(&raw const params, 0)).name,
            (*vector::<Param, allocator<Param>>::index(&raw const params, 1)).name,
        ])))
        .0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
        false,
        false,
    );
    object(
        t,
        &mut rt::scoped(vector::<*mut Node, allocator<*mut Node>>::from_initializer_list(initializer_list::of(&[
            method(t, string_view::of(c"then"), then) as *mut Node,
        ])))
        .0,
    ) as *mut Expression
}

/// A promise for code at `at`: a visible promise, Promise.resolve(v),
/// Promise.reject(e) or a new promise. With `may_reject` false, it is only a
/// visible promise or Promise.resolve(v). A loop over an array stops at the
/// first rejection, and the next rejections then stay unhandled.
pub unsafe fn some_promise(at: *mut GenContext, may_reject: bool) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let mut c = CodeGen::new(at);
    if Random::chance(r, Tunable::call(PROMISE_OPS_VISIBLE_CHANCE.p())) {
        let p = CodeGen::variable(&raw mut c, JsType::Promise);
        if !p.is_null() {
            return p as *mut Expression;
        }
    }
    if !may_reject || Random::coin(r) {
        return promise_call(
            t,
            string_view::of(c"resolve"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::value(&raw mut c, JsType::Unknown, 1)]),
            ))
            .0,
        );
    }
    if Random::chance(r, Tunable::call(PROMISE_OPS_REJECT_CHANCE.p())) {
        return promise_call(
            t,
            string_view::of(c"reject"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[CodeGen::value(&raw mut c, JsType::Unknown, 1)]),
            ))
            .0,
        );
    }
    new_promise(at)
}

/// An array of promises, thenables and values.
pub unsafe fn promise_array(at: *mut GenContext, may_reject: bool) -> *mut Expression {
    let r = GenContext::rng(at);
    let mut c = CodeGen::new(at);
    let count: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_ELEMENTS.p()).wrapping_sub(1), 0.5));
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        elements = vector::<*mut Expression, allocator<*mut Expression>>::new()
    );
    for _ in 0..count {
        if Random::chance(r, Tunable::call(PROMISE_OPS_PROMISE_ELEMENT_CHANCE.p())) {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut elements,
                some_promise(at, may_reject),
            );
        } else if Random::chance(r, Tunable::call(PROMISE_OPS_THENABLE_ELEMENT_CHANCE.p())) {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(&raw mut elements, thenable(at));
        } else {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                &raw mut elements,
                CodeGen::value(&raw mut c, JsType::Unknown, 1),
            );
        }
    }
    array(
        GenContext::tree(at),
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut elements)).0,
    ) as *mut Expression
}

/// The last statement of a callback: it returns a value, a thenable or a
/// promise, or it throws.
pub unsafe fn callback_end(nested: *mut GenContext) -> *mut Statement {
    let r = GenContext::rng(nested);
    let t = GenContext::tree(nested);
    let mut inner = CodeGen::new(nested);
    if Random::chance(r, Tunable::call(PROMISE_OPS_THROW_CHANCE.p())) {
        return throw(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement;
    }
    if Random::chance(r, Tunable::call(PROMISE_OPS_RETURN_THENABLE_CHANCE.p())) {
        return return_(t, thenable(nested)) as *mut Statement;
    }
    if Random::chance(r, Tunable::call(PROMISE_OPS_RETURN_PROMISE_CHANCE.p())) {
        return return_(t, some_promise(nested, true)) as *mut Statement;
    }
    return_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1)) as *mut Statement
}

/// A callback of a then, catch or finally link, or a mapping function: a
/// generated body and callback_end().
pub unsafe fn callback(at: *mut GenContext, param_count: i32) -> *mut Expression {
    let r = GenContext::rng(at);
    let arrow = Random::chance(r, Tunable::call(PROMISE_OPS_ARROW_CHANCE.p()));
    let is_async = Random::chance(r, Tunable::call(PROMISE_OPS_ASYNC_CALLBACK_CHANCE.p()));
    rt::scoped!(vector<Param, allocator<Param>>, params = vector::<Param, allocator<Param>>::new());
    for _ in 0..param_count {
        vector::<Param, allocator<Param>>::push_back_move_4(
            &raw mut params,
            &mut Param { name: Builder::fresh_name((*at).builder, string_view::of(c"x")), type_: JsType::Unknown },
        );
    }
    rt::object!(GenContext, nested = function_context(at, arrow, is_async, false, &raw const params));
    hide_enclosing_functions(nested);
    let mut inner = CodeGen::new(nested);
    rt::object!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = CodeGen::body(&raw mut inner, nested, promise_body_count(r))
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(body, callback_end(nested));
    make_function(
        GenContext::tree(at),
        arrow,
        is_async,
        &raw const params,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0,
    )
}

/// `promise.then(f).catch(g).finally(h)`: 1-3 links with generated callbacks.
pub unsafe fn chain(at: *mut GenContext, mut promise: *mut Expression) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let links: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_LINKS.p()).wrapping_sub(1), 0.5));
    for _ in 0..links {
        match Random::index(r, 4) {
            0 => {
                promise = call_method(
                    t,
                    promise,
                    string_view::of(c"then"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[callback(at, 1)]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            1 => {
                promise = call_method(
                    t,
                    promise,
                    string_view::of(c"then"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[callback(at, 1), callback(at, 1)]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            2 => {
                promise = call_method(
                    t,
                    promise,
                    string_view::of(c"catch"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[callback(at, 1)]),
                    ))
                    .0,
                ) as *mut Expression;
            }
            _ => {
                promise = call_method(
                    t,
                    promise,
                    string_view::of(c"finally"),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[callback(at, 0)]),
                    ))
                    .0,
                ) as *mut Expression;
            }
        }
    }
    promise
}

/// `promise.catch(e => e)` or `promise.then(v => v, e => e)`. These handlers
/// cannot throw, thus the result does not reject.
pub unsafe fn handled(at: *mut GenContext, promise: *mut Expression) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let mut c = CodeGen::new(at);
    let e = Builder::fresh_name((*at).builder, string_view::of(c"e"));
    let result: *mut Expression = if Random::coin(r) { id(t, e) as *mut Expression } else { plain_value(&raw mut c) };
    let on_rejected = arrow_expr(
        t,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(initializer_list::of(&[
            e,
        ])))
        .0,
        result,
        false,
    ) as *mut Expression;
    if Random::coin(r) {
        return call_method(
            t,
            promise,
            string_view::of(c"catch"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[on_rejected]),
            ))
            .0,
        ) as *mut Expression;
    }
    let v = Builder::fresh_name((*at).builder, string_view::of(c"v"));
    call_method(
        t,
        promise,
        string_view::of(c"then"),
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
            initializer_list::of(&[
                arrow_expr(
                    t,
                    &mut rt::scoped(vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::of(&[v]),
                    ))
                    .0,
                    id(t, v) as *mut Expression,
                    false,
                ) as *mut Expression,
                on_rejected,
            ]),
        ))
        .0,
    ) as *mut Expression
}

/// Appends `promise` as a declaration or as a statement. Most of the time, the
/// promise first gets a last handler.
pub unsafe fn emit_promise(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut promise: *mut Expression,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) {
    let r = GenContext::rng(ctx);
    if Random::chance(r, Tunable::call(PROMISE_OPS_HANDLED_CHANCE.p())) {
        promise = handled(ctx, promise);
    }
    if Random::chance(r, Tunable::call(PROMISE_OPS_DECLARE_CHANCE.p())) {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            out,
            CodeGen::declare(cg, promise, JsType::Promise, string_view::of(c"p")),
        );
    } else {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(out, CodeGen::stmt(cg, promise));
    }
}

/// `const w = Promise.withResolvers()` and a chain on w.promise. The call of
/// w.resolve(v) or w.reject(e) goes to `deferred`, after the other shapes.
pub unsafe fn with_resolvers(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    deferred: *mut vector<*mut Statement, allocator<*mut Statement>>,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        out,
        CodeGen::declare(
            cg,
            promise_call(
                t,
                string_view::of(c"withResolvers"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
            ),
            JsType::Object,
            string_view::of(c"w"),
        ),
    );
    let w = last_declared(ctx);
    let mut promise = member(t, id(t, w) as *mut Expression, string_view::of(c"promise")) as *mut Expression;
    if Random::coin(r) {
        promise = chain(ctx, promise);
    }
    emit_promise(ctx, cg, promise, out);
    let settle: *const i8 = if Random::chance(r, Tunable::call(PROMISE_OPS_REJECT_CHANCE.p())) {
        c"reject".as_ptr()
    } else {
        c"resolve".as_ptr()
    };
    let value = CodeGen::value(cg, JsType::Unknown, 1);
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        deferred,
        CodeGen::stmt(
            cg,
            call_method(
                t,
                id(t, w) as *mut Expression,
                string_view::from_s(settle),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[value]),
                ))
                .0,
            ) as *mut Expression,
        ),
    );
}

/// `async function* g(a) {...}` with generated statements and 1-3 yields of
/// generated values. Declares g at `ctx`, and returns its name and its number
/// of parameters.
pub unsafe fn async_generator(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    param_count: *mut i32,
) -> string_view {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let name = Builder::fresh_name((*ctx).builder, string_view::of(c"g"));
    rt::object!(nested = GenContext::nested(ctx, true, false, true, true));
    hide_enclosing_functions(nested);
    let np = Random::range(r, 0, Tunable::as_int(PROMISE_OPS_MAX_PARAMS.p()) as isize) as i32;
    rt::object!(
        vector<*mut Expression, allocator<*mut Expression>>,
        params = CodeGen::parameters(
            cg,
            nested,
            np,
            string_view::of(c"a"),
            std::ptr::null_mut::<vector<string_view, allocator<string_view>>>(),
            std::ptr::null_mut::<vector<JsType, allocator<JsType>>>()
        )
    );
    let mut inner = CodeGen::new(nested);
    // The statements and the yields come in program order. Thus a yield can
    // use the variables of the statements before it.
    let mut statements = Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_STATEMENTS.p()), 0.5);
    let mut yields: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_YIELDS.p()).wrapping_sub(1), 0.5));
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    while statements.wrapping_add(yields) > 0 {
        if Random::index(r, statements.wrapping_add(yields) as usize) < statements as usize {
            {
                rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
                CodeGen::body(t_2.p(), &raw mut inner, nested, 1);
                push_all(&raw mut body, t_2.live());
            }
            statements = statements.wrapping_sub(1);
        } else {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut body,
                CodeGen::stmt(
                    &raw mut inner,
                    yield_(t, CodeGen::value(&raw mut inner, JsType::Unknown, 1), false) as *mut Expression,
                ),
            );
            yields = yields.wrapping_sub(1);
        }
    }
    let fn_ = function_decl(
        t,
        name,
        &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
        true,
        true,
    );
    vector::<*mut Expression, allocator<*mut Expression>>::assign_move(
        &raw mut (*fn_).base_function_data.params,
        params,
    );
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(out, fn_ as *mut Statement);
    GenContext::declare(ctx, name, JsType::Function, false);
    *param_count = np;
    name
}

/// The iterable of Array.fromAsync or of for await: a call of a new async
/// generator, or an array of promises, thenables and values.
pub unsafe fn async_source(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> *mut Expression {
    if Random::chance(GenContext::rng(ctx), Tunable::call(PROMISE_OPS_ARRAY_CHANCE.p())) {
        return promise_array(ctx, false);
    }
    let mut param_count: i32 = 0;
    let g = async_generator(ctx, cg, out, &raw mut param_count);
    CodeGen::call_with_arguments(cg, id(GenContext::tree(ctx), g) as *mut Expression, param_count) as *mut Expression
}

/// `Array.fromAsync(source)`, sometimes with a mapping function.
pub unsafe fn from_async(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> *mut Expression {
    let t = GenContext::tree(ctx);
    rt::scoped!(
        vector<*mut Expression, allocator<*mut Expression>>,
        args = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(initializer_list::of(&[
            async_source(ctx, cg, out)
        ]))
    );
    if Random::chance(GenContext::rng(ctx), Tunable::call(PROMISE_OPS_MAPPER_CHANCE.p())) {
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(&raw mut args, callback(ctx, 2));
    }
    call_method(
        t,
        id(t, string_view::of(c"Array")) as *mut Expression,
        string_view::of(c"fromAsync"),
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
    ) as *mut Expression
}

/// `for await (const x of source) {...}` with a generated body. In an async
/// function, the loop can stay bare. Elsewhere it goes into a new async arrow
/// function that is called at once.
pub unsafe fn for_await(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let source = async_source(ctx, cg, out);
    let loop_ = move |at: *mut GenContext| -> *mut Statement {
        let x = Builder::fresh_name((*ctx).builder, string_view::of(c"x"));
        rt::object!(body_ctx = GenContext::inner(at, true, false));
        hide_enclosing_functions(body_ctx);
        GenContext::declare(body_ctx, x, JsType::Unknown, false);
        let mut body_cg = CodeGen::new(body_ctx);
        rt::object!(
            vector<*mut Statement, allocator<*mut Statement>>,
            body = CodeGen::body(&raw mut body_cg, body_ctx, promise_body_count(r))
        );
        let kind: VariableKind = if Random::coin(r) { VariableKind::Const } else { VariableKind::Let };
        for_of(
            t,
            kind,
            x,
            source,
            block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)).0)
                as *mut Statement,
            /* is_await= */ true,
        ) as *mut Statement
    };
    if (*ctx).syntax.in_async
        && !(*ctx).syntax.in_static_block
        && Random::chance(r, Tunable::call(PROMISE_OPS_DIRECT_CHANCE.p()))
    {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(out, loop_(ctx));
        return;
    }
    rt::object!(async_ctx = GenContext::nested(ctx, true, true, true, false));
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(initializer_list::<
            *mut Statement,
        >::of(&[loop_(
            async_ctx
        )]))
    );
    emit_promise(
        ctx,
        cg,
        call(
            t,
            arrow(
                t,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
                true,
            ) as *mut Expression,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
        ) as *mut Expression,
        out,
    );
}

/// Fuzzilli: PromiseGenerator (CodeGen/CodeGenerators.swift:3243) and
/// ForAwaitOfLoopGenerator (CodeGen/CodeGenerators.swift:2931). Fuzzilli gets
/// the combinators, the chains and Array.fromAsync from its typed builtins.
pub unsafe fn gen_promise_ops(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        deferred = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    let shapes: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_SHAPES.p()).wrapping_sub(1), 0.5));
    for _ in 0..shapes {
        match {
            Random::weighted(
                r,
                &rt::scoped(vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::of(&[
                    Tunable::call(PROMISE_OPS_EXECUTOR_WEIGHT.p()),
                    Tunable::call(PROMISE_OPS_COMBINATOR_WEIGHT.p()),
                    Tunable::call(PROMISE_OPS_CHAIN_WEIGHT.p()),
                    Tunable::call(PROMISE_OPS_FROM_ASYNC_WEIGHT.p()),
                    Tunable::call(PROMISE_OPS_FOR_AWAIT_WEIGHT.p()),
                ])))
                .0,
            )
        } {
            0 => {
                emit_promise(ctx, cg, new_promise(ctx), out);
            }
            1 => {
                if Random::chance(r, Tunable::call(PROMISE_OPS_WITH_RESOLVERS_CHANCE.p())) {
                    with_resolvers(ctx, cg, out, &raw mut deferred);
                } else {
                    let method = Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8>::of(&[
                            c"all".as_ptr(),
                            c"allSettled".as_ptr(),
                            c"any".as_ptr(),
                            c"race".as_ptr(),
                        ]),
                    );
                    emit_promise(
                        ctx,
                        cg,
                        promise_call(
                            GenContext::tree(ctx),
                            string_view::from_s(method),
                            &mut rt::scoped(
                                vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                    initializer_list::of(&[promise_array(ctx, true)]),
                                ),
                            )
                            .0,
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
    push_all(out, &raw const deferred);
    true
}

// --- HostObjectDecl
// --------------------------------------------------------------

/// One shape by default. An interceptor object and an access-checked object
/// in the same program make every later execution slower (6 ms to about
/// 250 ms each). This continues until the d8 process respawns.
pub static HOST_OBJECT_DECL_MAX_SHAPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_shapes() {
    Tunable::construct(
        HOST_OBJECT_DECL_MAX_SHAPES.p(),
        string_view::of(c"generators.HostObjectDecl.max_shapes"),
        1.0,
        1.0,
        16.0,
        string_view::of(c"most host object shapes in one invocation"),
    );
}

pub static HOST_OBJECT_DECL_INTERCEPTOR_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_interceptor_weight() {
    Tunable::construct(
        HOST_OBJECT_DECL_INTERCEPTOR_WEIGHT.p(),
        string_view::of(c"generators.HostObjectDecl.interceptor_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of d8.test.createInterceptorObject"),
    );
}

pub static HOST_OBJECT_DECL_ACCESS_CHECKED_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_access_checked_weight() {
    Tunable::construct(
        HOST_OBJECT_DECL_ACCESS_CHECKED_WEIGHT.p(),
        string_view::of(c"generators.HostObjectDecl.access_checked_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of d8.test.createAccessCheckedObject and createAccessCheckedInterceptorObject"),
    );
}

pub static HOST_OBJECT_DECL_SET_POLICY_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_set_policy_weight() {
    Tunable::construct(
        HOST_OBJECT_DECL_SET_POLICY_WEIGHT.p(),
        string_view::of(c"generators.HostObjectDecl.set_policy_weight"),
        1.0,
        0.0,
        1e02,
        string_view::of(c"weight of d8.test.setAccessPolicy"),
    );
}

pub static HOST_OBJECT_DECL_WITH_INTERCEPTOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_with_interceptor_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_WITH_INTERCEPTOR_CHANCE.p(),
        string_view::of(c"generators.HostObjectDecl.with_interceptor_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an access-checked object also has an interceptor"),
    );
}

pub static HOST_OBJECT_DECL_BOOLEAN_POLICY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_boolean_policy_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_BOOLEAN_POLICY_CHANCE.p(),
        string_view::of(c"generators.HostObjectDecl.boolean_policy_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an access policy is a boolean instead of a policy name"),
    );
}

pub static HOST_OBJECT_DECL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_statements() {
    Tunable::construct(
        HOST_OBJECT_DECL_MAX_STATEMENTS.p(),
        string_view::of(c"generators.HostObjectDecl.max_statements"),
        3.0,
        1.0,
        64.0,
        string_view::of(c"most generated statements in an interceptor callback"),
    );
}

pub static HOST_OBJECT_DECL_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_arrow_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_ARROW_CHANCE.p(),
        string_view::of(c"generators.HostObjectDecl.arrow_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an interceptor callback is an arrow function"),
    );
}

pub static HOST_OBJECT_DECL_KEY_CHECK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_key_check_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_KEY_CHECK_CHANCE.p(),
        string_view::of(c"generators.HostObjectDecl.key_check_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an interceptor callback returns a special value for one property name"),
    );
}

pub static HOST_OBJECT_DECL_GUARD_BODY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_guard_body_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_GUARD_BODY_CHANCE.p(),
        string_view::of(c"generators.HostObjectDecl.guard_body_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that the generated statements of an interceptor callback are in a try statement"),
    );
}

pub static HOST_OBJECT_DECL_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_ops() {
    Tunable::construct(
        HOST_OBJECT_DECL_MAX_OPS.p(),
        string_view::of(c"generators.HostObjectDecl.max_ops"),
        3.0,
        1.0,
        16.0,
        string_view::of(c"most property operations on a host object"),
    );
}

pub static HOST_OBJECT_DECL_UNGUARDED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_unguarded_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_UNGUARDED_CHANCE.p(),
        string_view::of(c"generators.HostObjectDecl.unguarded_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an operation on a host object that cannot throw is not in a try statement"),
    );
}

pub static HOST_OBJECT_DECL_LOOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_loop_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_LOOP_CHANCE.p(),
        string_view::of(c"generators.HostObjectDecl.loop_chance"),
        0.25,
        0.0,
        1.0,
        string_view::of(c"probability that the operations on a host object are in a loop"),
    );
}

pub static HOST_OBJECT_DECL_MAX_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_iterations() {
    Tunable::construct(
        HOST_OBJECT_DECL_MAX_ITERATIONS.p(),
        string_view::of(c"generators.HostObjectDecl.max_iterations"),
        1e01,
        1.0,
        1e03,
        string_view::of(c"most iterations of that loop"),
    );
}

pub static HOST_OBJECT_DECL_VISIBLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_visible_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_VISIBLE_CHANCE.p(),
        string_view::of(c"generators.HostObjectDecl.visible_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability that setAccessPolicy gets any visible variable, in a try statement"),
    );
}

pub static HOST_OBJECT_DECL_KNOWN_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_known_key_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_KNOWN_KEY_CHANCE.p(),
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
    t: *mut Tree,
    name: string_view,
    args: *mut vector<*mut Expression, allocator<*mut Expression>>,
) -> *mut Expression {
    call_method(
        t,
        member(t, id(t, string_view::of(c"d8")) as *mut Expression, string_view::of(c"test")) as *mut Expression,
        name,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(args)).0,
    ) as *mut Expression
}

/// The interceptor callback of a host object: a function of the property name
/// with generated statements. It returns a visible value or a literal.
/// Sets *may_throw if the callback can throw, and *key to the property name
/// that it checks. Fuzzilli: buildInterceptorCallback
/// (Profiles/V8CommonProfile.swift:360).
pub unsafe fn interceptor_callback(
    ctx: *mut GenContext,
    may_throw: *mut bool,
    key: *mut string_view,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let arrow = Random::chance(r, Tunable::call(HOST_OBJECT_DECL_ARROW_CHANCE.p()));
    rt::scoped!(vector<Param, allocator<Param>>, params = vector::<Param, allocator<Param>>::from_initializer_list_param(initializer_list::of(&[Param { name: Builder::fresh_name((*ctx).builder, string_view::of(c"k")), type_: JsType::Unknown }])));
    rt::object!(GenContext, nested = function_context(ctx, arrow, false, false, &raw const params));
    // The receiver of a plain callback is the host object. A load of this.p
    // in the callback calls the callback again, without end.
    (*nested).syntax.has_this = false;
    // Property operations call the callback later, also in other jobs.
    hide_enclosing_functions(nested);
    let mut inner = CodeGen::new(nested);
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        body = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    *key = string_view::new();
    if Random::chance(r, Tunable::call(HOST_OBJECT_DECL_KEY_CHECK_CHANCE.p())) {
        *key = CodeGen::property_name(&raw mut inner);
        let test = binary(
            t,
            BinaryOp::StrictEq,
            id(t, (*vector::<Param, allocator<Param>>::index(&raw const params, 0)).name) as *mut Expression,
            str_(t, *key) as *mut Expression,
        ) as *mut Expression;
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
            &raw mut body,
            if_(t, test, return_(t, plain_value(&raw mut inner)) as *mut Statement, std::ptr::null_mut::<Statement>())
                as *mut Statement,
        );
    }
    let count: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(HOST_OBJECT_DECL_MAX_STATEMENTS.p()).wrapping_sub(1),
        0.5,
    ));
    *may_throw = !Random::chance(r, Tunable::call(HOST_OBJECT_DECL_GUARD_BODY_CHANCE.p()));
    if *may_throw {
        {
            rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::body(t_2.p(), &raw mut inner, nested, count);
            push_all(&raw mut body, t_2.live());
        }
    } else {
        // The return statement must not see the variables of the try block.
        rt::object!(block = GenContext::construct_copy(nested));
        let mut block_cg = CodeGen::new(block);
        {
            rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
            rt::temp!(t_3, vector<*mut Statement, allocator<*mut Statement>>);
            CodeGen::body(t_2.p(), &raw mut block_cg, block, count);
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                &raw mut body,
                try_(
                    t,
                    t_2.live(),
                    Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
                    {
                        *t_3.p() = vector::<*mut Statement, allocator<*mut Statement>>::new();
                        t_3.live()
                    },
                    std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                ) as *mut Statement,
            );
        }
    }
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        &raw mut body,
        return_(t, plain_value(&raw mut inner)) as *mut Statement,
    );
    make_function(
        t,
        arrow,
        false,
        &raw const params,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut body)).0,
    )
}

/// An access policy that d8 accepts: true, false, "same-context" or
/// "security-token". Sets *denies for false, which stops all access.
/// Fuzzilli: buildAccessCheck (Profiles/V8CommonProfile.swift:353).
pub unsafe fn access_policy(ctx: *mut GenContext, denies: *mut bool) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if Random::chance(r, Tunable::call(HOST_OBJECT_DECL_BOOLEAN_POLICY_CHANCE.p())) {
        let allow = Random::coin(r);
        *denies = !allow;
        return bool_(t, allow) as *mut Expression;
    }
    *denies = false;
    str_(t, if Random::coin(r) { string_view::of(c"same-context") } else { string_view::of(c"security-token") })
        as *mut Expression
}

/// A key for a load or an `in` check on `object`.
pub unsafe fn host_object_key(c: *mut CodeGen, object: *const HostObject) -> *mut Expression {
    if !(*object).key.empty() && Random::chance(CodeGen::rng(c), Tunable::call(HOST_OBJECT_DECL_KNOWN_KEY_CHANCE.p())) {
        return str_(CodeGen::tree(c), (*object).key) as *mut Expression;
    }
    if Random::coin(CodeGen::rng(c)) {
        str_(CodeGen::tree(c), CodeGen::property_name(c)) as *mut Expression
    } else {
        CodeGen::key(c)
    }
}

/// 1-3 property loads, stores, `in` checks, removes or key lists on `object`,
/// sometimes in a loop. An operation that can throw is in a try statement.
pub unsafe fn host_object_ops(
    ctx: *mut GenContext,
    object: *const HostObject,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let loop_ = Random::chance(r, Tunable::call(HOST_OBJECT_DECL_LOOP_CHANCE.p()));
    rt::object!(loop_ctx = GenContext::inner(ctx, true, false));
    let mut counter = string_view::new();
    if loop_ {
        counter = Builder::fresh_name((*ctx).builder, string_view::of(c"i"));
        GenContext::declare(loop_ctx, counter, JsType::Number, false);
    }
    // Without a loop, later generators can use the new variables.
    let at: *mut GenContext = if loop_ { loop_ctx } else { ctx };
    let mut c = CodeGen::new(at);
    let guard = (*object).may_throw || !Random::chance(r, Tunable::call(HOST_OBJECT_DECL_UNGUARDED_CHANCE.p()));
    // A statement that can throw goes into a try statement.
    let guarded = move |s: *mut Statement| {
        if guard {
            try_(
                t,
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                    initializer_list::of(&[s]),
                ))
                .0,
                Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
                &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
            ) as *mut Statement
        } else {
            s
        }
    };
    rt::scoped!(
        vector<*mut Statement, allocator<*mut Statement>>,
        ops = vector::<*mut Statement, allocator<*mut Statement>>::new()
    );
    let count: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(HOST_OBJECT_DECL_MAX_OPS.p()).wrapping_sub(1), 0.5));
    for _ in 0..count {
        let o = id(t, (*object).name);
        match Random::index(r, 5) {
            0 => {
                let load: *mut Expression = if Random::coin(r) {
                    CodeGen::property(&raw mut c, o as *mut Expression)
                } else {
                    index(t, o as *mut Expression, host_object_key(&raw mut c, object)) as *mut Expression
                };
                if guard {
                    {
                        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
                        CodeGen::declare_guarded(t_2.p(), &raw mut c, load, JsType::Unknown, string_view::of(c"v"));
                        push_all(&raw mut ops, t_2.live());
                    }
                } else {
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                        &raw mut ops,
                        CodeGen::declare(&raw mut c, load, JsType::Unknown, string_view::of(c"v")),
                    );
                }
            }
            1 => {
                // An unguarded store gets a primitive value. Then a store to
                // __proto__ cannot make a cycle, which throws.
                let value: *mut Expression =
                    if guard { CodeGen::value(&raw mut c, JsType::Unknown, 1) } else { primitive_literal(&raw mut c) };
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    &raw mut ops,
                    guarded(CodeGen::stmt(
                        &raw mut c,
                        assign(t, CodeGen::property(&raw mut c, o as *mut Expression), value, AssignOp::Assign)
                            as *mut Expression,
                    )),
                );
            }
            2 => {
                let in_ = binary(t, BinaryOp::In, host_object_key(&raw mut c, object), o as *mut Expression)
                    as *mut Expression;
                if guard {
                    {
                        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
                        CodeGen::declare_guarded(t_2.p(), &raw mut c, in_, JsType::Boolean, string_view::of(c"v"));
                        push_all(&raw mut ops, t_2.live());
                    }
                } else {
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                        &raw mut ops,
                        CodeGen::declare(&raw mut c, in_, JsType::Boolean, string_view::of(c"v")),
                    );
                }
            }
            3 => {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                    &raw mut ops,
                    guarded(CodeGen::stmt(
                        &raw mut c,
                        unary(t, UnaryOp::Delete, CodeGen::property(&raw mut c, o as *mut Expression))
                            as *mut Expression,
                    )),
                );
            }
            _ => {
                let reflect = Random::coin(r);
                let method: *const i8 = if reflect {
                    c"ownKeys".as_ptr()
                } else {
                    Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8>::of(&[
                            c"keys".as_ptr(),
                            c"getOwnPropertyNames".as_ptr(),
                            c"entries".as_ptr(),
                        ]),
                    )
                };
                let keys = call_method(
                    t,
                    id(t, if reflect { string_view::of(c"Reflect") } else { string_view::of(c"Object") })
                        as *mut Expression,
                    string_view::from_s(method),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[o as *mut Expression]),
                    ))
                    .0,
                ) as *mut Expression;
                if guard {
                    {
                        rt::temp!(t_2, vector<*mut Statement, allocator<*mut Statement>>);
                        CodeGen::declare_guarded(t_2.p(), &raw mut c, keys, JsType::Array, string_view::of(c"v"));
                        push_all(&raw mut ops, t_2.live());
                    }
                } else {
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                        &raw mut ops,
                        CodeGen::declare(&raw mut c, keys, JsType::Array, string_view::of(c"v")),
                    );
                }
            }
        }
    }
    if !loop_ {
        push_all(out, &raw const ops);
        return;
    }
    let iterations = Random::range(r, 1, Tunable::as_int(HOST_OBJECT_DECL_MAX_ITERATIONS.p()) as isize) as f64;
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        out,
        counted_loop(
            t,
            counter,
            num(t, iterations) as *mut Expression,
            block(t, &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut ops)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
}

/// `d8.test.createInterceptorObject(function(k) {...})` and operations on it.
/// Fuzzilli: V8InterceptorObjectGenerator (Profiles/V8CommonProfile.swift:367).
pub unsafe fn interceptor_object(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    made: *mut vector<HostObject, allocator<HostObject>>,
) {
    let t = GenContext::tree(ctx);
    let mut object = HostObject::new();
    // The callback comes first, as in Fuzzilli. Its generated statements can
    // then not change the new object.
    let callback = interceptor_callback(ctx, &raw mut object.may_throw, &raw mut object.key);
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        out,
        CodeGen::declare(
            cg,
            d8_test_call(
                t,
                string_view::of(c"createInterceptorObject"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[callback]),
                ))
                .0,
            ),
            JsType::Object,
            string_view::of(c"io"),
        ),
    );
    object.name = last_declared(ctx);
    host_object_ops(ctx, &raw const object, out);
    vector::<HostObject, allocator<HostObject>>::push_back_copy_6(made, &raw const object);
}

/// `d8.test.createAccessCheckedObject(policy)`, or
/// `d8.test.createAccessCheckedInterceptorObject(policy, function(k) {...})`,
/// and operations on it. Fuzzilli: V8AccessCheckedObjectGenerator
/// (Profiles/V8CommonProfile.swift:383).
pub unsafe fn access_checked_object(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    made: *mut vector<HostObject, allocator<HostObject>>,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut object = HostObject::new();
    object.access_checked = true;
    let mut denies = false;
    let create: *mut Expression = if Random::chance(r, Tunable::call(HOST_OBJECT_DECL_WITH_INTERCEPTOR_CHANCE.p())) {
        // The callback runs only when the access check fails.
        let mut callback_may_throw = false;
        let callback = interceptor_callback(ctx, &raw mut callback_may_throw, &raw mut object.key);
        let policy = access_policy(ctx, &raw mut denies);
        d8_test_call(
            t,
            string_view::of(c"createAccessCheckedInterceptorObject"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[policy, callback]),
            ))
            .0,
        )
    } else {
        let policy = access_policy(ctx, &raw mut denies);
        d8_test_call(
            t,
            string_view::of(c"createAccessCheckedObject"),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                initializer_list::of(&[policy]),
            ))
            .0,
        )
    };
    // A failed access check throws, except for loads with an interceptor.
    object.may_throw = denies;
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        out,
        CodeGen::declare(cg, create, JsType::Object, string_view::of(c"aco")),
    );
    object.name = last_declared(ctx);
    host_object_ops(ctx, &raw const object, out);
    vector::<HostObject, allocator<HostObject>>::push_back_copy_6(made, &raw const object);
}

/// The method name of the call that initializes `v`
/// (`createAccessCheckedObject` for `let v = d8.test.createAccessCheckedObject(
/// p)`), or empty if `v` has another initializer or if an assignment changes
/// it.
pub unsafe fn initializer_method(v: *const Variable) -> string_view {
    let binding = (*v).binding as *const Binding;
    if binding.is_null() || (*binding).assigned || (*binding).declaration.is_null() {
        return string_view::new();
    }
    let declarator = Node::as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>((*binding).declaration);
    if declarator.is_null()
        || (*declarator).target != (*binding).identifier as *mut Expression
        || (*declarator).init.is_null()
    {
        return string_view::new();
    }
    let call = Node::as_mut::<CallExpression, { CallExpression::KIND as u8 }>((*declarator).init as *mut Node);
    if call.is_null() {
        return string_view::new();
    }
    let member = Node::as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>((*call).callee as *mut Node);
    if member.is_null() || (*member).computed {
        return string_view::new();
    }
    let property = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*member).property as *mut Node);
    if !property.is_null() { (*property).name } else { string_view::new() }
}

/// True if `v` holds an access-checked object of the program: its initializer
/// calls d8.test.createAccessCheckedObject or
/// createAccessCheckedInterceptorObject, and no assignment changes it.
pub unsafe fn is_access_checked_variable(v: *const Variable) -> bool {
    initializer_method(v).starts_with_str_2(c"createAccessChecked".as_ptr())
}

/// True if `v` holds an interceptor object of the program.
pub unsafe fn is_interceptor_variable(v: *const Variable) -> bool {
    eq(initializer_method(v), string_view::of(c"createInterceptorObject"))
}

/// `d8.test.setAccessPolicy(object, policy)` on an access-checked object of
/// this invocation or of the program, then operations on it. Sometimes the
/// object is any visible variable, and the call is in a try statement.
/// Without an access-checked object, it makes one first. Fuzzilli:
/// V8SetAccessPolicyGenerator (Profiles/V8CommonProfile.swift:407).
pub unsafe fn set_access_policy(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
    made: *mut vector<HostObject, allocator<HostObject>>,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut denies = false;
    if Random::chance(r, Tunable::call(HOST_OBJECT_DECL_VISIBLE_CHANCE.p())) {
        let any = CodeGen::variable(cg, JsType::Unknown);
        if !any.is_null() {
            let policy = access_policy(ctx, &raw mut denies);
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                out,
                try_(
                    t,
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                        initializer_list::of(&[CodeGen::stmt(
                            cg,
                            d8_test_call(
                                t,
                                string_view::of(c"setAccessPolicy"),
                                &mut rt::scoped(
                                    vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                                        initializer_list::of(&[any as *mut Expression, policy]),
                                    ),
                                )
                                .0,
                            ),
                        )]),
                    ))
                    .0,
                    Builder::fresh_name((*ctx).builder, string_view::of(c"e")),
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                    std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                ) as *mut Statement,
            );
            return;
        }
    }
    // Index into `made`, or -1 for a variable of the program.
    rt::scoped!(VectorStringViewI32, candidates = VectorStringViewI32::new());
    let mut i: usize = 0;
    while i < vector::<HostObject, allocator<HostObject>>::size(made) {
        if (*vector::<HostObject, allocator<HostObject>>::index_mut(made, i)).access_checked {
            VectorStringViewI32::emplace_back::<string_view, i32, *mut string_view, i32>(
                &raw mut candidates,
                (*vector::<HostObject, allocator<HostObject>>::index_mut(made, i)).name,
                i as i32,
            );
        }
        i += 1;
    }
    for v in rt::each(
        vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
        vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
    ) {
        if is_access_checked_variable(v) {
            VectorStringViewI32::emplace_back::<string_view, i32, *const string_view, i32>(
                &raw mut candidates,
                (*v).name,
                -1,
            );
        }
    }
    if VectorStringViewI32::empty(&raw const candidates) {
        access_checked_object(ctx, cg, out, made);
        VectorStringViewI32::emplace_back::<string_view, i32, *mut string_view, i32>(
            &raw mut candidates,
            (*vector::<HostObject, allocator<HostObject>>::back_mut(made)).name,
            vector::<HostObject, allocator<HostObject>>::size(made).wrapping_sub(1) as i32,
        );
    }
    let target = *Random::pick_mut::<pair<string_view, i32>>(r, &raw mut candidates);
    let policy = access_policy(ctx, &raw mut denies);
    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
        out,
        CodeGen::stmt(
            cg,
            d8_test_call(
                t,
                string_view::of(c"setAccessPolicy"),
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                    initializer_list::of(&[id(t, target.first) as *mut Expression, policy]),
                ))
                .0,
            ),
        ),
    );
    let mut object = HostObject::new();
    if target.second >= 0 {
        let own = vector::<HostObject, allocator<HostObject>>::index_mut(made, target.second as usize);
        (*own).may_throw = denies;
        object = *own;
    } else {
        // The program can have given it an interceptor that throws.
        object.name = target.first;
        object.access_checked = true;
        object.may_throw = true;
    }
    host_object_ops(ctx, &raw const object, out);
}

/// Fuzzilli: V8InterceptorObjectGenerator, V8AccessCheckedObjectGenerator and
/// V8SetAccessPolicyGenerator (Profiles/V8CommonProfile.swift:367-412).
/// A program gets either interceptor objects or access-checked objects, not
/// both. With both, every later execution in the same d8 process is slower,
/// until the process respawns.
pub unsafe fn gen_host_object_decl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut vector<*mut Statement, allocator<*mut Statement>>,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut has_interceptor = false;
    let mut has_access_checked = false;
    for v in rt::each(
        vector::<Variable, allocator<Variable>>::begin_mut(&raw mut (*ctx).visible).__i,
        vector::<Variable, allocator<Variable>>::end_mut(&raw mut (*ctx).visible).__i,
    ) {
        has_access_checked = has_access_checked || is_access_checked_variable(v);
        has_interceptor = has_interceptor || is_interceptor_variable(v);
    }
    if has_access_checked && has_interceptor {
        return false;
    }
    rt::scoped!(vector<HostObject, allocator<HostObject>>, made = vector::<HostObject, allocator<HostObject>>::new());
    let shapes: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(HOST_OBJECT_DECL_MAX_SHAPES.p()).wrapping_sub(1),
        0.5,
    ));
    for _ in 0..shapes {
        match {
            Random::weighted(
                r,
                &rt::scoped(vector::<f64, allocator<f64>>::from_initializer_list(initializer_list::<f64>::of(&[
                    if has_access_checked { 0.0 } else { Tunable::call(HOST_OBJECT_DECL_INTERCEPTOR_WEIGHT.p()) },
                    if has_interceptor { 0.0 } else { Tunable::call(HOST_OBJECT_DECL_ACCESS_CHECKED_WEIGHT.p()) },
                    if has_interceptor { 0.0 } else { Tunable::call(HOST_OBJECT_DECL_SET_POLICY_WEIGHT.p()) },
                ])))
                .0,
            )
        } {
            0 => {
                if has_access_checked {
                    // the weights of all shapes are 0
                    return false;
                }
                interceptor_object(ctx, cg, out, &raw mut made);
                has_interceptor = true;
            }
            1 => {
                access_checked_object(ctx, cg, out, &raw mut made);
                has_access_checked = true;
            }
            _ => {
                set_access_policy(ctx, cg, out, &raw mut made);
                has_access_checked = true;
            }
        }
    }
    true
}

/// Generators for builtin APIs that need more than one typed call: promise
/// combinators and async iteration, and the host objects of d8.test.
pub unsafe fn api_generators(ret: *mut vector<ApiGenerator, allocator<ApiGenerator>>) {
    *ret = vector::<ApiGenerator, allocator<ApiGenerator>>::from_initializer_list(initializer_list::of(&[ApiGenerator { name: c"PromiseOps".as_ptr(), description: c"new Promise(executor), Promise.all/allSettled/any/race/withResolvers, then/catch/finally chains, Array.fromAsync, for await".as_ptr(), weight: 2.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_promise_ops) }, ApiGenerator { name: c"HostObjectDecl".as_ptr(), description: c"d8.test interceptor and access-checked objects, setAccessPolicy, property operations on them".as_ptr(), weight: 1.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_host_object_decl) }]));
}
