// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/minimizer/minimizer.cc, experimental/redline/minimizer/minimizer.h

use std::ptr;
use crate::experimental::redline::base::time_util::{Stopwatch, monotonic_now_us};
use crate::experimental::redline::base::v8_runtime::SyntaxChecker;
use crate::experimental::redline::copies::lib::memory::{
    make_unique_dataflow_reducer, make_unique_expression_simplifier, make_unique_list_trimmer,
    make_unique_statement_remover, make_unique_truncator, make_unique_unwrapper,
};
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
use crate::experimental::redline::fast::scope::ScopeAnalysis;
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::algorithm::{UnwrapIterImplUsizeVector, remove_if, sort_with_comp};
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::map::{MapUsizeVector, ne};
use crate::lib::memory::{ConstructAtChunkSourceChunk, allocator, default_delete, unique_ptr};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::unordered_set::{
    UnorderedSetIdentifier, UnorderedSetStatementEqualTo, UnorderedSetStatementVector, UnorderedSetUsize,
};
use crate::lib::vector::{
    VectorConstructTransaction, VectorReducer, VectorStatement, VectorStatementPtr, VectorUsizeVector, vector,
};
use crate::src::copies::lib::vector::VectorBool;
use rt::{Place as _, Ptr, Text as _};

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
    pub tree: Ptr<Tree>,
    pub oracle: Ptr<function_2<*const string>>,
    pub checker: Ptr<SyntaxChecker>,
    pub options: Ptr<MinimizerOptions>,
    pub reducer: Ptr<Reducer>,
    pub result: MinimizationResult,
    pub start_us: usize,
}

impl MinimizationHelper {
    #[inline]
    pub unsafe fn tree(&self) -> Ptr<Tree> { self.tree }

    #[inline]
    pub unsafe fn set_reducer(&self, reducer: Ptr<Reducer>) { self.m().reducer = reducer; }

    #[inline]
    pub unsafe fn result(&self) -> Ptr<MinimizationResult> { self.result.p() }

    #[inline]
    pub unsafe fn mutable_result(&self) -> Ptr<MinimizationResult> { self.result.p() }
}

/// One minimization strategy (statement removal, block unwrapping, ...).
/// Reducers are Components: `redline minimize --reducer=NAME` runs one alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reducer {
    pub base: Component,
    pub description: string_view,
}

rt::derives!(Reducer, base: Component);

impl Reducer {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ReducerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Component::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, name: Ptr<string>, description: string_view) {
        Component::construct(self, Ptr::to(&mut rt::scoped(string::new_move(name)).0));
        self.m().vptr = Ptr::new(rt::table!(REDUCER_VTABLE));
        self.m().description = description;
    }

    #[inline]
    pub unsafe fn description(&self) -> string_view { self.description }

    /// Applies all reductions this reducer can find, keeping the ones the
    /// oracle accepts. Returns the number of accepted reductions.
    #[inline(always)]
    pub unsafe fn reduce(&self, helper: Ptr<MinimizationHelper>) -> i32 {
        ((*self.p().cast::<Ptr<ReducerVtable>>()).reduce)(self.p().raw(), helper.raw())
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
    type_info: ptr::null(),
    slots: ReducerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { (*p0).description() },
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
    pub unsafe fn reducers(&self) -> Ptr<VectorReducer> { self.reducers.p() }
}

impl rt::Destroy for Minimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Minimizer) { Minimizer::destroy(&*this) }
}

impl MinimizationHelper {
    // ---------------------------------------------------------------------------
    // MinimizationHelper

    pub unsafe fn construct(
        &self,
        tree: Ptr<Tree>,
        oracle: Ptr<function_2<*const string>>,
        checker: Ptr<SyntaxChecker>,
        options: Ptr<MinimizerOptions>,
    ) {
        self.m().tree = tree;
        self.m().oracle = oracle;
        self.m().checker = checker;
        self.m().options = options;
        self.m().reducer = Ptr::null();
        self.m().result = MinimizationResult::new();
        self.m().start_us = monotonic_now_us();
    }

    pub unsafe fn budget_exhausted(&self) -> bool {
        if self.result.tests >= self.options.max_tests {
            return true;
        }
        if self.options.max_time_ms != 0
            && monotonic_now_us().wrapping_sub(self.start_us) / 1000 >= self.options.max_time_ms
        {
            return true;
        }
        false
    }

    /// Prints the tree and asks the oracle whether the property still holds.
    /// Returns false without testing once the budget is exhausted.
    pub unsafe fn test(&self) -> bool {
        if self.budget_exhausted() {
            self.m().result.budget_exhausted = true;
            return false;
        }
        rt::object!(string, source = print(self.tree.root().cast(), Ptr::to(&mut PrintOptions::new())));
        if !self.checker.is_null() {
            rt::scoped!(string, message = string::new());
            if !self.checker.accepts(source.to_basic_string_view(), message.p()) {
                self.m().result.syntax_rejected = self.result.syntax_rejected.wrapping_add(1);
                if !self.reducer.is_null() {
                    self.reducer.stats_mut().invalid.post_inc(0);
                }
                return false;
            }
        }
        self.m().result.tests = self.result.tests.wrapping_add(1);
        let stopwatch = Stopwatch::new();
        let ok = self.oracle.call_2::<_, bool>(source);
        if !self.reducer.is_null() {
            let stats = self.reducer.stats_mut();
            stats.executed.post_inc(0);
            stats.time_us.add_assign(stopwatch.elapsed_us());
            if ok {
                stats.succeeded.post_inc(0);
            } else {
                stats.failed.post_inc(0);
            }
        }
        if ok {
            self.m().result.accepted = self.result.accepted.wrapping_add(1);
        }
        ok
    }
}

// ---------------------------------------------------------------------------
// Tree helpers

pub unsafe fn walk(node: Ptr<Node>, f: impl Fn(Ptr<Node>) + Copy) {
    if node.is_null() {
        return;
    }
    f(node);
    for_each_child_slot(node, move |slot: Ptr<Ptr<Node>>| {
        if !(*slot).is_null() {
            walk(*slot, f);
        }
    });
}

pub unsafe fn statement_list_of(node: Ptr<Node>) -> Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>> {
    match node.kind {
        NodeKind::Program => (*node).cast_mut::<Program>().body.p(),
        NodeKind::BlockStatement => (*node).cast_mut::<BlockStatement>().body.p(),
        NodeKind::SwitchCase => (*node).cast_mut::<SwitchCase>().consequent.p(),
        NodeKind::StaticBlock => (*node).cast_mut::<StaticBlock>().body.p(),
        _ => Ptr::null(),
    }
}

/// Every statement list reachable from `root`, outermost first.
pub unsafe fn collect_statement_lists(ret: Ptr<VectorStatementPtr>, root: Ptr<Node>) {
    *ret.m() = VectorStatementPtr::new();
    let _lists = rt::guard(ret);
    let visit = move |node: Ptr<Node>| {
        let list = statement_list_of(node);
        if !list.is_null() {
            ret.push_back_copy(list);
        }
    };
    walk(root, visit);
    core::mem::forget(_lists);
}

/// The statements of a body: the block's statements or the statement itself.
pub unsafe fn body_statements(body: Ptr<Statement>, out: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>) {
    if body.is_null() {
        return;
    }
    let block = body.as_mut::<BlockStatement, { BlockStatement::KIND as u8 }>();
    if !block.is_null() {
        out.insert_copy_with_last(__wrap_iter::from_ptr(out.end_mut()), block.body.begin_mut(), block.body.end_mut());
    } else {
        out.push_back_copy(body);
    }
}

pub unsafe fn is_unlabeled_break(s: Ptr<Statement>) -> bool {
    let b = s.as_::<BreakStatement, { BreakStatement::KIND as u8 }>();
    !b.is_null() && b.label.is_null()
}

/// Removes a contiguous range of a list, tests, and restores on failure.
/// Returns whether the removal was kept.
pub unsafe fn try_remove_range<T: Copy>(
    list: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
    begin: usize,
    end: usize,
    helper: Ptr<MinimizationHelper>,
) -> bool
where
    VectorConstructTransaction<Ptr<T>, allocator<Ptr<T>>, vector<Ptr<T>, allocator<Ptr<T>>>>: rt::Destroy,
    __split_buffer<Ptr<T>>: rt::Destroy,
    SplitBufferConstructTransaction<Ptr<T>, allocator<Ptr<T>>, __split_buffer<Ptr<T>>>: rt::Destroy,
    vector<Ptr<T>, allocator<Ptr<T>>>: rt::Destroy,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>
        + ConstructAtChunkSourceChunk<Ptr<T>, Ptr<Ptr<T>>, 0, 0, false>,
{
    rt::scoped!(
        vector<Ptr<T>, allocator<Ptr<T>>>,
        removed = vector::with_first_first_wrap_iter(
            list.begin_mut().add(begin as isize),
            list.begin_mut().add(end as isize)
        )
    );
    list.erase_wrap_iter(
        __wrap_iter::from_ptr(list.begin_mut().add(begin as isize)),
        __wrap_iter::from_ptr(list.begin_mut().add(end as isize)),
    );
    if helper.test() {
        return true;
    }
    list.insert_copy_with_last(
        __wrap_iter::from_ptr(list.begin_mut().add(begin as isize)),
        removed.begin_mut(),
        removed.end_mut(),
    );
    false
}

/// Delta-debugging style trimming of a list: tries to remove chunks of
/// halving size, from the end of the list (later elements rarely have
/// dependants). Never shrinks the list below `min_size`.
pub unsafe fn trim_list<T: Copy>(
    list: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>,
    min_size: usize,
    helper: Ptr<MinimizationHelper>,
) -> i32
where
    VectorConstructTransaction<Ptr<T>, allocator<Ptr<T>>, vector<Ptr<T>, allocator<Ptr<T>>>>: rt::Destroy,
    __split_buffer<Ptr<T>>: rt::Destroy,
    SplitBufferConstructTransaction<Ptr<T>, allocator<Ptr<T>>, __split_buffer<Ptr<T>>>: rt::Destroy,
    vector<Ptr<T>, allocator<Ptr<T>>>: rt::Destroy,
    Ptr<Ptr<T>>: ConstructAtChunkSourceChunk<Ptr<T>, Ptr<T>, 0, 0, false>
        + ConstructAtChunkSourceChunk<Ptr<T>, Ptr<Ptr<T>>, 0, 0, false>,
{
    let mut accepted: i32 = 0;
    if list.size() <= min_size {
        return 0;
    }
    let mut chunk = (list.size() / 2).max(1);
    while !helper.budget_exhausted() {
        let mut end = list.size();
        while end > 0 && list.size() > min_size && !helper.budget_exhausted() {
            let mut begin: usize = if end > chunk { end.wrapping_sub(chunk) } else { 0 };
            // Respect the minimum size.
            if list.size().wrapping_sub(end.wrapping_sub(begin)) < min_size {
                begin = end.wrapping_sub(list.size().wrapping_sub(min_size));
            }
            if begin >= end {
                break;
            }
            if try_remove_range(list, begin, end, helper) {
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
    list: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    min_size: usize,
    helper: Ptr<MinimizationHelper>,
) -> i32 {
    let mut accepted: i32 = 0;
    while list.size() > min_size && !helper.budget_exhausted() {
        let last = *list.back_mut();
        list.pop_back();
        if helper.test() {
            accepted = accepted.wrapping_add(1);
        } else {
            list.push_back_copy(last);
            break;
        }
    }
    accepted
}

pub unsafe fn remove_empty_statements(root: Ptr<Node>) {
    rt::object!(VectorStatementPtr, range = collect_statement_lists(root));
    for list in rt::values(range.begin_mut().__i, range.end_mut().__i) {
        list.erase_wrap_iter(
            __wrap_iter::from_ptr(remove_if(list.begin_mut(), list.end_mut(), |s: Ptr<Statement>| {
                s.is::<{ EmptyStatement::KIND as u8 }>()
            })),
            __wrap_iter::from_ptr(list.end_mut()),
        );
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

rt::derives!(Truncator, base: Reducer);

impl Truncator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TruncatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Reducer::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"truncate".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"keep the shortest prefix of the top-level statements"),
        );
        self.m().vptr = Ptr::new(rt::table!(TRUNCATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn reduce(&self, helper: Ptr<MinimizationHelper>) -> i32 {
        let body = statement_list_of(helper.tree().root().cast());
        if body.is_null() || body.size() < 2 {
            return 0;
        }
        rt::scoped!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, all = vector::new_copy(body));
        // Invariant: the prefix of length `good` passes (the whole program
        // does), prefixes shorter than `lo` were tested and failed.
        let mut lo: usize = 0;
        let mut good = all.size();
        while lo < good && !helper.budget_exhausted() {
            let mid = lo.wrapping_add(good.wrapping_sub(lo) / 2);
            body.assign_first::<_, ()>(all.begin(), all.begin().add(mid as isize));
            if helper.test() {
                good = mid;
            } else {
                lo = mid.wrapping_add(1);
            }
        }
        body.assign_first::<_, ()>(all.begin(), all.begin().add(good as isize));
        if good < all.size() { 1 } else { 0 }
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
    type_info: ptr::null(),
    slots: TruncatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Reducer).description() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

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

rt::derives!(DataflowReducer, base: Reducer);

impl DataflowReducer {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DataflowReducerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Reducer::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"dataflow".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"remove top-level statements the rest of the program does not use"),
        );
        self.m().vptr = Ptr::new(rt::table!(DATAFLOW_REDUCER_VTABLE));
    }

    #[inline]
    pub unsafe fn reduce(&self, helper: Ptr<MinimizationHelper>) -> i32 {
        let body = statement_list_of(helper.tree().root().cast());
        if body.is_null() || body.size() < 2 {
            return 0;
        }
        rt::object!(VectorUsizeVector, mut parts = Self::parts(helper.tree(), body));
        if parts.size() < 2 {
            return 0;
        }
        // Later parts first: later statements rarely have dependants.
        sort_with_comp::<_, _, Ptr<vector<usize, allocator<usize>>>, _, _, UnwrapIterImplUsizeVector>(
            parts.begin_mut(),
            parts.end_mut(),
            DataflowReducerReduceClosure { _empty: 0 },
        );
        rt::scoped!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, all = vector::new_copy(body));
        rt::object!(removed = VectorBool::construct_with_bool(all.size(), Ptr::to(&mut false)));
        let mut accepted: i32 = 0;
        for part in rt::each(parts.begin_mut().__i, parts.end_mut().__i) {
            if helper.budget_exhausted() {
                break;
            }
            for index in rt::values(part.begin().__i, part.end().__i) {
                Ptr::to(&mut removed.index_mut(index)).assign(true);
            }
            Self::assign(all.p(), removed, body);
            if body.empty() {
                for index in rt::values(part.begin().__i, part.end().__i) {
                    Ptr::to(&mut removed.index_mut(index)).assign(false);
                }
                continue;
            }
            if helper.test() {
                accepted = accepted.wrapping_add(1);
                continue;
            }
            for index in rt::values(part.begin().__i, part.end().__i) {
                Ptr::to(&mut removed.index_mut(index)).assign(false);
            }
        }
        Self::assign(all.p(), removed, body);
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
        &self,
        a: Ptr<vector<usize, allocator<usize>>>,
        b: Ptr<vector<usize, allocator<usize>>>,
    ) -> bool {
        *a.back() > *b.back()
    }
}

impl DataflowReducer {
    #[inline]
    pub unsafe fn assign(
        all: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
        removed: Ptr<VectorBool>,
        body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    ) {
        body.clear();
        let mut i: usize = 0;
        while i < all.size() {
            if !removed.index(i) {
                body.push_back_copy(*all.index(i));
            }
            i += 1;
        }
    }

    /// The connected parts of the def-use graph of the top-level statements,
    /// each as a sorted list of statement indices.
    #[inline]
    pub unsafe fn parts(
        ret: Ptr<VectorUsizeVector>,
        tree: Ptr<Tree>,
        body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    ) {
        // Which top-level statement each node belongs to.
        let none: usize = usize::MAX;
        rt::scoped!(vector<usize, allocator<usize>>, owner = vector::with_n_and_value_2(tree.id_limit() as usize, none.p()));
        let mut i: usize = 0;
        while i < body.size() {
            {
                let mark = {
                    let owner = owner.p();
                    let i = i.p();
                    move |node: Ptr<Node>| {
                        if (node.id as usize) < owner.size() {
                            *owner.index_mut(node.id as usize).m() = *i;
                        }
                    }
                };
                walk((*body.index(i)).cast(), mark);
            }
            i = i.wrapping_add(1);
        }
        rt::scoped!(vector<usize, allocator<usize>>, parent = vector::<usize, allocator<usize>>::with_n(body.size()));
        let mut i: usize = 0;
        while i < parent.size() {
            *parent.index_mut(i).m() = i;
            i += 1;
        }
        let find = {
            let parent = parent.p();
            move |mut x: usize| -> usize {
                while *parent.index_mut(x) != x {
                    *parent.index_mut(x).m() = *parent.index_mut(*parent.index_mut(x));
                    x = *parent.index_mut(x);
                }
                x
            }
        };
        rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, scopes = ScopeAnalysis::analyze(tree));
        let owner = owner.p();
        let owner_of = move |node: Ptr<Node>| {
            if !node.is_null() && (node.id as usize) < owner.size() { *owner.index_mut(node.id as usize) } else { none }
        };
        let range = scopes.bindings();
        let begin = range.begin();
        let end = range.end();
        while !eq_wrap_iter(begin, end) {
            'next: {
                let binding = *begin.deref();
                let declared: usize = owner_of(binding.identifier.base.base.p());
                if declared == none {
                    break 'next;
                }
                let begin_2 = binding.references.begin();
                let end_2 = binding.references.end();
                while !eq_wrap_iter(begin_2, end_2) {
                    let reference = *begin_2.deref();
                    let used: usize = owner_of(reference.base.base.p());
                    if used != none && used != declared {
                        *parent.index_mut(find(used)).m() = find(declared);
                    }
                    begin_2.inc();
                }
            }
            begin.inc();
        }
        rt::object!(by_root = MapUsizeVector::construct());
        let mut i: usize = 0;
        while i < body.size() {
            by_root.index_2(Ptr::to(&mut find(i))).push_back_copy_usize_2(i);
            i = i.wrapping_add(1);
        }
        *ret.m() = VectorUsizeVector::new();
        let _parts = rt::guard(ret);
        ret.reserve(by_root.size());
        let begin_2 = by_root.begin_mut();
        let end_2 = by_root.end_mut();
        while ne(begin_2, end_2) {
            let parts = begin_2.deref();
            let part = parts.second.p();
            ret.push_back(part);
            begin_2.inc();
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
    type_info: ptr::null(),
    slots: DataflowReducerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Reducer).description() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Removes statements: chunks first, then single statements, outermost
/// lists first. The workhorse; most of the size reduction comes from here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementRemover {
    pub base: Reducer,
}

rt::derives!(StatementRemover, base: Reducer);

impl StatementRemover {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StatementRemoverVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Reducer::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"statements".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"remove statements (chunks, then one by one)"),
        );
        self.m().vptr = Ptr::new(rt::table!(STATEMENT_REMOVER_VTABLE));
    }

    #[inline]
    pub unsafe fn reduce(&self, helper: Ptr<MinimizationHelper>) -> i32 {
        let mut accepted = Self::prune_unreferenced_declarations(helper);
        rt::scoped!(UnorderedSetStatementVector, done = UnorderedSetStatementVector::new());
        while !helper.budget_exhausted() {
            let mut list: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>> = Ptr::null();
            {
                rt::object!(VectorStatementPtr, range = collect_statement_lists(helper.tree().root().cast()));
                for candidate in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    if done.count(candidate.p()) == 0 {
                        list = candidate;
                        break;
                    }
                }
            }
            if list.is_null() {
                break;
            }
            done.insert_copy(list.p());
            accepted = accepted.wrapping_add(trim_list(list, 0, helper));
        }
        accepted
    }

    /// Removes top-level VariableDeclaration statements whose bindings have
    /// zero references in one probe before trim_list runs.
    #[inline]
    pub unsafe fn prune_unreferenced_declarations(helper: Ptr<MinimizationHelper>) -> i32 {
        if helper.budget_exhausted() {
            return 0;
        }
        let body = statement_list_of(helper.tree().root().cast());
        if body.is_null() || body.size() < 2 {
            return 0;
        }
        rt::scoped!(unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>, scopes = ScopeAnalysis::analyze(helper.tree()));
        rt::scoped!(UnorderedSetIdentifier, unreferenced = UnorderedSetIdentifier::new());
        let range = scopes.bindings();
        let begin = range.begin();
        let end = range.end();
        while !eq_wrap_iter(begin, end) {
            let binding = *begin.deref();
            if binding.references.empty() && !binding.identifier.is_null() {
                unreferenced.insert_copy(binding.identifier.p());
            }
            begin.inc();
        }
        if unreferenced.empty() {
            return 0;
        }
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            kept = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        kept.reserve(body.size());
        let mut removed_count: usize = 0;
        for stmt in rt::values(body.begin_mut().__i, body.end_mut().__i) {
            let decl = stmt.as_mut::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>();
            let mut all_unreferenced = !decl.is_null() && !decl.declarations.empty();
            if all_unreferenced {
                let begin_2 = decl.declarations.begin();
                let end_2 = decl.declarations.end();
                while !eq_wrap_iter(begin_2, end_2) {
                    let d = *begin_2.deref();
                    let id: Ptr<Identifier> = if !d.target.is_null() {
                        d.target.as_mut::<Identifier, { Identifier::KIND as u8 }>()
                    } else {
                        Ptr::null()
                    };
                    if id.is_null() || unreferenced.count(id.p()) == 0 {
                        all_unreferenced = false;
                        break;
                    }
                    begin_2.inc();
                }
            }
            if all_unreferenced {
                removed_count = removed_count.wrapping_add(1);
            } else {
                kept.push_back_copy(stmt);
            }
        }
        if removed_count < 2 || kept.empty() {
            return 0;
        }
        rt::scoped!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, saved = vector::new_move(body));
        body.assign_move(kept.p());
        if helper.test() {
            return 1;
        }
        body.assign_move(saved.p());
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
    type_info: ptr::null(),
    slots: StatementRemoverVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Reducer).description() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Replaces a compound statement by (parts of) its body: `if (c) { S }` by
/// `S`, a loop by its body, `try { S } catch {}` by `S`, an IIFE by its
/// statements, and so on. Exposes nested statements to StatementRemover.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unwrapper {
    pub base: Reducer,
}

rt::derives!(Unwrapper, base: Reducer);

impl Unwrapper {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<UnwrapperVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Reducer::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"unwrap".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"replace blocks, ifs, loops, try, IIFEs by their bodies"),
        );
        self.m().vptr = Ptr::new(rt::table!(UNWRAPPER_VTABLE));
    }

    #[inline]
    pub unsafe fn reduce(&self, helper: Ptr<MinimizationHelper>) -> i32 {
        let mut accepted: i32 = 0;
        rt::scoped!(UnorderedSetStatementEqualTo, failed = UnorderedSetStatementEqualTo::new());
        let mut progress = true;
        while progress && !helper.budget_exhausted() {
            progress = false;
            'restart: {
                rt::object!(VectorStatementPtr, range = collect_statement_lists(helper.tree().root().cast()));
                for list in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    let mut i: usize = 0;
                    while i < list.size() && !helper.budget_exhausted() {
                        'next: {
                            let statement = *list.index_mut(i);
                            if failed.count(statement.p()) != 0 {
                                break 'next;
                            }
                            rt::scoped!(VectorStatement, alternatives = VectorStatement::new());
                            Self::alternatives(helper.tree(), statement, alternatives.p());
                            if alternatives.empty() {
                                break 'next;
                            }
                            let mut kept = false;
                            for replacement in rt::each(alternatives.begin_mut().__i, alternatives.end_mut().__i) {
                                list.erase_ptr(__wrap_iter::from_ptr(list.begin_mut().add(i as isize)));
                                list.insert_copy_with_last(
                                    __wrap_iter::from_ptr(list.begin_mut().add(i as isize)),
                                    replacement.begin(),
                                    replacement.end(),
                                );
                                if helper.test() {
                                    kept = true;
                                    break;
                                }
                                list.erase_wrap_iter(
                                    __wrap_iter::from_ptr(list.begin_mut().add(i as isize)),
                                    __wrap_iter::from_ptr(
                                        list.begin_mut().add(i.wrapping_add(replacement.size()) as isize),
                                    ),
                                );
                                list.insert_copy(
                                    __wrap_iter::from_ptr(list.begin_mut().add(i as isize)),
                                    statement.p(),
                                );
                            }
                            if kept {
                                accepted = accepted.wrapping_add(1);
                                progress = true;
                                // The list and the nested lists changed: start over.
                                break 'restart;
                            }
                            failed.insert_copy(statement.p());
                        }
                        i = i.wrapping_add(1);
                    }
                }
            }
        }
        accepted
    }

    #[inline]
    pub unsafe fn alternatives(tree: Ptr<Tree>, statement: Ptr<Statement>, out: Ptr<VectorStatement>) {
        match statement.kind {
            NodeKind::BlockStatement => {
                out.push_back_copy_3((*statement).cast_mut::<BlockStatement>().body.p());
            }
            NodeKind::IfStatement => {
                let n = (*statement).cast_mut::<IfStatement>();
                out.emplace_back();
                body_statements(n.consequent, out.back_mut());
                if !n.alternate.is_null() {
                    out.emplace_back();
                    body_statements(n.alternate, out.back_mut());
                }
            }
            NodeKind::WhileStatement => {
                out.emplace_back();
                body_statements((*statement).cast_mut::<WhileStatement>().body, out.back_mut());
            }
            NodeKind::DoWhileStatement => {
                out.emplace_back();
                body_statements((*statement).cast_mut::<DoWhileStatement>().body, out.back_mut());
            }
            NodeKind::ForStatement => {
                let n = (*statement).cast_mut::<ForStatement>();
                out.emplace_back();
                if !n.init.is_null() {
                    if n.init.is_statement() {
                        out.back_mut().push_back_move(n.init.cast());
                    } else if n.init.is_expression() {
                        out.back_mut().push_back_move(expr_stmt(tree, n.init.cast()).cast());
                    }
                }
                body_statements(n.body, out.back_mut());
            }
            NodeKind::ForInStatement | NodeKind::ForOfStatement => {
                let fi = statement.as_mut::<ForInStatement, { ForInStatement::KIND as u8 }>();
                let left: Ptr<Node>;
                let right: Ptr<Expression>;
                let body: Ptr<Statement>;
                if !fi.is_null() {
                    left = fi.left;
                    right = fi.right;
                    body = fi.body;
                } else {
                    let fo = (*statement).cast_mut::<ForOfStatement>();
                    left = fo.left;
                    right = fo.right;
                    body = fo.body;
                }
                out.emplace_back();
                // Keep the data flow: bind the loop variable to the iterated value.
                let decl = left.as_mut::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>();
                if !decl.is_null() {
                    if decl.declarations.size() == 1 && (*decl.declarations.index_mut(0)).init.is_null() {
                        let bound = tree.make_variable_declaration(-1, -1);
                        bound.m().declaration_kind = if matches!(decl.declaration_kind, VariableKind::Const) {
                            VariableKind::Let
                        } else {
                            decl.declaration_kind
                        };
                        let declarator = tree.make_variable_declarator(-1, -1);
                        declarator.m().target = (*decl.declarations.index_mut(0)).target;
                        declarator.m().init = right;
                        bound.declarations.push_back_copy(declarator);
                        out.back_mut().push_back_move(bound.cast());
                    }
                } else if left.is_expression() {
                    out.back_mut().push_back_move(
                        expr_stmt(tree, assign(tree, left.cast(), right, AssignOp::Assign).cast()).cast(),
                    );
                }
                body_statements(body, out.back_mut());
            }
            NodeKind::TryStatement => {
                let n = (*statement).cast_mut::<TryStatement>();
                out.emplace_back_with_arg::<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, _>(
                    n.block.body.p(),
                );
                if !n.finalizer.is_null() {
                    out.back_mut().insert_copy_with_last(
                        __wrap_iter::from_ptr(out.back_mut().end_mut()),
                        n.finalizer.body.begin_mut(),
                        n.finalizer.body.end_mut(),
                    );
                }
                if !n.handler.is_null() && !n.handler.body.body.empty() {
                    out.emplace_back_with_arg::<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, _>(
                        n.handler.body.body.p(),
                    );
                }
            }
            NodeKind::LabeledStatement => {
                out.emplace_back();
                body_statements((*statement).cast_mut::<LabeledStatement>().body, out.back_mut());
            }
            NodeKind::WithStatement => {
                out.emplace_back();
                body_statements((*statement).cast_mut::<WithStatement>().body, out.back_mut());
            }
            NodeKind::SwitchStatement => {
                let n = (*statement).cast_mut::<SwitchStatement>();
                out.emplace_back();
                for c in rt::values(n.cases.begin_mut().__i, n.cases.end_mut().__i) {
                    for s in rt::values(c.consequent.begin_mut().__i, c.consequent.end_mut().__i) {
                        if !is_unlabeled_break(s) {
                            out.back_mut().push_back_copy(s);
                        }
                    }
                }
            }
            NodeKind::ExpressionStatement => {
                // IIFE: (function () { S })() or (() => { S })().
                let expression = (*statement).cast_mut::<ExpressionStatement>().expression;
                let call = expression.as_mut::<CallExpression, { CallExpression::KIND as u8 }>();
                if call.is_null() || !call.arguments.empty() {
                    return;
                }
                let mut fn_: Ptr<FunctionData> = Ptr::null();
                let f = call.callee.as_mut::<FunctionExpression, { FunctionExpression::KIND as u8 }>();
                if !f.is_null() {
                    fn_ = if f.is_null() { Ptr::null() } else { f.cast::<u8>().add(size_of::<Expression>()).cast() };
                }
                let a = call.callee.as_mut::<ArrowFunctionExpression, { ArrowFunctionExpression::KIND as u8 }>();
                if !a.is_null() {
                    fn_ = if a.is_null() { Ptr::null() } else { a.cast::<u8>().add(size_of::<Expression>()).cast() };
                }
                if fn_.is_null() || fn_.body.is_null() || !fn_.params.empty() {
                    return;
                }
                out.emplace_back_with_arg::<Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, _>(
                    fn_.body.body.p(),
                );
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
    type_info: ptr::null(),
    slots: UnwrapperVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Reducer).description() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

/// Shortens lists that are not statement lists: call arguments, array
/// elements, object properties, class members, declarators, parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTrimmer {
    pub base: Reducer,
}

rt::derives!(ListTrimmer, base: Reducer);

impl ListTrimmer {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ListTrimmerVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Reducer::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"lists".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"drop call arguments, array elements, properties, parameters"),
        );
        self.m().vptr = Ptr::new(rt::table!(LIST_TRIMMER_VTABLE));
    }

    #[inline]
    pub unsafe fn reduce(&self, helper: Ptr<MinimizationHelper>) -> i32 {
        let mut accepted: i32 = 0;
        let visit = {
            let accepted = accepted.p();
            move |node: Ptr<Node>| {
                if helper.budget_exhausted() {
                    return;
                }
                match node.kind {
                    NodeKind::CallExpression => {
                        let v = trim_list((*node).cast_mut::<CallExpression>().arguments.p(), 0, helper);
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::NewExpression => {
                        let v = trim_list((*node).cast_mut::<NewExpression>().arguments.p(), 0, helper);
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::ArrayExpression => {
                        let v = trim_list((*node).cast_mut::<ArrayExpression>().elements.p(), 0, helper);
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::ObjectExpression => {
                        let v = trim_list((*node).cast_mut::<ObjectExpression>().properties.p(), 0, helper);
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::ClassBody => {
                        let v = trim_list((*node).cast_mut::<ClassBody>().members.p(), 0, helper);
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::VariableDeclaration => {
                        let v = trim_list((*node).cast_mut::<VariableDeclaration>().declarations.p(), 1, helper);
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::SequenceExpression => {
                        let v = trim_list((*node).cast_mut::<SequenceExpression>().expressions.p(), 1, helper);
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::SwitchStatement => {
                        let v = trim_list((*node).cast_mut::<SwitchStatement>().cases.p(), 0, helper);
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::FunctionDeclaration => {
                        let v = trim_trailing(
                            rt::base_after!((*node).cast_mut::<FunctionDeclaration>(), Statement, FunctionData)
                                .params
                                .p(),
                            0,
                            helper,
                        );
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::FunctionExpression => {
                        let v = trim_trailing(
                            rt::base_after!((*node).cast_mut::<FunctionExpression>(), Expression, FunctionData)
                                .params
                                .p(),
                            0,
                            helper,
                        );
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    NodeKind::ArrowFunctionExpression => {
                        let v = trim_trailing(
                            rt::base_after!((*node).cast_mut::<ArrowFunctionExpression>(), Expression, FunctionData)
                                .params
                                .p(),
                            0,
                            helper,
                        );
                        *accepted.m() = (*accepted).wrapping_add(v);
                    }
                    _ => {}
                }
            }
        };
        walk(helper.tree().root().cast(), visit);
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
    type_info: ptr::null(),
    slots: ListTrimmerVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Reducer).description() },
        reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
    },
},));

pub static EXPRESSIONS_MAX_CALL_ARGUMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expressions_max_call_arguments() {
    EXPRESSIONS_MAX_CALL_ARGUMENTS.p().construct(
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

rt::derives!(ExpressionSimplifier, base: Reducer);

impl ExpressionSimplifier {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExpressionSimplifierVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Reducer::destroy(self); }
}

/// An expression slot in value position. `loop_test` marks the condition of
/// a loop, which must only be replaced by something that terminates it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierSlot {
    pub field: Ptr<Ptr<Node>>,
    pub loop_test: bool,
}

impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn construct(&self) {
        Reducer::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"expressions".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"replace expressions by an operand or a constant"),
        );
        self.m().vptr = Ptr::new(rt::table!(EXPRESSION_SIMPLIFIER_VTABLE));
    }

    #[inline]
    pub unsafe fn reduce(&self, helper: Ptr<MinimizationHelper>) -> i32 {
        let mut accepted: i32 = 0;
        // (slot, alternative index) pairs that were already rejected.
        rt::scoped!(UnorderedSetUsize, failed = UnorderedSetUsize::new());
        let mut progress = true;
        while progress && !helper.budget_exhausted() {
            progress = false;
            rt::object!(vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>, mut slots = Self::collect_slots(helper.tree().root().cast()));
            for s in rt::each(slots.begin_mut().__i, slots.end_mut().__i) {
                if helper.budget_exhausted() {
                    break;
                }
                let slot = s.field;
                let current = (*slot).cast::<Expression>();
                if Self::is_atomic(current) {
                    continue;
                }
                // A loop condition is only ever replaced by a falsy constant: any
                // other replacement risks turning the loop into an infinite one.
                let mut alternatives = rt::room!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
                if s.loop_test {
                    alternatives =
                        vector::from_initializer_list(initializer_list::of(&[num(helper.tree(), 0.0).cast()]));
                } else {
                    Self::alternatives(alternatives.p(), helper.tree(), current);
                }
                let _alternatives = rt::guard(alternatives.p());
                let mut alt: usize = 0;
                'outer: while alt < alternatives.size() {
                    'next: {
                        // Slots are 8-byte aligned pointers; 4 bits hold the index of
                        // any alternative (at most max_call_arguments + 3 of them).
                        let key = (slot.raw() as usize).wrapping_mul(16).wrapping_add(alt);
                        if failed.count(key.p()) != 0 {
                            break 'next;
                        }
                        *slot.m() = (*alternatives.index_mut(alt)).cast();
                        if helper.test() {
                            accepted = accepted.wrapping_add(1);
                            progress = true;
                            break 'outer;
                        }
                        *slot.m() = current.cast();
                        failed.insert_copy(key.p());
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
    pub unsafe fn is_atomic(e: Ptr<Expression>) -> bool {
        match e.kind {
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
    pub unsafe fn is_value_operand(e: Ptr<Expression>) -> bool {
        !e.is_null()
            && !e.is::<{ SpreadElement::KIND as u8 }>()
            && !e.is::<{ Super::KIND as u8 }>()
            && !e.is::<{ PrivateIdentifier::KIND as u8 }>()
            && !e.is_pattern()
    }

    /// Slots holding an expression in value position whose replacement by an
    /// arbitrary expression keeps the program syntactically valid.
    #[inline]
    pub unsafe fn collect_slots(
        ret: Ptr<vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>>,
        root: Ptr<Node>,
    ) {
        *ret.m() = vector::new();
        let _slots = rt::guard(ret);
        let mut add = ExpressionSimplifierCollectSlotsClosure { slots: ret };
        let mut add_loop_test = ExpressionSimplifierCollectSlotsClosure_2 { slots: ret };
        let add_list = {
            let add = add.p();
            move |list: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>| {
                for e in rt::each(list.begin_mut().__i, list.end_mut().__i) {
                    add.call(e);
                }
            }
        };
        let add = add.p();
        let add_loop_test = add_loop_test.p();
        let visit = move |node: Ptr<Node>| {
            match node.kind {
                NodeKind::ExpressionStatement => {
                    let n = (*node).cast_mut::<ExpressionStatement>();
                    if !n.is_directive {
                        add.call(n.expression.p());
                    }
                }
                NodeKind::VariableDeclarator => {
                    add.call((*node).cast_mut::<VariableDeclarator>().init.p());
                }
                NodeKind::ReturnStatement => {
                    add.call((*node).cast_mut::<ReturnStatement>().argument.p());
                }
                NodeKind::ThrowStatement => {
                    add.call((*node).cast_mut::<ThrowStatement>().argument.p());
                }
                NodeKind::IfStatement => {
                    add.call((*node).cast_mut::<IfStatement>().test.p());
                }
                NodeKind::WhileStatement => {
                    add_loop_test.call((*node).cast_mut::<WhileStatement>().test.p());
                }
                NodeKind::DoWhileStatement => {
                    add_loop_test.call((*node).cast_mut::<DoWhileStatement>().test.p());
                }
                NodeKind::ForStatement => {
                    // The update expression is deliberately left alone: `i++` -> `0`
                    // is an infinite loop whenever the test still depends on `i`.
                    add_loop_test.call((*node).cast_mut::<ForStatement>().test.p());
                }
                NodeKind::ForInStatement => {
                    add.call((*node).cast_mut::<ForInStatement>().right.p());
                }
                NodeKind::ForOfStatement => {
                    add.call((*node).cast_mut::<ForOfStatement>().right.p());
                }
                NodeKind::SwitchStatement => {
                    add.call((*node).cast_mut::<SwitchStatement>().discriminant.p());
                }
                NodeKind::SwitchCase => {
                    add.call((*node).cast_mut::<SwitchCase>().test.p());
                }
                NodeKind::CallExpression => {
                    add_list((*node).cast_mut::<CallExpression>().arguments.p());
                }
                NodeKind::NewExpression => {
                    add_list((*node).cast_mut::<NewExpression>().arguments.p());
                }
                NodeKind::NativeCallExpression => {
                    add_list((*node).cast_mut::<NativeCallExpression>().arguments.p());
                }
                NodeKind::BinaryExpression => {
                    let n = (*node).cast_mut::<BinaryExpression>();
                    add.call(n.left.p());
                    add.call(n.right.p());
                }
                NodeKind::LogicalExpression => {
                    let n = (*node).cast_mut::<LogicalExpression>();
                    add.call(n.left.p());
                    add.call(n.right.p());
                }
                NodeKind::AssignmentExpression => {
                    add.call((*node).cast_mut::<AssignmentExpression>().right.p());
                }
                NodeKind::UnaryExpression => {
                    let n = (*node).cast_mut::<UnaryExpression>();
                    if !matches!(n.op, UnaryOp::Delete) {
                        add.call(n.argument.p());
                    }
                }
                NodeKind::MemberExpression => {
                    let n = (*node).cast_mut::<MemberExpression>();
                    if n.computed {
                        add.call(n.property.p());
                    }
                }
                NodeKind::ConditionalExpression => {
                    let n = (*node).cast_mut::<ConditionalExpression>();
                    add.call(n.test.p());
                    add.call(n.consequent.p());
                    add.call(n.alternate.p());
                }
                NodeKind::ArrayExpression => {
                    add_list((*node).cast_mut::<ArrayExpression>().elements.p());
                }
                NodeKind::ObjectExpression => {
                    let range = (*node).cast_mut::<ObjectExpression>().properties.p();
                    for member in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                        let property = member.as_mut::<Property, { Property::KIND as u8 }>();
                        if property.is_null()
                            || !matches!(property.property_kind, PropertyKind::Init)
                            || property.shorthand
                            || property.method
                        {
                            continue;
                        }
                        add.call(property.value.p());
                        if property.computed {
                            add.call(property.key.p());
                        }
                    }
                }
                NodeKind::SpreadElement => {
                    add.call((*node).cast_mut::<SpreadElement>().argument.p());
                }
                NodeKind::AwaitExpression => {
                    add.call((*node).cast_mut::<AwaitExpression>().argument.p());
                }
                NodeKind::YieldExpression => {
                    add.call((*node).cast_mut::<YieldExpression>().argument.p());
                }
                NodeKind::SequenceExpression => {
                    add_list((*node).cast_mut::<SequenceExpression>().expressions.p());
                }
                NodeKind::TemplateLiteral => {
                    add_list((*node).cast_mut::<TemplateLiteral>().expressions.p());
                }
                NodeKind::ArrowFunctionExpression => {
                    add.call(
                        rt::base_after!((*node).cast_mut::<ArrowFunctionExpression>(), Expression, FunctionData)
                            .expression_body
                            .p(),
                    );
                }
                NodeKind::PropertyDefinition => {
                    add.call((*node).cast_mut::<PropertyDefinition>().value.p());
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
    pub slots: Ptr<vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>>,
}

impl ExpressionSimplifierCollectSlotsClosure {
    #[inline]
    pub unsafe fn call(&self, field: Ptr<Ptr<Expression>>) {
        if ExpressionSimplifier::is_value_operand(*field) {
            self.slots.push_back_move(ExpressionSimplifierSlot { field: field.cast(), loop_test: false });
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifierCollectSlotsClosure_2 {
    pub slots: Ptr<vector<ExpressionSimplifierSlot, allocator<ExpressionSimplifierSlot>>>,
}

impl ExpressionSimplifierCollectSlotsClosure_2 {
    #[inline]
    pub unsafe fn call(&self, field: Ptr<Ptr<Expression>>) {
        if ExpressionSimplifier::is_value_operand(*field) {
            self.slots.push_back_move(ExpressionSimplifierSlot { field: field.cast(), loop_test: true });
        }
    }
}

impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn alternatives(
        ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        tree: Ptr<Tree>,
        e: Ptr<Expression>,
    ) {
        *ret.m() = vector::new();
        let _out = rt::guard(ret);
        let operand = move |candidate: Ptr<Expression>| {
            if Self::is_value_operand(candidate) {
                ret.push_back_copy(candidate);
            }
        };
        match e.kind {
            NodeKind::BinaryExpression => {
                let n = (*e).cast_mut::<BinaryExpression>();
                operand(n.left);
                operand(n.right);
            }
            NodeKind::LogicalExpression => {
                let n = (*e).cast_mut::<LogicalExpression>();
                operand(n.left);
                operand(n.right);
            }
            NodeKind::ConditionalExpression => {
                let n = (*e).cast_mut::<ConditionalExpression>();
                operand(n.consequent);
                operand(n.alternate);
            }
            NodeKind::CallExpression => {
                let n = (*e).cast_mut::<CallExpression>();
                let max_args = EXPRESSIONS_MAX_CALL_ARGUMENTS.p().as_int() as usize;
                let mut i: usize = 0;
                while i < n.arguments.size() && i < max_args {
                    operand(*n.arguments.index_mut(i));
                    i += 1;
                }
                operand(n.callee);
            }
            NodeKind::NewExpression => {
                let n = (*e).cast_mut::<NewExpression>();
                let max_args = EXPRESSIONS_MAX_CALL_ARGUMENTS.p().as_int() as usize;
                let mut i: usize = 0;
                while i < n.arguments.size() && i < max_args {
                    operand(*n.arguments.index_mut(i));
                    i += 1;
                }
            }
            NodeKind::MemberExpression => {
                operand((*e).cast_mut::<MemberExpression>().object);
            }
            NodeKind::UnaryExpression => {
                operand((*e).cast_mut::<UnaryExpression>().argument);
            }
            NodeKind::AwaitExpression => {
                operand((*e).cast_mut::<AwaitExpression>().argument);
            }
            NodeKind::YieldExpression => {
                operand((*e).cast_mut::<YieldExpression>().argument);
            }
            NodeKind::AssignmentExpression => {
                operand((*e).cast_mut::<AssignmentExpression>().right);
            }
            NodeKind::SequenceExpression => {
                let n = (*e).cast_mut::<SequenceExpression>();
                if !n.expressions.empty() {
                    operand(*n.expressions.back_mut());
                }
            }
            NodeKind::ChainExpression => {
                operand((*e).cast_mut::<ChainExpression>().expression);
            }
            NodeKind::TaggedTemplateExpression => {
                operand((*e).cast_mut::<TaggedTemplateExpression>().quasi.cast());
            }
            _ => {}
        }
        if !e.is::<{ FunctionExpression::KIND as u8 }>()
            && !e.is::<{ ArrowFunctionExpression::KIND as u8 }>()
            && !e.is::<{ ClassExpression::KIND as u8 }>()
        {
            ret.push_back_move(num(tree, 0.0).cast());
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
        type_info: ptr::null(),
        slots: ExpressionSimplifierVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            description: |p0| unsafe { Ptr::new(p0 as *mut Reducer).description() },
            reduce: |p0, p1| unsafe { (*p0).reduce(Ptr::new(p1)) },
        },
    },));

impl Minimizer {
    // ---------------------------------------------------------------------------
    // Minimizer

    pub unsafe fn construct(&self, options: MinimizerOptions) {
        self.m().options = options;
        Self::create_default_reducers(self.reducers.p());
    }

    pub unsafe fn destroy(&self) { self.reducers.destroy_2(); }

    /// Every reducer (the components), in registration order.
    pub unsafe fn create_default_reducers(ret: Ptr<VectorReducer>) {
        *ret.m() = VectorReducer::new();
        let _reducers = rt::guard(ret);
        ret.push_back(Ptr::to(
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_statement_remover()).0,
            )))
            .0,
        ));
        ret.push_back(Ptr::to(
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_unwrapper()).0,
            )))
            .0,
        ));
        ret.push_back(Ptr::to(
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_list_trimmer()).0,
            )))
            .0,
        ));
        ret.push_back(Ptr::to(
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_expression_simplifier()).0,
            )))
            .0,
        ));
        // Not in the default order (see default_order): on crash reproducers they
        // reach the same result as `statements` with 5-12% more tests. Enable
        // them with stages.minimize.reducers or `minimize --reducer=`.
        ret.push_back(Ptr::to(
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_truncator()).0,
            )))
            .0,
        ));
        ret.push_back(Ptr::to(
            &mut rt::scoped(unique_ptr::<Reducer, default_delete<Reducer>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_dataflow_reducer()).0,
            )))
            .0,
        ));
        core::mem::forget(_reducers);
    }

    /// The reducers minimize() runs when no order is configured, in order.
    pub unsafe fn default_order() -> Ptr<vector<string_view, allocator<string_view>>> {
        // Never deleted: no destructor runs when the process exits.
        if DEFAULT_ORDER_ORDER_GUARD.begin() {
            *DEFAULT_ORDER_ORDER.start().m() = rt::new_at(
                rt::operator_new(size_of::<vector<string_view, allocator<string_view>>>())
                    .cast::<vector<string_view, allocator<string_view>>>(),
                vector::from_initializer_list(initializer_list::of(&[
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
pub static DEFAULT_ORDER_ORDER: rt::Late<Ptr<vector<string_view, allocator<string_view>>>> = rt::Late::zeroed();

pub static DEFAULT_ORDER_ORDER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Minimizer {
    pub unsafe fn find(&self, name: string_view) -> Ptr<Reducer> {
        for reducer in rt::each(self.reducers.begin().__i, self.reducers.end().__i) {
            if eq(name, reducer.name().to_basic_string_view()) {
                return reducer.get();
            }
        }
        Ptr::null()
    }

    pub unsafe fn names(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        ret.reserve(self.reducers.size());
        for reducer in rt::each(self.reducers.begin().__i, self.reducers.end().__i) {
            ret.push_back_copy_3(reducer.name());
        }
        core::mem::forget(_names);
    }

    pub unsafe fn components(&self, ret: Ptr<vector<Ptr<Component>, allocator<Ptr<Component>>>>) {
        *ret.m() = vector::new();
        let _components = rt::guard(ret);
        ret.reserve(self.reducers.size());
        for reducer in rt::each(self.reducers.begin().__i, self.reducers.end().__i) {
            ret.push_back_move(reducer.get().cast());
        }
        core::mem::forget(_components);
    }

    /// Minimizes `tree` in place with all reducers. `checker` (optional)
    /// filters candidates the V8 parser rejects before they reach the oracle.
    pub unsafe fn minimize(
        &self,
        tree: Ptr<Tree>,
        oracle: Ptr<function_2<*const string>>,
        checker: Ptr<SyntaxChecker>,
    ) -> MinimizationResult {
        self.minimize_with_options(tree, oracle, checker, self.options.p())
    }

    pub unsafe fn minimize_with_options(
        &self,
        tree: Ptr<Tree>,
        oracle: Ptr<function_2<*const string>>,
        checker: Ptr<SyntaxChecker>,
        options: Ptr<MinimizerOptions>,
    ) -> MinimizationResult {
        rt::scoped!(
            vector<Ptr<Reducer>, allocator<Ptr<Reducer>>>,
            reducers = vector::<Ptr<Reducer>, allocator<Ptr<Reducer>>>::new()
        );
        let range = Self::default_order();
        for name in rt::values(range.begin().__i, range.end().__i) {
            reducers.push_back_move(self.find(name));
        }
        self.minimize_with_with_options(reducers.p(), tree, oracle, checker, options)
    }

    /// Same with an explicit reducer sequence.
    pub unsafe fn minimize_with(
        &self,
        reducers: Ptr<vector<Ptr<Reducer>, allocator<Ptr<Reducer>>>>,
        tree: Ptr<Tree>,
        oracle: Ptr<function_2<*const string>>,
        checker: Ptr<SyntaxChecker>,
    ) -> MinimizationResult {
        self.minimize_with_with_options(reducers, tree, oracle, checker, self.options.p())
    }

    pub unsafe fn minimize_with_with_options(
        &self,
        reducers: Ptr<vector<Ptr<Reducer>, allocator<Ptr<Reducer>>>>,
        tree: Ptr<Tree>,
        oracle: Ptr<function_2<*const string>>,
        checker: Ptr<SyntaxChecker>,
        options: Ptr<MinimizerOptions>,
    ) -> MinimizationResult {
        let stopwatch = Stopwatch::new();
        rt::local!(helper = MinimizationHelper::construct(tree, oracle, checker, options));
        helper.mutable_result().m().nodes_before = count_nodes(tree.root().cast());
        let mut last_changer: i32 = -1;
        let mut round: i32 = 0;
        while round < options.max_rounds {
            let mut accepted: i32 = 0;
            let mut fixed_point = false;
            let mut i: usize = 0;
            while i < reducers.size() {
                if last_changer == i as i32 {
                    fixed_point = true;
                    break;
                }
                if helper.budget_exhausted() {
                    break;
                }
                let reducer = *reducers.index(i);
                helper.set_reducer(reducer);
                reducer.stats_mut().invocations.post_inc(0);
                let n = reducer.reduce(helper);
                reducer.stats_mut().produced.add_assign(n as usize);
                accepted = accepted.wrapping_add(n);
                if n > 0 {
                    last_changer = i as i32;
                }
                i += 1;
            }
            if fixed_point || accepted == 0 || helper.budget_exhausted() {
                break;
            }
            round += 1;
        }
        // Semantically neutral clean-up that needs no test.
        remove_empty_statements(tree.root().cast());
        let mut result = *helper.result();
        result.nodes_after = count_nodes(tree.root().cast());
        result.time_us = stopwatch.elapsed_us();
        result.budget_exhausted = helper.budget_exhausted();
        result
    }
}

impl MinimizerOptions {
    /// The test budget for a program that executes in exec_time_us.
    pub unsafe fn tests_for(&self, exec_time_us: usize) -> i32 {
        if self.target_time_ms == 0 || exec_time_us == 0 {
            return self.max_tests;
        }
        let affordable = self.target_time_ms.wrapping_mul(1000) / exec_time_us;
        let tests: i32 = if affordable > self.max_tests as usize { self.max_tests } else { affordable as i32 };
        tests.max(self.min_tests.min(self.max_tests))
    }

    /// These options with max_tests replaced by tests_for(exec_time_us).
    pub unsafe fn for_program(&self, exec_time_us: usize) -> Self {
        let mut scaled = *self;
        scaled.max_tests = self.tests_for(exec_time_us);
        scaled
    }
}
