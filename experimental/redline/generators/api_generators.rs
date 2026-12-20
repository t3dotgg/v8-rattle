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
use crate::experimental::redline::core_::builder::{Builder, Call, JsType, Variable};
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
use crate::lib::algorithm::find_ptr___wrap_iter_4;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringViewBasicStringViewConstI32;
use crate::lib::vector::{
    VectorApiGenerator, VectorExpressionPtrAllocator, VectorF64Allocator, VectorHostObject, VectorJsType,
    VectorNodePtrAllocator, VectorParam, VectorStatementPtrAllocator, VectorStringViewAllocator,
    VectorStringViewPairAllocatorI32, VectorVariableAllocator,
};

/// One generator of api_generators.cc. GeneratorSet::CreateDefault() registers
/// these entries after the generators of generators.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiGenerator {
    pub name: *const i8,
    pub description: *const i8,
    pub weight: f64,
    pub requirements: u32,
    pub fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut VectorStatementPtrAllocator) -> bool>,
}

pub unsafe fn push_all(out: *mut VectorStatementPtrAllocator, statements: *const VectorStatementPtrAllocator) {
    VectorStatementPtrAllocator::insert_with_last_ptr___wrap_iter_ptr___wrap_iter(
        out,
        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(out)),
        VectorStatementPtrAllocator::begin_const(statements),
        VectorStatementPtrAllocator::end_const(statements),
    );
}

/// The name that the last cg.Declare() registered. Declare() puts the new
/// variable at the front of the visible list.
pub unsafe fn last_declared(ctx: *const GenContext) -> basic_string_view<i8, CharTraitsI8> {
    (*VectorVariableAllocator::front_const(&raw const (*ctx).visible)).name
}

/// A parameter of a new function, with the type that its body sees.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Param {
    pub name: basic_string_view<i8, CharTraitsI8>,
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
    params: *const VectorParam,
) {
    GenContext::nested(ret, at, true, arrow, is_async, is_generator);
    let _nested = rt::guard(ret);
    for p in rt::each(VectorParam::begin_const(params).__i, VectorParam::end_const(params).__i) {
        GenContext::declare(ret, (*p).name, (*p).type_, false);
    }
    core::mem::forget(_nested);
}

/// A function expression or an arrow function with `params` and `body`.
pub unsafe fn make_function(
    t: *mut Tree,
    arrow: bool,
    is_async: bool,
    params: *const VectorParam,
    body: *mut VectorStatementPtrAllocator,
) -> *mut Expression {
    rt::scoped!(VectorStringViewAllocator, names = VectorStringViewAllocator::new());
    VectorStringViewAllocator::reserve(&raw mut names, VectorParam::size(params));
    for p in rt::each(VectorParam::begin_const(params).__i, VectorParam::end_const(params).__i) {
        VectorStringViewAllocator::push_back(&raw mut names, (*p).name);
    }
    if arrow {
        return ast_builder::arrow(
            t,
            &mut rt::scoped(VectorStringViewAllocator::new_move(&raw mut names)).0,
            &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
            is_async,
        ) as *mut Expression;
    }
    function(
        t,
        basic_string_view::<i8, CharTraitsI8> { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
        &mut rt::scoped(VectorStringViewAllocator::new_move(&raw mut names)).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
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
            initializer_list::<JsType> {
                __begin: &[JsType::Number, JsType::String, JsType::Boolean, JsType::Nullish] as *const [JsType; 4]
                    as *const JsType,
                __size: 4,
            },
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
pub unsafe fn enclosing_function_names(ret: *mut VectorStringViewAllocator, ctx: *mut GenContext) {
    *ret = VectorStringViewAllocator::new();
    let _names = rt::guard(ret);
    let mut node = (*ctx).slot.owner;
    while !node.is_null() {
        'next: {
            let mut function: *const FunctionData = std::ptr::null::<FunctionData>();
            let declaration = Node::as_::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>(node);
            if !declaration.is_null() {
                function = if declaration.is_null() {
                    std::ptr::null_mut::<FunctionData>()
                } else {
                    &raw mut (*declaration).base_function_data
                };
            } else {
                let expression = Node::as_::<FunctionExpression, { FunctionExpression::KIND as u8 }>(node);
                if !expression.is_null() {
                    function = if expression.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*expression).base_function_data
                    };
                } else {
                    let arrow = Node::as_::<ArrowFunctionExpression, { ArrowFunctionExpression::KIND as u8 }>(node);
                    if !arrow.is_null() {
                        function = if arrow.is_null() {
                            std::ptr::null_mut::<FunctionData>()
                        } else {
                            &raw mut (*arrow).base_function_data
                        };
                    }
                }
            }
            if function.is_null() {
                break 'next;
            }
            if !(*function).name.is_null() {
                VectorStringViewAllocator::push_back(ret, (*(*function).name).name);
            }
            let parent = Builder::parent_of((*ctx).builder, node);
            if parent.is_null() {
                break 'next;
            }
            let declarator = Node::as_::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>(parent);
            if !declarator.is_null() {
                let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*declarator).target as *mut Node);
                if !id.is_null() {
                    VectorStringViewAllocator::push_back(ret, (*id).name);
                }
            } else {
                let assignment = Node::as_::<AssignmentExpression, { AssignmentExpression::KIND as u8 }>(parent);
                if !assignment.is_null() {
                    let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*assignment).left as *mut Node);
                    if !id.is_null() {
                        VectorStringViewAllocator::push_back(ret, (*id).name);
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
    rt::object!(VectorStringViewAllocator, names = enclosing_function_names(later));
    if VectorStringViewAllocator::empty(names) {
        return;
    }
    erase_if_variable(&raw mut (*later).visible, HideEnclosingFunctionsClosure { names: names });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HideEnclosingFunctionsClosure {
    pub names: *const VectorStringViewAllocator,
}

impl HideEnclosingFunctionsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, v: *const Variable) -> bool {
        !eq_wrap_iter_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
            find_ptr___wrap_iter_4::<*const basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                VectorStringViewAllocator::begin_const((*this).names),
                VectorStringViewAllocator::end_const((*this).names),
                &raw const (*v).name,
            ),
            VectorStringViewAllocator::end_const((*this).names),
        )
    }
}

impl Call<Variable> for HideEnclosingFunctionsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, v: *const Variable) -> bool { HideEnclosingFunctionsClosure::call(this, v) }
}

// --- PromiseOps
// ------------------------------------------------------------------

pub static PROMISE_OPS_MAX_SHAPES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_shapes() {
    Tunable::construct(
        PROMISE_OPS_MAX_SHAPES.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.max_shapes".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most promise shapes in one invocation".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_EXECUTOR_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_executor_weight() {
    Tunable::construct(
        PROMISE_OPS_EXECUTOR_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.executor_weight".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"weight of new Promise(executor) with a generated executor".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_COMBINATOR_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_combinator_weight() {
    Tunable::construct(
        PROMISE_OPS_COMBINATOR_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.combinator_weight".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        1.5,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"weight of Promise.all, allSettled, any, race and withResolvers".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_CHAIN_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_chain_weight() {
    Tunable::construct(
        PROMISE_OPS_CHAIN_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.chain_weight".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        1.5,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"weight of then, catch and finally chains".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_FROM_ASYNC_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_from_async_weight() {
    Tunable::construct(
        PROMISE_OPS_FROM_ASYNC_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.from_async_weight".as_ptr(),
            __size: 39,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"weight of Array.fromAsync".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_FOR_AWAIT_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_for_await_weight() {
    Tunable::construct(
        PROMISE_OPS_FOR_AWAIT_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.for_await_weight".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"weight of for await loops".as_ptr(),
            __size: 25,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_statements() {
    Tunable::construct(
        PROMISE_OPS_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.max_statements".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in an executor, a callback, a then method or a loop body".as_ptr(),
            __size: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_arrow_chance() {
    Tunable::construct(
        PROMISE_OPS_ARROW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.arrow_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an executor or a callback is an arrow function".as_ptr(),
            __size: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_ASYNC_CALLBACK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_async_callback_chance() {
    Tunable::construct(
        PROMISE_OPS_ASYNC_CALLBACK_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.async_callback_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callback is an async function".as_ptr(),
            __size: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_REJECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_reject_chance() {
    Tunable::construct(
        PROMISE_OPS_REJECT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.reject_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an executor, a thenable or a new promise rejects instead of resolving".as_ptr(),
            __size: 86,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_THROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_throw_chance() {
    Tunable::construct(
        PROMISE_OPS_THROW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.throw_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an executor, a thenable or a callback throws".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_SILENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_silent_chance() {
    Tunable::construct(
        PROMISE_OPS_SILENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.silent_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a thenable never calls back".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_VISIBLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_visible_chance() {
    Tunable::construct(
        PROMISE_OPS_VISIBLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.visible_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability to use a visible promise, if there is one, instead of a new promise".as_ptr(),
            __size: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_MAX_ELEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_elements() {
    Tunable::construct(
        PROMISE_OPS_MAX_ELEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.max_elements".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most elements in an array of promises, thenables and values".as_ptr(),
            __size: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_PROMISE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_promise_element_chance() {
    Tunable::construct(
        PROMISE_OPS_PROMISE_ELEMENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.promise_element_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an element of such an array is a promise".as_ptr(),
            __size: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_THENABLE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_thenable_element_chance() {
    Tunable::construct(
        PROMISE_OPS_THENABLE_ELEMENT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.thenable_element_chance".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an element of such an array that is not a promise is a thenable".as_ptr(),
            __size: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_WITH_RESOLVERS_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_with_resolvers_chance() {
    Tunable::construct(
        PROMISE_OPS_WITH_RESOLVERS_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.with_resolvers_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability of Promise.withResolvers() and a later resolve or reject call instead of a combinator"
                    .as_ptr(),
            __size: 97,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_MAX_LINKS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_links() {
    Tunable::construct(
        PROMISE_OPS_MAX_LINKS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.max_links".as_ptr(),
            __size: 31,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most then, catch and finally links in a chain".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_RETURN_THENABLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_return_thenable_chance() {
    Tunable::construct(
        PROMISE_OPS_RETURN_THENABLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.return_thenable_chance".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callback returns a thenable".as_ptr(),
            __size: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_RETURN_PROMISE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_return_promise_chance() {
    Tunable::construct(
        PROMISE_OPS_RETURN_PROMISE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.return_promise_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a callback returns a promise".as_ptr(),
            __size: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_HANDLED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_handled_chance() {
    Tunable::construct(
        PROMISE_OPS_HANDLED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.handled_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.95,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that a promise gets a last handler that cannot throw: .catch(f) or .then(f, g)"
                .as_ptr(),
            __size: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_DECLARE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_declare_chance() {
    Tunable::construct(
        PROMISE_OPS_DECLARE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.declare_chance".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the resulting promise is declared for later generators".as_ptr(),
            __size: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_MAX_YIELDS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_yields() {
    Tunable::construct(
        PROMISE_OPS_MAX_YIELDS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.max_yields".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most yields in a new async generator".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_MAX_PARAMS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_max_params() {
    Tunable::construct(
        PROMISE_OPS_MAX_PARAMS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.max_params".as_ptr(),
            __size: 32,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most parameters of a new async generator".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_MAPPER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_mapper_chance() {
    Tunable::construct(
        PROMISE_OPS_MAPPER_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.mapper_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that Array.fromAsync gets a mapping function".as_ptr(),
            __size: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_ARRAY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_array_chance() {
    Tunable::construct(
        PROMISE_OPS_ARRAY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.array_chance".as_ptr(),
            __size: 34,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that Array.fromAsync or for await iterates an array instead of an async generator"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static PROMISE_OPS_DIRECT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_promise_ops_direct_chance() {
    Tunable::construct(
        PROMISE_OPS_DIRECT_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.PromiseOps.direct_chance".as_ptr(),
            __size: 35,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that for await in an async function is not in a new async arrow function".as_ptr(),
            __size: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn promise_body_count(r: *mut Random) -> i32 {
    1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_STATEMENTS.p()).wrapping_sub(1), 0.5))
}

/// `Promise.name(args)`.
pub unsafe fn promise_call(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    args: *mut VectorExpressionPtrAllocator,
) -> *mut Expression {
    call_method(
        t,
        id(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Promise".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        name,
        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
    ) as *mut Expression
}

/// The last statement of an executor or of a then method: a call of `resolve`
/// or `reject`, or a throw. It is nullptr for a then method that never calls
/// back.
pub unsafe fn settle(
    nested: *mut GenContext,
    mut resolve: basic_string_view<i8, CharTraitsI8>,
    mut reject: basic_string_view<i8, CharTraitsI8>,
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
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        CodeGen::stmt(
            &raw mut inner,
            call(t, id(t, callee) as *mut Expression, {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_3.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            t_2 = [CodeGen::value(&raw mut inner, JsType::Unknown, 1)];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size: 1,
                    },
                );
                t_3.live()
            }) as *mut Expression,
        )
    }
}

/// `new Promise((resolve, reject) => {...})` with a generated body, then a
/// resolve or reject call or a throw.
pub unsafe fn new_promise(at: *mut GenContext) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let arrow = Random::chance(r, Tunable::call(PROMISE_OPS_ARROW_CHANCE.p()));
    rt::object!(
        params = VectorParam::construct_from_initializer_list_param(initializer_list::<Param> {
            __begin: &[
                Param {
                    name: Builder::fresh_name(
                        (*at).builder,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"resolve".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData
                        }
                    ),
                    type_: JsType::Function
                },
                Param {
                    name: Builder::fresh_name(
                        (*at).builder,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"reject".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData
                        }
                    ),
                    type_: JsType::Function
                }
            ] as *const [Param; 2] as *const Param,
            __size: 2
        })
    );
    rt::object!(GenContext, nested = function_context(at, arrow, false, false, params));
    let mut inner = CodeGen::new(nested);
    rt::object!(VectorStatementPtrAllocator, body = CodeGen::body(&raw mut inner, nested, promise_body_count(r)));
    VectorStatementPtrAllocator::push_back_move_move(
        body,
        settle(nested, (*VectorParam::index_const(params, 0)).name, (*VectorParam::index_const(params, 1)).name, false),
    );
    {
        rt::temp!(t_2, VectorStatementPtrAllocator);
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_4, VectorExpressionPtrAllocator);
        make(
            t,
            id(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Promise".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_4.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            *t_2.p() = VectorStatementPtrAllocator::new_move(body);
                            t_3 = [make_function(t, arrow, false, params, t_2.live())];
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

/// `{ then(resolve, reject) {...} }` with a generated body, then a resolve or
/// reject call, a throw or nothing.
pub unsafe fn thenable(at: *mut GenContext) -> *mut Expression {
    let t = GenContext::tree(at);
    rt::object!(
        params = VectorParam::construct_from_initializer_list_param(initializer_list::<Param> {
            __begin: &[
                Param {
                    name: Builder::fresh_name(
                        (*at).builder,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"r".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        }
                    ),
                    type_: JsType::Function
                },
                Param {
                    name: Builder::fresh_name(
                        (*at).builder,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"j".as_ptr(),
                            __size: 1,
                            _of: std::marker::PhantomData
                        }
                    ),
                    type_: JsType::Function
                }
            ] as *const [Param; 2] as *const Param,
            __size: 2
        })
    );
    rt::object!(GenContext, nested = function_context(at, false, false, false, params));
    (*nested).syntax.in_method = true;
    hide_enclosing_functions(nested);
    let mut inner = CodeGen::new(nested);
    rt::object!(
        VectorStatementPtrAllocator,
        body = CodeGen::body(&raw mut inner, nested, promise_body_count(GenContext::rng(at)))
    );
    let end =
        settle(nested, (*VectorParam::index_const(params, 0)).name, (*VectorParam::index_const(params, 1)).name, true);
    if !end.is_null() {
        VectorStatementPtrAllocator::push_back(body, end);
    }
    let then: *mut FunctionExpression = {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
        rt::temp!(t_4, VectorStringViewAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        function(
            t,
            basic_string_view::<i8, CharTraitsI8> {
                __data: rt::EMPTY.as_ptr(),
                __size: 0,
                _of: std::marker::PhantomData,
            },
            {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_4.p(),
                    InitializerListStringView {
                        __begin: {
                            t_2 = [
                                (*VectorParam::index_const(params, 0)).name,
                                (*VectorParam::index_const(params, 1)).name,
                            ];
                            &raw const t_2
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 2,
                    },
                );
                t_4.live()
            },
            {
                *t_3.p() = VectorStatementPtrAllocator::new_move(body);
                t_3.live()
            },
            false,
            false,
        )
    };
    {
        let mut t_2 = rt::room!([*mut Node; 1]);
        rt::temp!(t_4, VectorNodePtrAllocator);
        VectorNodePtrAllocator::construct_from_initializer_list(
            t_4.p(),
            initializer_list::<*mut Node> {
                __begin: {
                    t_2 = [method(
                        t,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"then".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                        then,
                    ) as *mut Node];
                    &raw const t_2
                } as *const *mut Node,
                __size: 1,
            },
        );
        object(t, t_4.live()) as *mut Expression
    }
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
        return {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            promise_call(
                t,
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
                                t_2 = [CodeGen::value(&raw mut c, JsType::Unknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            )
        };
    }
    if Random::chance(r, Tunable::call(PROMISE_OPS_REJECT_CHANCE.p())) {
        return {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            promise_call(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"reject".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [CodeGen::value(&raw mut c, JsType::Unknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            )
        };
    }
    new_promise(at)
}

/// An array of promises, thenables and values.
pub unsafe fn promise_array(at: *mut GenContext, may_reject: bool) -> *mut Expression {
    let r = GenContext::rng(at);
    let mut c = CodeGen::new(at);
    let count: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_ELEMENTS.p()).wrapping_sub(1), 0.5));
    rt::scoped!(VectorExpressionPtrAllocator, elements = VectorExpressionPtrAllocator::new());
    for _ in 0..count {
        if Random::chance(r, Tunable::call(PROMISE_OPS_PROMISE_ELEMENT_CHANCE.p())) {
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut elements, some_promise(at, may_reject));
        } else if Random::chance(r, Tunable::call(PROMISE_OPS_THENABLE_ELEMENT_CHANCE.p())) {
            VectorExpressionPtrAllocator::push_back_move_move(&raw mut elements, thenable(at));
        } else {
            VectorExpressionPtrAllocator::push_back_move_move(
                &raw mut elements,
                CodeGen::value(&raw mut c, JsType::Unknown, 1),
            );
        }
    }
    array(GenContext::tree(at), &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut elements)).0)
        as *mut Expression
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
    rt::scoped!(VectorParam, params = VectorParam::new());
    for _ in 0..param_count {
        VectorParam::push_back_move_move_2(
            &raw mut params,
            &mut Param {
                name: Builder::fresh_name(
                    (*at).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"x".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                type_: JsType::Unknown,
            },
        );
    }
    rt::object!(GenContext, nested = function_context(at, arrow, is_async, false, &raw const params));
    hide_enclosing_functions(nested);
    let mut inner = CodeGen::new(nested);
    rt::object!(VectorStatementPtrAllocator, body = CodeGen::body(&raw mut inner, nested, promise_body_count(r)));
    VectorStatementPtrAllocator::push_back_move_move(body, callback_end(nested));
    make_function(
        GenContext::tree(at),
        arrow,
        is_async,
        &raw const params,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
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
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                promise = call_method(
                    t,
                    promise,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"then".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [callback(at, 1)];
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
                let mut t_2 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                promise = call_method(
                    t,
                    promise,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"then".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [callback(at, 1), callback(at, 1)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
            2 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                promise = call_method(
                    t,
                    promise,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"catch".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [callback(at, 1)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
            _ => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_3, VectorExpressionPtrAllocator);
                promise = call_method(
                    t,
                    promise,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"finally".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [callback(at, 0)];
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
    promise
}

/// `promise.catch(e => e)` or `promise.then(v => v, e => e)`. These handlers
/// cannot throw, thus the result does not reject.
pub unsafe fn handled(at: *mut GenContext, promise: *mut Expression) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let mut c = CodeGen::new(at);
    let e = Builder::fresh_name(
        (*at).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"e".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    let result: *mut Expression = if Random::coin(r) { id(t, e) as *mut Expression } else { plain_value(&raw mut c) };
    let on_rejected: *mut Expression = {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
        rt::temp!(t_3, VectorStringViewAllocator);
        VectorStringViewAllocator::construct_from_initializer_list(
            t_3.p(),
            InitializerListStringView {
                __begin: {
                    t_2 = [e];
                    &raw const t_2
                } as *const basic_string_view<i8, CharTraitsI8>,
                __size: 1,
            },
        );
        arrow_expr(t, t_3.live(), result, false) as *mut Expression
    };
    if Random::coin(r) {
        return {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            call_method(
                t,
                promise,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"catch".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [on_rejected];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        };
    }
    let v = Builder::fresh_name(
        (*at).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"v".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    {
        let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
        rt::temp!(t_3, VectorStringViewAllocator);
        let mut t_4 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_5, VectorExpressionPtrAllocator);
        call_method(
            t,
            promise,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"then".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            {
                VectorExpressionPtrAllocator::construct_from_initializer_list(
                    t_5.p(),
                    initializer_list::<*mut Expression> {
                        __begin: {
                            VectorStringViewAllocator::construct_from_initializer_list(
                                t_3.p(),
                                InitializerListStringView {
                                    __begin: {
                                        t_2 = [v];
                                        &raw const t_2
                                    }
                                        as *const basic_string_view<i8, CharTraitsI8>,
                                    __size: 1,
                                },
                            );
                            t_4 = [
                                arrow_expr(t, t_3.live(), id(t, v) as *mut Expression, false) as *mut Expression,
                                on_rejected,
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
}

/// Appends `promise` as a declaration or as a statement. Most of the time, the
/// promise first gets a last handler.
pub unsafe fn emit_promise(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut promise: *mut Expression,
    out: *mut VectorStatementPtrAllocator,
) {
    let r = GenContext::rng(ctx);
    if Random::chance(r, Tunable::call(PROMISE_OPS_HANDLED_CHANCE.p())) {
        promise = handled(ctx, promise);
    }
    if Random::chance(r, Tunable::call(PROMISE_OPS_DECLARE_CHANCE.p())) {
        VectorStatementPtrAllocator::push_back_move_move(
            out,
            CodeGen::declare(
                cg,
                promise,
                JsType::Promise,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"p".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        VectorStatementPtrAllocator::push_back_move_move(out, CodeGen::stmt(cg, promise));
    }
}

/// `const w = Promise.withResolvers()` and a chain on w.promise. The call of
/// w.resolve(v) or w.reject(e) goes to `deferred`, after the other shapes.
pub unsafe fn with_resolvers(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    deferred: *mut VectorStatementPtrAllocator,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    VectorStatementPtrAllocator::push_back_move_move(
        out,
        CodeGen::declare(
            cg,
            promise_call(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"withResolvers".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
            ),
            JsType::Object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"w".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ),
    );
    let w = last_declared(ctx);
    let mut promise = member(
        t,
        id(t, w) as *mut Expression,
        basic_string_view::<i8, CharTraitsI8> { __data: c"promise".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) as *mut Expression;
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
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        VectorStatementPtrAllocator::push_back_move_move(
            deferred,
            CodeGen::stmt(
                cg,
                call_method(t, id(t, w) as *mut Expression, basic_string_view::<i8, CharTraitsI8>::from_s(settle), {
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
                }) as *mut Expression,
            ),
        );
    }
}

/// `async function* g(a) {...}` with generated statements and 1-3 yields of
/// generated values. Declares g at `ctx`, and returns its name and its number
/// of parameters.
pub unsafe fn async_generator(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    param_count: *mut i32,
) -> basic_string_view<i8, CharTraitsI8> {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let name = Builder::fresh_name(
        (*ctx).builder,
        basic_string_view::<i8, CharTraitsI8> { __data: c"g".as_ptr(), __size: 1, _of: std::marker::PhantomData },
    );
    rt::object!(nested = GenContext::nested(ctx, true, false, true, true));
    hide_enclosing_functions(nested);
    let np = Random::range(r, 0, Tunable::as_int(PROMISE_OPS_MAX_PARAMS.p()) as isize) as i32;
    rt::object!(
        VectorExpressionPtrAllocator,
        params = CodeGen::parameters(
            cg,
            nested,
            np,
            basic_string_view::<i8, CharTraitsI8> { __data: c"a".as_ptr(), __size: 1, _of: std::marker::PhantomData },
            std::ptr::null_mut::<VectorStringViewAllocator>(),
            std::ptr::null_mut::<VectorJsType>()
        )
    );
    let mut inner = CodeGen::new(nested);
    // The statements and the yields come in program order. Thus a yield can
    // use the variables of the statements before it.
    let mut statements = Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_STATEMENTS.p()), 0.5);
    let mut yields: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_YIELDS.p()).wrapping_sub(1), 0.5));
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    while statements.wrapping_add(yields) > 0 {
        if Random::index(r, statements.wrapping_add(yields) as usize) < statements as usize {
            {
                rt::temp!(t_2, VectorStatementPtrAllocator);
                CodeGen::body(t_2.p(), &raw mut inner, nested, 1);
                push_all(&raw mut body, t_2.live());
            }
            statements = statements.wrapping_sub(1);
        } else {
            VectorStatementPtrAllocator::push_back_move_move(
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
        &mut rt::scoped(VectorStringViewAllocator::new()).0,
        &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0,
        true,
        true,
    );
    VectorExpressionPtrAllocator::assign_move(&raw mut (*fn_).base_function_data.params, params);
    VectorStatementPtrAllocator::push_back_move_move(out, fn_ as *mut Statement);
    GenContext::declare(ctx, name, JsType::Function, false);
    *param_count = np;
    name
}

/// The iterable of Array.fromAsync or of for await: a call of a new async
/// generator, or an array of promises, thenables and values.
pub unsafe fn async_source(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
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
    out: *mut VectorStatementPtrAllocator,
) -> *mut Expression {
    let t = GenContext::tree(ctx);
    rt::object!(
        args = VectorExpressionPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Expression> {
            __begin: &[async_source(ctx, cg, out)] as *const [*mut Expression; 1] as *const *mut Expression,
            __size: 1
        })
    );
    if Random::chance(GenContext::rng(ctx), Tunable::call(PROMISE_OPS_MAPPER_CHANCE.p())) {
        VectorExpressionPtrAllocator::push_back_move_move(args, callback(ctx, 2));
    }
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
        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
    ) as *mut Expression
}

/// `for await (const x of source) {...}` with a generated body. In an async
/// function, the loop can stay bare. Elsewhere it goes into a new async arrow
/// function that is called at once.
pub unsafe fn for_await(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) {
    let r = GenContext::rng(ctx);
    let mut t = GenContext::tree(ctx);
    let mut source = async_source(ctx, cg, out);
    let loop_ = ForAwaitClosure { ctx, r, t: &raw mut t, source: &raw mut source };
    if (*ctx).syntax.in_async
        && !(*ctx).syntax.in_static_block
        && Random::chance(r, Tunable::call(PROMISE_OPS_DIRECT_CHANCE.p()))
    {
        VectorStatementPtrAllocator::push_back_move_move(out, ForAwaitClosure::call(&raw const loop_, ctx));
        return;
    }
    rt::object!(async_ctx = GenContext::nested(ctx, true, true, true, false));
    rt::object!(
        body = VectorStatementPtrAllocator::construct_from_initializer_list(initializer_list::<*mut Statement> {
            __begin: &[ForAwaitClosure::call(&raw const loop_, async_ctx)] as *const [*mut Statement; 1]
                as *const *mut Statement,
            __size: 1
        })
    );
    emit_promise(
        ctx,
        cg,
        call(
            t,
            arrow(
                t,
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
                &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0,
                true,
            ) as *mut Expression,
            &mut rt::scoped(VectorExpressionPtrAllocator::new()).0,
        ) as *mut Expression,
        out,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForAwaitClosure {
    pub ctx: *mut GenContext,
    pub r: *mut Random,
    pub t: *mut *mut Tree,
    pub source: *mut *mut Expression,
}

impl ForAwaitClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, at: *mut GenContext) -> *mut Statement {
        let x = Builder::fresh_name(
            (*(*this).ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"x".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        rt::object!(body_ctx = GenContext::inner(at, true, false));
        hide_enclosing_functions(body_ctx);
        GenContext::declare(body_ctx, x, JsType::Unknown, false);
        let mut body_cg = CodeGen::new(body_ctx);
        rt::object!(
            VectorStatementPtrAllocator,
            body = CodeGen::body(&raw mut body_cg, body_ctx, promise_body_count((*this).r))
        );
        let kind: VariableKind = if Random::coin((*this).r) { VariableKind::Const } else { VariableKind::Let };
        for_of(
            *(*this).t,
            kind,
            x,
            *(*this).source,
            block(*(*this).t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(body)).0) as *mut Statement,
            /* is_await= */ true,
        ) as *mut Statement
    }
}

/// Fuzzilli: PromiseGenerator (CodeGen/CodeGenerators.swift:3243) and
/// ForAwaitOfLoopGenerator (CodeGen/CodeGenerators.swift:2931). Fuzzilli gets
/// the combinators, the chains and Array.fromAsync from its typed builtins.
pub unsafe fn gen_promise_ops(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut VectorStatementPtrAllocator) -> bool {
    let r = GenContext::rng(ctx);
    rt::scoped!(VectorStatementPtrAllocator, deferred = VectorStatementPtrAllocator::new());
    let shapes: i32 =
        1i32.wrapping_add(Random::small_count(r, Tunable::as_int(PROMISE_OPS_MAX_SHAPES.p()).wrapping_sub(1), 0.5));
    for _ in 0..shapes {
        match {
            let mut t = rt::room!([f64; 5]);
            rt::temp!(t_2, VectorF64Allocator);
            VectorF64Allocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<f64> {
                    __begin: {
                        t = [
                            Tunable::call(PROMISE_OPS_EXECUTOR_WEIGHT.p()),
                            Tunable::call(PROMISE_OPS_COMBINATOR_WEIGHT.p()),
                            Tunable::call(PROMISE_OPS_CHAIN_WEIGHT.p()),
                            Tunable::call(PROMISE_OPS_FROM_ASYNC_WEIGHT.p()),
                            Tunable::call(PROMISE_OPS_FOR_AWAIT_WEIGHT.p()),
                        ];
                        &raw const t
                    } as *const f64,
                    __size: 5,
                },
            );
            Random::weighted(r, t_2.live())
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
                        initializer_list::<*const i8> {
                            __begin: &[c"all".as_ptr(), c"allSettled".as_ptr(), c"any".as_ptr(), c"race".as_ptr()]
                                as *const [*const i8; 4] as *const *const i8,
                            __size: 4,
                        },
                    );
                    {
                        let mut t = rt::room!([*mut Expression; 1]);
                        rt::temp!(t_2, VectorExpressionPtrAllocator);
                        emit_promise(
                            ctx,
                            cg,
                            promise_call(
                                GenContext::tree(ctx),
                                basic_string_view::<i8, CharTraitsI8>::from_s(method),
                                {
                                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin: {
                                                t = [promise_array(ctx, true)];
                                                &raw const t
                                            }
                                                as *const *mut Expression,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            out,
                        );
                    }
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
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.max_shapes".as_ptr(),
            __size: 36,
            _of: std::marker::PhantomData,
        },
        1.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most host object shapes in one invocation".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_INTERCEPTOR_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_interceptor_weight() {
    Tunable::construct(
        HOST_OBJECT_DECL_INTERCEPTOR_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.interceptor_weight".as_ptr(),
            __size: 44,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"weight of d8.test.createInterceptorObject".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_ACCESS_CHECKED_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_access_checked_weight() {
    Tunable::construct(
        HOST_OBJECT_DECL_ACCESS_CHECKED_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.access_checked_weight".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"weight of d8.test.createAccessCheckedObject and createAccessCheckedInterceptorObject".as_ptr(),
            __size: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_SET_POLICY_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_set_policy_weight() {
    Tunable::construct(
        HOST_OBJECT_DECL_SET_POLICY_WEIGHT.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.set_policy_weight".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"weight of d8.test.setAccessPolicy".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_WITH_INTERCEPTOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_with_interceptor_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_WITH_INTERCEPTOR_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.with_interceptor_chance".as_ptr(),
            __size: 49,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an access-checked object also has an interceptor".as_ptr(),
            __size: 65,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_BOOLEAN_POLICY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_boolean_policy_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_BOOLEAN_POLICY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.boolean_policy_chance".as_ptr(),
            __size: 47,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an access policy is a boolean instead of a policy name".as_ptr(),
            __size: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_statements() {
    Tunable::construct(
        HOST_OBJECT_DECL_MAX_STATEMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.max_statements".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most generated statements in an interceptor callback".as_ptr(),
            __size: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_ARROW_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_arrow_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_ARROW_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.arrow_chance".as_ptr(),
            __size: 38,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an interceptor callback is an arrow function".as_ptr(),
            __size: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_KEY_CHECK_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_key_check_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_KEY_CHECK_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.key_check_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an interceptor callback returns a special value for one property name".as_ptr(),
            __size: 86,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_GUARD_BODY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_guard_body_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_GUARD_BODY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.guard_body_chance".as_ptr(),
            __size: 43,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the generated statements of an interceptor callback are in a try statement"
                .as_ptr(),
            __size: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_MAX_OPS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_ops() {
    Tunable::construct(
        HOST_OBJECT_DECL_MAX_OPS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.max_ops".as_ptr(),
            __size: 33,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most property operations on a host object".as_ptr(),
            __size: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_UNGUARDED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_unguarded_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_UNGUARDED_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.unguarded_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that an operation on a host object that cannot throw is not in a try statement"
                .as_ptr(),
            __size: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_LOOP_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_loop_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_LOOP_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.loop_chance".as_ptr(),
            __size: 37,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that the operations on a host object are in a loop".as_ptr(),
            __size: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_MAX_ITERATIONS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_max_iterations() {
    Tunable::construct(
        HOST_OBJECT_DECL_MAX_ITERATIONS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.max_iterations".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        1e01,
        1.0,
        1e03,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"most iterations of that loop".as_ptr(),
            __size: 28,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_VISIBLE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_visible_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_VISIBLE_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.visible_chance".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"probability that setAccessPolicy gets any visible variable, in a try statement".as_ptr(),
            __size: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static HOST_OBJECT_DECL_KNOWN_KEY_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_host_object_decl_known_key_chance() {
    Tunable::construct(
        HOST_OBJECT_DECL_KNOWN_KEY_CHANCE.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"generators.HostObjectDecl.known_key_chance".as_ptr(),
            __size: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data:
                c"probability that a load or an in check uses the special property name of the interceptor callback"
                    .as_ptr(),
            __size: 97,
            _of: std::marker::PhantomData,
        },
    );
}

/// A host object that this invocation made.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HostObject {
    pub name: basic_string_view<i8, CharTraitsI8>,
    /// True if setAccessPolicy accepts the object.
    pub access_checked: bool,
    /// True if a property operation on the object can throw.
    pub may_throw: bool,
    /// The property name that the interceptor callback checks, or empty.
    pub key: basic_string_view<i8, CharTraitsI8>,
}

impl HostObject {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: basic_string_view::<i8, CharTraitsI8>::new(),
            access_checked: false,
            may_throw: false,
            key: basic_string_view::<i8, CharTraitsI8>::new(),
        }
    }
}

/// `d8.test.name(args)`.
pub unsafe fn d8_test_call(
    t: *mut Tree,
    name: basic_string_view<i8, CharTraitsI8>,
    args: *mut VectorExpressionPtrAllocator,
) -> *mut Expression {
    call_method(
        t,
        member(
            t,
            id(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"test".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        name,
        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(args)).0,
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
    key: *mut basic_string_view<i8, CharTraitsI8>,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let arrow = Random::chance(r, Tunable::call(HOST_OBJECT_DECL_ARROW_CHANCE.p()));
    rt::object!(
        params = VectorParam::construct_from_initializer_list_param(initializer_list::<Param> {
            __begin: &[Param {
                name: Builder::fresh_name(
                    (*ctx).builder,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"k".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData
                    }
                ),
                type_: JsType::Unknown
            }] as *const [Param; 1] as *const Param,
            __size: 1
        })
    );
    rt::object!(GenContext, nested = function_context(ctx, arrow, false, false, params));
    // The receiver of a plain callback is the host object. A load of this.p
    // in the callback calls the callback again, without end.
    (*nested).syntax.has_this = false;
    // Property operations call the callback later, also in other jobs.
    hide_enclosing_functions(nested);
    let mut inner = CodeGen::new(nested);
    rt::scoped!(VectorStatementPtrAllocator, body = VectorStatementPtrAllocator::new());
    *key = basic_string_view::<i8, CharTraitsI8>::new();
    if Random::chance(r, Tunable::call(HOST_OBJECT_DECL_KEY_CHECK_CHANCE.p())) {
        *key = CodeGen::property_name(&raw mut inner);
        let test = binary(
            t,
            BinaryOp::StrictEq,
            id(t, (*VectorParam::index_const(params, 0)).name) as *mut Expression,
            str_(t, *key) as *mut Expression,
        ) as *mut Expression;
        VectorStatementPtrAllocator::push_back_move_move(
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
            rt::temp!(t_2, VectorStatementPtrAllocator);
            CodeGen::body(t_2.p(), &raw mut inner, nested, count);
            push_all(&raw mut body, t_2.live());
        }
    } else {
        // The return statement must not see the variables of the try block.
        rt::object!(block = GenContext::construct_copy(nested));
        let mut block_cg = CodeGen::new(block);
        {
            rt::temp!(t_2, VectorStatementPtrAllocator);
            rt::temp!(t_3, VectorStatementPtrAllocator);
            CodeGen::body(t_2.p(), &raw mut block_cg, block, count);
            VectorStatementPtrAllocator::push_back_move_move(
                &raw mut body,
                try_(
                    t,
                    t_2.live(),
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
    }
    VectorStatementPtrAllocator::push_back_move_move(
        &raw mut body,
        return_(t, plain_value(&raw mut inner)) as *mut Statement,
    );
    make_function(t, arrow, false, params, &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut body)).0)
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
    str_(
        t,
        if Random::coin(r) {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"same-context".as_ptr(),
                __size: 12,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"security-token".as_ptr(),
                __size: 14,
                _of: std::marker::PhantomData,
            }
        },
    ) as *mut Expression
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
pub unsafe fn host_object_ops(ctx: *mut GenContext, object: *const HostObject, out: *mut VectorStatementPtrAllocator) {
    let r = GenContext::rng(ctx);
    let mut t = GenContext::tree(ctx);
    let loop_ = Random::chance(r, Tunable::call(HOST_OBJECT_DECL_LOOP_CHANCE.p()));
    rt::object!(loop_ctx = GenContext::inner(ctx, true, false));
    let mut counter = basic_string_view::<i8, CharTraitsI8>::new();
    if loop_ {
        counter = Builder::fresh_name(
            (*ctx).builder,
            basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        );
        GenContext::declare(loop_ctx, counter, JsType::Number, false);
    }
    // Without a loop, later generators can use the new variables.
    let at: *mut GenContext = if loop_ { loop_ctx } else { ctx };
    let mut c = CodeGen::new(at);
    let guard = (*object).may_throw || !Random::chance(r, Tunable::call(HOST_OBJECT_DECL_UNGUARDED_CHANCE.p()));
    // A statement that can throw goes into a try statement.
    let guarded = HostObjectOpsClosure { guard: &raw const guard, t: &raw mut t, ctx };
    rt::scoped!(VectorStatementPtrAllocator, ops = VectorStatementPtrAllocator::new());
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
                        rt::temp!(t_2, VectorStatementPtrAllocator);
                        CodeGen::declare_guarded(
                            t_2.p(),
                            &raw mut c,
                            load,
                            JsType::Unknown,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"v".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        push_all(&raw mut ops, t_2.live());
                    }
                } else {
                    VectorStatementPtrAllocator::push_back_move_move(
                        &raw mut ops,
                        CodeGen::declare(
                            &raw mut c,
                            load,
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
            1 => {
                // An unguarded store gets a primitive value. Then a store to
                // __proto__ cannot make a cycle, which throws.
                let value: *mut Expression =
                    if guard { CodeGen::value(&raw mut c, JsType::Unknown, 1) } else { primitive_literal(&raw mut c) };
                VectorStatementPtrAllocator::push_back_move_move(
                    &raw mut ops,
                    HostObjectOpsClosure::call(
                        &raw const guarded,
                        CodeGen::stmt(
                            &raw mut c,
                            assign(t, CodeGen::property(&raw mut c, o as *mut Expression), value, AssignOp::Assign)
                                as *mut Expression,
                        ),
                    ),
                );
            }
            2 => {
                let in_ = binary(t, BinaryOp::In, host_object_key(&raw mut c, object), o as *mut Expression)
                    as *mut Expression;
                if guard {
                    {
                        rt::temp!(t_2, VectorStatementPtrAllocator);
                        CodeGen::declare_guarded(
                            t_2.p(),
                            &raw mut c,
                            in_,
                            JsType::Boolean,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"v".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        push_all(&raw mut ops, t_2.live());
                    }
                } else {
                    VectorStatementPtrAllocator::push_back_move_move(
                        &raw mut ops,
                        CodeGen::declare(
                            &raw mut c,
                            in_,
                            JsType::Boolean,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"v".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            }
            3 => {
                VectorStatementPtrAllocator::push_back_move_move(
                    &raw mut ops,
                    HostObjectOpsClosure::call(
                        &raw const guarded,
                        CodeGen::stmt(
                            &raw mut c,
                            unary(t, UnaryOp::Delete, CodeGen::property(&raw mut c, o as *mut Expression))
                                as *mut Expression,
                        ),
                    ),
                );
            }
            _ => {
                let reflect = Random::coin(r);
                let method: *const i8 = if reflect {
                    c"ownKeys".as_ptr()
                } else {
                    Random::pick_initializer_list::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin: &[c"keys".as_ptr(), c"getOwnPropertyNames".as_ptr(), c"entries".as_ptr()]
                                as *const [*const i8; 3] as *const *const i8,
                            __size: 3,
                        },
                    )
                };
                let keys: *mut Expression = {
                    let mut t_2 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, VectorExpressionPtrAllocator);
                    call_method(
                        t,
                        id(
                            t,
                            if reflect {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"Reflect".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"Object".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, CharTraitsI8>::from_s(method),
                        {
                            VectorExpressionPtrAllocator::construct_from_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_2 = [o as *mut Expression];
                                        &raw const t_2
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression
                };
                if guard {
                    {
                        rt::temp!(t_2, VectorStatementPtrAllocator);
                        CodeGen::declare_guarded(
                            t_2.p(),
                            &raw mut c,
                            keys,
                            JsType::Array,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"v".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        push_all(&raw mut ops, t_2.live());
                    }
                } else {
                    VectorStatementPtrAllocator::push_back_move_move(
                        &raw mut ops,
                        CodeGen::declare(
                            &raw mut c,
                            keys,
                            JsType::Array,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"v".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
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
    VectorStatementPtrAllocator::push_back_move_move(
        out,
        counted_loop(
            t,
            counter,
            num(t, iterations) as *mut Expression,
            block(t, &mut rt::scoped(VectorStatementPtrAllocator::new_move(&raw mut ops)).0) as *mut Statement,
        ) as *mut Statement,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HostObjectOpsClosure {
    pub guard: *const bool,
    pub t: *mut *mut Tree,
    pub ctx: *mut GenContext,
}

impl HostObjectOpsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut Statement) -> *mut Statement {
        let mut t = rt::room!([*mut Statement; 1]);
        rt::temp!(t_2, VectorStatementPtrAllocator);
        rt::temp!(t_3, VectorStatementPtrAllocator);
        if *(*this).guard {
            try_(
                *(*this).t,
                {
                    VectorStatementPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t = [s];
                                &raw const t
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                Builder::fresh_name(
                    (*(*this).ctx).builder,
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
            ) as *mut Statement
        } else {
            s
        }
    }
}

/// `d8.test.createInterceptorObject(function(k) {...})` and operations on it.
/// Fuzzilli: V8InterceptorObjectGenerator (Profiles/V8CommonProfile.swift:367).
pub unsafe fn interceptor_object(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    made: *mut VectorHostObject,
) {
    let t = GenContext::tree(ctx);
    let mut object = HostObject::new();
    // The callback comes first, as in Fuzzilli. Its generated statements can
    // then not change the new object.
    let callback = interceptor_callback(ctx, &raw mut object.may_throw, &raw mut object.key);
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator);
        VectorStatementPtrAllocator::push_back_move_move(
            out,
            CodeGen::declare(
                cg,
                d8_test_call(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"createInterceptorObject".as_ptr(),
                        __size: 23,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [callback];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                ),
                JsType::Object,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"io".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    object.name = last_declared(ctx);
    host_object_ops(ctx, &raw const object, out);
    VectorHostObject::push_back_5(made, &raw const object);
}

/// `d8.test.createAccessCheckedObject(policy)`, or
/// `d8.test.createAccessCheckedInterceptorObject(policy, function(k) {...})`,
/// and operations on it. Fuzzilli: V8AccessCheckedObjectGenerator
/// (Profiles/V8CommonProfile.swift:383).
pub unsafe fn access_checked_object(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    made: *mut VectorHostObject,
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
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            d8_test_call(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"createAccessCheckedInterceptorObject".as_ptr(),
                    __size: 36,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [policy, callback];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 2,
                        },
                    );
                    t_3.live()
                },
            )
        }
    } else {
        let policy = access_policy(ctx, &raw mut denies);
        {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, VectorExpressionPtrAllocator);
            d8_test_call(
                t,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"createAccessCheckedObject".as_ptr(),
                    __size: 25,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t_2 = [policy];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            )
        }
    };
    // A failed access check throws, except for loads with an interceptor.
    object.may_throw = denies;
    VectorStatementPtrAllocator::push_back_move_move(
        out,
        CodeGen::declare(
            cg,
            create,
            JsType::Object,
            basic_string_view::<i8, CharTraitsI8> { __data: c"aco".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ),
    );
    object.name = last_declared(ctx);
    host_object_ops(ctx, &raw const object, out);
    VectorHostObject::push_back_5(made, &raw const object);
}

/// The method name of the call that initializes `v`
/// (`createAccessCheckedObject` for `let v = d8.test.createAccessCheckedObject(
/// p)`), or empty if `v` has another initializer or if an assignment changes
/// it.
pub unsafe fn initializer_method(v: *const Variable) -> basic_string_view<i8, CharTraitsI8> {
    let binding = (*v).binding as *const Binding;
    if binding.is_null() || (*binding).assigned || (*binding).declaration.is_null() {
        return basic_string_view::new();
    }
    let declarator = Node::as_::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>((*binding).declaration);
    if declarator.is_null()
        || (*declarator).target != (*binding).identifier as *mut Expression
        || (*declarator).init.is_null()
    {
        return basic_string_view::new();
    }
    let call = Node::as_::<CallExpression, { CallExpression::KIND as u8 }>((*declarator).init as *mut Node);
    if call.is_null() {
        return basic_string_view::new();
    }
    let member = Node::as_::<MemberExpression, { MemberExpression::KIND as u8 }>((*call).callee as *mut Node);
    if member.is_null() || (*member).computed {
        return basic_string_view::new();
    }
    let property = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*member).property as *mut Node);
    if !property.is_null() { (*property).name } else { basic_string_view::<i8, CharTraitsI8>::new() }
}

/// True if `v` holds an access-checked object of the program: its initializer
/// calls d8.test.createAccessCheckedObject or
/// createAccessCheckedInterceptorObject, and no assignment changes it.
pub unsafe fn is_access_checked_variable(v: *const Variable) -> bool {
    initializer_method(v).starts_with_str_2(c"createAccessChecked".as_ptr())
}

/// True if `v` holds an interceptor object of the program.
pub unsafe fn is_interceptor_variable(v: *const Variable) -> bool {
    eq(
        initializer_method(v),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"createInterceptorObject".as_ptr(),
            __size: 23,
            _of: std::marker::PhantomData,
        },
    )
}

/// `d8.test.setAccessPolicy(object, policy)` on an access-checked object of
/// this invocation or of the program, then operations on it. Sometimes the
/// object is any visible variable, and the call is in a try statement.
/// Without an access-checked object, it makes one first. Fuzzilli:
/// V8SetAccessPolicyGenerator (Profiles/V8CommonProfile.swift:407).
pub unsafe fn set_access_policy(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut VectorStatementPtrAllocator,
    made: *mut VectorHostObject,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut denies = false;
    if Random::chance(r, Tunable::call(HOST_OBJECT_DECL_VISIBLE_CHANCE.p())) {
        let any = CodeGen::variable(cg, JsType::Unknown);
        if !any.is_null() {
            let policy = access_policy(ctx, &raw mut denies);
            {
                let mut t_3 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_2, VectorExpressionPtrAllocator);
                let mut t_4 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_6, VectorStatementPtrAllocator);
                rt::temp!(t_5, VectorStatementPtrAllocator);
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    t_6.p(),
                    initializer_list::<*mut Statement> {
                        __begin: {
                            t_4 = [CodeGen::stmt(
                                cg,
                                d8_test_call(
                                    t,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setAccessPolicy".as_ptr(),
                                        __size: 15,
                                        _of: std::marker::PhantomData,
                                    },
                                    {
                                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Expression> {
                                                __begin: {
                                                    t_3 = [any as *mut Expression, policy];
                                                    &raw const t_3
                                                }
                                                    as *const *mut Expression,
                                                __size: 2,
                                            },
                                        );
                                        t_2.live()
                                    },
                                ),
                            )];
                            &raw const t_4
                        } as *const *mut Statement,
                        __size: 1,
                    },
                );
                VectorStatementPtrAllocator::push_back_move_move(
                    out,
                    try_(
                        t,
                        t_6.live(),
                        Builder::fresh_name(
                            (*ctx).builder,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"e".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                        {
                            *t_5.p() = VectorStatementPtrAllocator::new();
                            t_5.live()
                        },
                        std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                    ) as *mut Statement,
                );
            }
            return;
        }
    }
    // Index into `made`, or -1 for a variable of the program.
    rt::scoped!(VectorStringViewPairAllocatorI32, candidates = VectorStringViewPairAllocatorI32::new());
    let mut i: usize = 0;
    while i < VectorHostObject::size(made) {
        if (*VectorHostObject::index(made, i)).access_checked {
            VectorStringViewPairAllocatorI32::emplace_back::<
                basic_string_view<i8, CharTraitsI8>,
                i32,
                *mut basic_string_view<i8, CharTraitsI8>,
                i32,
            >(&raw mut candidates, (*VectorHostObject::index(made, i)).name, i as i32);
        }
        i += 1;
    }
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        if is_access_checked_variable(v) {
            VectorStringViewPairAllocatorI32::emplace_back::<
                basic_string_view<i8, CharTraitsI8>,
                i32,
                *const basic_string_view<i8, CharTraitsI8>,
                i32,
            >(&raw mut candidates, (*v).name, -1);
        }
    }
    if VectorStringViewPairAllocatorI32::empty(&raw const candidates) {
        access_checked_object(ctx, cg, out, made);
        VectorStringViewPairAllocatorI32::emplace_back::<
            basic_string_view<i8, CharTraitsI8>,
            i32,
            *mut basic_string_view<i8, CharTraitsI8>,
            i32,
        >(
            &raw mut candidates,
            (*VectorHostObject::back(made)).name,
            VectorHostObject::size(made).wrapping_sub(1) as i32,
        );
    }
    let target = *Random::pick_ref::<PairStringViewBasicStringViewConstI32>(r, &raw mut candidates);
    let policy = access_policy(ctx, &raw mut denies);
    {
        let mut t_2 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_6, VectorExpressionPtrAllocator);
        VectorStatementPtrAllocator::push_back_move_move(
            out,
            CodeGen::stmt(
                cg,
                d8_test_call(
                    t,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"setAccessPolicy".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                    {
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_6.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [id(t, target.first) as *mut Expression, policy];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_6.live()
                    },
                ),
            ),
        );
    }
    let mut object = HostObject::new();
    if target.second >= 0 {
        let own = VectorHostObject::index(made, target.second as usize);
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
    out: *mut VectorStatementPtrAllocator,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut has_interceptor = false;
    let mut has_access_checked = false;
    for v in rt::each(
        VectorVariableAllocator::begin(&raw mut (*ctx).visible).__i,
        VectorVariableAllocator::end(&raw mut (*ctx).visible).__i,
    ) {
        has_access_checked = has_access_checked || is_access_checked_variable(v);
        has_interceptor = has_interceptor || is_interceptor_variable(v);
    }
    if has_access_checked && has_interceptor {
        return false;
    }
    rt::scoped!(VectorHostObject, made = VectorHostObject::new());
    let shapes: i32 = 1i32.wrapping_add(Random::small_count(
        r,
        Tunable::as_int(HOST_OBJECT_DECL_MAX_SHAPES.p()).wrapping_sub(1),
        0.5,
    ));
    for _ in 0..shapes {
        match {
            let mut t = rt::room!([f64; 3]);
            rt::temp!(t_2, VectorF64Allocator);
            VectorF64Allocator::construct_from_initializer_list(
                t_2.p(),
                initializer_list::<f64> {
                    __begin: {
                        t = [
                            if has_access_checked {
                                0.0
                            } else {
                                Tunable::call(HOST_OBJECT_DECL_INTERCEPTOR_WEIGHT.p())
                            },
                            if has_interceptor {
                                0.0
                            } else {
                                Tunable::call(HOST_OBJECT_DECL_ACCESS_CHECKED_WEIGHT.p())
                            },
                            if has_interceptor { 0.0 } else { Tunable::call(HOST_OBJECT_DECL_SET_POLICY_WEIGHT.p()) },
                        ];
                        &raw const t
                    } as *const f64,
                    __size: 3,
                },
            );
            Random::weighted(r, t_2.live())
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
pub unsafe fn api_generators(ret: *mut VectorApiGenerator) {
    VectorApiGenerator::construct_from_initializer_list(ret, initializer_list::<ApiGenerator> { __begin: &[ApiGenerator { name: c"PromiseOps".as_ptr(), description: c"new Promise(executor), Promise.all/allSettled/any/race/withResolvers, then/catch/finally chains, Array.fromAsync, for await".as_ptr(), weight: 2.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_promise_ops) }, ApiGenerator { name: c"HostObjectDecl".as_ptr(), description: c"d8.test interceptor and access-checked objects, setAccessPolicy, property operations on them".as_ptr(), weight: 1.0, requirements: GenRequirement::Recursive as u32, fn_: Some(gen_host_object_decl) }] as *const [ApiGenerator; 2] as *const ApiGenerator, __size: 2 });
}
