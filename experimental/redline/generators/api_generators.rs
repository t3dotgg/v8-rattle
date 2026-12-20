// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/generators/api_generators.cc, experimental/redline/generators/api_generators.h

use crate::experimental::redline::copies::lib::__algorithm::find::find_a73d;
use crate::experimental::redline::copies::lib::__vector::erase::erase_if_Variable_5c63;
use crate::experimental::redline::core_::ast_builder::{
    Array, Arrow, ArrowExpr, Assign, Binary, Block, Bool, Call, CallMethod, CountedLoop, ForOf, Function, FunctionDecl,
    Id, If, Index, Member, Method, New, Num, Object, Return, Str, Throw, Try, Unary, Yield,
};
use crate::experimental::redline::core_::builder::{Builder, JsType, Variable, js_type};
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ArrowFunctionExpression, AssignmentExpression, CallExpression, Expression, FunctionData, FunctionDeclaration,
    FunctionExpression, Identifier, MemberExpression, Node, Statement, VariableDeclarator, VariableKind, assign_op,
    binary_op, unary_op, variable_kind,
};
use crate::experimental::redline::fast::scope::Binding;
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::CodeGen;
use crate::experimental::redline::generators::generator::{GenContext, kRecursive};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair_const_string_view_i32;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Statement_ptr_35b77, vector_ApiGenerator,
    vector_HostObject, vector_JsType, vector_Param, vector_Variable, vector_f64, vector_pair_string_view_i32,
    vector_string_view,
};
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

pub unsafe fn PushAll(out: *mut __Cr_vector_Statement_ptr_35b77, statements: *const __Cr_vector_Statement_ptr_35b77) {
    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_3e311(
        out,
        __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(out)),
        __Cr_vector_Statement_ptr_35b77::begin_const(statements),
        __Cr_vector_Statement_ptr_35b77::end_const(statements),
    );
}

/// The name that the last cg.Declare() registered. Declare() puts the new
/// variable at the front of the visible list.
pub unsafe fn LastDeclared(ctx: *const GenContext) -> basic_string_view<i8, char_traits_i8> {
    (*vector_Variable::front_const(&raw const (*ctx).visible)).name
}

/// A parameter of a new function, with the type that its body sees.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Param {
    pub name: basic_string_view<i8, char_traits_i8>,
    pub type_: JsType,
}

/// The context of the body of a new function at `at`. The body sees the
/// parameters.
pub unsafe fn FunctionContext(
    ret: *mut GenContext,
    at: *const GenContext,
    arrow: bool,
    is_async: bool,
    is_generator: bool,
    params: *const vector_Param,
) {
    GenContext::Nested(ret, at, true, arrow, is_async, is_generator);
    let _nested = rt::guard(ret);
    for p in rt::each(vector_Param::begin_const(params).__i_, vector_Param::end_const(params).__i_) {
        GenContext::Declare(ret, (*p).name, (*p).type_, false);
    }
    core::mem::forget(_nested);
}

/// A function expression or an arrow function with `params` and `body`.
pub unsafe fn MakeFunction(
    t: *mut Tree,
    arrow: bool,
    is_async: bool,
    params: *const vector_Param,
    body: *mut __Cr_vector_Statement_ptr_35b77,
) -> *mut Expression {
    let mut names = vector_string_view::new();
    let _names = rt::guard(&raw mut names);
    vector_string_view::__Cr_reserve_usize_4df19(&raw mut names, vector_Param::size(params));
    for p in rt::each(vector_Param::begin_const(params).__i_, vector_Param::end_const(params).__i_) {
        vector_string_view::__Cr_push_back_T_7444b(&raw mut names, (*p).name);
    }
    if arrow {
        return Arrow(
            t,
            &mut rt::scoped(vector_string_view::__Cr_new_T_8c437(&raw mut names)).0,
            &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
            is_async,
        ) as *mut Expression;
    }
    Function(
        t,
        basic_string_view::<i8, char_traits_i8> {
            __data_: rt::EMPTY.as_ptr(),
            __size_: 0,
            _of: std::marker::PhantomData,
        },
        &mut rt::scoped(vector_string_view::__Cr_new_T_8c437(&raw mut names)).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
        is_async,
        false,
    ) as *mut Expression
}

/// A number, string, boolean, null or undefined literal.
pub unsafe fn PrimitiveLiteral(c: *mut CodeGen) -> *mut Expression {
    CodeGen::Literal(
        c,
        Random::Pick_87::<JsType>(
            CodeGen::rng(c),
            initializer_list::<u8> {
                __begin_: &[js_type::kNumber, js_type::kString, js_type::kBoolean, js_type::kNullish]
                    as *const [JsType; 4] as *const JsType,
                __size_: 4,
            },
        ),
    )
}

/// A visible variable or a primitive literal. This expression cannot throw.
pub unsafe fn PlainValue(c: *mut CodeGen) -> *mut Expression {
    if Random::Coin(CodeGen::rng(c)) {
        let id = CodeGen::Variable(c, js_type::kUnknown);
        if !id.is_null() {
            return id as *mut Expression;
        }
    }
    PrimitiveLiteral(c)
}

/// The names of the program functions around the insertion point of `ctx`:
/// `function f() {}`, `let f = function() {}` and `f = () => {}`.
pub unsafe fn EnclosingFunctionNames(ret: *mut vector_string_view, ctx: *mut GenContext) {
    *ret = vector_string_view::new();
    let _names = rt::guard(ret);
    let mut node = (*ctx).slot.owner;
    while !node.is_null() {
        'next: {
            let mut function: *const FunctionData = std::ptr::null::<FunctionData>();
            let declaration = Node::As::<FunctionDeclaration, { FunctionDeclaration::kKind }>(node);
            if !declaration.is_null() {
                function = if declaration.is_null() {
                    std::ptr::null_mut::<FunctionData>()
                } else {
                    &raw mut (*declaration).base_FunctionData
                };
            } else {
                let expression = Node::As::<FunctionExpression, { FunctionExpression::kKind }>(node);
                if !expression.is_null() {
                    function = if expression.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*expression).base_FunctionData
                    };
                } else {
                    let arrow = Node::As::<ArrowFunctionExpression, { ArrowFunctionExpression::kKind }>(node);
                    if !arrow.is_null() {
                        function = if arrow.is_null() {
                            std::ptr::null_mut::<FunctionData>()
                        } else {
                            &raw mut (*arrow).base_FunctionData
                        };
                    }
                }
            }
            if function.is_null() {
                break 'next;
            }
            if !(*function).name.is_null() {
                vector_string_view::__Cr_push_back_T_7444b(ret, (*(*function).name).name);
            }
            let parent = Builder::ParentOf((*ctx).builder, node);
            if parent.is_null() {
                break 'next;
            }
            let declarator = Node::As::<VariableDeclarator, { VariableDeclarator::kKind }>(parent);
            if !declarator.is_null() {
                let id = Node::As::<Identifier, { Identifier::kKind }>((*declarator).target as *mut Node);
                if !id.is_null() {
                    vector_string_view::__Cr_push_back_T_7444b(ret, (*id).name);
                }
            } else {
                let assignment = Node::As::<AssignmentExpression, { AssignmentExpression::kKind }>(parent);
                if !assignment.is_null() {
                    let id = Node::As::<Identifier, { Identifier::kKind }>((*assignment).left as *mut Node);
                    if !id.is_null() {
                        vector_string_view::__Cr_push_back_T_7444b(ret, (*id).name);
                    }
                }
            }
        }
        node = Builder::ParentOf((*ctx).builder, node);
    }
    core::mem::forget(_names);
}

/// Makes the program functions around the insertion point invisible in
/// `later`, a context for code that runs in a later job. A call of such a
/// function there can start the same job again, without end, and the program
/// then times out.
pub unsafe fn HideEnclosingFunctions(later: *mut GenContext) {
    rt::local!(names, vector_string_view);
    EnclosingFunctionNames(names, later);
    let _names = rt::guard(names);
    if vector_string_view::empty(names) {
        return;
    }
    erase_if_Variable_5c63(&raw mut (*later).visible, HideEnclosingFunctions_Lambda { names: names });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HideEnclosingFunctions_Lambda {
    pub names: *const vector_string_view,
}

impl HideEnclosingFunctions_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, v: *const Variable) -> bool {
        !__Cr_op_eq_T_T_1f82b::<basic_string_view<i8, char_traits_i8>>(
            find_a73d(
                vector_string_view::begin_const((*this).names),
                vector_string_view::end_const((*this).names),
                &raw const (*v).name,
            ),
            vector_string_view::end_const((*this).names),
        )
    }
}

// --- PromiseOps
// ------------------------------------------------------------------

pub static kPromiseOpsMaxShapes: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsMaxShapes() {
    Tunable::ctor(
        kPromiseOpsMaxShapes.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.max_shapes".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        2.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most promise shapes in one invocation".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsExecutorWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsExecutorWeight() {
    Tunable::ctor(
        kPromiseOpsExecutorWeight.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.executor_weight".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weight of new Promise(executor) with a generated executor".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsCombinatorWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsCombinatorWeight() {
    Tunable::ctor(
        kPromiseOpsCombinatorWeight.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.combinator_weight".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        1.5,
        0.0,
        1e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weight of Promise.all, allSettled, any, race and withResolvers".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsChainWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsChainWeight() {
    Tunable::ctor(
        kPromiseOpsChainWeight.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.chain_weight".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        1.5,
        0.0,
        1e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weight of then, catch and finally chains".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsFromAsyncWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsFromAsyncWeight() {
    Tunable::ctor(
        kPromiseOpsFromAsyncWeight.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.from_async_weight".as_ptr(),
            __size_: 39,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weight of Array.fromAsync".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsForAwaitWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsForAwaitWeight() {
    Tunable::ctor(
        kPromiseOpsForAwaitWeight.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.for_await_weight".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weight of for await loops".as_ptr(),
            __size_: 25,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsMaxStatements() {
    Tunable::ctor(
        kPromiseOpsMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.max_statements".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in an executor, a callback, a then method or a loop body".as_ptr(),
            __size_: 82,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsArrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsArrowChance() {
    Tunable::ctor(
        kPromiseOpsArrowChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.arrow_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an executor or a callback is an arrow function".as_ptr(),
            __size_: 63,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsAsyncCallbackChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsAsyncCallbackChance() {
    Tunable::ctor(
        kPromiseOpsAsyncCallbackChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.async_callback_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a callback is an async function".as_ptr(),
            __size_: 48,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsRejectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsRejectChance() {
    Tunable::ctor(
        kPromiseOpsRejectChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.reject_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an executor, a thenable or a new promise rejects instead of resolving".as_ptr(),
            __size_: 86,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsThrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsThrowChance() {
    Tunable::ctor(
        kPromiseOpsThrowChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.throw_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an executor, a thenable or a callback throws".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsSilentChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsSilentChance() {
    Tunable::ctor(
        kPromiseOpsSilentChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.silent_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.1,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a thenable never calls back".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsVisibleChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsVisibleChance() {
    Tunable::ctor(
        kPromiseOpsVisibleChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.visible_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability to use a visible promise, if there is one, instead of a new promise".as_ptr(),
            __size_: 79,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsMaxElements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsMaxElements() {
    Tunable::ctor(
        kPromiseOpsMaxElements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.max_elements".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        4.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most elements in an array of promises, thenables and values".as_ptr(),
            __size_: 59,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsPromiseElementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsPromiseElementChance() {
    Tunable::ctor(
        kPromiseOpsPromiseElementChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.promise_element_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an element of such an array is a promise".as_ptr(),
            __size_: 57,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsThenableElementChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsThenableElementChance() {
    Tunable::ctor(
        kPromiseOpsThenableElementChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.thenable_element_chance".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
        0.4,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an element of such an array that is not a promise is a thenable".as_ptr(),
            __size_: 80,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsWithResolversChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsWithResolversChance() {
    Tunable::ctor(
        kPromiseOpsWithResolversChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.with_resolvers_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability of Promise.withResolvers() and a later resolve or reject call instead of a combinator"
                    .as_ptr(),
            __size_: 97,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsMaxLinks: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsMaxLinks() {
    Tunable::ctor(
        kPromiseOpsMaxLinks.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.max_links".as_ptr(),
            __size_: 31,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most then, catch and finally links in a chain".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsReturnThenableChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsReturnThenableChance() {
    Tunable::ctor(
        kPromiseOpsReturnThenableChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.return_thenable_chance".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a callback returns a thenable".as_ptr(),
            __size_: 46,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsReturnPromiseChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsReturnPromiseChance() {
    Tunable::ctor(
        kPromiseOpsReturnPromiseChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.return_promise_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.15,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a callback returns a promise".as_ptr(),
            __size_: 45,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsHandledChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsHandledChance() {
    Tunable::ctor(
        kPromiseOpsHandledChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.handled_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.95,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that a promise gets a last handler that cannot throw: .catch(f) or .then(f, g)"
                .as_ptr(),
            __size_: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsDeclareChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsDeclareChance() {
    Tunable::ctor(
        kPromiseOpsDeclareChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.declare_chance".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        0.6,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the resulting promise is declared for later generators".as_ptr(),
            __size_: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsMaxYields: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsMaxYields() {
    Tunable::ctor(
        kPromiseOpsMaxYields.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.max_yields".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most yields in a new async generator".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsMaxParams: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsMaxParams() {
    Tunable::ctor(
        kPromiseOpsMaxParams.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.max_params".as_ptr(),
            __size_: 32,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most parameters of a new async generator".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsMapperChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsMapperChance() {
    Tunable::ctor(
        kPromiseOpsMapperChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.mapper_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that Array.fromAsync gets a mapping function".as_ptr(),
            __size_: 56,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsArrayChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsArrayChance() {
    Tunable::ctor(
        kPromiseOpsArrayChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.array_chance".as_ptr(),
            __size_: 34,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that Array.fromAsync or for await iterates an array instead of an async generator"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kPromiseOpsDirectChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kPromiseOpsDirectChance() {
    Tunable::ctor(
        kPromiseOpsDirectChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.PromiseOps.direct_chance".as_ptr(),
            __size_: 35,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that for await in an async function is not in a new async arrow function".as_ptr(),
            __size_: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn PromiseBodyCount(r: *mut Random) -> i32 {
    1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kPromiseOpsMaxStatements.p()).wrapping_sub(1), 0.5))
}

/// `Promise.name(args)`.
pub unsafe fn PromiseCall(
    t: *mut Tree,
    name: basic_string_view<i8, char_traits_i8>,
    args: *mut __Cr_vector_Expression_ptr_1a37f,
) -> *mut Expression {
    CallMethod(
        t,
        Id(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Promise".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        name,
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
    ) as *mut Expression
}

/// The last statement of an executor or of a then method: a call of `resolve`
/// or `reject`, or a throw. It is nullptr for a then method that never calls
/// back.
pub unsafe fn Settle(
    nested: *mut GenContext,
    mut resolve: basic_string_view<i8, char_traits_i8>,
    mut reject: basic_string_view<i8, char_traits_i8>,
    may_be_silent: bool,
) -> *mut Statement {
    let r = GenContext::rng(nested);
    let t = GenContext::tree(nested);
    let mut inner = CodeGen::new(nested);
    if may_be_silent && Random::Chance(r, Tunable::call(kPromiseOpsSilentChance.p())) {
        return std::ptr::null_mut::<Statement>();
    }
    if Random::Chance(r, Tunable::call(kPromiseOpsThrowChance.p())) {
        return Throw(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement;
    }
    let callee =
        *if Random::Chance(r, Tunable::call(kPromiseOpsRejectChance.p())) { &raw mut reject } else { &raw mut resolve };
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        CodeGen::Stmt(
            &raw mut inner,
            Call(t, Id(t, callee) as *mut Expression, {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            t_2 = [CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)];
                            &raw const t_2
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_1.live()
            }) as *mut Expression,
        )
    }
}

/// `new Promise((resolve, reject) => {...})` with a generated body, then a
/// resolve or reject call or a throw.
pub unsafe fn NewPromise(at: *mut GenContext) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let arrow = Random::Chance(r, Tunable::call(kPromiseOpsArrowChance.p()));
    rt::local!(params, vector_Param);
    vector_Param::__Cr_ctor_T_8ffb9::<17>(
        params,
        initializer_list::<Param> {
            __begin_: &[
                Param {
                    name: Builder::FreshName(
                        (*at).builder,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"resolve".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    type_: js_type::kFunction,
                },
                Param {
                    name: Builder::FreshName(
                        (*at).builder,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"reject".as_ptr(),
                            __size_: 6,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    type_: js_type::kFunction,
                },
            ] as *const [Param; 2] as *const Param,
            __size_: 2,
        },
    );
    let _params = rt::guard(params);
    rt::local!(nested, GenContext);
    FunctionContext(nested, at, arrow, false, false, params);
    let _nested = rt::guard(nested);
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(body, &raw mut inner, nested, PromiseBodyCount(r));
    let _body = rt::guard(body);
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        body,
        Settle(
            nested,
            (*vector_Param::op_index_const(params, 0)).name,
            (*vector_Param::op_index_const(params, 1)).name,
            false,
        ),
    );
    {
        rt::temp!(t_2, __Cr_vector_Statement_ptr_35b77);
        let mut t_3 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        New(
            t,
            Id(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Promise".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            *t_2.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body);
                            t_3 = [MakeFunction(t, arrow, false, params, t_2.live())];
                            &raw const t_3
                        } as *const *mut Expression,
                        __size_: 1,
                    },
                );
                t_1.live()
            },
        ) as *mut Expression
    }
}

/// `{ then(resolve, reject) {...} }` with a generated body, then a resolve or
/// reject call, a throw or nothing.
pub unsafe fn Thenable(at: *mut GenContext) -> *mut Expression {
    let t = GenContext::tree(at);
    rt::local!(params, vector_Param);
    vector_Param::__Cr_ctor_T_8ffb9::<17>(
        params,
        initializer_list::<Param> {
            __begin_: &[
                Param {
                    name: Builder::FreshName(
                        (*at).builder,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"r".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    type_: js_type::kFunction,
                },
                Param {
                    name: Builder::FreshName(
                        (*at).builder,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"j".as_ptr(),
                            __size_: 1,
                            _of: std::marker::PhantomData,
                        },
                    ),
                    type_: js_type::kFunction,
                },
            ] as *const [Param; 2] as *const Param,
            __size_: 2,
        },
    );
    let _params = rt::guard(params);
    rt::local!(nested, GenContext);
    FunctionContext(nested, at, false, false, false, params);
    let _nested = rt::guard(nested);
    (*nested).syntax.in_method = true;
    HideEnclosingFunctions(nested);
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(body, &raw mut inner, nested, PromiseBodyCount(GenContext::rng(at)));
    let _body = rt::guard(body);
    let end = Settle(
        nested,
        (*vector_Param::op_index_const(params, 0)).name,
        (*vector_Param::op_index_const(params, 1)).name,
        true,
    );
    if !end.is_null() {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(body, end);
    }
    let then: *mut FunctionExpression = {
        let mut t_2 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
        rt::temp!(t_1, vector_string_view);
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        Function(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: rt::EMPTY.as_ptr(),
                __size_: 0,
                _of: std::marker::PhantomData,
            },
            {
                vector_string_view::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list_string_view {
                        __begin_: {
                            t_2 = [
                                (*vector_Param::op_index_const(params, 0)).name,
                                (*vector_Param::op_index_const(params, 1)).name,
                            ];
                            &raw const t_2
                        } as *const basic_string_view<i8, char_traits_i8>,
                        __size_: 2,
                    },
                );
                t_1.live()
            },
            {
                *t_3.p() = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body);
                t_3.live()
            },
            false,
            false,
        )
    };
    {
        let mut t_5 = rt::room!([*mut Node; 1]);
        rt::temp!(t_4, __Cr_vector_Node_ptr_bfb49);
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_494ed(
            t_4.p(),
            initializer_list::<*mut Node> {
                __begin_: {
                    t_5 = [Method(
                        t,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"then".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                        then,
                    ) as *mut Node];
                    &raw const t_5
                } as *const *mut Node,
                __size_: 1,
            },
        );
        Object(t, t_4.live()) as *mut Expression
    }
}

/// A promise for code at `at`: a visible promise, Promise.resolve(v),
/// Promise.reject(e) or a new promise. With `may_reject` false, it is only a
/// visible promise or Promise.resolve(v). A loop over an array stops at the
/// first rejection, and the next rejections then stay unhandled.
pub unsafe fn SomePromise(at: *mut GenContext, may_reject: bool) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let mut c = CodeGen::new(at);
    if Random::Chance(r, Tunable::call(kPromiseOpsVisibleChance.p())) {
        let p = CodeGen::Variable(&raw mut c, js_type::kPromise);
        if !p.is_null() {
            return p as *mut Expression;
        }
    }
    if !may_reject || Random::Coin(r) {
        return {
            let mut t_2 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            PromiseCall(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"resolve".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [CodeGen::Value(&raw mut c, js_type::kUnknown, 1)];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
            )
        };
    }
    if Random::Chance(r, Tunable::call(kPromiseOpsRejectChance.p())) {
        return {
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            PromiseCall(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"reject".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_4 = [CodeGen::Value(&raw mut c, js_type::kUnknown, 1)];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                },
            )
        };
    }
    NewPromise(at)
}

/// An array of promises, thenables and values.
pub unsafe fn PromiseArray(at: *mut GenContext, may_reject: bool) -> *mut Expression {
    let r = GenContext::rng(at);
    let mut c = CodeGen::new(at);
    let count: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kPromiseOpsMaxElements.p()).wrapping_sub(1), 0.5));
    let mut elements = __Cr_vector_Expression_ptr_1a37f::new();
    let _elements = rt::guard(&raw mut elements);
    for _ in 0..count {
        if Random::Chance(r, Tunable::call(kPromiseOpsPromiseElementChance.p())) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut elements, SomePromise(at, may_reject));
        } else if Random::Chance(r, Tunable::call(kPromiseOpsThenableElementChance.p())) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(&raw mut elements, Thenable(at));
        } else {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                &raw mut elements,
                CodeGen::Value(&raw mut c, js_type::kUnknown, 1),
            );
        }
    }
    Array(
        GenContext::tree(at),
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut elements)).0,
    ) as *mut Expression
}

/// The last statement of a callback: it returns a value, a thenable or a
/// promise, or it throws.
pub unsafe fn CallbackEnd(nested: *mut GenContext) -> *mut Statement {
    let r = GenContext::rng(nested);
    let t = GenContext::tree(nested);
    let mut inner = CodeGen::new(nested);
    if Random::Chance(r, Tunable::call(kPromiseOpsThrowChance.p())) {
        return Throw(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement;
    }
    if Random::Chance(r, Tunable::call(kPromiseOpsReturnThenableChance.p())) {
        return Return(t, Thenable(nested)) as *mut Statement;
    }
    if Random::Chance(r, Tunable::call(kPromiseOpsReturnPromiseChance.p())) {
        return Return(t, SomePromise(nested, true)) as *mut Statement;
    }
    Return(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1)) as *mut Statement
}

/// A callback of a then, catch or finally link, or a mapping function: a
/// generated body and CallbackEnd().
pub unsafe fn Callback(at: *mut GenContext, param_count: i32) -> *mut Expression {
    let r = GenContext::rng(at);
    let arrow = Random::Chance(r, Tunable::call(kPromiseOpsArrowChance.p()));
    let is_async = Random::Chance(r, Tunable::call(kPromiseOpsAsyncCallbackChance.p()));
    let mut params = vector_Param::new();
    let _params = rt::guard(&raw mut params);
    for _ in 0..param_count {
        vector_Param::__Cr_push_back_T_6da8b(
            &raw mut params,
            &mut Param {
                name: Builder::FreshName(
                    (*at).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"x".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                type_: js_type::kUnknown,
            },
        );
    }
    rt::local!(nested, GenContext);
    FunctionContext(nested, at, arrow, is_async, false, &raw const params);
    let _nested = rt::guard(nested);
    HideEnclosingFunctions(nested);
    let mut inner = CodeGen::new(nested);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    CodeGen::Body(body, &raw mut inner, nested, PromiseBodyCount(r));
    let _body = rt::guard(body);
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(body, CallbackEnd(nested));
    MakeFunction(
        GenContext::tree(at),
        arrow,
        is_async,
        &raw const params,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
    )
}

/// `promise.then(f).catch(g).finally(h)`: 1-3 links with generated callbacks.
pub unsafe fn Chain(at: *mut GenContext, mut promise: *mut Expression) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let links: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kPromiseOpsMaxLinks.p()).wrapping_sub(1), 0.5));
    for _ in 0..links {
        match Random::Index(r, 4) {
            0 => {
                let mut t_2 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
                promise = CallMethod(
                    t,
                    promise,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"then".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [Callback(at, 1)];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ) as *mut Expression;
            }
            1 => {
                let mut t_4 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                promise = CallMethod(
                    t,
                    promise,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"then".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_4 = [Callback(at, 1), Callback(at, 1)];
                                    &raw const t_4
                                } as *const *mut Expression,
                                __size_: 2,
                            },
                        );
                        t_3.live()
                    },
                ) as *mut Expression;
            }
            2 => {
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
                promise = CallMethod(
                    t,
                    promise,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"catch".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_5.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_6 = [Callback(at, 1)];
                                    &raw const t_6
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_5.live()
                    },
                ) as *mut Expression;
            }
            _ => {
                let mut t_8 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_7, __Cr_vector_Expression_ptr_1a37f);
                promise = CallMethod(
                    t,
                    promise,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"finally".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_7.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_8 = [Callback(at, 0)];
                                    &raw const t_8
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_7.live()
                    },
                ) as *mut Expression;
            }
        }
    }
    promise
}

/// `promise.catch(e => e)` or `promise.then(v => v, e => e)`. These handlers
/// cannot throw, thus the result does not reject.
pub unsafe fn Handled(at: *mut GenContext, promise: *mut Expression) -> *mut Expression {
    let r = GenContext::rng(at);
    let t = GenContext::tree(at);
    let mut c = CodeGen::new(at);
    let e = Builder::FreshName(
        (*at).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"e".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    let result: *mut Expression = if Random::Coin(r) { Id(t, e) as *mut Expression } else { PlainValue(&raw mut c) };
    let on_rejected: *mut Expression = {
        let mut t_2 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
        rt::temp!(t_1, vector_string_view);
        vector_string_view::__Cr_ctor_T_494ed(
            t_1.p(),
            initializer_list_string_view {
                __begin_: {
                    t_2 = [e];
                    &raw const t_2
                } as *const basic_string_view<i8, char_traits_i8>,
                __size_: 1,
            },
        );
        ArrowExpr(t, t_1.live(), result, false) as *mut Expression
    };
    if Random::Coin(r) {
        return {
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            CallMethod(
                t,
                promise,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"catch".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_4 = [on_rejected];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                },
            ) as *mut Expression
        };
    }
    let v = Builder::FreshName(
        (*at).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"v".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    {
        let mut t_7 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
        rt::temp!(t_6, vector_string_view);
        let mut t_8 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_5, __Cr_vector_Expression_ptr_1a37f);
        CallMethod(
            t,
            promise,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"then".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
            {
                __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                    t_5.p(),
                    initializer_list::<*mut Expression> {
                        __begin_: {
                            vector_string_view::__Cr_ctor_T_494ed(
                                t_6.p(),
                                initializer_list_string_view {
                                    __begin_: {
                                        t_7 = [v];
                                        &raw const t_7
                                    }
                                        as *const basic_string_view<i8, char_traits_i8>,
                                    __size_: 1,
                                },
                            );
                            t_8 = [
                                ArrowExpr(t, t_6.live(), Id(t, v) as *mut Expression, false) as *mut Expression,
                                on_rejected,
                            ];
                            &raw const t_8
                        } as *const *mut Expression,
                        __size_: 2,
                    },
                );
                t_5.live()
            },
        ) as *mut Expression
    }
}

/// Appends `promise` as a declaration or as a statement. Most of the time, the
/// promise first gets a last handler.
pub unsafe fn EmitPromise(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    mut promise: *mut Expression,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) {
    let r = GenContext::rng(ctx);
    if Random::Chance(r, Tunable::call(kPromiseOpsHandledChance.p())) {
        promise = Handled(ctx, promise);
    }
    if Random::Chance(r, Tunable::call(kPromiseOpsDeclareChance.p())) {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            out,
            CodeGen::Declare(
                cg,
                promise,
                js_type::kPromise,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"p".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    } else {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(out, CodeGen::Stmt(cg, promise));
    }
}

/// `const w = Promise.withResolvers()` and a chain on w.promise. The call of
/// w.resolve(v) or w.reject(e) goes to `deferred`, after the other shapes.
pub unsafe fn WithResolvers(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    deferred: *mut __Cr_vector_Statement_ptr_35b77,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        out,
        CodeGen::Declare(
            cg,
            PromiseCall(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"withResolvers".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
            ),
            js_type::kObject,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"w".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ),
    );
    let w = LastDeclared(ctx);
    let mut promise = Member(
        t,
        Id(t, w) as *mut Expression,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"promise".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) as *mut Expression;
    if Random::Coin(r) {
        promise = Chain(ctx, promise);
    }
    EmitPromise(ctx, cg, promise, out);
    let settle: *const i8 = if Random::Chance(r, Tunable::call(kPromiseOpsRejectChance.p())) {
        c"reject".as_ptr()
    } else {
        c"resolve".as_ptr()
    };
    let value = CodeGen::Value(cg, js_type::kUnknown, 1);
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            deferred,
            CodeGen::Stmt(
                cg,
                CallMethod(
                    t,
                    Id(t, w) as *mut Expression,
                    basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(settle),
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
                ) as *mut Expression,
            ),
        );
    }
}

/// `async function* g(a) {...}` with generated statements and 1-3 yields of
/// generated values. Declares g at `ctx`, and returns its name and its number
/// of parameters.
pub unsafe fn AsyncGenerator(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    param_count: *mut i32,
) -> basic_string_view<i8, char_traits_i8> {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let name = Builder::FreshName(
        (*ctx).builder,
        basic_string_view::<i8, char_traits_i8> { __data_: c"g".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
    );
    rt::local!(nested, GenContext);
    GenContext::Nested(nested, ctx, true, false, true, true);
    let _nested = rt::guard(nested);
    HideEnclosingFunctions(nested);
    let np = Random::Range(r, 0, Tunable::AsInt(kPromiseOpsMaxParams.p()) as isize) as i32;
    rt::local!(params, __Cr_vector_Expression_ptr_1a37f);
    CodeGen::Parameters(
        params,
        cg,
        nested,
        np,
        basic_string_view::<i8, char_traits_i8> { __data_: c"a".as_ptr(), __size_: 1, _of: std::marker::PhantomData },
        std::ptr::null_mut::<vector_string_view>(),
        std::ptr::null_mut::<vector_JsType>(),
    );
    let _params = rt::guard(params);
    let mut inner = CodeGen::new(nested);
    // The statements and the yields come in program order. Thus a yield can
    // use the variables of the statements before it.
    let mut statements = Random::SmallCount(r, Tunable::AsInt(kPromiseOpsMaxStatements.p()), 0.5);
    let mut yields: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kPromiseOpsMaxYields.p()).wrapping_sub(1), 0.5));
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    while statements.wrapping_add(yields) > 0 {
        if Random::Index(r, statements.wrapping_add(yields) as usize) < statements as usize {
            {
                rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
                CodeGen::Body(t_1.p(), &raw mut inner, nested, 1);
                PushAll(&raw mut body, t_1.live());
            }
            statements = statements.wrapping_sub(1);
        } else {
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                CodeGen::Stmt(
                    &raw mut inner,
                    Yield(t, CodeGen::Value(&raw mut inner, js_type::kUnknown, 1), false) as *mut Expression,
                ),
            );
            yields = yields.wrapping_sub(1);
        }
    }
    let fn_ = FunctionDecl(
        t,
        name,
        &mut rt::scoped(vector_string_view::new()).0,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
        true,
        true,
    );
    __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*fn_).base_FunctionData.params, params);
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(out, fn_ as *mut Statement);
    GenContext::Declare(ctx, name, js_type::kFunction, false);
    *param_count = np;
    name
}

/// The iterable of Array.fromAsync or of for await: a call of a new async
/// generator, or an array of promises, thenables and values.
pub unsafe fn AsyncSource(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> *mut Expression {
    if Random::Chance(GenContext::rng(ctx), Tunable::call(kPromiseOpsArrayChance.p())) {
        return PromiseArray(ctx, false);
    }
    let mut param_count: i32 = 0;
    let g = AsyncGenerator(ctx, cg, out, &raw mut param_count);
    CodeGen::CallWithArguments(cg, Id(GenContext::tree(ctx), g) as *mut Expression, param_count) as *mut Expression
}

/// `Array.fromAsync(source)`, sometimes with a mapping function.
pub unsafe fn FromAsync(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> *mut Expression {
    let t = GenContext::tree(ctx);
    rt::local!(args, __Cr_vector_Expression_ptr_1a37f);
    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
        args,
        initializer_list::<*mut Expression> {
            __begin_: &[AsyncSource(ctx, cg, out)] as *const [*mut Expression; 1] as *const *mut Expression,
            __size_: 1,
        },
    );
    let _args = rt::guard(args);
    if Random::Chance(GenContext::rng(ctx), Tunable::call(kPromiseOpsMapperChance.p())) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(args, Callback(ctx, 2));
    }
    CallMethod(
        t,
        Id(
            t,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Array".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"fromAsync".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
    ) as *mut Expression
}

/// `for await (const x of source) {...}` with a generated body. In an async
/// function, the loop can stay bare. Elsewhere it goes into a new async arrow
/// function that is called at once.
pub unsafe fn ForAwait(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) {
    let r = GenContext::rng(ctx);
    let mut t = GenContext::tree(ctx);
    let mut source = AsyncSource(ctx, cg, out);
    let loop_ = ForAwait_Lambda { ctx, r, t: &raw mut t, source: &raw mut source };
    if (*ctx).syntax.in_async
        && !(*ctx).syntax.in_static_block
        && Random::Chance(r, Tunable::call(kPromiseOpsDirectChance.p()))
    {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(out, ForAwait_Lambda::call(&raw const loop_, ctx));
        return;
    }
    rt::local!(async_ctx, GenContext);
    GenContext::Nested(async_ctx, ctx, true, true, true, false);
    let _async_ctx = rt::guard(async_ctx);
    rt::local!(body, __Cr_vector_Statement_ptr_35b77);
    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
        body,
        initializer_list::<*mut Statement> {
            __begin_: &[ForAwait_Lambda::call(&raw const loop_, async_ctx)] as *const [*mut Statement; 1]
                as *const *mut Statement,
            __size_: 1,
        },
    );
    let _body = rt::guard(body);
    EmitPromise(
        ctx,
        cg,
        Call(
            t,
            Arrow(
                t,
                &mut rt::scoped(vector_string_view::new()).0,
                &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0,
                true,
            ) as *mut Expression,
            &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::new()).0,
        ) as *mut Expression,
        out,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForAwait_Lambda {
    pub ctx: *mut GenContext,
    pub r: *mut Random,
    pub t: *mut *mut Tree,
    pub source: *mut *mut Expression,
}

impl ForAwait_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, at: *mut GenContext) -> *mut Statement {
        let x = Builder::FreshName(
            (*(*this).ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"x".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        rt::local!(body_ctx, GenContext);
        GenContext::Inner(body_ctx, at, true, false);
        let _body_ctx = rt::guard(body_ctx);
        HideEnclosingFunctions(body_ctx);
        GenContext::Declare(body_ctx, x, js_type::kUnknown, false);
        let mut body_cg = CodeGen::new(body_ctx);
        rt::local!(body, __Cr_vector_Statement_ptr_35b77);
        CodeGen::Body(body, &raw mut body_cg, body_ctx, PromiseBodyCount((*this).r));
        let _body = rt::guard(body);
        let kind: VariableKind = if Random::Coin((*this).r) { variable_kind::kConst } else { variable_kind::kLet };
        ForOf(
            *(*this).t,
            kind,
            x,
            *(*this).source,
            Block(*(*this).t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body)).0)
                as *mut Statement,
            /* is_await= */ true,
        ) as *mut Statement
    }
}

/// Fuzzilli: PromiseGenerator (CodeGen/CodeGenerators.swift:3243) and
/// ForAwaitOfLoopGenerator (CodeGen/CodeGenerators.swift:2931). Fuzzilli gets
/// the combinators, the chains and Array.fromAsync from its typed builtins.
pub unsafe fn GenPromiseOps(ctx: *mut GenContext, cg: *mut CodeGen, out: *mut __Cr_vector_Statement_ptr_35b77) -> bool {
    let r = GenContext::rng(ctx);
    let mut deferred = __Cr_vector_Statement_ptr_35b77::new();
    let _deferred = rt::guard(&raw mut deferred);
    let shapes: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kPromiseOpsMaxShapes.p()).wrapping_sub(1), 0.5));
    for _ in 0..shapes {
        match {
            let mut t_2 = rt::room!([f64; 5]);
            rt::temp!(t_1, vector_f64);
            vector_f64::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<f64> {
                    __begin_: {
                        t_2 = [
                            Tunable::call(kPromiseOpsExecutorWeight.p()),
                            Tunable::call(kPromiseOpsCombinatorWeight.p()),
                            Tunable::call(kPromiseOpsChainWeight.p()),
                            Tunable::call(kPromiseOpsFromAsyncWeight.p()),
                            Tunable::call(kPromiseOpsForAwaitWeight.p()),
                        ];
                        &raw const t_2
                    } as *const f64,
                    __size_: 5,
                },
            );
            Random::Weighted(r, t_1.live())
        } {
            0 => {
                EmitPromise(ctx, cg, NewPromise(ctx), out);
            }
            1 => {
                if Random::Chance(r, Tunable::call(kPromiseOpsWithResolversChance.p())) {
                    WithResolvers(ctx, cg, out, &raw mut deferred);
                } else {
                    let method = Random::Pick_87::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin_: &[c"all".as_ptr(), c"allSettled".as_ptr(), c"any".as_ptr(), c"race".as_ptr()]
                                as *const [*const i8; 4] as *const *const i8,
                            __size_: 4,
                        },
                    );
                    {
                        let mut t_4 = rt::room!([*mut Expression; 1]);
                        rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                        EmitPromise(
                            ctx,
                            cg,
                            PromiseCall(
                                GenContext::tree(ctx),
                                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
                                {
                                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                        t_3.p(),
                                        initializer_list::<*mut Expression> {
                                            __begin_: {
                                                t_4 = [PromiseArray(ctx, true)];
                                                &raw const t_4
                                            }
                                                as *const *mut Expression,
                                            __size_: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                            out,
                        );
                    }
                }
            }
            2 => {
                EmitPromise(ctx, cg, Chain(ctx, SomePromise(ctx, true)), out);
            }
            3 => {
                EmitPromise(ctx, cg, FromAsync(ctx, cg, out), out);
            }
            _ => {
                ForAwait(ctx, cg, out);
            }
        }
    }
    PushAll(out, &raw const deferred);
    true
}

// --- HostObjectDecl
// --------------------------------------------------------------

/// One shape by default. An interceptor object and an access-checked object
/// in the same program make every later execution slower (6 ms to about
/// 250 ms each). This continues until the d8 process respawns.
pub static kHostObjectDeclMaxShapes: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclMaxShapes() {
    Tunable::ctor(
        kHostObjectDeclMaxShapes.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.max_shapes".as_ptr(),
            __size_: 36,
            _of: std::marker::PhantomData,
        },
        1.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most host object shapes in one invocation".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclInterceptorWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclInterceptorWeight() {
    Tunable::ctor(
        kHostObjectDeclInterceptorWeight.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.interceptor_weight".as_ptr(),
            __size_: 44,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weight of d8.test.createInterceptorObject".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclAccessCheckedWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclAccessCheckedWeight() {
    Tunable::ctor(
        kHostObjectDeclAccessCheckedWeight.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.access_checked_weight".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weight of d8.test.createAccessCheckedObject and createAccessCheckedInterceptorObject".as_ptr(),
            __size_: 84,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclSetPolicyWeight: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclSetPolicyWeight() {
    Tunable::ctor(
        kHostObjectDeclSetPolicyWeight.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.set_policy_weight".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        1.0,
        0.0,
        1e02,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"weight of d8.test.setAccessPolicy".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclWithInterceptorChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclWithInterceptorChance() {
    Tunable::ctor(
        kHostObjectDeclWithInterceptorChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.with_interceptor_chance".as_ptr(),
            __size_: 49,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an access-checked object also has an interceptor".as_ptr(),
            __size_: 65,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclBooleanPolicyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclBooleanPolicyChance() {
    Tunable::ctor(
        kHostObjectDeclBooleanPolicyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.boolean_policy_chance".as_ptr(),
            __size_: 47,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an access policy is a boolean instead of a policy name".as_ptr(),
            __size_: 71,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclMaxStatements: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclMaxStatements() {
    Tunable::ctor(
        kHostObjectDeclMaxStatements.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.max_statements".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        64.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most generated statements in an interceptor callback".as_ptr(),
            __size_: 52,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclArrowChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclArrowChance() {
    Tunable::ctor(
        kHostObjectDeclArrowChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.arrow_chance".as_ptr(),
            __size_: 38,
            _of: std::marker::PhantomData,
        },
        0.2,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an interceptor callback is an arrow function".as_ptr(),
            __size_: 61,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclKeyCheckChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclKeyCheckChance() {
    Tunable::ctor(
        kHostObjectDeclKeyCheckChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.key_check_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an interceptor callback returns a special value for one property name".as_ptr(),
            __size_: 86,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclGuardBodyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclGuardBodyChance() {
    Tunable::ctor(
        kHostObjectDeclGuardBodyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.guard_body_chance".as_ptr(),
            __size_: 43,
            _of: std::marker::PhantomData,
        },
        0.7,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the generated statements of an interceptor callback are in a try statement"
                .as_ptr(),
            __size_: 91,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclMaxOps: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclMaxOps() {
    Tunable::ctor(
        kHostObjectDeclMaxOps.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.max_ops".as_ptr(),
            __size_: 33,
            _of: std::marker::PhantomData,
        },
        3.0,
        1.0,
        16.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most property operations on a host object".as_ptr(),
            __size_: 41,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclUnguardedChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclUnguardedChance() {
    Tunable::ctor(
        kHostObjectDeclUnguardedChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.unguarded_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that an operation on a host object that cannot throw is not in a try statement"
                .as_ptr(),
            __size_: 90,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclLoopChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclLoopChance() {
    Tunable::ctor(
        kHostObjectDeclLoopChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.loop_chance".as_ptr(),
            __size_: 37,
            _of: std::marker::PhantomData,
        },
        0.25,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that the operations on a host object are in a loop".as_ptr(),
            __size_: 62,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclMaxIterations: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclMaxIterations() {
    Tunable::ctor(
        kHostObjectDeclMaxIterations.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.max_iterations".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        1e01,
        1.0,
        1e03,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"most iterations of that loop".as_ptr(),
            __size_: 28,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclVisibleChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclVisibleChance() {
    Tunable::ctor(
        kHostObjectDeclVisibleChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.visible_chance".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        0.3,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"probability that setAccessPolicy gets any visible variable, in a try statement".as_ptr(),
            __size_: 78,
            _of: std::marker::PhantomData,
        },
    );
}

pub static kHostObjectDeclKnownKeyChance: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kHostObjectDeclKnownKeyChance() {
    Tunable::ctor(
        kHostObjectDeclKnownKeyChance.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"generators.HostObjectDecl.known_key_chance".as_ptr(),
            __size_: 42,
            _of: std::marker::PhantomData,
        },
        0.5,
        0.0,
        1.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_:
                c"probability that a load or an in check uses the special property name of the interceptor callback"
                    .as_ptr(),
            __size_: 97,
            _of: std::marker::PhantomData,
        },
    );
}

/// A host object that this invocation made.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HostObject {
    pub name: basic_string_view<i8, char_traits_i8>,
    /// True if setAccessPolicy accepts the object.
    pub access_checked: bool,
    /// True if a property operation on the object can throw.
    pub may_throw: bool,
    /// The property name that the interceptor callback checks, or empty.
    pub key: basic_string_view<i8, char_traits_i8>,
}

impl HostObject {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: basic_string_view::<i8, char_traits_i8>::new(),
            access_checked: false,
            may_throw: false,
            key: basic_string_view::<i8, char_traits_i8>::new(),
        }
    }
}

/// `d8.test.name(args)`.
pub unsafe fn D8TestCall(
    t: *mut Tree,
    name: basic_string_view<i8, char_traits_i8>,
    args: *mut __Cr_vector_Expression_ptr_1a37f,
) -> *mut Expression {
    CallMethod(
        t,
        Member(
            t,
            Id(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            ) as *mut Expression,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"test".as_ptr(),
                __size_: 4,
                _of: std::marker::PhantomData,
            },
        ) as *mut Expression,
        name,
        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(args)).0,
    ) as *mut Expression
}

/// The interceptor callback of a host object: a function of the property name
/// with generated statements. It returns a visible value or a literal.
/// Sets *may_throw if the callback can throw, and *key to the property name
/// that it checks. Fuzzilli: buildInterceptorCallback
/// (Profiles/V8CommonProfile.swift:360).
pub unsafe fn InterceptorCallback(
    ctx: *mut GenContext,
    may_throw: *mut bool,
    key: *mut basic_string_view<i8, char_traits_i8>,
) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let arrow = Random::Chance(r, Tunable::call(kHostObjectDeclArrowChance.p()));
    rt::local!(params, vector_Param);
    vector_Param::__Cr_ctor_T_8ffb9::<17>(
        params,
        initializer_list::<Param> {
            __begin_: &[Param {
                name: Builder::FreshName(
                    (*ctx).builder,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"k".as_ptr(),
                        __size_: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                type_: js_type::kUnknown,
            }] as *const [Param; 1] as *const Param,
            __size_: 1,
        },
    );
    let _params = rt::guard(params);
    rt::local!(nested, GenContext);
    FunctionContext(nested, ctx, arrow, false, false, params);
    let _nested = rt::guard(nested);
    // The receiver of a plain callback is the host object. A load of this.p
    // in the callback calls the callback again, without end.
    (*nested).syntax.has_this = false;
    // Property operations call the callback later, also in other jobs.
    HideEnclosingFunctions(nested);
    let mut inner = CodeGen::new(nested);
    let mut body = __Cr_vector_Statement_ptr_35b77::new();
    let _body = rt::guard(&raw mut body);
    *key = basic_string_view::<i8, char_traits_i8>::new();
    if Random::Chance(r, Tunable::call(kHostObjectDeclKeyCheckChance.p())) {
        *key = CodeGen::PropertyName(&raw mut inner);
        let test = Binary(
            t,
            binary_op::kStrictEq,
            Id(t, (*vector_Param::op_index_const(params, 0)).name) as *mut Expression,
            Str(t, *key) as *mut Expression,
        ) as *mut Expression;
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            &raw mut body,
            If(t, test, Return(t, PlainValue(&raw mut inner)) as *mut Statement, std::ptr::null_mut::<Statement>())
                as *mut Statement,
        );
    }
    let count: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kHostObjectDeclMaxStatements.p()).wrapping_sub(1), 0.5));
    *may_throw = !Random::Chance(r, Tunable::call(kHostObjectDeclGuardBodyChance.p()));
    if *may_throw {
        {
            rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
            CodeGen::Body(t_1.p(), &raw mut inner, nested, count);
            PushAll(&raw mut body, t_1.live());
        }
    } else {
        // The return statement must not see the variables of the try block.
        rt::local!(block, GenContext);
        GenContext::redline_ctor_GenContext_ref_f6c87(block, nested);
        let _block = rt::guard(block);
        let mut block_cg = CodeGen::new(block);
        {
            rt::temp!(t_2, __Cr_vector_Statement_ptr_35b77);
            rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
            CodeGen::Body(t_2.p(), &raw mut block_cg, block, count);
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                &raw mut body,
                Try(
                    t,
                    t_2.live(),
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
    }
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        &raw mut body,
        Return(t, PlainValue(&raw mut inner)) as *mut Statement,
    );
    MakeFunction(
        t,
        arrow,
        false,
        params,
        &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut body)).0,
    )
}

/// An access policy that d8 accepts: true, false, "same-context" or
/// "security-token". Sets *denies for false, which stops all access.
/// Fuzzilli: buildAccessCheck (Profiles/V8CommonProfile.swift:353).
pub unsafe fn AccessPolicy(ctx: *mut GenContext, denies: *mut bool) -> *mut Expression {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    if Random::Chance(r, Tunable::call(kHostObjectDeclBooleanPolicyChance.p())) {
        let allow = Random::Coin(r);
        *denies = !allow;
        return Bool(t, allow) as *mut Expression;
    }
    *denies = false;
    Str(
        t,
        if Random::Coin(r) {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"same-context".as_ptr(),
                __size_: 12,
                _of: std::marker::PhantomData,
            }
        } else {
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"security-token".as_ptr(),
                __size_: 14,
                _of: std::marker::PhantomData,
            }
        },
    ) as *mut Expression
}

/// A key for a load or an `in` check on `object`.
pub unsafe fn HostObjectKey(c: *mut CodeGen, object: *const HostObject) -> *mut Expression {
    if !(*object).key.empty() && Random::Chance(CodeGen::rng(c), Tunable::call(kHostObjectDeclKnownKeyChance.p())) {
        return Str(CodeGen::tree(c), (*object).key) as *mut Expression;
    }
    if Random::Coin(CodeGen::rng(c)) {
        Str(CodeGen::tree(c), CodeGen::PropertyName(c)) as *mut Expression
    } else {
        CodeGen::Key(c)
    }
}

/// 1-3 property loads, stores, `in` checks, removes or key lists on `object`,
/// sometimes in a loop. An operation that can throw is in a try statement.
pub unsafe fn HostObjectOps(
    ctx: *mut GenContext,
    object: *const HostObject,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) {
    let r = GenContext::rng(ctx);
    let mut t = GenContext::tree(ctx);
    let loop_ = Random::Chance(r, Tunable::call(kHostObjectDeclLoopChance.p()));
    rt::local!(loop_ctx, GenContext);
    GenContext::Inner(loop_ctx, ctx, true, false);
    let _loop_ctx = rt::guard(loop_ctx);
    let mut counter = basic_string_view::<i8, char_traits_i8>::new();
    if loop_ {
        counter = Builder::FreshName(
            (*ctx).builder,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"i".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        );
        GenContext::Declare(loop_ctx, counter, js_type::kNumber, false);
    }
    // Without a loop, later generators can use the new variables.
    let at: *mut GenContext = if loop_ { loop_ctx } else { ctx };
    let mut c = CodeGen::new(at);
    let guard = (*object).may_throw || !Random::Chance(r, Tunable::call(kHostObjectDeclUnguardedChance.p()));
    // A statement that can throw goes into a try statement.
    let guarded = HostObjectOps_Lambda { guard: &raw const guard, t: &raw mut t, ctx };
    let mut ops = __Cr_vector_Statement_ptr_35b77::new();
    let _ops = rt::guard(&raw mut ops);
    let count: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kHostObjectDeclMaxOps.p()).wrapping_sub(1), 0.5));
    for _ in 0..count {
        let o = Id(t, (*object).name);
        match Random::Index(r, 5) {
            0 => {
                let load: *mut Expression = if Random::Coin(r) {
                    CodeGen::Property(&raw mut c, o as *mut Expression)
                } else {
                    Index(t, o as *mut Expression, HostObjectKey(&raw mut c, object)) as *mut Expression
                };
                if guard {
                    {
                        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
                        CodeGen::DeclareGuarded(
                            t_1.p(),
                            &raw mut c,
                            load,
                            js_type::kUnknown,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"v".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        PushAll(&raw mut ops, t_1.live());
                    }
                } else {
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        &raw mut ops,
                        CodeGen::Declare(
                            &raw mut c,
                            load,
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
            1 => {
                // An unguarded store gets a primitive value. Then a store to
                // __proto__ cannot make a cycle, which throws.
                let value: *mut Expression =
                    if guard { CodeGen::Value(&raw mut c, js_type::kUnknown, 1) } else { PrimitiveLiteral(&raw mut c) };
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut ops,
                    HostObjectOps_Lambda::call(
                        &raw const guarded,
                        CodeGen::Stmt(
                            &raw mut c,
                            Assign(t, CodeGen::Property(&raw mut c, o as *mut Expression), value, assign_op::kAssign)
                                as *mut Expression,
                        ),
                    ),
                );
            }
            2 => {
                let in_ = Binary(t, binary_op::kIn, HostObjectKey(&raw mut c, object), o as *mut Expression)
                    as *mut Expression;
                if guard {
                    {
                        rt::temp!(t_2, __Cr_vector_Statement_ptr_35b77);
                        CodeGen::DeclareGuarded(
                            t_2.p(),
                            &raw mut c,
                            in_,
                            js_type::kBoolean,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"v".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        PushAll(&raw mut ops, t_2.live());
                    }
                } else {
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        &raw mut ops,
                        CodeGen::Declare(
                            &raw mut c,
                            in_,
                            js_type::kBoolean,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"v".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            }
            3 => {
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                    &raw mut ops,
                    HostObjectOps_Lambda::call(
                        &raw const guarded,
                        CodeGen::Stmt(
                            &raw mut c,
                            Unary(t, unary_op::kDelete, CodeGen::Property(&raw mut c, o as *mut Expression))
                                as *mut Expression,
                        ),
                    ),
                );
            }
            _ => {
                let reflect = Random::Coin(r);
                let method: *const i8 = if reflect {
                    c"ownKeys".as_ptr()
                } else {
                    Random::Pick_87::<*const i8>(
                        r,
                        initializer_list::<*const i8> {
                            __begin_: &[c"keys".as_ptr(), c"getOwnPropertyNames".as_ptr(), c"entries".as_ptr()]
                                as *const [*const i8; 3] as *const *const i8,
                            __size_: 3,
                        },
                    )
                };
                let keys: *mut Expression = {
                    let mut t_4 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
                    CallMethod(
                        t,
                        Id(
                            t,
                            if reflect {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"Reflect".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                }
                            } else {
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"Object".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                }
                            },
                        ) as *mut Expression,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(method),
                        {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                t_3.p(),
                                initializer_list::<*mut Expression> {
                                    __begin_: {
                                        t_4 = [o as *mut Expression];
                                        &raw const t_4
                                    } as *const *mut Expression,
                                    __size_: 1,
                                },
                            );
                            t_3.live()
                        },
                    ) as *mut Expression
                };
                if guard {
                    {
                        rt::temp!(t_5, __Cr_vector_Statement_ptr_35b77);
                        CodeGen::DeclareGuarded(
                            t_5.p(),
                            &raw mut c,
                            keys,
                            js_type::kArray,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"v".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        );
                        PushAll(&raw mut ops, t_5.live());
                    }
                } else {
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        &raw mut ops,
                        CodeGen::Declare(
                            &raw mut c,
                            keys,
                            js_type::kArray,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"v".as_ptr(),
                                __size_: 1,
                                _of: std::marker::PhantomData,
                            },
                        ),
                    );
                }
            }
        }
    }
    if !loop_ {
        PushAll(out, &raw const ops);
        return;
    }
    let iterations = Random::Range(r, 1, Tunable::AsInt(kHostObjectDeclMaxIterations.p()) as isize) as f64;
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        out,
        CountedLoop(
            t,
            counter,
            Num(t, iterations) as *mut Expression,
            Block(t, &mut rt::scoped(__Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(&raw mut ops)).0)
                as *mut Statement,
        ) as *mut Statement,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HostObjectOps_Lambda {
    pub guard: *const bool,
    pub t: *mut *mut Tree,
    pub ctx: *mut GenContext,
}

impl HostObjectOps_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut Statement) -> *mut Statement {
        let mut t_2 = rt::room!([*mut Statement; 1]);
        rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
        rt::temp!(t_3, __Cr_vector_Statement_ptr_35b77);
        if *(*this).guard {
            Try(
                *(*this).t,
                {
                    __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Statement> {
                            __begin_: {
                                t_2 = [s];
                                &raw const t_2
                            } as *const *mut Statement,
                            __size_: 1,
                        },
                    );
                    t_1.live()
                },
                Builder::FreshName(
                    (*(*this).ctx).builder,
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
            ) as *mut Statement
        } else {
            s
        }
    }
}

/// `d8.test.createInterceptorObject(function(k) {...})` and operations on it.
/// Fuzzilli: V8InterceptorObjectGenerator (Profiles/V8CommonProfile.swift:367).
pub unsafe fn InterceptorObject(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    made: *mut vector_HostObject,
) {
    let t = GenContext::tree(ctx);
    let mut object = HostObject::new();
    // The callback comes first, as in Fuzzilli. Its generated statements can
    // then not change the new object.
    let callback = InterceptorCallback(ctx, &raw mut object.may_throw, &raw mut object.key);
    {
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            out,
            CodeGen::Declare(
                cg,
                D8TestCall(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"createInterceptorObject".as_ptr(),
                        __size_: 23,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_1.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_2 = [callback];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        t_1.live()
                    },
                ),
                js_type::kObject,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"io".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            ),
        );
    }
    object.name = LastDeclared(ctx);
    HostObjectOps(ctx, &raw const object, out);
    vector_HostObject::__Cr_push_back_T_e0fab(made, &raw const object);
}

/// `d8.test.createAccessCheckedObject(policy)`, or
/// `d8.test.createAccessCheckedInterceptorObject(policy, function(k) {...})`,
/// and operations on it. Fuzzilli: V8AccessCheckedObjectGenerator
/// (Profiles/V8CommonProfile.swift:383).
pub unsafe fn AccessCheckedObject(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    made: *mut vector_HostObject,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut object = HostObject::new();
    object.access_checked = true;
    let mut denies = false;
    let create: *mut Expression = if Random::Chance(r, Tunable::call(kHostObjectDeclWithInterceptorChance.p())) {
        // The callback runs only when the access check fails.
        let mut callback_may_throw = false;
        let callback = InterceptorCallback(ctx, &raw mut callback_may_throw, &raw mut object.key);
        let policy = AccessPolicy(ctx, &raw mut denies);
        {
            let mut t_2 = rt::room!([*mut Expression; 2]);
            rt::temp!(t_1, __Cr_vector_Expression_ptr_1a37f);
            D8TestCall(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"createAccessCheckedInterceptorObject".as_ptr(),
                    __size_: 36,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_2 = [policy, callback];
                                &raw const t_2
                            } as *const *mut Expression,
                            __size_: 2,
                        },
                    );
                    t_1.live()
                },
            )
        }
    } else {
        let policy = AccessPolicy(ctx, &raw mut denies);
        {
            let mut t_4 = rt::room!([*mut Expression; 1]);
            rt::temp!(t_3, __Cr_vector_Expression_ptr_1a37f);
            D8TestCall(
                t,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"createAccessCheckedObject".as_ptr(),
                    __size_: 25,
                    _of: std::marker::PhantomData,
                },
                {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_3.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_4 = [policy];
                                &raw const t_4
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    t_3.live()
                },
            )
        }
    };
    // A failed access check throws, except for loads with an interceptor.
    object.may_throw = denies;
    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
        out,
        CodeGen::Declare(
            cg,
            create,
            js_type::kObject,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"aco".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ),
    );
    object.name = LastDeclared(ctx);
    HostObjectOps(ctx, &raw const object, out);
    vector_HostObject::__Cr_push_back_T_e0fab(made, &raw const object);
}

/// The method name of the call that initializes `v`
/// (`createAccessCheckedObject` for `let v = d8.test.createAccessCheckedObject(
/// p)`), or empty if `v` has another initializer or if an assignment changes
/// it.
pub unsafe fn InitializerMethod(v: *const Variable) -> basic_string_view<i8, char_traits_i8> {
    let binding = (*v).binding as *const Binding;
    if binding.is_null() || (*binding).assigned || (*binding).declaration.is_null() {
        return basic_string_view::<i8, char_traits_i8>::new();
    }
    let declarator = Node::As::<VariableDeclarator, { VariableDeclarator::kKind }>((*binding).declaration);
    if declarator.is_null()
        || (*declarator).target != (*binding).identifier as *mut Expression
        || (*declarator).init.is_null()
    {
        return basic_string_view::<i8, char_traits_i8>::new();
    }
    let call = Node::As::<CallExpression, { CallExpression::kKind }>((*declarator).init as *mut Node);
    if call.is_null() {
        return basic_string_view::<i8, char_traits_i8>::new();
    }
    let member = Node::As::<MemberExpression, { MemberExpression::kKind }>((*call).callee as *mut Node);
    if member.is_null() || (*member).computed {
        return basic_string_view::<i8, char_traits_i8>::new();
    }
    let property = Node::As::<Identifier, { Identifier::kKind }>((*member).property as *mut Node);
    if !property.is_null() { (*property).name } else { basic_string_view::<i8, char_traits_i8>::new() }
}

/// True if `v` holds an access-checked object of the program: its initializer
/// calls d8.test.createAccessCheckedObject or
/// createAccessCheckedInterceptorObject, and no assignment changes it.
pub unsafe fn IsAccessCheckedVariable(v: *const Variable) -> bool {
    InitializerMethod(v).__Cr_starts_with_i8_ptr_const_e23b3(c"createAccessChecked".as_ptr())
}

/// True if `v` holds an interceptor object of the program.
pub unsafe fn IsInterceptorVariable(v: *const Variable) -> bool {
    op_eq_i8_char_traits_i8_1(
        InitializerMethod(v),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"createInterceptorObject".as_ptr(),
            __size_: 23,
            _of: std::marker::PhantomData,
        },
    )
}

/// `d8.test.setAccessPolicy(object, policy)` on an access-checked object of
/// this invocation or of the program, then operations on it. Sometimes the
/// object is any visible variable, and the call is in a try statement.
/// Without an access-checked object, it makes one first. Fuzzilli:
/// V8SetAccessPolicyGenerator (Profiles/V8CommonProfile.swift:407).
pub unsafe fn SetAccessPolicy(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
    made: *mut vector_HostObject,
) {
    let r = GenContext::rng(ctx);
    let t = GenContext::tree(ctx);
    let mut denies = false;
    if Random::Chance(r, Tunable::call(kHostObjectDeclVisibleChance.p())) {
        let any = CodeGen::Variable(cg, js_type::kUnknown);
        if !any.is_null() {
            let policy = AccessPolicy(ctx, &raw mut denies);
            {
                let mut t_3 = rt::room!([*mut Expression; 2]);
                rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                let mut t_4 = rt::room!([*mut Statement; 1]);
                rt::temp!(t_1, __Cr_vector_Statement_ptr_35b77);
                rt::temp!(t_5, __Cr_vector_Statement_ptr_35b77);
                __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_494ed(
                    t_1.p(),
                    initializer_list::<*mut Statement> {
                        __begin_: {
                            t_4 = [CodeGen::Stmt(
                                cg,
                                D8TestCall(
                                    t,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setAccessPolicy".as_ptr(),
                                        __size_: 15,
                                        _of: std::marker::PhantomData,
                                    },
                                    {
                                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                                            t_2.p(),
                                            initializer_list::<*mut Expression> {
                                                __begin_: {
                                                    t_3 = [any as *mut Expression, policy];
                                                    &raw const t_3
                                                }
                                                    as *const *mut Expression,
                                                __size_: 2,
                                            },
                                        );
                                        t_2.live()
                                    },
                                ),
                            )];
                            &raw const t_4
                        } as *const *mut Statement,
                        __size_: 1,
                    },
                );
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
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
                            *t_5.p() = __Cr_vector_Statement_ptr_35b77::new();
                            t_5.live()
                        },
                        std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
                    ) as *mut Statement,
                );
            }
            return;
        }
    }
    // Index into `made`, or -1 for a variable of the program.
    let mut candidates = vector_pair_string_view_i32::new();
    let _candidates = rt::guard(&raw mut candidates);
    let mut i: usize = 0;
    while i < vector_HostObject::size(made) {
        if (*vector_HostObject::op_index(made, i)).access_checked {
            vector_pair_string_view_i32::__Cr_emplace_back_T_T_1091_e37cb(
                &raw mut candidates,
                (*vector_HostObject::op_index(made, i)).name,
                i as i32,
            );
        }
        i = i.wrapping_add(1);
    }
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        if IsAccessCheckedVariable(v) {
            vector_pair_string_view_i32::__Cr_emplace_back_T_T_1091_e37cb(&raw mut candidates, (*v).name, -1);
        }
    }
    if vector_pair_string_view_i32::empty(&raw const candidates) {
        AccessCheckedObject(ctx, cg, out, made);
        vector_pair_string_view_i32::__Cr_emplace_back_T_T_1091_e37cb(
            &raw mut candidates,
            (*vector_HostObject::back(made)).name,
            vector_HostObject::size(made).wrapping_sub(1) as i32,
        );
    }
    let target = *Random::Pick_83::<pair_const_string_view_i32>(r, &raw mut candidates);
    let policy = AccessPolicy(ctx, &raw mut denies);
    {
        let mut t_7 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
            out,
            CodeGen::Stmt(
                cg,
                D8TestCall(
                    t,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"setAccessPolicy".as_ptr(),
                        __size_: 15,
                        _of: std::marker::PhantomData,
                    },
                    {
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_6.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_7 = [Id(t, target.first) as *mut Expression, policy];
                                    &raw const t_7
                                } as *const *mut Expression,
                                __size_: 2,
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
        let own = vector_HostObject::op_index(made, target.second as usize);
        (*own).may_throw = denies;
        object = *own;
    } else {
        // The program can have given it an interceptor that throws.
        object.name = target.first;
        object.access_checked = true;
        object.may_throw = true;
    }
    HostObjectOps(ctx, &raw const object, out);
}

/// Fuzzilli: V8InterceptorObjectGenerator, V8AccessCheckedObjectGenerator and
/// V8SetAccessPolicyGenerator (Profiles/V8CommonProfile.swift:367-412).
/// A program gets either interceptor objects or access-checked objects, not
/// both. With both, every later execution in the same d8 process is slower,
/// until the process respawns.
pub unsafe fn GenHostObjectDecl(
    ctx: *mut GenContext,
    cg: *mut CodeGen,
    out: *mut __Cr_vector_Statement_ptr_35b77,
) -> bool {
    let r = GenContext::rng(ctx);
    let mut has_interceptor = false;
    let mut has_access_checked = false;
    for v in rt::each(
        vector_Variable::begin(&raw mut (*ctx).visible).__i_,
        vector_Variable::end(&raw mut (*ctx).visible).__i_,
    ) {
        has_access_checked = has_access_checked || IsAccessCheckedVariable(v);
        has_interceptor = has_interceptor || IsInterceptorVariable(v);
    }
    if has_access_checked && has_interceptor {
        return false;
    }
    let mut made = vector_HostObject::new();
    let _made = rt::guard(&raw mut made);
    let shapes: i32 =
        1i32.wrapping_add(Random::SmallCount(r, Tunable::AsInt(kHostObjectDeclMaxShapes.p()).wrapping_sub(1), 0.5));
    for _ in 0..shapes {
        match {
            let mut t_2 = rt::room!([f64; 3]);
            rt::temp!(t_1, vector_f64);
            vector_f64::__Cr_ctor_T_494ed(
                t_1.p(),
                initializer_list::<f64> {
                    __begin_: {
                        t_2 = [
                            if has_access_checked { 0.0 } else { Tunable::call(kHostObjectDeclInterceptorWeight.p()) },
                            if has_interceptor { 0.0 } else { Tunable::call(kHostObjectDeclAccessCheckedWeight.p()) },
                            if has_interceptor { 0.0 } else { Tunable::call(kHostObjectDeclSetPolicyWeight.p()) },
                        ];
                        &raw const t_2
                    } as *const f64,
                    __size_: 3,
                },
            );
            Random::Weighted(r, t_1.live())
        } {
            0 => {
                if has_access_checked {
                    // the weights of all shapes are 0
                    return false;
                }
                InterceptorObject(ctx, cg, out, &raw mut made);
                has_interceptor = true;
            }
            1 => {
                AccessCheckedObject(ctx, cg, out, &raw mut made);
                has_access_checked = true;
            }
            _ => {
                SetAccessPolicy(ctx, cg, out, &raw mut made);
                has_access_checked = true;
            }
        }
    }
    true
}

/// Generators for builtin APIs that need more than one typed call: promise
/// combinators and async iteration, and the host objects of d8.test.
pub unsafe fn ApiGenerators(ret: *mut vector_ApiGenerator) {
    vector_ApiGenerator::__Cr_ctor_T_494ed(ret, initializer_list::<ApiGenerator> { __begin_: &[ApiGenerator { name: c"PromiseOps".as_ptr(), description: c"new Promise(executor), Promise.all/allSettled/any/race/withResolvers, then/catch/finally chains, Array.fromAsync, for await".as_ptr(), weight: 2.0, requirements: kRecursive, fn_: Some(GenPromiseOps) }, ApiGenerator { name: c"HostObjectDecl".as_ptr(), description: c"d8.test interceptor and access-checked objects, setAccessPolicy, property operations on them".as_ptr(), weight: 1.0, requirements: kRecursive, fn_: Some(GenHostObjectDecl) }] as *const [ApiGenerator; 2] as *const ApiGenerator, __size_: 2 });
}

/// One generator of api_generators.cc. GeneratorSet::CreateDefault() registers
/// these entries after the generators of generators.cc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ApiGenerator {
    pub name: *const i8,
    pub description: *const i8,
    pub weight: f64,
    pub requirements: u32,
    pub fn_: Option<unsafe fn(*mut GenContext, *mut CodeGen, *mut __Cr_vector_Statement_ptr_35b77) -> bool>,
}
