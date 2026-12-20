// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/minimizer/minimizer.cc, experimental/redline/minimizer/minimizer.h

use crate::experimental::redline::base::time_util::{Stopwatch, monotonic_now_us};
use crate::experimental::redline::base::v8_runtime::SyntaxChecker;
use crate::experimental::redline::copies::lib::algorithm::remove_if_statement;
use crate::experimental::redline::core_::ast_builder::{assign, expr_stmt, num};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrowFunctionExpression, AssignOp, AssignmentExpression, AwaitExpression, BinaryExpression,
    BlockStatement, BreakStatement, CallExpression, ChainExpression, ClassBody, ClassExpression, ConditionalExpression,
    DoWhileStatement, EmptyStatement, Expression, ExpressionStatement, ForInStatement, ForOfStatement, ForStatement,
    FunctionData, FunctionDeclaration, FunctionExpression, Identifier, IfStatement, LabeledStatement,
    LogicalExpression, MemberExpression, NativeCallExpression, NewExpression, Node, NodeKind, ObjectExpression,
    PrivateIdentifier, Program, Property, PropertyDefinition, PropertyKind, ReturnStatement, SequenceExpression,
    SpreadElement, Statement, StaticBlock, Super, SwitchCase, SwitchStatement, TaggedTemplateExpression,
    TemplateLiteral, ThrowStatement, TryStatement, UnaryExpression, UnaryOp, VariableDeclaration, VariableDeclarator,
    VariableKind, WhileStatement, WithStatement, YieldExpression, count_nodes,
};
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
use crate::experimental::redline::fast::printer::{PrintOptions, print};
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::include::v8_maybe::Destroy;
use crate::lib::algorithm::{UnwrapIterImplUsizeVector, sort_with_comp};
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{MapIteratorUsizeVector, MapUsizeVector, ne};
use crate::lib::memory::{ConstructWithOptions, Delete, allocator, default_delete, make_unique_2, unique_ptr};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::tree::__tree_node;
use crate::lib::unordered_set::{
    UnorderedSetIdentifier, UnorderedSetStatementEqualTo, UnorderedSetStatementVector, UnorderedSetUsize,
};
use crate::lib::utility::PairUsizeConstUsize;
use crate::lib::vector::{
    VectorConstructTransaction, VectorReducer, VectorStatement, VectorStatementPtr, VectorUsizeVector, vector,
};
use crate::opaque::ValueTypeUsize;
use crate::src::base::lazy_instance::Construct;
use crate::src::copies::lib::vector::VectorBool;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimizerOptions {
    /// Oracle calls per minimization. Executions are the expensive part, so
    /// this bounds the cost of adding one program to the corpus.
    pub max_tests: i32,
    /// Wall-clock bound per minimization (0 = none).
    pub max_time_ms: usize,
    /// Passes over all reducers (a pass that changes nothing ends early).
    pub max_rounds: i32,
    /// Adaptive budget: a program's test budget is max_tests scaled down so
    /// that about target_time_ms are spent (each probe costs one execution
    /// of a program about as slow as the original), but never below
    /// min_tests. 0 disables the scaling.
    pub target_time_ms: usize,
    pub min_tests: i32,
}

impl MinimizerOptions {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { max_tests: 300, max_time_ms: 30000, max_rounds: 3, target_time_ms: 6000, min_tests: 40 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimizationResult {
    /// oracle calls
    pub tests: i32,
    /// ... that kept the property (reductions kept)
    pub accepted: i32,
    /// candidates the V8 parser refused (not executed)
    pub syntax_rejected: i32,
    pub nodes_before: usize,
    pub nodes_after: usize,
    pub time_us: usize,
    pub budget_exhausted: bool,
}

impl MinimizationResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            tests: 0,
            accepted: 0,
            syntax_rejected: 0,
            nodes_before: 0,
            nodes_after: 0,
            time_us: 0,
            budget_exhausted: false,
        }
    }
}

/// Shared state of one minimization: the tree, the oracle, the budget and
/// the statistics. Reducers edit the tree and call Test(); on a false return
/// they must undo their edit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimizationHelper {
    pub tree: *mut Tree,
    pub oracle: *const function_3<*const string>,
    pub checker: *mut SyntaxChecker,
    pub options: *const MinimizerOptions,
    pub reducer: *mut Reducer,
    pub result: MinimizationResult,
    pub start_us: usize,
}

impl MinimizationHelper {
    #[inline]
    pub unsafe fn tree(this: *mut Self) -> *mut Tree { (*this).tree }

    #[inline]
    pub unsafe fn set_reducer(this: *mut Self, reducer: *mut Reducer) { (*this).reducer = reducer; }

    #[inline]
    pub unsafe fn result(this: *const Self) -> *const MinimizationResult { &raw const (*this).result }

    #[inline]
    pub unsafe fn mutable_result(this: *mut Self) -> *mut MinimizationResult { &raw mut (*this).result }
}

/// One minimization strategy (statement removal, block unwrapping, ...).
/// Reducers are Components: `redline minimize --reducer=NAME` runs one alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reducer {
    pub base: Component,
    pub description: string_view,
}

impl Reducer {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ReducerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Component::destroy(this as *mut Component); }
}

rt::forward!(Reducer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Reducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self, name: *mut string, description: string_view) {
        Component::construct(this as *mut Component, &mut rt::scoped(string::new_move(name)).0);
        (*this).base.vptr = rt::table!(REDUCER_VTABLE);
        (*this).description = description;
    }

    #[inline]
    pub unsafe fn description(this: *const Self) -> string_view { (*this).description }

    /// Applies all reductions this reducer can find, keeping the ones the
    /// oracle accepts. Returns the number of accepted reductions.
    #[inline(always)]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        ((**(this as *const *const ReducerVtable)).reduce)(this, helper)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerVtable {
    pub destroy: unsafe fn(*mut Reducer),
    pub delete: unsafe fn(*mut Reducer),
    pub description: unsafe fn(*const Reducer) -> string_view,
    pub reduce: unsafe fn(*mut Reducer, *mut MinimizationHelper) -> i32,
}

pub static REDUCER_VTABLE: rt::Const<(rt::VTable<ReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ReducerVtable {
        destroy: Reducer::destroy,
        delete: |p0| unsafe {
            Reducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: Reducer::description,
        reduce: |p0, p1| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Minimizer {
    pub options: MinimizerOptions,
    pub reducers: VectorReducer,
}

impl Minimizer {
    #[inline]
    pub unsafe fn reducers(this: *const Self) -> *const VectorReducer { &raw const (*this).reducers }
}

impl rt::Destroy for Minimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Minimizer) { Minimizer::destroy(this) }
}

impl MinimizationHelper {
    // ---------------------------------------------------------------------------
    // MinimizationHelper

    pub unsafe fn construct(
        this: *mut Self,
        tree: *mut Tree,
        oracle: *const function_3<*const string>,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) {
        (*this).tree = tree;
        (*this).oracle = oracle;
        (*this).checker = checker;
        (*this).options = options;
        (*this).reducer = std::ptr::null_mut::<Reducer>();
        (*this).result = MinimizationResult::new();
        (*this).start_us = monotonic_now_us();
    }

    pub unsafe fn budget_exhausted(this: *const Self) -> bool {
        if (*this).result.tests >= (*(*this).options).max_tests {
            return true;
        }
        if (*(*this).options).max_time_ms != 0
            && monotonic_now_us().wrapping_sub((*this).start_us) / 1000 >= (*(*this).options).max_time_ms
        {
            return true;
        }
        false
    }

    /// Prints the tree and asks the oracle whether the property still holds.
    /// Returns false without testing once the budget is exhausted.
    pub unsafe fn test(this: *mut Self) -> bool {
        if Self::budget_exhausted(this) {
            (*this).result.budget_exhausted = true;
            return false;
        }
        rt::object!(string, source = print(Tree::root((*this).tree) as *const Node, &PrintOptions::new()));
        if !(*this).checker.is_null() {
            rt::scoped!(string, message = string::new());
            if !SyntaxChecker::accepts((*this).checker, string::to_string_view(source), &raw mut message) {
                (*this).result.syntax_rejected = (*this).result.syntax_rejected.wrapping_add(1);
                if !(*this).reducer.is_null() {
                    AtomicBaseTrue::<usize>::post_inc(
                        &raw mut (*Component::stats_mut((*this).reducer as *mut Component)).invalid.base,
                        0,
                    );
                }
                return false;
            }
        }
        (*this).result.tests = (*this).result.tests.wrapping_add(1);
        let stopwatch = Stopwatch::new();
        let ok = <function_3<*const string>>::call((*this).oracle, source);
        if !(*this).reducer.is_null() {
            let stats = Component::stats_mut((*this).reducer as *mut Component);
            AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).executed.base, 0);
            AtomicBaseTrue::<usize>::add_assign(
                &raw mut (*stats).time_us.base,
                Stopwatch::elapsed_us(&raw const stopwatch),
            );
            if ok {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).succeeded.base, 0);
            } else {
                AtomicBaseTrue::<usize>::post_inc(&raw mut (*stats).failed.base, 0);
            }
        }
        if ok {
            (*this).result.accepted = (*this).result.accepted.wrapping_add(1);
        }
        ok
    }
}

// ---------------------------------------------------------------------------
// Tree helpers

pub unsafe fn walk(node: *mut Node, f: impl Fn(*mut Node) + Copy) {
    if node.is_null() {
        return;
    }
    f(node);
    for_each_child_slot(node, move |slot: *mut *mut Node| {
        if !(*slot).is_null() {
            walk(*slot, f);
        }
    });
}

pub unsafe fn statement_list_of(node: *mut Node) -> *mut vector<*mut Statement, allocator<*mut Statement>> {
    match (*node).kind {
        NodeKind::Program => &raw mut (*Node::cast_mut::<Program>(node)).body,
        NodeKind::BlockStatement => &raw mut (*Node::cast_mut::<BlockStatement>(node)).body,
        NodeKind::SwitchCase => &raw mut (*Node::cast_mut::<SwitchCase>(node)).consequent,
        NodeKind::StaticBlock => &raw mut (*Node::cast_mut::<StaticBlock>(node)).body,
        _ => std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
    }
}

/// Every statement list reachable from `root`, outermost first.
pub unsafe fn collect_statement_lists(ret: *mut VectorStatementPtr, root: *mut Node) {
    *ret = VectorStatementPtr::new();
    let _lists = rt::guard(ret);
    let visit = move |node: *mut Node| {
        let list = statement_list_of(node);
        if !list.is_null() {
            VectorStatementPtr::push_back_copy(ret, list);
        }
    };
    walk(root, visit);
    core::mem::forget(_lists);
}

/// The statements of a body: the block's statements or the statement itself.
pub unsafe fn body_statements(body: *mut Statement, out: *mut vector<*mut Statement, allocator<*mut Statement>>) {
    if body.is_null() {
        return;
    }
    let block = Node::as_mut::<BlockStatement, { BlockStatement::KIND as u8 }>(body as *mut Node);
    if !block.is_null() {
        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
            out,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::end_mut(out),
            ),
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut (*block).body),
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut (*block).body),
        );
    } else {
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(out, body);
    }
}

pub unsafe fn is_unlabeled_break(s: *const Statement) -> bool {
    let b = Node::as_::<BreakStatement, { BreakStatement::KIND as u8 }>(s as *const Node);
    !b.is_null() && (*b).label.is_null()
}

/// Removes a contiguous range of a list, tests, and restores on failure.
/// Returns whether the removal was kept.
pub unsafe fn try_remove_range<T: Copy>(
    list: *mut vector<*mut T, allocator<*mut T>>,
    begin: usize,
    end: usize,
    helper: *mut MinimizationHelper,
) -> bool
where
    VectorConstructTransaction<*mut T, allocator<*mut T>, vector<*mut T, allocator<*mut T>>>: rt::Destroy,
    __split_buffer<*mut T>: rt::Destroy,
    SplitBufferConstructTransaction<*mut T, allocator<*mut T>, __split_buffer<*mut T>>: rt::Destroy,
    vector<*mut T, allocator<*mut T>>: rt::Destroy,
{
    rt::scoped!(
        vector<*mut T, allocator<*mut T>>,
        removed = vector::<*mut T, allocator<*mut T>>::with_first_first::<__wrap_iter<*mut *mut T>, *mut *mut T>(
            vector::<*mut T, allocator<*mut T>>::begin_mut(list).add(begin as isize),
            vector::<*mut T, allocator<*mut T>>::begin_mut(list).add(end as isize)
        )
    );
    vector::<*mut T, allocator<*mut T>>::erase_wrap_iter(
        list,
        __wrap_iter::<*const *mut T>::from_ptr(
            vector::<*mut T, allocator<*mut T>>::begin_mut(list).add(begin as isize),
        ),
        __wrap_iter::<*const *mut T>::from_ptr(vector::<*mut T, allocator<*mut T>>::begin_mut(list).add(end as isize)),
    );
    if MinimizationHelper::test(helper) {
        return true;
    }
    vector::<*mut T, allocator<*mut T>>::insert_copy_with_last(
        list,
        __wrap_iter::<*const *mut T>::from_ptr(
            vector::<*mut T, allocator<*mut T>>::begin_mut(list).add(begin as isize),
        ),
        vector::<*mut T, allocator<*mut T>>::begin_mut(&raw mut removed),
        vector::<*mut T, allocator<*mut T>>::end_mut(&raw mut removed),
    );
    false
}

/// Delta-debugging style trimming of a list: tries to remove chunks of
/// halving size, from the end of the list (later elements rarely have
/// dependants). Never shrinks the list below `min_size`.
pub unsafe fn trim_list<T: Copy>(
    list: *mut vector<*mut T, allocator<*mut T>>,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32
where
    VectorConstructTransaction<*mut T, allocator<*mut T>, vector<*mut T, allocator<*mut T>>>: rt::Destroy,
    __split_buffer<*mut T>: rt::Destroy,
    SplitBufferConstructTransaction<*mut T, allocator<*mut T>, __split_buffer<*mut T>>: rt::Destroy,
    vector<*mut T, allocator<*mut T>>: rt::Destroy,
{
    let mut accepted: i32 = 0;
    if vector::<*mut T, allocator<*mut T>>::size(list) <= min_size {
        return 0;
    }
    let mut chunk = (vector::<*mut T, allocator<*mut T>>::size(list) / 2).max(1);
    while !MinimizationHelper::budget_exhausted(helper) {
        let mut end = vector::<*mut T, allocator<*mut T>>::size(list);
        while end > 0
            && vector::<*mut T, allocator<*mut T>>::size(list) > min_size
            && !MinimizationHelper::budget_exhausted(helper)
        {
            let mut begin: usize = if end > chunk { end.wrapping_sub(chunk) } else { 0 };
            // Respect the minimum size.
            if vector::<*mut T, allocator<*mut T>>::size(list).wrapping_sub(end.wrapping_sub(begin)) < min_size {
                begin = end.wrapping_sub(vector::<*mut T, allocator<*mut T>>::size(list).wrapping_sub(min_size));
            }
            if begin >= end {
                break;
            }
            if try_remove_range::<T>(list, begin, end, helper) {
                accepted = accepted.wrapping_add(1);
            }
            end = begin;
        }
        if chunk == 1 {
            break;
        }
        chunk = (chunk / 2).max(1);
    }
    accepted
}

/// Removes trailing elements one at a time until the oracle objects.
pub unsafe fn trim_trailing(
    list: *mut vector<*mut Expression, allocator<*mut Expression>>,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32 {
    let mut accepted: i32 = 0;
    while vector::<*mut Expression, allocator<*mut Expression>>::size(list) > min_size
        && !MinimizationHelper::budget_exhausted(helper)
    {
        let last = *vector::<*mut Expression, allocator<*mut Expression>>::back_mut(list);
        vector::<*mut Expression, allocator<*mut Expression>>::pop_back(list);
        if MinimizationHelper::test(helper) {
            accepted = accepted.wrapping_add(1);
        } else {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_copy(list, last);
            break;
        }
    }
    accepted
}

pub unsafe fn remove_empty_statements(root: *mut Node) {
    {
        rt::object!(VectorStatementPtr, range = collect_statement_lists(root));
        for list in rt::values(VectorStatementPtr::begin_mut(range).__i, VectorStatementPtr::end_mut(range).__i) {
            vector::<*mut Statement, allocator<*mut Statement>>::erase_wrap_iter(
                list,
                __wrap_iter::<*const *mut Statement>::from_ptr(remove_if_statement(
                    vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(list),
                    vector::<*mut Statement, allocator<*mut Statement>>::end_mut(list),
                    |s: *mut Statement| (*s).base.is::<{ EmptyStatement::KIND as u8 }>(),
                )),
                __wrap_iter::<*const *mut Statement>::from_ptr(
                    vector::<*mut Statement, allocator<*mut Statement>>::end_mut(list),
                ),
            );
        }
    }
}

// ---------------------------------------------------------------------------
// Reducers

/// Keeps the shortest prefix of the top-level statements that still passes
/// the oracle: what comes after the point where the preserved property is
/// reached goes away in about log2(N) tests (binary search on the prefix
/// length). Works with any oracle. Runs before `statements`, which then
/// works on the shorter program.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Truncator {
    pub base: Reducer,
}

impl Truncator {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TruncatorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }
}

rt::forward!(Truncator as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Truncator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Reducer::construct(
            this as *mut Reducer,
            &mut rt::scoped(string::with_s(c"truncate".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"keep the shortest prefix of the top-level statements"),
        );
        (*this).base.base.vptr = rt::table!(TRUNCATOR_VTABLE);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let body = statement_list_of(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || vector::<*mut Statement, allocator<*mut Statement>>::size(body) < 2 {
            return 0;
        }
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            all = vector::<*mut Statement, allocator<*mut Statement>>::new_copy(body)
        );
        // Invariant: the prefix of length `good` passes (the whole program
        // does), prefixes shorter than `lo` were tested and failed.
        let mut lo: usize = 0;
        let mut good = vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const all);
        while lo < good && !MinimizationHelper::budget_exhausted(helper) {
            let mid = lo.wrapping_add(good.wrapping_sub(lo) / 2);
            vector::<*mut Statement, allocator<*mut Statement>>::assign_first::<
                __wrap_iter<*const *mut Statement>,
                *const *mut Statement,
                *const *mut Statement,
            >(
                body,
                vector::<*mut Statement, allocator<*mut Statement>>::begin(&raw const all),
                vector::<*mut Statement, allocator<*mut Statement>>::begin(&raw const all).add(mid as isize),
            );
            if MinimizationHelper::test(helper) {
                good = mid;
            } else {
                lo = mid.wrapping_add(1);
            }
        }
        vector::<*mut Statement, allocator<*mut Statement>>::assign_first::<
            __wrap_iter<*const *mut Statement>,
            *const *mut Statement,
            *const *mut Statement,
        >(
            body,
            vector::<*mut Statement, allocator<*mut Statement>>::begin(&raw const all),
            vector::<*mut Statement, allocator<*mut Statement>>::begin(&raw const all).add(good as isize),
        );
        if good < vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const all) { 1 } else { 0 }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TruncatorVtable {
    pub destroy: unsafe fn(*mut Truncator),
    pub delete: unsafe fn(*mut Truncator),
    pub description: unsafe fn(*const Truncator) -> string_view,
    pub reduce: unsafe fn(*mut Truncator, *mut MinimizationHelper) -> i32,
}

pub static TRUNCATOR_VTABLE: rt::Const<(rt::VTable<TruncatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TruncatorVtable {
        destroy: Truncator::destroy,
        delete: |p0| unsafe {
            Truncator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        reduce: Truncator::reduce,
    },
},));

rt::forward!(Truncator as Construct: construct(this: *mut Self) = Self::construct);

/// Removes the parts of the program that the rest does not use: the
/// top-level statements form a graph in which two statements are connected
/// when one references a binding the other declares (scope analysis
/// resolves every identifier). Each connected part that does not contain
/// every statement is removed with one test. Side effects through globals,
/// prototypes or getters can connect statements that share no binding, so
/// the graph only proposes the cut; the oracle decides.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer {
    pub base: Reducer,
}

impl DataflowReducer {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const DataflowReducerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }
}

rt::forward!(DataflowReducer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl DataflowReducer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Reducer::construct(
            this as *mut Reducer,
            &mut rt::scoped(string::with_s(c"dataflow".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"remove top-level statements the rest of the program does not use"),
        );
        (*this).base.base.vptr = rt::table!(DATAFLOW_REDUCER_VTABLE);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let body = statement_list_of(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || vector::<*mut Statement, allocator<*mut Statement>>::size(body) < 2 {
            return 0;
        }
        let mut parts = rt::room!(VectorUsizeVector);
        Self::parts(&raw mut parts, MinimizationHelper::tree(helper), body);
        let _parts = rt::guard(&raw mut parts);
        if VectorUsizeVector::size(&raw const parts) < 2 {
            return 0;
        }
        // Later parts first: later statements rarely have dependants.
        sort_with_comp::<
            __wrap_iter<*mut vector<usize, allocator<usize>>>,
            DataflowReducerReduceClosure,
            *mut vector<usize, allocator<usize>>,
            (),
            UnwrapIterImplUsizeVector,
        >(
            VectorUsizeVector::begin_mut(&raw mut parts),
            VectorUsizeVector::end_mut(&raw mut parts),
            DataflowReducerReduceClosure { _empty: 0 },
        );
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            all = vector::<*mut Statement, allocator<*mut Statement>>::new_copy(body)
        );
        rt::object!(
            removed = VectorBool::construct_with_x(
                vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const all),
                &false
            )
        );
        let mut accepted: i32 = 0;
        for part in
            rt::each(VectorUsizeVector::begin_mut(&raw mut parts).__i, VectorUsizeVector::end_mut(&raw mut parts).__i)
        {
            if MinimizationHelper::budget_exhausted(helper) {
                break;
            }
            for index in rt::values(
                vector::<usize, allocator<usize>>::begin(part).__i,
                vector::<usize, allocator<usize>>::end(part).__i,
            ) {
                __bit_reference::<VectorBool>::assign(&mut VectorBool::index_mut(removed, index), true);
            }
            Self::assign(&raw const all, removed, body);
            if vector::<*mut Statement, allocator<*mut Statement>>::empty(body) {
                for index in rt::values(
                    vector::<usize, allocator<usize>>::begin(part).__i,
                    vector::<usize, allocator<usize>>::end(part).__i,
                ) {
                    __bit_reference::<VectorBool>::assign(&mut VectorBool::index_mut(removed, index), false);
                }
                continue;
            }
            if MinimizationHelper::test(helper) {
                accepted = accepted.wrapping_add(1);
                continue;
            }
            for index in rt::values(
                vector::<usize, allocator<usize>>::begin(part).__i,
                vector::<usize, allocator<usize>>::end(part).__i,
            ) {
                __bit_reference::<VectorBool>::assign(&mut VectorBool::index_mut(removed, index), false);
            }
        }
        Self::assign(&raw const all, removed, body);
        accepted
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducerReduceClosure {
    pub _empty: u8,
}

impl DataflowReducerReduceClosure {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        a: *const vector<usize, allocator<usize>>,
        b: *const vector<usize, allocator<usize>>,
    ) -> bool {
        *vector::<usize, allocator<usize>>::back(a) > *vector::<usize, allocator<usize>>::back(b)
    }
}

impl DataflowReducer {
    #[inline]
    pub unsafe fn assign(
        all: *const vector<*mut Statement, allocator<*mut Statement>>,
        removed: *const VectorBool,
        body: *mut vector<*mut Statement, allocator<*mut Statement>>,
    ) {
        vector::<*mut Statement, allocator<*mut Statement>>::clear(body);
        let mut i: usize = 0;
        while i < vector::<*mut Statement, allocator<*mut Statement>>::size(all) {
            if !VectorBool::index(removed, i) {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(
                    body,
                    *vector::<*mut Statement, allocator<*mut Statement>>::index(all, i),
                );
            }
            i += 1;
        }
    }

    /// The connected parts of the def-use graph of the top-level statements,
    /// each as a sorted list of statement indices.
    #[inline]
    pub unsafe fn parts(
        ret: *mut VectorUsizeVector,
        tree: *mut Tree,
        body: *const vector<*mut Statement, allocator<*mut Statement>>,
    ) {
        // Which top-level statement each node belongs to.
        let none: usize = usize::MAX;
        rt::scoped!(vector<usize, allocator<usize>>, owner = vector::<usize, allocator<usize>>::with_n_and_x(Tree::id_limit(tree) as usize, &raw const none));
        let mut i: usize = 0;
        while i < vector::<*mut Statement, allocator<*mut Statement>>::size(body) {
            {
                let mark = {
                    let owner = &raw mut owner;
                    let i = &raw const i;
                    move |node: *mut Node| {
                        if ((*node).id as usize) < vector::<usize, allocator<usize>>::size(owner) {
                            *vector::<usize, allocator<usize>>::index_mut(owner, (*node).id as usize) = *i;
                        }
                    }
                };
                walk(*vector::<*mut Statement, allocator<*mut Statement>>::index(body, i) as *mut Node, mark);
            }
            i = i.wrapping_add(1);
        }
        rt::scoped!(vector<usize, allocator<usize>>, parent = vector::<usize, allocator<usize>>::with_n(vector::<*mut Statement, allocator<*mut Statement>>::size(body)));
        let mut i: usize = 0;
        while i < vector::<usize, allocator<usize>>::size(&raw const parent) {
            *vector::<usize, allocator<usize>>::index_mut(&raw mut parent, i) = i;
            i += 1;
        }
        let find = {
            let parent = &raw mut parent;
            move |mut x: usize| -> usize {
                while *vector::<usize, allocator<usize>>::index_mut(parent, x) != x {
                    *vector::<usize, allocator<usize>>::index_mut(parent, x) =
                        *vector::<usize, allocator<usize>>::index_mut(
                            parent,
                            *vector::<usize, allocator<usize>>::index_mut(parent, x),
                        );
                    x = *vector::<usize, allocator<usize>>::index_mut(parent, x);
                }
                x
            }
        };
        rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, scopes = ScopeAnalysis::analyze(tree));
        let owner = &raw mut owner;
        let owner_of = move |node: *const Node| {
            if !node.is_null() && ((*node).id as usize) < vector::<usize, allocator<usize>>::size(owner) {
                *vector::<usize, allocator<usize>>::index_mut(owner, (*node).id as usize)
            } else {
                none
            }
        };
        let range = ScopeAnalysis::bindings(scopes.arrow());
        let mut begin = vector::<*mut Binding, allocator<*mut Binding>>::begin(range);
        let end = vector::<*mut Binding, allocator<*mut Binding>>::end(range);
        while !eq_wrap_iter_wrap_iter::<*mut Binding>(begin, end) {
            'next: {
                let binding = *begin.deref() as *const Binding;
                let declared: usize = owner_of(&raw const (*(*binding).identifier).base.base);
                if declared == none {
                    break 'next;
                }
                let mut begin_2 =
                    vector::<*mut Identifier, allocator<*mut Identifier>>::begin(&raw const (*binding).references);
                let end_2 =
                    vector::<*mut Identifier, allocator<*mut Identifier>>::end(&raw const (*binding).references);
                while !eq_wrap_iter_wrap_iter::<*mut Identifier>(begin_2, end_2) {
                    let reference = *begin_2.deref() as *const Identifier;
                    let used: usize = owner_of(&raw const (*reference).base.base);
                    if used != none && used != declared {
                        *vector::<usize, allocator<usize>>::index_mut(&raw mut parent, find(used)) = find(declared);
                    }
                    __wrap_iter::<*const *mut Identifier>::inc(&raw mut begin_2);
                }
            }
            __wrap_iter::<*const *mut Binding>::inc(&raw mut begin);
        }
        rt::object!(by_root = MapUsizeVector::construct());
        let mut i: usize = 0;
        while i < vector::<*mut Statement, allocator<*mut Statement>>::size(body) {
            vector::<usize, allocator<usize>>::push_back_copy_usize_2(
                MapUsizeVector::index_usize(by_root, &mut find(i)),
                i,
            );
            i = i.wrapping_add(1);
        }
        *ret = VectorUsizeVector::new();
        let _parts = rt::guard(ret);
        VectorUsizeVector::reserve(ret, MapUsizeVector::size(by_root));
        let mut begin_2 = MapUsizeVector::begin_mut(by_root);
        let end_2 = MapUsizeVector::end_mut(by_root);
        while ne::<usize, vector<usize, allocator<usize>>, __tree_node<ValueTypeUsize, PairUsizeConstUsize>>(
            begin_2, end_2,
        ) {
            let parts = MapIteratorUsizeVector::deref(&raw const begin_2);
            let part = &raw mut (*parts).second;
            VectorUsizeVector::push_back(ret, part);
            MapIteratorUsizeVector::inc(&raw mut begin_2);
        }
        core::mem::forget(_parts);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducerVtable {
    pub destroy: unsafe fn(*mut DataflowReducer),
    pub delete: unsafe fn(*mut DataflowReducer),
    pub description: unsafe fn(*const DataflowReducer) -> string_view,
    pub reduce: unsafe fn(*mut DataflowReducer, *mut MinimizationHelper) -> i32,
}

pub static DATAFLOW_REDUCER_VTABLE: rt::Const<(rt::VTable<DataflowReducerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DataflowReducerVtable {
        destroy: DataflowReducer::destroy,
        delete: |p0| unsafe {
            DataflowReducer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        reduce: DataflowReducer::reduce,
    },
},));

rt::forward!(DataflowReducer as Construct: construct(this: *mut Self) = Self::construct);

/// Removes statements: chunks first, then single statements, outermost
/// lists first. The workhorse; most of the size reduction comes from here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementRemover {
    pub base: Reducer,
}

impl StatementRemover {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StatementRemoverVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }
}

rt::forward!(StatementRemover as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StatementRemover {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Reducer::construct(
            this as *mut Reducer,
            &mut rt::scoped(string::with_s(c"statements".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"remove statements (chunks, then one by one)"),
        );
        (*this).base.base.vptr = rt::table!(STATEMENT_REMOVER_VTABLE);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted = Self::prune_unreferenced_declarations(helper);
        rt::scoped!(UnorderedSetStatementVector, done = UnorderedSetStatementVector::new());
        while !MinimizationHelper::budget_exhausted(helper) {
            let mut list: *mut vector<*mut Statement, allocator<*mut Statement>> =
                std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>();
            {
                rt::object!(
                    VectorStatementPtr,
                    range = collect_statement_lists(Tree::root(MinimizationHelper::tree(helper)) as *mut Node)
                );
                for candidate in
                    rt::values(VectorStatementPtr::begin_mut(range).__i, VectorStatementPtr::end_mut(range).__i)
                {
                    if UnorderedSetStatementVector::count(&raw const done, &raw const candidate) == 0 {
                        list = candidate;
                        break;
                    }
                }
            }
            if list.is_null() {
                break;
            }
            UnorderedSetStatementVector::insert_copy(&raw mut done, &raw const list);
            accepted = accepted.wrapping_add(trim_list::<Statement>(list, 0, helper));
        }
        accepted
    }

    /// Removes top-level VariableDeclaration statements whose bindings have
    /// zero references in one probe before trim_list runs.
    #[inline]
    pub unsafe fn prune_unreferenced_declarations(helper: *mut MinimizationHelper) -> i32 {
        if MinimizationHelper::budget_exhausted(helper) {
            return 0;
        }
        let body = statement_list_of(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || vector::<*mut Statement, allocator<*mut Statement>>::size(body) < 2 {
            return 0;
        }
        rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, scopes = ScopeAnalysis::analyze(MinimizationHelper::tree(helper)));
        rt::scoped!(UnorderedSetIdentifier, unreferenced = UnorderedSetIdentifier::new());
        let range = ScopeAnalysis::bindings(scopes.arrow());
        let mut begin = vector::<*mut Binding, allocator<*mut Binding>>::begin(range);
        let end = vector::<*mut Binding, allocator<*mut Binding>>::end(range);
        while !eq_wrap_iter_wrap_iter::<*mut Binding>(begin, end) {
            let binding = *begin.deref() as *const Binding;
            if vector::<*mut Identifier, allocator<*mut Identifier>>::empty(&raw const (*binding).references)
                && !(*binding).identifier.is_null()
            {
                UnorderedSetIdentifier::insert_copy(
                    &raw mut unreferenced,
                    &raw const (*binding).identifier as *const *const Identifier,
                );
            }
            __wrap_iter::<*const *mut Binding>::inc(&raw mut begin);
        }
        if UnorderedSetIdentifier::empty(&raw const unreferenced) {
            return 0;
        }
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            kept = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        vector::<*mut Statement, allocator<*mut Statement>>::reserve(
            &raw mut kept,
            vector::<*mut Statement, allocator<*mut Statement>>::size(body),
        );
        let mut removed_count: usize = 0;
        for stmt in rt::values(
            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(body).__i,
            vector::<*mut Statement, allocator<*mut Statement>>::end_mut(body).__i,
        ) {
            let decl = Node::as_mut::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(stmt as *mut Node)
                as *const VariableDeclaration;
            let mut all_unreferenced = !decl.is_null()
                && !vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::empty(
                    &raw const (*decl).declarations,
                );
            if all_unreferenced {
                let mut begin_2 = vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::begin(
                    &raw const (*decl).declarations,
                );
                let end_2 = vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::end(
                    &raw const (*decl).declarations,
                );
                while !eq_wrap_iter_wrap_iter::<*mut VariableDeclarator>(begin_2, end_2) {
                    let d = *begin_2.deref() as *const VariableDeclarator;
                    let id = if !(*d).target.is_null() {
                        Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*d).target as *mut Node)
                    } else {
                        std::ptr::null_mut::<Identifier>()
                    } as *const Identifier;
                    if id.is_null() || UnorderedSetIdentifier::count(&raw const unreferenced, &raw const id) == 0 {
                        all_unreferenced = false;
                        break;
                    }
                    __wrap_iter::<*const *mut VariableDeclarator>::inc(&raw mut begin_2);
                }
            }
            if all_unreferenced {
                removed_count = removed_count.wrapping_add(1);
            } else {
                vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(&raw mut kept, stmt);
            }
        }
        if removed_count < 2 || vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const kept) {
            return 0;
        }
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            saved = vector::<*mut Statement, allocator<*mut Statement>>::new_move(body)
        );
        vector::<*mut Statement, allocator<*mut Statement>>::assign_move(body, &raw mut kept);
        if MinimizationHelper::test(helper) {
            return 1;
        }
        vector::<*mut Statement, allocator<*mut Statement>>::assign_move(body, &raw mut saved);
        0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementRemoverVtable {
    pub destroy: unsafe fn(*mut StatementRemover),
    pub delete: unsafe fn(*mut StatementRemover),
    pub description: unsafe fn(*const StatementRemover) -> string_view,
    pub reduce: unsafe fn(*mut StatementRemover, *mut MinimizationHelper) -> i32,
}

pub static STATEMENT_REMOVER_VTABLE: rt::Const<(rt::VTable<StatementRemoverVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatementRemoverVtable {
        destroy: StatementRemover::destroy,
        delete: |p0| unsafe {
            StatementRemover::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        reduce: StatementRemover::reduce,
    },
},));

rt::forward!(StatementRemover as Construct: construct(this: *mut Self) = Self::construct);

/// Replaces a compound statement by (parts of) its body: `if (c) { S }` by
/// `S`, a loop by its body, `try { S } catch {}` by `S`, an IIFE by its
/// statements, and so on. Exposes nested statements to StatementRemover.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unwrapper {
    pub base: Reducer,
}

impl Unwrapper {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const UnwrapperVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }
}

rt::forward!(Unwrapper as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl Unwrapper {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Reducer::construct(
            this as *mut Reducer,
            &mut rt::scoped(string::with_s(c"unwrap".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"replace blocks, ifs, loops, try, IIFEs by their bodies"),
        );
        (*this).base.base.vptr = rt::table!(UNWRAPPER_VTABLE);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted: i32 = 0;
        rt::scoped!(UnorderedSetStatementEqualTo, failed = UnorderedSetStatementEqualTo::new());
        let mut progress = true;
        while progress && !MinimizationHelper::budget_exhausted(helper) {
            progress = false;
            'restart: {
                {
                    rt::object!(
                        VectorStatementPtr,
                        range = collect_statement_lists(Tree::root(MinimizationHelper::tree(helper)) as *mut Node)
                    );
                    for list in
                        rt::values(VectorStatementPtr::begin_mut(range).__i, VectorStatementPtr::end_mut(range).__i)
                    {
                        let mut i: usize = 0;
                        while i < vector::<*mut Statement, allocator<*mut Statement>>::size(list)
                            && !MinimizationHelper::budget_exhausted(helper)
                        {
                            'next: {
                                let statement =
                                    *vector::<*mut Statement, allocator<*mut Statement>>::index_mut(list, i);
                                if UnorderedSetStatementEqualTo::count(&raw const failed, &raw const statement) != 0 {
                                    break 'next;
                                }
                                rt::scoped!(VectorStatement, alternatives = VectorStatement::new());
                                Self::alternatives(MinimizationHelper::tree(helper), statement, &raw mut alternatives);
                                if VectorStatement::empty(&raw const alternatives) {
                                    break 'next;
                                }
                                let mut kept = false;
                                for replacement in rt::each(
                                    VectorStatement::begin_mut(&raw mut alternatives).__i,
                                    VectorStatement::end_mut(&raw mut alternatives).__i,
                                ) {
                                    vector::<*mut Statement, allocator<*mut Statement>>::erase_ptr(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::from_ptr(
                                            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(list)
                                                .add(i as isize),
                                        ),
                                    );
                                    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last_wrap_iter_ptr(list, __wrap_iter::<*const *mut Statement>::from_ptr(vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(list).add(i as isize)), vector::<*mut Statement, allocator<*mut Statement>>::begin(replacement), vector::<*mut Statement, allocator<*mut Statement>>::end(replacement));
                                    if MinimizationHelper::test(helper) {
                                        kept = true;
                                        break;
                                    }
                                    vector::<*mut Statement, allocator<*mut Statement>>::erase_wrap_iter(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::from_ptr(
                                            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(list)
                                                .add(i as isize),
                                        ),
                                        __wrap_iter::<*const *mut Statement>::from_ptr(
                                            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(list).add(
                                                i.wrapping_add(
                                                    vector::<*mut Statement, allocator<*mut Statement>>::size(
                                                        replacement,
                                                    ),
                                                ) as isize,
                                            ),
                                        ),
                                    );
                                    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::from_ptr(
                                            vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(list)
                                                .add(i as isize),
                                        ),
                                        &raw const statement,
                                    );
                                }
                                if kept {
                                    accepted = accepted.wrapping_add(1);
                                    progress = true;
                                    // The list and the nested lists changed: start over.
                                    break 'restart;
                                }
                                UnorderedSetStatementEqualTo::insert_copy(&raw mut failed, &raw const statement);
                            }
                            i = i.wrapping_add(1);
                        }
                    }
                }
            }
        }
        accepted
    }

    #[inline]
    pub unsafe fn alternatives(tree: *mut Tree, statement: *mut Statement, out: *mut VectorStatement) {
        match (*statement).base.kind {
            NodeKind::BlockStatement => {
                VectorStatement::push_back_copy_vector(
                    out,
                    &raw const (*Node::cast_mut::<BlockStatement>(statement as *mut Node)).body,
                );
            }
            NodeKind::IfStatement => {
                let n = Node::cast_mut::<IfStatement>(statement as *mut Node);
                VectorStatement::emplace_back_2(out);
                body_statements((*n).consequent, VectorStatement::back_mut(out));
                if !(*n).alternate.is_null() {
                    VectorStatement::emplace_back_2(out);
                    body_statements((*n).alternate, VectorStatement::back_mut(out));
                }
            }
            NodeKind::WhileStatement => {
                VectorStatement::emplace_back_2(out);
                body_statements(
                    (*Node::cast_mut::<WhileStatement>(statement as *mut Node)).body,
                    VectorStatement::back_mut(out),
                );
            }
            NodeKind::DoWhileStatement => {
                VectorStatement::emplace_back_2(out);
                body_statements(
                    (*Node::cast_mut::<DoWhileStatement>(statement as *mut Node)).body,
                    VectorStatement::back_mut(out),
                );
            }
            NodeKind::ForStatement => {
                let n = Node::cast_mut::<ForStatement>(statement as *mut Node);
                VectorStatement::emplace_back_2(out);
                if !(*n).init.is_null() {
                    if (*(*n).init).is_statement() {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                            VectorStatement::back_mut(out),
                            (*n).init as *mut Statement,
                        );
                    } else if (*(*n).init).is_expression() {
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                            VectorStatement::back_mut(out),
                            expr_stmt(tree, (*n).init as *mut Expression) as *mut Statement,
                        );
                    }
                }
                body_statements((*n).body, VectorStatement::back_mut(out));
            }
            NodeKind::ForInStatement | NodeKind::ForOfStatement => {
                let fi = Node::as_mut::<ForInStatement, { ForInStatement::KIND as u8 }>(statement as *mut Node);
                let left: *mut Node;
                let right: *mut Expression;
                let body: *mut Statement;
                if !fi.is_null() {
                    left = (*fi).left;
                    right = (*fi).right;
                    body = (*fi).body;
                } else {
                    let fo = Node::cast_mut::<ForOfStatement>(statement as *mut Node);
                    left = (*fo).left;
                    right = (*fo).right;
                    body = (*fo).body;
                }
                VectorStatement::emplace_back_2(out);
                // Keep the data flow: bind the loop variable to the iterated value.
                let decl = Node::as_mut::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(left);
                if !decl.is_null() {
                    if vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::size(
                        &raw const (*decl).declarations,
                    ) == 1
                        && (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
                            &raw mut (*decl).declarations,
                            0,
                        ))
                        .init
                        .is_null()
                    {
                        let bound = Tree::make_2::<VariableDeclaration>(tree, -1, -1);
                        (*bound).declaration_kind = if matches!((*decl).declaration_kind, VariableKind::Const) {
                            VariableKind::Let
                        } else {
                            (*decl).declaration_kind
                        };
                        let declarator = Tree::make::<VariableDeclarator>(tree, -1, -1);
                        (*declarator).target =
                            (**vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index_mut(
                                &raw mut (*decl).declarations,
                                0,
                            ))
                            .target;
                        (*declarator).init = right;
                        vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::push_back_copy(
                            &raw mut (*bound).declarations,
                            declarator,
                        );
                        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                            VectorStatement::back_mut(out),
                            bound as *mut Statement,
                        );
                    }
                } else if (*left).is_expression() {
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move(
                        VectorStatement::back_mut(out),
                        expr_stmt(
                            tree,
                            assign(tree, left as *mut Expression, right, AssignOp::Assign) as *mut Expression,
                        ) as *mut Statement,
                    );
                }
                body_statements(body, VectorStatement::back_mut(out));
            }
            NodeKind::TryStatement => {
                let n = Node::cast_mut::<TryStatement>(statement as *mut Node);
                VectorStatement::emplace_back_statement(out, &raw mut (*(*n).block).body);
                if !(*n).finalizer.is_null() {
                    vector::<*mut Statement, allocator<*mut Statement>>::insert_copy_with_last(
                        VectorStatement::back_mut(out),
                        __wrap_iter::<*const *mut Statement>::from_ptr(vector::<
                            *mut Statement,
                            allocator<*mut Statement>,
                        >::end_mut(
                            VectorStatement::back_mut(out)
                        )),
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut (*(*n).finalizer).body),
                        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut (*(*n).finalizer).body),
                    );
                }
                if !(*n).handler.is_null()
                    && !vector::<*mut Statement, allocator<*mut Statement>>::empty(
                        &raw const (*(*(*n).handler).body).body,
                    )
                {
                    VectorStatement::emplace_back_statement(out, &raw mut (*(*(*n).handler).body).body);
                }
            }
            NodeKind::LabeledStatement => {
                VectorStatement::emplace_back_2(out);
                body_statements(
                    (*Node::cast_mut::<LabeledStatement>(statement as *mut Node)).body,
                    VectorStatement::back_mut(out),
                );
            }
            NodeKind::WithStatement => {
                VectorStatement::emplace_back_2(out);
                body_statements(
                    (*Node::cast_mut::<WithStatement>(statement as *mut Node)).body,
                    VectorStatement::back_mut(out),
                );
            }
            NodeKind::SwitchStatement => {
                let n = Node::cast_mut::<SwitchStatement>(statement as *mut Node);
                VectorStatement::emplace_back_2(out);
                for c in rt::values(
                    vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::begin_mut(&raw mut (*n).cases).__i,
                    vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::end_mut(&raw mut (*n).cases).__i,
                ) {
                    for s in rt::values(
                        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut (*c).consequent).__i,
                        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut (*c).consequent).__i,
                    ) {
                        if !is_unlabeled_break(s) {
                            vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy(
                                VectorStatement::back_mut(out),
                                s,
                            );
                        }
                    }
                }
            }
            NodeKind::ExpressionStatement => {
                // IIFE: (function () { S })() or (() => { S })().
                let expression = (*Node::cast_mut::<ExpressionStatement>(statement as *mut Node)).expression;
                let call = Node::as_mut::<CallExpression, { CallExpression::KIND as u8 }>(expression as *mut Node);
                if call.is_null()
                    || !vector::<*mut Expression, allocator<*mut Expression>>::empty(&raw const (*call).arguments)
                {
                    return;
                }
                let mut fn_: *mut FunctionData = std::ptr::null_mut::<FunctionData>();
                let f =
                    Node::as_mut::<FunctionExpression, { FunctionExpression::KIND as u8 }>((*call).callee as *mut Node);
                if !f.is_null() {
                    fn_ = if f.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        rt::base_after::<Expression, _, _>(f)
                    };
                }
                let a = Node::as_mut::<ArrowFunctionExpression, { ArrowFunctionExpression::KIND as u8 }>(
                    (*call).callee as *mut Node,
                );
                if !a.is_null() {
                    fn_ = if a.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        rt::base_after::<Expression, _, _>(a)
                    };
                }
                if fn_.is_null()
                    || (*fn_).body.is_null()
                    || !vector::<*mut Expression, allocator<*mut Expression>>::empty(&raw const (*fn_).params)
                {
                    return;
                }
                VectorStatement::emplace_back_statement(out, &raw mut (*(*fn_).body).body);
            }
            _ => {}
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwrapperVtable {
    pub destroy: unsafe fn(*mut Unwrapper),
    pub delete: unsafe fn(*mut Unwrapper),
    pub description: unsafe fn(*const Unwrapper) -> string_view,
    pub reduce: unsafe fn(*mut Unwrapper, *mut MinimizationHelper) -> i32,
}

pub static UNWRAPPER_VTABLE: rt::Const<(rt::VTable<UnwrapperVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnwrapperVtable {
        destroy: Unwrapper::destroy,
        delete: |p0| unsafe {
            Unwrapper::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        reduce: Unwrapper::reduce,
    },
},));

rt::forward!(Unwrapper as Construct: construct(this: *mut Self) = Self::construct);

/// Shortens lists that are not statement lists: call arguments, array
/// elements, object properties, class members, declarators, parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTrimmer {
    pub base: Reducer,
}

impl ListTrimmer {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ListTrimmerVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }
}

rt::forward!(ListTrimmer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl ListTrimmer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Reducer::construct(
            this as *mut Reducer,
            &mut rt::scoped(string::with_s(c"lists".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"drop call arguments, array elements, properties, parameters"),
        );
        (*this).base.base.vptr = rt::table!(LIST_TRIMMER_VTABLE);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted: i32 = 0;
        let visit = {
            let accepted = &raw mut accepted;
            move |node: *mut Node| {
                if MinimizationHelper::budget_exhausted(helper) {
                    return;
                }
                match (*node).kind {
                    NodeKind::CallExpression => {
                        let v = trim_list::<Expression>(
                            &raw mut (*Node::cast_mut::<CallExpression>(node)).arguments,
                            0,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::NewExpression => {
                        let v = trim_list::<Expression>(
                            &raw mut (*Node::cast_mut::<NewExpression>(node)).arguments,
                            0,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::ArrayExpression => {
                        let v = trim_list::<Expression>(
                            &raw mut (*Node::cast_mut::<ArrayExpression>(node)).elements,
                            0,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::ObjectExpression => {
                        let v = trim_list::<Node>(
                            &raw mut (*Node::cast_mut::<ObjectExpression>(node)).properties,
                            0,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::ClassBody => {
                        let v = trim_list::<Node>(&raw mut (*Node::cast_mut::<ClassBody>(node)).members, 0, helper);
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::VariableDeclaration => {
                        let v = trim_list::<VariableDeclarator>(
                            &raw mut (*Node::cast_mut::<VariableDeclaration>(node)).declarations,
                            1,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::SequenceExpression => {
                        let v = trim_list::<Expression>(
                            &raw mut (*Node::cast_mut::<SequenceExpression>(node)).expressions,
                            1,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::SwitchStatement => {
                        let v = trim_list::<SwitchCase>(
                            &raw mut (*Node::cast_mut::<SwitchStatement>(node)).cases,
                            0,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::FunctionDeclaration => {
                        let v = trim_trailing(
                            &raw mut (*rt::base_after::<Statement, _, FunctionData>(Node::cast_mut::<
                                FunctionDeclaration,
                            >(
                                node
                            )))
                            .params,
                            0,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::FunctionExpression => {
                        let v = trim_trailing(
                            &raw mut (*rt::base_after::<Expression, _, FunctionData>(Node::cast_mut::<
                                FunctionExpression,
                            >(
                                node
                            )))
                            .params,
                            0,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    NodeKind::ArrowFunctionExpression => {
                        let v = trim_trailing(
                            &raw mut (*rt::base_after::<Expression, _, FunctionData>(Node::cast_mut::<
                                ArrowFunctionExpression,
                            >(
                                node
                            )))
                            .params,
                            0,
                            helper,
                        );
                        *accepted = (*accepted).wrapping_add(v);
                    }
                    _ => {}
                }
            }
        };
        walk(Tree::root(MinimizationHelper::tree(helper)) as *mut Node, visit);
        accepted
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTrimmerVtable {
    pub destroy: unsafe fn(*mut ListTrimmer),
    pub delete: unsafe fn(*mut ListTrimmer),
    pub description: unsafe fn(*const ListTrimmer) -> string_view,
    pub reduce: unsafe fn(*mut ListTrimmer, *mut MinimizationHelper) -> i32,
}

pub static LIST_TRIMMER_VTABLE: rt::Const<(rt::VTable<ListTrimmerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ListTrimmerVtable {
        destroy: ListTrimmer::destroy,
        delete: |p0| unsafe {
            ListTrimmer::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        reduce: ListTrimmer::reduce,
    },
},));

rt::forward!(ListTrimmer as Construct: construct(this: *mut Self) = Self::construct);

pub static EXPRESSIONS_MAX_CALL_ARGUMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expressions_max_call_arguments() {
    Tunable::construct(
        EXPRESSIONS_MAX_CALL_ARGUMENTS.p(),
        string_view::of(c"minimizer.expressions.max_call_arguments"),
        2.0,
        0.0,
        8.0,
        string_view::of(
            c"leading arguments of a call or `new` that are tried as its replacement (the callee always is)",
        ),
    );
}

/// Replaces expressions by one of their operands or by a constant:
/// `a + f(b)` -> `a`, `f(b)` -> `b`, `o.p.q` -> `o.p`, `x ? y : z` -> `y`,
/// anything -> `0` / `undefined`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier {
    pub base: Reducer,
}

impl ExpressionSimplifier {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ExpressionSimplifierVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }
}

rt::forward!(ExpressionSimplifier as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

/// An expression slot in value position. `loop_test` marks the condition of
/// a loop, which must only be replaced by something that terminates it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierSlot {
    pub field: *mut *mut Node,
    pub loop_test: bool,
}

impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Reducer::construct(
            this as *mut Reducer,
            &mut rt::scoped(string::with_s(c"expressions".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            string_view::of(c"replace expressions by an operand or a constant"),
        );
        (*this).base.base.vptr = rt::table!(EXPRESSION_SIMPLIFIER_VTABLE);
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted: i32 = 0;
        // (slot, alternative index) pairs that were already rejected.
        rt::scoped!(UnorderedSetUsize, failed = UnorderedSetUsize::new());
        let mut progress = true;
        while progress && !MinimizationHelper::budget_exhausted(helper) {
            progress = false;
            let mut slots = rt::room!(vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>);
            Self::collect_slots(&raw mut slots, Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
            let _slots = rt::guard(&raw mut slots);
            for s in rt::each(
                vector::<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>::begin_mut(&raw mut slots).__i,
                vector::<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>::end_mut(&raw mut slots).__i,
            ) {
                if MinimizationHelper::budget_exhausted(helper) {
                    break;
                }
                let slot = (*s).field;
                let current = *slot as *mut Expression;
                if Self::is_atomic(current) {
                    continue;
                }
                // A loop condition is only ever replaced by a falsy constant: any
                // other replacement risks turning the loop into an infinite one.
                let mut alternatives = rt::room!(vector<*mut Expression, allocator<*mut Expression>>);
                if (*s).loop_test {
                    alternatives = vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list(
                        initializer_list::of(&[num(MinimizationHelper::tree(helper), 0.0) as *mut Expression]),
                    );
                } else {
                    Self::alternatives(&raw mut alternatives, MinimizationHelper::tree(helper), current);
                }
                let _alternatives = rt::guard(&raw mut alternatives);
                let mut alt: usize = 0;
                'outer: while alt < vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const alternatives)
                {
                    'next: {
                        // Slots are 8-byte aligned pointers; 4 bits hold the index of
                        // any alternative (at most max_call_arguments + 3 of them).
                        let key = (slot as usize).wrapping_mul(16).wrapping_add(alt);
                        if UnorderedSetUsize::count(&raw const failed, &raw const key) != 0 {
                            break 'next;
                        }
                        *slot = *vector::<*mut Expression, allocator<*mut Expression>>::index_mut(
                            &raw mut alternatives,
                            alt,
                        ) as *mut Node;
                        if MinimizationHelper::test(helper) {
                            accepted = accepted.wrapping_add(1);
                            progress = true;
                            break 'outer;
                        }
                        *slot = current as *mut Node;
                        UnorderedSetUsize::insert_copy(&raw mut failed, &raw const key);
                    }
                    alt += 1;
                }
                if progress {
                    // the tree changed: recollect the slots
                    break;
                }
            }
        }
        accepted
    }

    #[inline]
    pub unsafe fn is_atomic(e: *const Expression) -> bool {
        match (*e).base.kind {
            NodeKind::Identifier
            | NodeKind::NullLiteral
            | NodeKind::BooleanLiteral
            | NodeKind::NumericLiteral
            | NodeKind::BigIntLiteral
            | NodeKind::StringLiteral
            | NodeKind::RegExpLiteral
            | NodeKind::ThisExpression
            | NodeKind::Super
            | NodeKind::PrivateIdentifier
            | NodeKind::MetaProperty
            | NodeKind::TemplateLiteral => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn is_value_operand(e: *const Expression) -> bool {
        !e.is_null()
            && !(*e).base.is::<{ SpreadElement::KIND as u8 }>()
            && !(*e).base.is::<{ Super::KIND as u8 }>()
            && !(*e).base.is::<{ PrivateIdentifier::KIND as u8 }>()
            && !Node::is_pattern(e as *const Node)
    }

    /// Slots holding an expression in value position whose replacement by an
    /// arbitrary expression keeps the program syntactically valid.
    #[inline]
    pub unsafe fn collect_slots(
        ret: *mut vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>,
        root: *mut Node,
    ) {
        *ret = vector::<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>::new();
        let _slots = rt::guard(ret);
        let mut add = ExpressionSimplifierCollectSlotsClosure { slots: ret };
        let mut add_loop_test = ExpressionSimplifierCollectSlotsClosure_2 { slots: ret };
        let add_list = {
            let add = &raw mut add;
            move |list: *mut vector<*mut Expression, allocator<*mut Expression>>| {
                for e in rt::each(
                    vector::<*mut Expression, allocator<*mut Expression>>::begin_mut(list).__i,
                    vector::<*mut Expression, allocator<*mut Expression>>::end_mut(list).__i,
                ) {
                    ExpressionSimplifierCollectSlotsClosure::call(add, e);
                }
            }
        };
        let add = &raw mut add;
        let add_loop_test = &raw mut add_loop_test;
        let visit = move |node: *mut Node| {
            match (*node).kind {
                NodeKind::ExpressionStatement => {
                    let n = Node::cast_mut::<ExpressionStatement>(node);
                    if !(*n).is_directive {
                        ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).expression);
                    }
                }
                NodeKind::VariableDeclarator => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<VariableDeclarator>(node)).init,
                    );
                }
                NodeKind::ReturnStatement => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<ReturnStatement>(node)).argument,
                    );
                }
                NodeKind::ThrowStatement => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<ThrowStatement>(node)).argument,
                    );
                }
                NodeKind::IfStatement => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<IfStatement>(node)).test,
                    );
                }
                NodeKind::WhileStatement => {
                    ExpressionSimplifierCollectSlotsClosure_2::call(
                        add_loop_test,
                        &raw mut (*Node::cast_mut::<WhileStatement>(node)).test,
                    );
                }
                NodeKind::DoWhileStatement => {
                    ExpressionSimplifierCollectSlotsClosure_2::call(
                        add_loop_test,
                        &raw mut (*Node::cast_mut::<DoWhileStatement>(node)).test,
                    );
                }
                NodeKind::ForStatement => {
                    // The update expression is deliberately left alone: `i++` -> `0`
                    // is an infinite loop whenever the test still depends on `i`.
                    ExpressionSimplifierCollectSlotsClosure_2::call(
                        add_loop_test,
                        &raw mut (*Node::cast_mut::<ForStatement>(node)).test,
                    );
                }
                NodeKind::ForInStatement => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<ForInStatement>(node)).right,
                    );
                }
                NodeKind::ForOfStatement => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<ForOfStatement>(node)).right,
                    );
                }
                NodeKind::SwitchStatement => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<SwitchStatement>(node)).discriminant,
                    );
                }
                NodeKind::SwitchCase => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<SwitchCase>(node)).test,
                    );
                }
                NodeKind::CallExpression => {
                    add_list(&raw mut (*Node::cast_mut::<CallExpression>(node)).arguments);
                }
                NodeKind::NewExpression => {
                    add_list(&raw mut (*Node::cast_mut::<NewExpression>(node)).arguments);
                }
                NodeKind::NativeCallExpression => {
                    add_list(&raw mut (*Node::cast_mut::<NativeCallExpression>(node)).arguments);
                }
                NodeKind::BinaryExpression => {
                    let n = Node::cast_mut::<BinaryExpression>(node);
                    ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).left);
                    ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).right);
                }
                NodeKind::LogicalExpression => {
                    let n = Node::cast_mut::<LogicalExpression>(node);
                    ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).left);
                    ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).right);
                }
                NodeKind::AssignmentExpression => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<AssignmentExpression>(node)).right,
                    );
                }
                NodeKind::UnaryExpression => {
                    let n = Node::cast_mut::<UnaryExpression>(node);
                    if !matches!((*n).op, UnaryOp::Delete) {
                        ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).argument);
                    }
                }
                NodeKind::MemberExpression => {
                    let n = Node::cast_mut::<MemberExpression>(node);
                    if (*n).computed {
                        ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).property);
                    }
                }
                NodeKind::ConditionalExpression => {
                    let n = Node::cast_mut::<ConditionalExpression>(node);
                    ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).test);
                    ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).consequent);
                    ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*n).alternate);
                }
                NodeKind::ArrayExpression => {
                    add_list(&raw mut (*Node::cast_mut::<ArrayExpression>(node)).elements);
                }
                NodeKind::ObjectExpression => {
                    let range = &raw mut (*Node::cast_mut::<ObjectExpression>(node)).properties;
                    for member in rt::values(
                        vector::<*mut Node, allocator<*mut Node>>::begin_mut(range).__i,
                        vector::<*mut Node, allocator<*mut Node>>::end_mut(range).__i,
                    ) {
                        let property = Node::as_mut::<Property, { Property::KIND as u8 }>(member);
                        if property.is_null()
                            || !matches!((*property).property_kind, PropertyKind::Init)
                            || (*property).shorthand
                            || (*property).method
                        {
                            continue;
                        }
                        ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*property).value);
                        if (*property).computed {
                            ExpressionSimplifierCollectSlotsClosure::call(add, &raw mut (*property).key);
                        }
                    }
                }
                NodeKind::SpreadElement => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<SpreadElement>(node)).argument,
                    );
                }
                NodeKind::AwaitExpression => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<AwaitExpression>(node)).argument,
                    );
                }
                NodeKind::YieldExpression => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<YieldExpression>(node)).argument,
                    );
                }
                NodeKind::SequenceExpression => {
                    add_list(&raw mut (*Node::cast_mut::<SequenceExpression>(node)).expressions);
                }
                NodeKind::TemplateLiteral => {
                    add_list(&raw mut (*Node::cast_mut::<TemplateLiteral>(node)).expressions);
                }
                NodeKind::ArrowFunctionExpression => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*rt::base_after::<Expression, _, FunctionData>(Node::cast_mut::<
                            ArrowFunctionExpression,
                        >(node)))
                        .expression_body,
                    );
                }
                NodeKind::PropertyDefinition => {
                    ExpressionSimplifierCollectSlotsClosure::call(
                        add,
                        &raw mut (*Node::cast_mut::<PropertyDefinition>(node)).value,
                    );
                }
                _ => {}
            }
        };
        walk(root, visit);
        core::mem::forget(_slots);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierCollectSlotsClosure {
    pub slots: *mut vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>,
}

impl ExpressionSimplifierCollectSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, field: *mut *mut Expression) {
        if ExpressionSimplifier::is_value_operand(*field) {
            vector::<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>::push_back_move(
                (*this).slots,
                ExpressionSimplifierSlot { field: field as *mut *mut Node, loop_test: false },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierCollectSlotsClosure_2 {
    pub slots: *mut vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>,
}

impl ExpressionSimplifierCollectSlotsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, field: *mut *mut Expression) {
        if ExpressionSimplifier::is_value_operand(*field) {
            vector::<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>::push_back_move(
                (*this).slots,
                ExpressionSimplifierSlot { field: field as *mut *mut Node, loop_test: true },
            );
        }
    }
}

impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn alternatives(
        ret: *mut vector<*mut Expression, allocator<*mut Expression>>,
        tree: *mut Tree,
        e: *mut Expression,
    ) {
        *ret = vector::<*mut Expression, allocator<*mut Expression>>::new();
        let _out = rt::guard(ret);
        let operand = move |candidate: *mut Expression| {
            if Self::is_value_operand(candidate) {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_copy(ret, candidate);
            }
        };
        match (*e).base.kind {
            NodeKind::BinaryExpression => {
                let n = Node::cast_mut::<BinaryExpression>(e as *mut Node);
                operand((*n).left);
                operand((*n).right);
            }
            NodeKind::LogicalExpression => {
                let n = Node::cast_mut::<LogicalExpression>(e as *mut Node);
                operand((*n).left);
                operand((*n).right);
            }
            NodeKind::ConditionalExpression => {
                let n = Node::cast_mut::<ConditionalExpression>(e as *mut Node);
                operand((*n).consequent);
                operand((*n).alternate);
            }
            NodeKind::CallExpression => {
                let n = Node::cast_mut::<CallExpression>(e as *mut Node);
                let max_args = Tunable::as_int(EXPRESSIONS_MAX_CALL_ARGUMENTS.p()) as usize;
                let mut i: usize = 0;
                while i < vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*n).arguments)
                    && i < max_args
                {
                    operand(*vector::<*mut Expression, allocator<*mut Expression>>::index_mut(
                        &raw mut (*n).arguments,
                        i,
                    ));
                    i += 1;
                }
                operand((*n).callee);
            }
            NodeKind::NewExpression => {
                let n = Node::cast_mut::<NewExpression>(e as *mut Node);
                let max_args = Tunable::as_int(EXPRESSIONS_MAX_CALL_ARGUMENTS.p()) as usize;
                let mut i: usize = 0;
                while i < vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*n).arguments)
                    && i < max_args
                {
                    operand(*vector::<*mut Expression, allocator<*mut Expression>>::index_mut(
                        &raw mut (*n).arguments,
                        i,
                    ));
                    i += 1;
                }
            }
            NodeKind::MemberExpression => {
                operand((*Node::cast_mut::<MemberExpression>(e as *mut Node)).object);
            }
            NodeKind::UnaryExpression => {
                operand((*Node::cast_mut::<UnaryExpression>(e as *mut Node)).argument);
            }
            NodeKind::AwaitExpression => {
                operand((*Node::cast_mut::<AwaitExpression>(e as *mut Node)).argument);
            }
            NodeKind::YieldExpression => {
                operand((*Node::cast_mut::<YieldExpression>(e as *mut Node)).argument);
            }
            NodeKind::AssignmentExpression => {
                operand((*Node::cast_mut::<AssignmentExpression>(e as *mut Node)).right);
            }
            NodeKind::SequenceExpression => {
                let n = Node::cast_mut::<SequenceExpression>(e as *mut Node);
                if !vector::<*mut Expression, allocator<*mut Expression>>::empty(&raw const (*n).expressions) {
                    operand(*vector::<*mut Expression, allocator<*mut Expression>>::back_mut(
                        &raw mut (*n).expressions,
                    ));
                }
            }
            NodeKind::ChainExpression => {
                operand((*Node::cast_mut::<ChainExpression>(e as *mut Node)).expression);
            }
            NodeKind::TaggedTemplateExpression => {
                operand((*Node::cast_mut::<TaggedTemplateExpression>(e as *mut Node)).quasi as *mut Expression);
            }
            _ => {}
        }
        if !(*e).base.is::<{ FunctionExpression::KIND as u8 }>()
            && !(*e).base.is::<{ ArrowFunctionExpression::KIND as u8 }>()
            && !(*e).base.is::<{ ClassExpression::KIND as u8 }>()
        {
            vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                ret,
                num(tree, 0.0) as *mut Expression,
            );
        }
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierVtable {
    pub destroy: unsafe fn(*mut ExpressionSimplifier),
    pub delete: unsafe fn(*mut ExpressionSimplifier),
    pub description: unsafe fn(*const ExpressionSimplifier) -> string_view,
    pub reduce: unsafe fn(*mut ExpressionSimplifier, *mut MinimizationHelper) -> i32,
}

pub static EXPRESSION_SIMPLIFIER_VTABLE: rt::Const<(rt::VTable<ExpressionSimplifierVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExpressionSimplifierVtable {
            destroy: ExpressionSimplifier::destroy,
            delete: |p0| unsafe {
                ExpressionSimplifier::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
            reduce: ExpressionSimplifier::reduce,
        },
    },));

rt::forward!(ExpressionSimplifier as Construct: construct(this: *mut Self) = Self::construct);

impl Minimizer {
    // ---------------------------------------------------------------------------
    // Minimizer

    pub unsafe fn construct(this: *mut Self, options: MinimizerOptions) {
        (*this).options = options;
        Self::create_default_reducers(&raw mut (*this).reducers);
    }
}

rt::forward!(Minimizer as ConstructWithOptions<MinimizerOptions>: construct(this: *mut Self, options: MinimizerOptions) = Self::construct);

impl Minimizer {
    pub unsafe fn destroy(this: *mut Self) { VectorReducer::destroy_2(&raw mut (*this).reducers); }
}

rt::forward!(Minimizer as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Minimizer {
    /// Every reducer (the components), in registration order.
    pub unsafe fn create_default_reducers(ret: *mut VectorReducer) {
        *ret = VectorReducer::new();
        let _reducers = rt::guard(ret);
        VectorReducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr::<
                unique_ptr<StatementRemover, default_delete<StatementRemover>>,
                StatementRemover,
            >(&mut rt::scoped(make_unique_2::<StatementRemover>()).0))
            .0,
        );
        VectorReducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr::<
                unique_ptr<Unwrapper, default_delete<Unwrapper>>,
                Unwrapper,
            >(&mut rt::scoped(make_unique_2::<Unwrapper>()).0))
            .0,
        );
        VectorReducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr::<
                unique_ptr<ListTrimmer, default_delete<ListTrimmer>>,
                ListTrimmer,
            >(&mut rt::scoped(make_unique_2::<ListTrimmer>()).0))
            .0,
        );
        VectorReducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr::<
                unique_ptr<ExpressionSimplifier, default_delete<ExpressionSimplifier>>,
                ExpressionSimplifier,
            >(&mut rt::scoped(make_unique_2::<ExpressionSimplifier>()).0))
            .0,
        );
        // Not in the default order (see default_order): on crash reproducers they
        // reach the same result as `statements` with 5-12% more tests. Enable
        // them with stages.minimize.reducers or `minimize --reducer=`.
        VectorReducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr::<
                unique_ptr<Truncator, default_delete<Truncator>>,
                Truncator,
            >(&mut rt::scoped(make_unique_2::<Truncator>()).0))
            .0,
        );
        VectorReducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr::<
                unique_ptr<DataflowReducer, default_delete<DataflowReducer>>,
                DataflowReducer,
            >(&mut rt::scoped(make_unique_2::<DataflowReducer>()).0))
            .0,
        );
        core::mem::forget(_reducers);
    }

    /// The reducers minimize() runs when no order is configured, in order.
    pub unsafe fn default_order() -> *const vector<string_view, allocator<string_view>> {
        // Never deleted: no destructor runs when the process exits.
        if DEFAULT_ORDER_ORDER_GUARD.begin() {
            *DEFAULT_ORDER_ORDER.start() = rt::new_at(
                rt::operator_new(size_of::<vector<string_view, allocator<string_view>>>())
                    as *mut vector<string_view, allocator<string_view>>,
                vector::<string_view, allocator<string_view>>::from_initializer_list(initializer_list::of(&[
                    string_view::of(c"statements"),
                    string_view::of(c"unwrap"),
                    string_view::of(c"lists"),
                    string_view::of(c"expressions"),
                ])),
            );
            DEFAULT_ORDER_ORDER_GUARD.end();
        }
        *DEFAULT_ORDER_ORDER.p()
    }
}

/// Never deleted: no destructor runs when the process exits.
pub static DEFAULT_ORDER_ORDER: rt::Late<*const vector<string_view, allocator<string_view>>> = rt::Late::zeroed();

pub static DEFAULT_ORDER_ORDER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Minimizer {
    pub unsafe fn find(this: *const Self, name: string_view) -> *mut Reducer {
        for reducer in rt::each(
            VectorReducer::begin(&raw const (*this).reducers).__i,
            VectorReducer::end(&raw const (*this).reducers).__i,
        ) {
            if eq(name, string::to_string_view(Component::name((*reducer).arrow() as *const Component))) {
                return (*reducer).get();
            }
        }
        std::ptr::null_mut::<Reducer>()
    }

    pub unsafe fn names(ret: *mut vector<string, allocator<string>>, this: *const Self) {
        *ret = vector::<string, allocator<string>>::new();
        let _names = rt::guard(ret);
        vector::<string, allocator<string>>::reserve(ret, VectorReducer::size(&raw const (*this).reducers));
        for reducer in rt::each(
            VectorReducer::begin(&raw const (*this).reducers).__i,
            VectorReducer::end(&raw const (*this).reducers).__i,
        ) {
            vector::<string, allocator<string>>::push_back_copy_string_basic_string_2(
                ret,
                Component::name((*reducer).arrow() as *const Component),
            );
        }
        core::mem::forget(_names);
    }

    pub unsafe fn components(ret: *mut vector<*const Component, allocator<*const Component>>, this: *const Self) {
        *ret = vector::<*const Component, allocator<*const Component>>::new();
        let _components = rt::guard(ret);
        vector::<*const Component, allocator<*const Component>>::reserve(
            ret,
            VectorReducer::size(&raw const (*this).reducers),
        );
        for reducer in rt::each(
            VectorReducer::begin(&raw const (*this).reducers).__i,
            VectorReducer::end(&raw const (*this).reducers).__i,
        ) {
            vector::<*const Component, allocator<*const Component>>::push_back_move(
                ret,
                (*reducer).get() as *const Component,
            );
        }
        core::mem::forget(_components);
    }

    /// Minimizes `tree` in place with all reducers. `checker` (optional)
    /// filters candidates the V8 parser rejects before they reach the oracle.
    pub unsafe fn minimize(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const function_3<*const string>,
        checker: *mut SyntaxChecker,
    ) -> MinimizationResult {
        Self::minimize_with_options(this, tree, oracle, checker, &raw const (*this).options)
    }

    pub unsafe fn minimize_with_options(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const function_3<*const string>,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) -> MinimizationResult {
        rt::scoped!(
            vector<*mut Reducer, allocator<*mut Reducer>>,
            reducers = vector::<*mut Reducer, allocator<*mut Reducer>>::new()
        );
        let range = Self::default_order();
        for name in rt::values(
            vector::<string_view, allocator<string_view>>::begin(range).__i,
            vector::<string_view, allocator<string_view>>::end(range).__i,
        ) {
            vector::<*mut Reducer, allocator<*mut Reducer>>::push_back_move(&raw mut reducers, Self::find(this, name));
        }
        Self::minimize_with_with_options(this, &raw const reducers, tree, oracle, checker, options)
    }

    /// Same with an explicit reducer sequence.
    pub unsafe fn minimize_with(
        this: *const Self,
        reducers: *const vector<*mut Reducer, allocator<*mut Reducer>>,
        tree: *mut Tree,
        oracle: *const function_3<*const string>,
        checker: *mut SyntaxChecker,
    ) -> MinimizationResult {
        Self::minimize_with_with_options(this, reducers, tree, oracle, checker, &raw const (*this).options)
    }

    pub unsafe fn minimize_with_with_options(
        this: *const Self,
        reducers: *const vector<*mut Reducer, allocator<*mut Reducer>>,
        tree: *mut Tree,
        oracle: *const function_3<*const string>,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) -> MinimizationResult {
        let stopwatch = Stopwatch::new();
        rt::local!(helper = MinimizationHelper::construct(tree, oracle, checker, options));
        (*MinimizationHelper::mutable_result(helper)).nodes_before = count_nodes(Tree::root(tree) as *const Node);
        let mut last_changer: i32 = -1;
        let mut round: i32 = 0;
        while round < (*options).max_rounds {
            let mut accepted: i32 = 0;
            let mut fixed_point = false;
            let mut i: usize = 0;
            while i < vector::<*mut Reducer, allocator<*mut Reducer>>::size(reducers) {
                if last_changer == i as i32 {
                    fixed_point = true;
                    break;
                }
                if MinimizationHelper::budget_exhausted(helper) {
                    break;
                }
                let reducer = *vector::<*mut Reducer, allocator<*mut Reducer>>::index(reducers, i);
                MinimizationHelper::set_reducer(helper, reducer);
                AtomicBaseTrue::<usize>::post_inc(
                    &raw mut (*Component::stats_mut(reducer as *mut Component)).invocations.base,
                    0,
                );
                let n = Reducer::reduce(reducer, helper);
                AtomicBaseTrue::<usize>::add_assign(
                    &raw mut (*Component::stats_mut(reducer as *mut Component)).produced.base,
                    n as usize,
                );
                accepted = accepted.wrapping_add(n);
                if n > 0 {
                    last_changer = i as i32;
                }
                i += 1;
            }
            if fixed_point || accepted == 0 || MinimizationHelper::budget_exhausted(helper) {
                break;
            }
            round += 1;
        }
        // Semantically neutral clean-up that needs no test.
        remove_empty_statements(Tree::root(tree) as *mut Node);
        let mut result = *MinimizationHelper::result(helper);
        result.nodes_after = count_nodes(Tree::root(tree) as *const Node);
        result.time_us = Stopwatch::elapsed_us(&raw const stopwatch);
        result.budget_exhausted = MinimizationHelper::budget_exhausted(helper);
        result
    }
}

impl MinimizerOptions {
    /// The test budget for a program that executes in exec_time_us.
    pub unsafe fn tests_for(this: *const Self, exec_time_us: usize) -> i32 {
        if (*this).target_time_ms == 0 || exec_time_us == 0 {
            return (*this).max_tests;
        }
        let affordable = (*this).target_time_ms.wrapping_mul(1000) / exec_time_us;
        let tests: i32 = if affordable > (*this).max_tests as usize { (*this).max_tests } else { affordable as i32 };
        tests.max((*this).min_tests.min((*this).max_tests))
    }

    /// These options with max_tests replaced by tests_for(exec_time_us).
    pub unsafe fn for_program(this: *const Self, exec_time_us: usize) -> Self {
        let mut scaled = *this;
        scaled.max_tests = Self::tests_for(this, exec_time_us);
        scaled
    }
}
