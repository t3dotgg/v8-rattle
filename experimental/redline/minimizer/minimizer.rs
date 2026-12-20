// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/minimizer/minimizer.cc, experimental/redline/minimizer/minimizer.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::commands::minimize_command;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::lib::algorithm::{__unwrap_iter_impl, remove_if, sort_with_comp};
use crate::lib::atomic::AtomicBaseTrue;
use crate::lib::bit_reference::__bit_reference;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{MapUsizeVector, __map_iterator, ne};
use crate::lib::memory::{allocator, make_unique_2};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::tree::{TreeIteratorUsizeVector, TreeNodeUsizeVector};
use crate::lib::unordered_set::UnorderedSetUsize;
use crate::lib::vector::{
    VectorConstructTransaction, VectorElementOfImplCorpusTypeAllocator, VectorStringAllocator,
    VectorStringViewAllocator, VectorUsizeVectorAllocator, vector,
};
use crate::src::copies::lib::vector::VectorBoolAllocator;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::time_util::{Stopwatch, monotonic_now_us};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::v8_runtime::SyntaxChecker;
#[cfg(feature = "redline")]
use crate::experimental::redline::copies::minimizer::minimizer::trim_trailing;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::ast_builder::{assign, expr_stmt, num};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::builder::Call_2;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::component::Component;
#[cfg(feature = "redline")]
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
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::printer::{PrintOptions, print};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::lib::memory::{
    UniquePtrDataflowReducer, UniquePtrExpressionSimplifier, UniquePtrListTrimmer, UniquePtrReducer,
    UniquePtrScopeAnalysis, UniquePtrStatementRemover, UniquePtrTruncator, UniquePtrUnwrapper,
};
#[cfg(feature = "redline")]
use crate::lib::unordered_set::{
    UnorderedSetIdentifier, UnorderedSetStatementPtrEqualTo, UnorderedSetStatementPtrVectorPtrEqualTo,
};
#[cfg(feature = "redline")]
use crate::lib::vector::{
    VectorBinding, VectorComponent, VectorExpressionPtrAllocator, VectorExpressionSimplifierSlot, VectorIdentifier,
    VectorNodePtrAllocator, VectorReducerPtrAllocator, VectorReducerUniquePtrAllocator, VectorStatementPtrAllocator,
    VectorStatementPtrVectorAllocator, VectorStatementPtrVectorPtrAllocator, VectorSwitchCase,
    VectorVariableDeclarator,
};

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
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimizationHelper {
    pub tree: *mut Tree,
    pub oracle: *const function_3<*const basic_string<i8>>,
    pub checker: *mut SyntaxChecker,
    pub options: *const MinimizerOptions,
    pub reducer: *mut Reducer,
    pub result: MinimizationResult,
    pub start_us: usize,
}

#[cfg(feature = "redline")]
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
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reducer {
    pub base: Component,
    pub description: basic_string_view<i8, CharTraitsI8>,
}

#[cfg(feature = "redline")]
impl Reducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Component::destroy(this as *mut Component); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        name: *mut basic_string<i8>,
        description: basic_string_view<i8, CharTraitsI8>,
    ) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_move(t.p(), name);
            Component::construct(this as *mut Component, t.live());
        }
        (*this).base.vptr = &raw const REDUCER_VTABLE.0.0.slots as *const rt::Table;
        (*this).description = description;
    }

    #[inline]
    pub unsafe fn description(this: *const Self) -> basic_string_view<i8, CharTraitsI8> { (*this).description }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReducerVtable {
    pub destroy: unsafe fn(*mut Reducer),
    pub delete: unsafe fn(*mut Reducer),
    pub description: unsafe fn(*const Reducer) -> basic_string_view<i8, CharTraitsI8>,
    pub reduce: unsafe fn(*mut Reducer, *mut MinimizationHelper) -> i32,
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Minimizer {
    pub options: MinimizerOptions,
    pub reducers: VectorReducerUniquePtrAllocator,
}

#[cfg(feature = "redline")]
impl Minimizer {
    #[inline]
    pub unsafe fn reducers(this: *const Self) -> *const VectorReducerUniquePtrAllocator { &raw const (*this).reducers }
}

#[cfg(feature = "redline")]
impl rt::Destroy for Minimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Minimizer) { Minimizer::destroy(this) }
}

#[cfg(feature = "redline")]
impl MinimizationHelper {
    // ---------------------------------------------------------------------------
    // MinimizationHelper

    pub unsafe fn construct(
        this: *mut Self,
        tree: *mut Tree,
        oracle: *const function_3<*const basic_string<i8>>,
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
        rt::object!(basic_string<i8>, source = print(Tree::root((*this).tree) as *const Node, &PrintOptions::new()));
        if !(*this).checker.is_null() {
            rt::object!(basic_string<i8>, message = <basic_string<i8>>::construct());
            if !SyntaxChecker::accepts((*this).checker, <basic_string<i8>>::to_string_view(source), message) {
                (*this).result.syntax_rejected = (*this).result.syntax_rejected.wrapping_add(1);
                if !(*this).reducer.is_null() {
                    AtomicBaseTrue::<usize>::post_inc(
                        &raw mut (*Component::stats((*this).reducer as *mut Component)).invalid.base,
                        0,
                    );
                }
                return false;
            }
        }
        (*this).result.tests = (*this).result.tests.wrapping_add(1);
        let stopwatch = Stopwatch::new();
        let ok = <function_3<*const basic_string<i8>>>::call((*this).oracle, source);
        if !(*this).reducer.is_null() {
            let stats = Component::stats((*this).reducer as *mut Component);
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

#[cfg(feature = "redline")]
pub unsafe fn walk<F: Copy>(node: *mut Node, f: *mut F)
where
    F: Call,
{
    if node.is_null() {
        return;
    }
    <F as Call>::call(f, node);
    for_each_child_slot::<WalkClosure<F>>(node, &mut WalkClosure::<F> { f });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WalkClosure<F> {
    pub f: *mut F,
}

impl<F: Copy> WalkClosure<F> {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node)
    where
        F: Call,
    {
        if !(*slot).is_null() {
            walk::<F>(*slot, (*this).f);
        }
    }
}

#[cfg(feature = "redline")]
impl<F: Copy> Call_2 for WalkClosure<F>
where
    F: Call,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: *mut *mut Node) { WalkClosure::<F>::call(this, slot) }
}

#[cfg(feature = "redline")]
pub unsafe fn statement_list_of(node: *mut Node) -> *mut VectorStatementPtrAllocator {
    match (*node).kind {
        NodeKind::Program => &raw mut (*Node::cast::<Program>(node)).body,
        NodeKind::BlockStatement => &raw mut (*Node::cast::<BlockStatement>(node)).body,
        NodeKind::SwitchCase => &raw mut (*Node::cast::<SwitchCase>(node)).consequent,
        NodeKind::StaticBlock => &raw mut (*Node::cast::<StaticBlock>(node)).body,
        _ => std::ptr::null_mut::<VectorStatementPtrAllocator>(),
    }
}

/// Every statement list reachable from `root`, outermost first.
#[cfg(feature = "redline")]
pub unsafe fn collect_statement_lists(ret: *mut VectorStatementPtrVectorPtrAllocator, root: *mut Node) {
    *ret = VectorStatementPtrVectorPtrAllocator::new();
    let _lists = rt::guard(ret);
    let mut visit = CollectStatementListsClosure { lists: ret };
    walk::<CollectStatementListsClosure>(root, &raw mut visit);
    core::mem::forget(_lists);
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectStatementListsClosure {
    pub lists: *mut VectorStatementPtrVectorPtrAllocator,
}

#[cfg(feature = "redline")]
impl CollectStatementListsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        let list = statement_list_of(node);
        if !list.is_null() {
            VectorStatementPtrVectorPtrAllocator::push_back((*this).lists, list);
        }
    }
}

#[cfg(feature = "redline")]
pub trait Call: Sized {
    unsafe fn call(this: *const Self, node: *mut Node);
}

#[cfg(feature = "redline")]
impl Call for CollectStatementListsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) { CollectStatementListsClosure::call(this, node) }
}

/// The statements of a body: the block's statements or the statement itself.
#[cfg(feature = "redline")]
pub unsafe fn body_statements(body: *mut Statement, out: *mut VectorStatementPtrAllocator) {
    if body.is_null() {
        return;
    }
    let block = Node::as_::<BlockStatement, { BlockStatement::KIND as u8 }>(body as *mut Node);
    if !block.is_null() {
        VectorStatementPtrAllocator::insert_with_last(
            out,
            __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(out)),
            VectorStatementPtrAllocator::begin(&raw mut (*block).body),
            VectorStatementPtrAllocator::end(&raw mut (*block).body),
        );
    } else {
        VectorStatementPtrAllocator::push_back(out, body);
    }
}

#[cfg(feature = "redline")]
pub unsafe fn is_unlabeled_break(s: *const Statement) -> bool {
    let b = Node::as_const::<BreakStatement, { BreakStatement::KIND as u8 }>(s as *const Node);
    !b.is_null() && (*b).label.is_null()
}

/// Removes a contiguous range of a list, tests, and restores on failure.
/// Returns whether the removal was kept.
#[cfg(feature = "redline")]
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
    rt::object!(
        vector<*mut T, allocator<*mut T>>,
        removed =
            vector::<*mut T, allocator<*mut T>>::construct_with_first_first::<__wrap_iter<*mut *mut T>, *mut *mut T>(
                vector::<*mut T, allocator<*mut T>>::begin(list).add(begin as isize),
                vector::<*mut T, allocator<*mut T>>::begin(list).add(end as isize)
            )
    );
    vector::<*mut T, allocator<*mut T>>::erase_wrap_iter(
        list,
        __wrap_iter::<*const *mut T>::from_ptr(vector::<*mut T, allocator<*mut T>>::begin(list).add(begin as isize)),
        __wrap_iter::<*const *mut T>::from_ptr(vector::<*mut T, allocator<*mut T>>::begin(list).add(end as isize)),
    );
    if MinimizationHelper::test(helper) {
        return true;
    }
    vector::<*mut T, allocator<*mut T>>::insert_with_last(
        list,
        __wrap_iter::<*const *mut T>::from_ptr(vector::<*mut T, allocator<*mut T>>::begin(list).add(begin as isize)),
        vector::<*mut T, allocator<*mut T>>::begin(removed),
        vector::<*mut T, allocator<*mut T>>::end(removed),
    );
    false
}

/// Delta-debugging style trimming of a list: tries to remove chunks of
/// halving size, from the end of the list (later elements rarely have
/// dependants). Never shrinks the list below `min_size`.
#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
pub unsafe fn remove_empty_statements(root: *mut Node) {
    {
        rt::object!(VectorStatementPtrVectorPtrAllocator, range = collect_statement_lists(root));
        for list in rt::values(
            VectorStatementPtrVectorPtrAllocator::begin(range).__i,
            VectorStatementPtrVectorPtrAllocator::end(range).__i,
        ) {
            VectorStatementPtrAllocator::erase_wrap_iter(
                list,
                __wrap_iter::<*const *mut Statement>::from_ptr(
                    remove_if::<*mut Statement, RemoveEmptyStatementsClosure>(
                        VectorStatementPtrAllocator::begin(list),
                        VectorStatementPtrAllocator::end(list),
                        RemoveEmptyStatementsClosure { _empty: 0 },
                    ),
                ),
                __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(list)),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveEmptyStatementsClosure {
    pub _empty: u8,
}

impl RemoveEmptyStatementsClosure {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut Statement) -> bool {
        (*s).base.is::<{ EmptyStatement::KIND as u8 }>()
    }
}

#[cfg(feature = "redline")]
impl minimize_command::Call<*mut Statement, bool, 0, (), 0> for RemoveEmptyStatementsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, s: *mut Statement) -> bool { RemoveEmptyStatementsClosure::call(this, s) }
}

// ---------------------------------------------------------------------------
// Reducers

/// Keeps the shortest prefix of the top-level statements that still passes
/// the oracle: what comes after the point where the preserved property is
/// reached goes away in about log2(N) tests (binary search on the prefix
/// length). Works with any oracle. Runs before `statements`, which then
/// works on the shorter program.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Truncator {
    pub base: Reducer,
}

#[cfg(feature = "redline")]
impl Truncator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::construct(
                this as *mut Reducer,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"keep the shortest prefix of the top-level statements".as_ptr(),
                    __size: 52,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const TRUNCATOR_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let body = statement_list_of(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || VectorStatementPtrAllocator::size(body) < 2 {
            return 0;
        }
        rt::object!(all = VectorStatementPtrAllocator::construct_copy(body));
        // Invariant: the prefix of length `good` passes (the whole program
        // does), prefixes shorter than `lo` were tested and failed.
        let mut lo: usize = 0;
        let mut good = VectorStatementPtrAllocator::size(all);
        while lo < good && !MinimizationHelper::budget_exhausted(helper) {
            let mid = lo.wrapping_add(good.wrapping_sub(lo) / 2);
            VectorStatementPtrAllocator::assign_first::<
                __wrap_iter<*const *mut Statement>,
                *const *mut Statement,
                *const *mut Statement,
            >(
                body,
                VectorStatementPtrAllocator::begin_const(all),
                VectorStatementPtrAllocator::begin_const(all).add(mid as isize),
            );
            if MinimizationHelper::test(helper) {
                good = mid;
            } else {
                lo = mid.wrapping_add(1);
            }
        }
        VectorStatementPtrAllocator::assign_first::<
            __wrap_iter<*const *mut Statement>,
            *const *mut Statement,
            *const *mut Statement,
        >(
            body,
            VectorStatementPtrAllocator::begin_const(all),
            VectorStatementPtrAllocator::begin_const(all).add(good as isize),
        );
        if good < VectorStatementPtrAllocator::size(all) { 1 } else { 0 }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TruncatorVtable {
    pub destroy: unsafe fn(*mut Truncator),
    pub delete: unsafe fn(*mut Truncator),
    pub description: unsafe fn(*const Truncator) -> basic_string_view<i8, CharTraitsI8>,
    pub reduce: unsafe fn(*mut Truncator, *mut MinimizationHelper) -> i32,
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
impl json_parser::Construct for Truncator {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Truncator::construct(this) }
}

/// Removes the parts of the program that the rest does not use: the
/// top-level statements form a graph in which two statements are connected
/// when one references a binding the other declares (scope analysis
/// resolves every identifier). Each connected part that does not contain
/// every statement is removed with one test. Side effects through globals,
/// prototypes or getters can connect statements that share no binding, so
/// the graph only proposes the cut; the oracle decides.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer {
    pub base: Reducer,
}

#[cfg(feature = "redline")]
impl DataflowReducer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"dataflow".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::construct(
                this as *mut Reducer,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"remove top-level statements the rest of the program does not use".as_ptr(),
                    __size: 64,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const DATAFLOW_REDUCER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let body = statement_list_of(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || VectorStatementPtrAllocator::size(body) < 2 {
            return 0;
        }
        let mut parts = rt::room!(VectorUsizeVectorAllocator);
        Self::parts(&raw mut parts, MinimizationHelper::tree(helper), body);
        let _parts = rt::guard(&raw mut parts);
        if VectorUsizeVectorAllocator::size(&raw const parts) < 2 {
            return 0;
        }
        // Later parts first: later statements rarely have dependants.
        sort_with_comp::<
            __wrap_iter<*mut VectorElementOfImplCorpusTypeAllocator>,
            DataflowReducerReduceClosure,
            *mut VectorElementOfImplCorpusTypeAllocator,
            (),
            __unwrap_iter_impl<__wrap_iter<*mut VectorElementOfImplCorpusTypeAllocator>>,
        >(
            VectorUsizeVectorAllocator::begin(&raw mut parts),
            VectorUsizeVectorAllocator::end(&raw mut parts),
            DataflowReducerReduceClosure { _empty: 0 },
        );
        rt::object!(all = VectorStatementPtrAllocator::construct_copy(body));
        rt::object!(removed = VectorBoolAllocator::construct_with_x(VectorStatementPtrAllocator::size(all), &false));
        let mut accepted: i32 = 0;
        for part in rt::each(
            VectorUsizeVectorAllocator::begin(&raw mut parts).__i,
            VectorUsizeVectorAllocator::end(&raw mut parts).__i,
        ) {
            if MinimizationHelper::budget_exhausted(helper) {
                break;
            }
            for index in rt::values(
                VectorElementOfImplCorpusTypeAllocator::begin_const(part).__i,
                VectorElementOfImplCorpusTypeAllocator::end_const(part).__i,
            ) {
                __bit_reference::<VectorBoolAllocator>::assign(&mut VectorBoolAllocator::index(removed, index), true);
            }
            Self::assign(all, removed, body);
            if VectorStatementPtrAllocator::empty(body) {
                for index in rt::values(
                    VectorElementOfImplCorpusTypeAllocator::begin_const(part).__i,
                    VectorElementOfImplCorpusTypeAllocator::end_const(part).__i,
                ) {
                    __bit_reference::<VectorBoolAllocator>::assign(
                        &mut VectorBoolAllocator::index(removed, index),
                        false,
                    );
                }
                continue;
            }
            if MinimizationHelper::test(helper) {
                accepted = accepted.wrapping_add(1);
                continue;
            }
            for index in rt::values(
                VectorElementOfImplCorpusTypeAllocator::begin_const(part).__i,
                VectorElementOfImplCorpusTypeAllocator::end_const(part).__i,
            ) {
                __bit_reference::<VectorBoolAllocator>::assign(&mut VectorBoolAllocator::index(removed, index), false);
            }
        }
        Self::assign(all, removed, body);
        accepted
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducerReduceClosure {
    pub _empty: u8,
}

#[cfg(feature = "redline")]
impl DataflowReducer {
    #[inline]
    pub unsafe fn assign(
        all: *const VectorStatementPtrAllocator,
        removed: *const VectorBoolAllocator,
        body: *mut VectorStatementPtrAllocator,
    ) {
        VectorStatementPtrAllocator::clear(body);
        let mut i: usize = 0;
        while i < VectorStatementPtrAllocator::size(all) {
            if !VectorBoolAllocator::index_const(removed, i) {
                VectorStatementPtrAllocator::push_back(body, *VectorStatementPtrAllocator::index_const(all, i));
            }
            i += 1;
        }
    }

    /// The connected parts of the def-use graph of the top-level statements,
    /// each as a sorted list of statement indices.
    #[inline]
    pub unsafe fn parts(
        ret: *mut VectorUsizeVectorAllocator,
        tree: *mut Tree,
        body: *const VectorStatementPtrAllocator,
    ) {
        // Which top-level statement each node belongs to.
        let none: usize = usize::MAX;
        rt::object!(
            owner = VectorElementOfImplCorpusTypeAllocator::construct_with_x(
                Tree::id_limit(tree) as usize,
                &raw const none
            )
        );
        let mut i: usize = 0;
        while i < VectorStatementPtrAllocator::size(body) {
            let mut mark = DataflowReducerPartsClosure { owner, i: &raw mut i };
            walk::<DataflowReducerPartsClosure>(
                *VectorStatementPtrAllocator::index_const(body, i) as *mut Node,
                &raw mut mark,
            );
            i = i.wrapping_add(1);
        }
        rt::object!(
            parent = VectorElementOfImplCorpusTypeAllocator::construct(VectorStatementPtrAllocator::size(body))
        );
        let mut i: usize = 0;
        while i < VectorElementOfImplCorpusTypeAllocator::size(parent) {
            *VectorElementOfImplCorpusTypeAllocator::index(parent, i) = i;
            i += 1;
        }
        let find = DataflowReducerPartsClosure_2 { parent };
        rt::scoped!(UniquePtrScopeAnalysis, scopes = ScopeAnalysis::analyze(tree));
        let owner_of = DataflowReducerPartsClosure_3 { owner };
        let range = ScopeAnalysis::bindings(scopes.arrow());
        let mut begin = VectorBinding::begin_const(range);
        let end = VectorBinding::end_const(range);
        while !eq_wrap_iter_wrap_iter::<*mut Binding>(begin, end) {
            'next: {
                let binding = *begin.deref() as *const Binding;
                let declared = DataflowReducerPartsClosure_3::call(
                    &raw const owner_of,
                    &raw const (*(*binding).identifier).base.base,
                );
                if declared == none {
                    break 'next;
                }
                let mut begin_2 = VectorIdentifier::begin_const(&raw const (*binding).references);
                let end_2 = VectorIdentifier::end_const(&raw const (*binding).references);
                while !eq_wrap_iter_wrap_iter::<*mut Identifier>(begin_2, end_2) {
                    let reference = *begin_2.deref() as *const Identifier;
                    let used =
                        DataflowReducerPartsClosure_3::call(&raw const owner_of, &raw const (*reference).base.base);
                    if used != none && used != declared {
                        *VectorElementOfImplCorpusTypeAllocator::index(
                            parent,
                            DataflowReducerPartsClosure_2::call(&raw const find, used),
                        ) = DataflowReducerPartsClosure_2::call(&raw const find, declared);
                    }
                    __wrap_iter::<*const *mut Identifier>::inc(&raw mut begin_2);
                }
            }
            __wrap_iter::<*const *mut Binding>::inc(&raw mut begin);
        }
        rt::object!(by_root = MapUsizeVector::construct());
        let mut i: usize = 0;
        while i < VectorStatementPtrAllocator::size(body) {
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(
                MapUsizeVector::index_move_2(by_root, &mut DataflowReducerPartsClosure_2::call(&raw const find, i)),
                i,
            );
            i = i.wrapping_add(1);
        }
        *ret = VectorUsizeVectorAllocator::new();
        let _parts = rt::guard(ret);
        VectorUsizeVectorAllocator::reserve(ret, MapUsizeVector::size(by_root));
        let mut begin_2 = MapUsizeVector::begin(by_root);
        let end_2 = MapUsizeVector::end(by_root);
        while ne::<usize, VectorElementOfImplCorpusTypeAllocator, TreeNodeUsizeVector>(begin_2, end_2) {
            let parts = __map_iterator::<TreeIteratorUsizeVector>::deref(&raw const begin_2);
            let part = &raw mut (*parts).second;
            VectorUsizeVectorAllocator::push_back_move(ret, part);
            __map_iterator::<TreeIteratorUsizeVector>::inc(&raw mut begin_2);
        }
        core::mem::forget(_parts);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducerPartsClosure {
    pub owner: *mut VectorElementOfImplCorpusTypeAllocator,
    pub i: *mut usize,
}

impl DataflowReducerPartsClosure {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        if ((*node).id as usize) < VectorElementOfImplCorpusTypeAllocator::size((*this).owner) {
            *VectorElementOfImplCorpusTypeAllocator::index((*this).owner, (*node).id as usize) = *(*this).i;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducerPartsClosure_2 {
    pub parent: *mut VectorElementOfImplCorpusTypeAllocator,
}

impl DataflowReducerPartsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut x: usize) -> usize {
        while *VectorElementOfImplCorpusTypeAllocator::index((*this).parent, x) != x {
            *VectorElementOfImplCorpusTypeAllocator::index((*this).parent, x) =
                *VectorElementOfImplCorpusTypeAllocator::index(
                    (*this).parent,
                    *VectorElementOfImplCorpusTypeAllocator::index((*this).parent, x),
                );
            x = *VectorElementOfImplCorpusTypeAllocator::index((*this).parent, x);
        }
        x
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducerPartsClosure_3 {
    pub owner: *mut VectorElementOfImplCorpusTypeAllocator,
}

impl DataflowReducerPartsClosure_3 {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) -> usize {
        if !node.is_null() && ((*node).id as usize) < VectorElementOfImplCorpusTypeAllocator::size((*this).owner) {
            *VectorElementOfImplCorpusTypeAllocator::index((*this).owner, (*node).id as usize)
        } else {
            usize::MAX
        }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducerVtable {
    pub destroy: unsafe fn(*mut DataflowReducer),
    pub delete: unsafe fn(*mut DataflowReducer),
    pub description: unsafe fn(*const DataflowReducer) -> basic_string_view<i8, CharTraitsI8>,
    pub reduce: unsafe fn(*mut DataflowReducer, *mut MinimizationHelper) -> i32,
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
impl json_parser::Construct for DataflowReducer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { DataflowReducer::construct(this) }
}

#[cfg(feature = "redline")]
impl Call for DataflowReducerPartsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) { DataflowReducerPartsClosure::call(this, node) }
}

/// Removes statements: chunks first, then single statements, outermost
/// lists first. The workhorse; most of the size reduction comes from here.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementRemover {
    pub base: Reducer,
}

#[cfg(feature = "redline")]
impl StatementRemover {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"statements".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::construct(
                this as *mut Reducer,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"remove statements (chunks, then one by one)".as_ptr(),
                    __size: 43,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const STATEMENT_REMOVER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted = Self::prune_unreferenced_declarations(helper);
        rt::scoped!(UnorderedSetStatementPtrVectorPtrEqualTo, done = UnorderedSetStatementPtrVectorPtrEqualTo::new());
        while !MinimizationHelper::budget_exhausted(helper) {
            let mut list: *mut VectorStatementPtrAllocator = std::ptr::null_mut::<VectorStatementPtrAllocator>();
            {
                rt::object!(
                    VectorStatementPtrVectorPtrAllocator,
                    range = collect_statement_lists(Tree::root(MinimizationHelper::tree(helper)) as *mut Node)
                );
                for candidate in rt::values(
                    VectorStatementPtrVectorPtrAllocator::begin(range).__i,
                    VectorStatementPtrVectorPtrAllocator::end(range).__i,
                ) {
                    if UnorderedSetStatementPtrVectorPtrEqualTo::count(&raw const done, &raw const candidate) == 0 {
                        list = candidate;
                        break;
                    }
                }
            }
            if list.is_null() {
                break;
            }
            UnorderedSetStatementPtrVectorPtrEqualTo::insert_x(&raw mut done, &raw const list);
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
        if body.is_null() || VectorStatementPtrAllocator::size(body) < 2 {
            return 0;
        }
        rt::scoped!(UniquePtrScopeAnalysis, scopes = ScopeAnalysis::analyze(MinimizationHelper::tree(helper)));
        rt::scoped!(UnorderedSetIdentifier, unreferenced = UnorderedSetIdentifier::new());
        let range = ScopeAnalysis::bindings(scopes.arrow());
        let mut begin = VectorBinding::begin_const(range);
        let end = VectorBinding::end_const(range);
        while !eq_wrap_iter_wrap_iter::<*mut Binding>(begin, end) {
            let binding = *begin.deref() as *const Binding;
            if VectorIdentifier::empty(&raw const (*binding).references) && !(*binding).identifier.is_null() {
                UnorderedSetIdentifier::insert_x(
                    &raw mut unreferenced,
                    &raw const (*binding).identifier as *const *const Identifier,
                );
            }
            __wrap_iter::<*const *mut Binding>::inc(&raw mut begin);
        }
        if UnorderedSetIdentifier::empty(&raw const unreferenced) {
            return 0;
        }
        rt::scoped!(VectorStatementPtrAllocator, kept = VectorStatementPtrAllocator::new());
        VectorStatementPtrAllocator::reserve(&raw mut kept, VectorStatementPtrAllocator::size(body));
        let mut removed_count: usize = 0;
        for stmt in rt::values(VectorStatementPtrAllocator::begin(body).__i, VectorStatementPtrAllocator::end(body).__i)
        {
            let decl = Node::as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(stmt as *mut Node)
                as *const VariableDeclaration;
            let mut all_unreferenced =
                !decl.is_null() && !VectorVariableDeclarator::empty(&raw const (*decl).declarations);
            if all_unreferenced {
                let mut begin_2 = VectorVariableDeclarator::begin_const(&raw const (*decl).declarations);
                let end_2 = VectorVariableDeclarator::end_const(&raw const (*decl).declarations);
                while !eq_wrap_iter_wrap_iter::<*mut VariableDeclarator>(begin_2, end_2) {
                    let d = *begin_2.deref() as *const VariableDeclarator;
                    let id = if !(*d).target.is_null() {
                        Node::as_::<Identifier, { Identifier::KIND as u8 }>((*d).target as *mut Node)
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
                VectorStatementPtrAllocator::push_back(&raw mut kept, stmt);
            }
        }
        if removed_count < 2 || VectorStatementPtrAllocator::empty(&raw const kept) {
            return 0;
        }
        rt::scoped!(VectorStatementPtrAllocator, saved = VectorStatementPtrAllocator::new_move(body));
        VectorStatementPtrAllocator::assign_move(body, &raw mut kept);
        if MinimizationHelper::test(helper) {
            return 1;
        }
        VectorStatementPtrAllocator::assign_move(body, &raw mut saved);
        0
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementRemoverVtable {
    pub destroy: unsafe fn(*mut StatementRemover),
    pub delete: unsafe fn(*mut StatementRemover),
    pub description: unsafe fn(*const StatementRemover) -> basic_string_view<i8, CharTraitsI8>,
    pub reduce: unsafe fn(*mut StatementRemover, *mut MinimizationHelper) -> i32,
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
impl json_parser::Construct for StatementRemover {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { StatementRemover::construct(this) }
}

/// Replaces a compound statement by (parts of) its body: `if (c) { S }` by
/// `S`, a loop by its body, `try { S } catch {}` by `S`, an IIFE by its
/// statements, and so on. Exposes nested statements to StatementRemover.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unwrapper {
    pub base: Reducer,
}

#[cfg(feature = "redline")]
impl Unwrapper {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"unwrap".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::construct(
                this as *mut Reducer,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"replace blocks, ifs, loops, try, IIFEs by their bodies".as_ptr(),
                    __size: 54,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const UNWRAPPER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted: i32 = 0;
        rt::scoped!(UnorderedSetStatementPtrEqualTo, failed = UnorderedSetStatementPtrEqualTo::new());
        let mut progress = true;
        while progress && !MinimizationHelper::budget_exhausted(helper) {
            progress = false;
            'restart: {
                {
                    rt::object!(
                        VectorStatementPtrVectorPtrAllocator,
                        range = collect_statement_lists(Tree::root(MinimizationHelper::tree(helper)) as *mut Node)
                    );
                    for list in rt::values(
                        VectorStatementPtrVectorPtrAllocator::begin(range).__i,
                        VectorStatementPtrVectorPtrAllocator::end(range).__i,
                    ) {
                        let mut i: usize = 0;
                        while i < VectorStatementPtrAllocator::size(list)
                            && !MinimizationHelper::budget_exhausted(helper)
                        {
                            'next: {
                                let statement = *VectorStatementPtrAllocator::index(list, i);
                                if UnorderedSetStatementPtrEqualTo::count(&raw const failed, &raw const statement) != 0
                                {
                                    break 'next;
                                }
                                rt::scoped!(
                                    VectorStatementPtrVectorAllocator,
                                    alternatives = VectorStatementPtrVectorAllocator::new()
                                );
                                Self::alternatives(MinimizationHelper::tree(helper), statement, &raw mut alternatives);
                                if VectorStatementPtrVectorAllocator::empty(&raw const alternatives) {
                                    break 'next;
                                }
                                let mut kept = false;
                                for replacement in rt::each(
                                    VectorStatementPtrVectorAllocator::begin(&raw mut alternatives).__i,
                                    VectorStatementPtrVectorAllocator::end(&raw mut alternatives).__i,
                                ) {
                                    VectorStatementPtrAllocator::erase_ptr___wrap_iter(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::from_ptr(
                                            VectorStatementPtrAllocator::begin(list).add(i as isize),
                                        ),
                                    );
                                    VectorStatementPtrAllocator::insert_with_last_ptr___wrap_iter_ptr___wrap_iter(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::from_ptr(
                                            VectorStatementPtrAllocator::begin(list).add(i as isize),
                                        ),
                                        VectorStatementPtrAllocator::begin_const(replacement),
                                        VectorStatementPtrAllocator::end_const(replacement),
                                    );
                                    if MinimizationHelper::test(helper) {
                                        kept = true;
                                        break;
                                    }
                                    VectorStatementPtrAllocator::erase_wrap_iter(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::from_ptr(
                                            VectorStatementPtrAllocator::begin(list).add(i as isize),
                                        ),
                                        __wrap_iter::<*const *mut Statement>::from_ptr(
                                            VectorStatementPtrAllocator::begin(list)
                                                .add(i.wrapping_add(VectorStatementPtrAllocator::size(replacement))
                                                    as isize),
                                        ),
                                    );
                                    VectorStatementPtrAllocator::insert(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::from_ptr(
                                            VectorStatementPtrAllocator::begin(list).add(i as isize),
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
                                UnorderedSetStatementPtrEqualTo::insert_x(&raw mut failed, &raw const statement);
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
    pub unsafe fn alternatives(
        tree: *mut Tree,
        statement: *mut Statement,
        out: *mut VectorStatementPtrVectorAllocator,
    ) {
        match (*statement).base.kind {
            NodeKind::BlockStatement => {
                VectorStatementPtrVectorAllocator::push_back_vector(
                    out,
                    &raw const (*Node::cast::<BlockStatement>(statement as *mut Node)).body,
                );
            }
            NodeKind::IfStatement => {
                let n = Node::cast::<IfStatement>(statement as *mut Node);
                VectorStatementPtrVectorAllocator::emplace_back_3(out);
                body_statements((*n).consequent, VectorStatementPtrVectorAllocator::back(out));
                if !(*n).alternate.is_null() {
                    VectorStatementPtrVectorAllocator::emplace_back_3(out);
                    body_statements((*n).alternate, VectorStatementPtrVectorAllocator::back(out));
                }
            }
            NodeKind::WhileStatement => {
                VectorStatementPtrVectorAllocator::emplace_back_3(out);
                body_statements(
                    (*Node::cast::<WhileStatement>(statement as *mut Node)).body,
                    VectorStatementPtrVectorAllocator::back(out),
                );
            }
            NodeKind::DoWhileStatement => {
                VectorStatementPtrVectorAllocator::emplace_back_3(out);
                body_statements(
                    (*Node::cast::<DoWhileStatement>(statement as *mut Node)).body,
                    VectorStatementPtrVectorAllocator::back(out),
                );
            }
            NodeKind::ForStatement => {
                let n = Node::cast::<ForStatement>(statement as *mut Node);
                VectorStatementPtrVectorAllocator::emplace_back_3(out);
                if !(*n).init.is_null() {
                    if (*(*n).init).is_statement() {
                        VectorStatementPtrAllocator::push_back_move_move(
                            VectorStatementPtrVectorAllocator::back(out),
                            (*n).init as *mut Statement,
                        );
                    } else if (*(*n).init).is_expression() {
                        VectorStatementPtrAllocator::push_back_move_move(
                            VectorStatementPtrVectorAllocator::back(out),
                            expr_stmt(tree, (*n).init as *mut Expression) as *mut Statement,
                        );
                    }
                }
                body_statements((*n).body, VectorStatementPtrVectorAllocator::back(out));
            }
            NodeKind::ForInStatement | NodeKind::ForOfStatement => {
                let fi = Node::as_::<ForInStatement, { ForInStatement::KIND as u8 }>(statement as *mut Node);
                let left: *mut Node;
                let right: *mut Expression;
                let body: *mut Statement;
                if !fi.is_null() {
                    left = (*fi).left;
                    right = (*fi).right;
                    body = (*fi).body;
                } else {
                    let fo = Node::cast::<ForOfStatement>(statement as *mut Node);
                    left = (*fo).left;
                    right = (*fo).right;
                    body = (*fo).body;
                }
                VectorStatementPtrVectorAllocator::emplace_back_3(out);
                // Keep the data flow: bind the loop variable to the iterated value.
                let decl = Node::as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(left);
                if !decl.is_null() {
                    if VectorVariableDeclarator::size(&raw const (*decl).declarations) == 1
                        && (**VectorVariableDeclarator::index(&raw mut (*decl).declarations, 0)).init.is_null()
                    {
                        let bound = Tree::make_2::<VariableDeclaration>(tree, -1, -1);
                        (*bound).declaration_kind = if matches!((*decl).declaration_kind, VariableKind::Const) {
                            VariableKind::Let
                        } else {
                            (*decl).declaration_kind
                        };
                        let declarator = Tree::make::<VariableDeclarator>(tree, -1, -1);
                        (*declarator).target =
                            (**VectorVariableDeclarator::index(&raw mut (*decl).declarations, 0)).target;
                        (*declarator).init = right;
                        VectorVariableDeclarator::push_back(&raw mut (*bound).declarations, declarator);
                        VectorStatementPtrAllocator::push_back_move_move(
                            VectorStatementPtrVectorAllocator::back(out),
                            bound as *mut Statement,
                        );
                    }
                } else if (*left).is_expression() {
                    VectorStatementPtrAllocator::push_back_move_move(
                        VectorStatementPtrVectorAllocator::back(out),
                        expr_stmt(
                            tree,
                            assign(tree, left as *mut Expression, right, AssignOp::Assign) as *mut Expression,
                        ) as *mut Statement,
                    );
                }
                body_statements(body, VectorStatementPtrVectorAllocator::back(out));
            }
            NodeKind::TryStatement => {
                let n = Node::cast::<TryStatement>(statement as *mut Node);
                VectorStatementPtrVectorAllocator::emplace_back_statement(out, &raw mut (*(*n).block).body);
                if !(*n).finalizer.is_null() {
                    VectorStatementPtrAllocator::insert_with_last(
                        VectorStatementPtrVectorAllocator::back(out),
                        __wrap_iter::<*const *mut Statement>::from_ptr(VectorStatementPtrAllocator::end(
                            VectorStatementPtrVectorAllocator::back(out),
                        )),
                        VectorStatementPtrAllocator::begin(&raw mut (*(*n).finalizer).body),
                        VectorStatementPtrAllocator::end(&raw mut (*(*n).finalizer).body),
                    );
                }
                if !(*n).handler.is_null()
                    && !VectorStatementPtrAllocator::empty(&raw const (*(*(*n).handler).body).body)
                {
                    VectorStatementPtrVectorAllocator::emplace_back_statement(
                        out,
                        &raw mut (*(*(*n).handler).body).body,
                    );
                }
            }
            NodeKind::LabeledStatement => {
                VectorStatementPtrVectorAllocator::emplace_back_3(out);
                body_statements(
                    (*Node::cast::<LabeledStatement>(statement as *mut Node)).body,
                    VectorStatementPtrVectorAllocator::back(out),
                );
            }
            NodeKind::WithStatement => {
                VectorStatementPtrVectorAllocator::emplace_back_3(out);
                body_statements(
                    (*Node::cast::<WithStatement>(statement as *mut Node)).body,
                    VectorStatementPtrVectorAllocator::back(out),
                );
            }
            NodeKind::SwitchStatement => {
                let n = Node::cast::<SwitchStatement>(statement as *mut Node);
                VectorStatementPtrVectorAllocator::emplace_back_3(out);
                for c in rt::values(
                    VectorSwitchCase::begin(&raw mut (*n).cases).__i,
                    VectorSwitchCase::end(&raw mut (*n).cases).__i,
                ) {
                    for s in rt::values(
                        VectorStatementPtrAllocator::begin(&raw mut (*c).consequent).__i,
                        VectorStatementPtrAllocator::end(&raw mut (*c).consequent).__i,
                    ) {
                        if !is_unlabeled_break(s) {
                            VectorStatementPtrAllocator::push_back(VectorStatementPtrVectorAllocator::back(out), s);
                        }
                    }
                }
            }
            NodeKind::ExpressionStatement => {
                // IIFE: (function () { S })() or (() => { S })().
                let expression = (*Node::cast::<ExpressionStatement>(statement as *mut Node)).expression;
                let call = Node::as_::<CallExpression, { CallExpression::KIND as u8 }>(expression as *mut Node);
                if call.is_null() || !VectorExpressionPtrAllocator::empty(&raw const (*call).arguments) {
                    return;
                }
                let mut fn_: *mut FunctionData = std::ptr::null_mut::<FunctionData>();
                let f =
                    Node::as_::<FunctionExpression, { FunctionExpression::KIND as u8 }>((*call).callee as *mut Node);
                if !f.is_null() {
                    fn_ = if f.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*f).base_function_data
                    };
                }
                let a = Node::as_::<ArrowFunctionExpression, { ArrowFunctionExpression::KIND as u8 }>(
                    (*call).callee as *mut Node,
                );
                if !a.is_null() {
                    fn_ = if a.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*a).base_function_data
                    };
                }
                if fn_.is_null()
                    || (*fn_).body.is_null()
                    || !VectorExpressionPtrAllocator::empty(&raw const (*fn_).params)
                {
                    return;
                }
                VectorStatementPtrVectorAllocator::emplace_back_statement(out, &raw mut (*(*fn_).body).body);
            }
            _ => {}
        }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnwrapperVtable {
    pub destroy: unsafe fn(*mut Unwrapper),
    pub delete: unsafe fn(*mut Unwrapper),
    pub description: unsafe fn(*const Unwrapper) -> basic_string_view<i8, CharTraitsI8>,
    pub reduce: unsafe fn(*mut Unwrapper, *mut MinimizationHelper) -> i32,
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
impl json_parser::Construct for Unwrapper {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { Unwrapper::construct(this) }
}

/// Shortens lists that are not statement lists: call arguments, array
/// elements, object properties, class members, declarators, parameters.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTrimmer {
    pub base: Reducer,
}

#[cfg(feature = "redline")]
impl ListTrimmer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"lists".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::construct(
                this as *mut Reducer,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"drop call arguments, array elements, properties, parameters".as_ptr(),
                    __size: 59,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const LIST_TRIMMER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted: i32 = 0;
        let mut visit = ListTrimmerReduceClosure { helper, accepted: &raw mut accepted };
        walk::<ListTrimmerReduceClosure>(Tree::root(MinimizationHelper::tree(helper)) as *mut Node, &raw mut visit);
        accepted
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTrimmerReduceClosure {
    pub helper: *mut MinimizationHelper,
    pub accepted: *mut i32,
}

#[cfg(feature = "redline")]
impl ListTrimmerReduceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        if MinimizationHelper::budget_exhausted((*this).helper) {
            return;
        }
        match (*node).kind {
            NodeKind::CallExpression => {
                let v = trim_list::<Expression>(
                    &raw mut (*Node::cast::<CallExpression>(node)).arguments,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::NewExpression => {
                let v =
                    trim_list::<Expression>(&raw mut (*Node::cast::<NewExpression>(node)).arguments, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::ArrayExpression => {
                let v = trim_list::<Expression>(
                    &raw mut (*Node::cast::<ArrayExpression>(node)).elements,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::ObjectExpression => {
                let v =
                    trim_list::<Node>(&raw mut (*Node::cast::<ObjectExpression>(node)).properties, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::ClassBody => {
                let v = trim_list::<Node>(&raw mut (*Node::cast::<ClassBody>(node)).members, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::VariableDeclaration => {
                let v = trim_list::<VariableDeclarator>(
                    &raw mut (*Node::cast::<VariableDeclaration>(node)).declarations,
                    1,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::SequenceExpression => {
                let v = trim_list::<Expression>(
                    &raw mut (*Node::cast::<SequenceExpression>(node)).expressions,
                    1,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::SwitchStatement => {
                let v =
                    trim_list::<SwitchCase>(&raw mut (*Node::cast::<SwitchStatement>(node)).cases, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::FunctionDeclaration => {
                let v = trim_trailing(
                    &raw mut (*Node::cast::<FunctionDeclaration>(node)).base_function_data.params,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::FunctionExpression => {
                let v = trim_trailing(
                    &raw mut (*Node::cast::<FunctionExpression>(node)).base_function_data.params,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            NodeKind::ArrowFunctionExpression => {
                let v = trim_trailing(
                    &raw mut (*Node::cast::<ArrowFunctionExpression>(node)).base_function_data.params,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v);
            }
            _ => {}
        }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTrimmerVtable {
    pub destroy: unsafe fn(*mut ListTrimmer),
    pub delete: unsafe fn(*mut ListTrimmer),
    pub description: unsafe fn(*const ListTrimmer) -> basic_string_view<i8, CharTraitsI8>,
    pub reduce: unsafe fn(*mut ListTrimmer, *mut MinimizationHelper) -> i32,
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
impl json_parser::Construct for ListTrimmer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ListTrimmer::construct(this) }
}

#[cfg(feature = "redline")]
impl Call for ListTrimmerReduceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) { ListTrimmerReduceClosure::call(this, node) }
}

#[cfg(feature = "redline")]
pub static EXPRESSIONS_MAX_CALL_ARGUMENTS: rt::Global<Tunable> = rt::Global::zeroed();

#[cfg(feature = "redline")]
pub unsafe fn start_expressions_max_call_arguments() {
    Tunable::construct(
        EXPRESSIONS_MAX_CALL_ARGUMENTS.p(),
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"minimizer.expressions.max_call_arguments".as_ptr(),
            __size: 40,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        8.0,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"leading arguments of a call or `new` that are tried as its replacement (the callee always is)"
                .as_ptr(),
            __size: 93,
            _of: std::marker::PhantomData,
        },
    );
}

/// Replaces expressions by one of their operands or by a constant:
/// `a + f(b)` -> `a`, `f(b)` -> `b`, `o.p.q` -> `o.p`, `x ? y : z` -> `y`,
/// anything -> `0` / `undefined`.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier {
    pub base: Reducer,
}

#[cfg(feature = "redline")]
impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Reducer::destroy(this as *mut Reducer); }
}

/// An expression slot in value position. `loop_test` marks the condition of
/// a loop, which must only be replaced by something that terminates it.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierSlot {
    pub field: *mut *mut Node,
    pub loop_test: bool,
}

#[cfg(feature = "redline")]
impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"expressions".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::construct(
                this as *mut Reducer,
                t.live(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"replace expressions by an operand or a constant".as_ptr(),
                    __size: 47,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const EXPRESSION_SIMPLIFIER_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted: i32 = 0;
        // (slot, alternative index) pairs that were already rejected.
        rt::scoped!(UnorderedSetUsize, failed = UnorderedSetUsize::new());
        let mut progress = true;
        while progress && !MinimizationHelper::budget_exhausted(helper) {
            progress = false;
            let mut slots = rt::room!(VectorExpressionSimplifierSlot);
            Self::collect_slots(&raw mut slots, Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
            let _slots = rt::guard(&raw mut slots);
            for s in rt::each(
                VectorExpressionSimplifierSlot::begin(&raw mut slots).__i,
                VectorExpressionSimplifierSlot::end(&raw mut slots).__i,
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
                let mut alternatives = rt::room!(VectorExpressionPtrAllocator);
                if (*s).loop_test {
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        &raw mut alternatives,
                        initializer_list::<*mut Expression> {
                            __begin: &[num(MinimizationHelper::tree(helper), 0.0) as *mut Expression]
                                as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size: 1,
                        },
                    );
                } else {
                    Self::alternatives(&raw mut alternatives, MinimizationHelper::tree(helper), current);
                }
                let _alternatives = rt::guard(&raw mut alternatives);
                let mut alt: usize = 0;
                'outer: while alt < VectorExpressionPtrAllocator::size(&raw const alternatives) {
                    'next: {
                        // Slots are 8-byte aligned pointers; 4 bits hold the index of
                        // any alternative (at most max_call_arguments + 3 of them).
                        let key = (slot as usize).wrapping_mul(16).wrapping_add(alt);
                        if UnorderedSetUsize::count(&raw const failed, &raw const key) != 0 {
                            break 'next;
                        }
                        *slot = *VectorExpressionPtrAllocator::index(&raw mut alternatives, alt) as *mut Node;
                        if MinimizationHelper::test(helper) {
                            accepted = accepted.wrapping_add(1);
                            progress = true;
                            break 'outer;
                        }
                        *slot = current as *mut Node;
                        UnorderedSetUsize::insert_x(&raw mut failed, &raw const key);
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
    pub unsafe fn collect_slots(ret: *mut VectorExpressionSimplifierSlot, root: *mut Node) {
        *ret = VectorExpressionSimplifierSlot::new();
        let _slots = rt::guard(ret);
        let mut add = ExpressionSimplifierCollectSlotsClosure { slots: ret };
        let mut add_loop_test = ExpressionSimplifierCollectSlotsClosure_3 { slots: ret };
        let mut add_list = ExpressionSimplifierCollectSlotsClosure_4 { add: &raw mut add };
        let mut visit = ExpressionSimplifierCollectSlotsClosure_2 {
            add: &raw mut add,
            add_loop_test: &raw mut add_loop_test,
            add_list: &raw mut add_list,
        };
        walk::<ExpressionSimplifierCollectSlotsClosure_2>(root, &raw mut visit);
        core::mem::forget(_slots);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierCollectSlotsClosure {
    pub slots: *mut VectorExpressionSimplifierSlot,
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierCollectSlotsClosure_3 {
    pub slots: *mut VectorExpressionSimplifierSlot,
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierCollectSlotsClosure_4 {
    pub add: *mut ExpressionSimplifierCollectSlotsClosure,
}

#[cfg(feature = "redline")]
impl ExpressionSimplifierCollectSlotsClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, list: *mut VectorExpressionPtrAllocator) {
        for e in rt::each(VectorExpressionPtrAllocator::begin(list).__i, VectorExpressionPtrAllocator::end(list).__i) {
            ExpressionSimplifierCollectSlotsClosure::call((*this).add, e);
        }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierCollectSlotsClosure_2 {
    pub add: *mut ExpressionSimplifierCollectSlotsClosure,
    pub add_loop_test: *mut ExpressionSimplifierCollectSlotsClosure_3,
    pub add_list: *mut ExpressionSimplifierCollectSlotsClosure_4,
}

#[cfg(feature = "redline")]
impl ExpressionSimplifierCollectSlotsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        match (*node).kind {
            NodeKind::ExpressionStatement => {
                let n = Node::cast::<ExpressionStatement>(node);
                if !(*n).is_directive {
                    ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).expression);
                }
            }
            NodeKind::VariableDeclarator => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<VariableDeclarator>(node)).init,
                );
            }
            NodeKind::ReturnStatement => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<ReturnStatement>(node)).argument,
                );
            }
            NodeKind::ThrowStatement => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<ThrowStatement>(node)).argument,
                );
            }
            NodeKind::IfStatement => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<IfStatement>(node)).test,
                );
            }
            NodeKind::WhileStatement => {
                ExpressionSimplifierCollectSlotsClosure_3::call(
                    (*this).add_loop_test,
                    &raw mut (*Node::cast::<WhileStatement>(node)).test,
                );
            }
            NodeKind::DoWhileStatement => {
                ExpressionSimplifierCollectSlotsClosure_3::call(
                    (*this).add_loop_test,
                    &raw mut (*Node::cast::<DoWhileStatement>(node)).test,
                );
            }
            NodeKind::ForStatement => {
                // The update expression is deliberately left alone: `i++` -> `0`
                // is an infinite loop whenever the test still depends on `i`.
                ExpressionSimplifierCollectSlotsClosure_3::call(
                    (*this).add_loop_test,
                    &raw mut (*Node::cast::<ForStatement>(node)).test,
                );
            }
            NodeKind::ForInStatement => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<ForInStatement>(node)).right,
                );
            }
            NodeKind::ForOfStatement => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<ForOfStatement>(node)).right,
                );
            }
            NodeKind::SwitchStatement => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<SwitchStatement>(node)).discriminant,
                );
            }
            NodeKind::SwitchCase => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<SwitchCase>(node)).test,
                );
            }
            NodeKind::CallExpression => {
                ExpressionSimplifierCollectSlotsClosure_4::call(
                    (*this).add_list,
                    &raw mut (*Node::cast::<CallExpression>(node)).arguments,
                );
            }
            NodeKind::NewExpression => {
                ExpressionSimplifierCollectSlotsClosure_4::call(
                    (*this).add_list,
                    &raw mut (*Node::cast::<NewExpression>(node)).arguments,
                );
            }
            NodeKind::NativeCallExpression => {
                ExpressionSimplifierCollectSlotsClosure_4::call(
                    (*this).add_list,
                    &raw mut (*Node::cast::<NativeCallExpression>(node)).arguments,
                );
            }
            NodeKind::BinaryExpression => {
                let n = Node::cast::<BinaryExpression>(node);
                ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).left);
                ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).right);
            }
            NodeKind::LogicalExpression => {
                let n = Node::cast::<LogicalExpression>(node);
                ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).left);
                ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).right);
            }
            NodeKind::AssignmentExpression => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<AssignmentExpression>(node)).right,
                );
            }
            NodeKind::UnaryExpression => {
                let n = Node::cast::<UnaryExpression>(node);
                if !matches!((*n).op, UnaryOp::Delete) {
                    ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).argument);
                }
            }
            NodeKind::MemberExpression => {
                let n = Node::cast::<MemberExpression>(node);
                if (*n).computed {
                    ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).property);
                }
            }
            NodeKind::ConditionalExpression => {
                let n = Node::cast::<ConditionalExpression>(node);
                ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).test);
                ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).consequent);
                ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*n).alternate);
            }
            NodeKind::ArrayExpression => {
                ExpressionSimplifierCollectSlotsClosure_4::call(
                    (*this).add_list,
                    &raw mut (*Node::cast::<ArrayExpression>(node)).elements,
                );
            }
            NodeKind::ObjectExpression => {
                let range = &raw mut (*Node::cast::<ObjectExpression>(node)).properties;
                for member in
                    rt::values(VectorNodePtrAllocator::begin(range).__i, VectorNodePtrAllocator::end(range).__i)
                {
                    let property = Node::as_::<Property, { Property::KIND as u8 }>(member);
                    if property.is_null()
                        || !matches!((*property).property_kind, PropertyKind::Init)
                        || (*property).shorthand
                        || (*property).method
                    {
                        continue;
                    }
                    ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*property).value);
                    if (*property).computed {
                        ExpressionSimplifierCollectSlotsClosure::call((*this).add, &raw mut (*property).key);
                    }
                }
            }
            NodeKind::SpreadElement => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<SpreadElement>(node)).argument,
                );
            }
            NodeKind::AwaitExpression => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<AwaitExpression>(node)).argument,
                );
            }
            NodeKind::YieldExpression => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<YieldExpression>(node)).argument,
                );
            }
            NodeKind::SequenceExpression => {
                ExpressionSimplifierCollectSlotsClosure_4::call(
                    (*this).add_list,
                    &raw mut (*Node::cast::<SequenceExpression>(node)).expressions,
                );
            }
            NodeKind::TemplateLiteral => {
                ExpressionSimplifierCollectSlotsClosure_4::call(
                    (*this).add_list,
                    &raw mut (*Node::cast::<TemplateLiteral>(node)).expressions,
                );
            }
            NodeKind::ArrowFunctionExpression => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<ArrowFunctionExpression>(node)).base_function_data.expression_body,
                );
            }
            NodeKind::PropertyDefinition => {
                ExpressionSimplifierCollectSlotsClosure::call(
                    (*this).add,
                    &raw mut (*Node::cast::<PropertyDefinition>(node)).value,
                );
            }
            _ => {}
        }
    }
}

#[cfg(feature = "redline")]
impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn alternatives(ret: *mut VectorExpressionPtrAllocator, tree: *mut Tree, e: *mut Expression) {
        *ret = VectorExpressionPtrAllocator::new();
        let _out = rt::guard(ret);
        let operand = AlternativesClosure { out: ret };
        match (*e).base.kind {
            NodeKind::BinaryExpression => {
                let n = Node::cast::<BinaryExpression>(e as *mut Node);
                AlternativesClosure::call(&raw const operand, (*n).left);
                AlternativesClosure::call(&raw const operand, (*n).right);
            }
            NodeKind::LogicalExpression => {
                let n = Node::cast::<LogicalExpression>(e as *mut Node);
                AlternativesClosure::call(&raw const operand, (*n).left);
                AlternativesClosure::call(&raw const operand, (*n).right);
            }
            NodeKind::ConditionalExpression => {
                let n = Node::cast::<ConditionalExpression>(e as *mut Node);
                AlternativesClosure::call(&raw const operand, (*n).consequent);
                AlternativesClosure::call(&raw const operand, (*n).alternate);
            }
            NodeKind::CallExpression => {
                let n = Node::cast::<CallExpression>(e as *mut Node);
                let max_args = Tunable::as_int(EXPRESSIONS_MAX_CALL_ARGUMENTS.p()) as usize;
                let mut i: usize = 0;
                while i < VectorExpressionPtrAllocator::size(&raw const (*n).arguments) && i < max_args {
                    AlternativesClosure::call(
                        &raw const operand,
                        *VectorExpressionPtrAllocator::index(&raw mut (*n).arguments, i),
                    );
                    i += 1;
                }
                AlternativesClosure::call(&raw const operand, (*n).callee);
            }
            NodeKind::NewExpression => {
                let n = Node::cast::<NewExpression>(e as *mut Node);
                let max_args = Tunable::as_int(EXPRESSIONS_MAX_CALL_ARGUMENTS.p()) as usize;
                let mut i: usize = 0;
                while i < VectorExpressionPtrAllocator::size(&raw const (*n).arguments) && i < max_args {
                    AlternativesClosure::call(
                        &raw const operand,
                        *VectorExpressionPtrAllocator::index(&raw mut (*n).arguments, i),
                    );
                    i += 1;
                }
            }
            NodeKind::MemberExpression => {
                AlternativesClosure::call(&raw const operand, (*Node::cast::<MemberExpression>(e as *mut Node)).object);
            }
            NodeKind::UnaryExpression => {
                AlternativesClosure::call(
                    &raw const operand,
                    (*Node::cast::<UnaryExpression>(e as *mut Node)).argument,
                );
            }
            NodeKind::AwaitExpression => {
                AlternativesClosure::call(
                    &raw const operand,
                    (*Node::cast::<AwaitExpression>(e as *mut Node)).argument,
                );
            }
            NodeKind::YieldExpression => {
                AlternativesClosure::call(
                    &raw const operand,
                    (*Node::cast::<YieldExpression>(e as *mut Node)).argument,
                );
            }
            NodeKind::AssignmentExpression => {
                AlternativesClosure::call(
                    &raw const operand,
                    (*Node::cast::<AssignmentExpression>(e as *mut Node)).right,
                );
            }
            NodeKind::SequenceExpression => {
                let n = Node::cast::<SequenceExpression>(e as *mut Node);
                if !VectorExpressionPtrAllocator::empty(&raw const (*n).expressions) {
                    AlternativesClosure::call(
                        &raw const operand,
                        *VectorExpressionPtrAllocator::back(&raw mut (*n).expressions),
                    );
                }
            }
            NodeKind::ChainExpression => {
                AlternativesClosure::call(
                    &raw const operand,
                    (*Node::cast::<ChainExpression>(e as *mut Node)).expression,
                );
            }
            NodeKind::TaggedTemplateExpression => {
                AlternativesClosure::call(
                    &raw const operand,
                    (*Node::cast::<TaggedTemplateExpression>(e as *mut Node)).quasi as *mut Expression,
                );
            }
            _ => {}
        }
        if !(*e).base.is::<{ FunctionExpression::KIND as u8 }>()
            && !(*e).base.is::<{ ArrowFunctionExpression::KIND as u8 }>()
            && !(*e).base.is::<{ ClassExpression::KIND as u8 }>()
        {
            VectorExpressionPtrAllocator::push_back_move_move(ret, num(tree, 0.0) as *mut Expression);
        }
        core::mem::forget(_out);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlternativesClosure {
    pub out: *mut VectorExpressionPtrAllocator,
}

#[cfg(feature = "redline")]
impl AlternativesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *mut Expression) {
        if ExpressionSimplifier::is_value_operand(candidate) {
            VectorExpressionPtrAllocator::push_back((*this).out, candidate);
        }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierVtable {
    pub destroy: unsafe fn(*mut ExpressionSimplifier),
    pub delete: unsafe fn(*mut ExpressionSimplifier),
    pub description: unsafe fn(*const ExpressionSimplifier) -> basic_string_view<i8, CharTraitsI8>,
    pub reduce: unsafe fn(*mut ExpressionSimplifier, *mut MinimizationHelper) -> i32,
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
impl json_parser::Construct for ExpressionSimplifier {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ExpressionSimplifier::construct(this) }
}

#[cfg(feature = "redline")]
impl Call for ExpressionSimplifierCollectSlotsClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) { ExpressionSimplifierCollectSlotsClosure_2::call(this, node) }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, options: T);
}

#[cfg(feature = "redline")]
impl Minimizer {
    // ---------------------------------------------------------------------------
    // Minimizer

    pub unsafe fn construct(this: *mut Self, options: MinimizerOptions) {
        (*this).options = options;
        Self::create_default_reducers(&raw mut (*this).reducers);
    }
}

#[cfg(feature = "redline")]
impl Construct<MinimizerOptions> for Minimizer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, options: MinimizerOptions) { Minimizer::construct(this, options) }
}

#[cfg(feature = "redline")]
impl Minimizer {
    pub unsafe fn destroy(this: *mut Self) { VectorReducerUniquePtrAllocator::destroy_2(&raw mut (*this).reducers); }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for Minimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Minimizer::destroy(this) }
}

#[cfg(feature = "redline")]
impl Minimizer {
    /// Every reducer (the components), in registration order.
    pub unsafe fn create_default_reducers(ret: *mut VectorReducerUniquePtrAllocator) {
        *ret = VectorReducerUniquePtrAllocator::new();
        let _reducers = rt::guard(ret);
        VectorReducerUniquePtrAllocator::push_back_move(
            ret,
            &mut rt::scoped(UniquePtrReducer::from_unique_ptr::<UniquePtrStatementRemover, StatementRemover>(
                &mut rt::scoped(make_unique_2::<StatementRemover>()).0,
            ))
            .0,
        );
        VectorReducerUniquePtrAllocator::push_back_move(
            ret,
            &mut rt::scoped(UniquePtrReducer::from_unique_ptr::<UniquePtrUnwrapper, Unwrapper>(
                &mut rt::scoped(make_unique_2::<Unwrapper>()).0,
            ))
            .0,
        );
        VectorReducerUniquePtrAllocator::push_back_move(
            ret,
            &mut rt::scoped(UniquePtrReducer::from_unique_ptr::<UniquePtrListTrimmer, ListTrimmer>(
                &mut rt::scoped(make_unique_2::<ListTrimmer>()).0,
            ))
            .0,
        );
        VectorReducerUniquePtrAllocator::push_back_move(
            ret,
            &mut rt::scoped(UniquePtrReducer::from_unique_ptr::<UniquePtrExpressionSimplifier, ExpressionSimplifier>(
                &mut rt::scoped(make_unique_2::<ExpressionSimplifier>()).0,
            ))
            .0,
        );
        // Not in the default order (see default_order): on crash reproducers they
        // reach the same result as `statements` with 5-12% more tests. Enable
        // them with stages.minimize.reducers or `minimize --reducer=`.
        VectorReducerUniquePtrAllocator::push_back_move(
            ret,
            &mut rt::scoped(UniquePtrReducer::from_unique_ptr::<UniquePtrTruncator, Truncator>(
                &mut rt::scoped(make_unique_2::<Truncator>()).0,
            ))
            .0,
        );
        VectorReducerUniquePtrAllocator::push_back_move(
            ret,
            &mut rt::scoped(UniquePtrReducer::from_unique_ptr::<UniquePtrDataflowReducer, DataflowReducer>(
                &mut rt::scoped(make_unique_2::<DataflowReducer>()).0,
            ))
            .0,
        );
        core::mem::forget(_reducers);
    }

    /// The reducers minimize() runs when no order is configured, in order.
    pub unsafe fn default_order() -> *const VectorStringViewAllocator {
        // Never deleted: no destructor runs when the process exits.
        if DEFAULT_ORDER_ORDER_GUARD.begin() {
            *DEFAULT_ORDER_ORDER.start() = {
                let p = rt::operator_new(size_of::<VectorStringViewAllocator>()) as *mut VectorStringViewAllocator;
                let t: [basic_string_view<i8, CharTraitsI8>; 4] = [
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"statements".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"unwrap".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"lists".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"expressions".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                ];
                VectorStringViewAllocator::construct_from_initializer_list(
                    p,
                    InitializerListStringView {
                        __begin: &raw const t as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 4,
                    },
                );
                p
            };
            DEFAULT_ORDER_ORDER_GUARD.end();
        }
        *DEFAULT_ORDER_ORDER.p()
    }
}

/// Never deleted: no destructor runs when the process exits.
pub static DEFAULT_ORDER_ORDER: rt::Late<*const VectorStringViewAllocator> = rt::Late::zeroed();

pub static DEFAULT_ORDER_ORDER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

#[cfg(feature = "redline")]
impl Minimizer {
    pub unsafe fn find(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> *mut Reducer {
        for reducer in rt::each(
            VectorReducerUniquePtrAllocator::begin_const(&raw const (*this).reducers).__i,
            VectorReducerUniquePtrAllocator::end_const(&raw const (*this).reducers).__i,
        ) {
            if eq(name, <basic_string<i8>>::to_string_view(Component::name((*reducer).arrow() as *const Component))) {
                return (*reducer).get();
            }
        }
        std::ptr::null_mut::<Reducer>()
    }

    pub unsafe fn names(ret: *mut VectorStringAllocator, this: *const Self) {
        *ret = VectorStringAllocator::new();
        let _names = rt::guard(ret);
        VectorStringAllocator::reserve(ret, VectorReducerUniquePtrAllocator::size(&raw const (*this).reducers));
        for reducer in rt::each(
            VectorReducerUniquePtrAllocator::begin_const(&raw const (*this).reducers).__i,
            VectorReducerUniquePtrAllocator::end_const(&raw const (*this).reducers).__i,
        ) {
            VectorStringAllocator::push_back_string_basic_string_2(
                ret,
                Component::name((*reducer).arrow() as *const Component),
            );
        }
        core::mem::forget(_names);
    }

    pub unsafe fn components(ret: *mut VectorComponent, this: *const Self) {
        *ret = VectorComponent::new();
        let _components = rt::guard(ret);
        VectorComponent::reserve(ret, VectorReducerUniquePtrAllocator::size(&raw const (*this).reducers));
        for reducer in rt::each(
            VectorReducerUniquePtrAllocator::begin_const(&raw const (*this).reducers).__i,
            VectorReducerUniquePtrAllocator::end_const(&raw const (*this).reducers).__i,
        ) {
            VectorComponent::push_back_move_move(ret, (*reducer).get() as *const Component);
        }
        core::mem::forget(_components);
    }

    /// Minimizes `tree` in place with all reducers. `checker` (optional)
    /// filters candidates the V8 parser rejects before they reach the oracle.
    pub unsafe fn minimize(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const function_3<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
    ) -> MinimizationResult {
        Self::minimize_with_options(this, tree, oracle, checker, &raw const (*this).options)
    }

    pub unsafe fn minimize_with_options(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const function_3<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) -> MinimizationResult {
        rt::scoped!(VectorReducerPtrAllocator, reducers = VectorReducerPtrAllocator::new());
        let range = Self::default_order();
        for name in rt::values(
            VectorStringViewAllocator::begin_const(range).__i,
            VectorStringViewAllocator::end_const(range).__i,
        ) {
            VectorReducerPtrAllocator::push_back_move_move(&raw mut reducers, Self::find(this, name));
        }
        Self::minimize_with_with_options(this, &raw const reducers, tree, oracle, checker, options)
    }

    /// Same with an explicit reducer sequence.
    pub unsafe fn minimize_with(
        this: *const Self,
        reducers: *const VectorReducerPtrAllocator,
        tree: *mut Tree,
        oracle: *const function_3<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
    ) -> MinimizationResult {
        Self::minimize_with_with_options(this, reducers, tree, oracle, checker, &raw const (*this).options)
    }

    pub unsafe fn minimize_with_with_options(
        this: *const Self,
        reducers: *const VectorReducerPtrAllocator,
        tree: *mut Tree,
        oracle: *const function_3<*const basic_string<i8>>,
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
            while i < VectorReducerPtrAllocator::size(reducers) {
                if last_changer == i as i32 {
                    fixed_point = true;
                    break;
                }
                if MinimizationHelper::budget_exhausted(helper) {
                    break;
                }
                let reducer = *VectorReducerPtrAllocator::index_const(reducers, i);
                MinimizationHelper::set_reducer(helper, reducer);
                AtomicBaseTrue::<usize>::post_inc(
                    &raw mut (*Component::stats(reducer as *mut Component)).invocations.base,
                    0,
                );
                let n: i32 = ((**(reducer as *const *const ReducerVtable)).reduce)(reducer, helper);
                AtomicBaseTrue::<usize>::add_assign(
                    &raw mut (*Component::stats(reducer as *mut Component)).produced.base,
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
