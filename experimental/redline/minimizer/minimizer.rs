// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/minimizer/minimizer.cc, experimental/redline/minimizer/minimizer.h

use crate::experimental::redline::base::time_util::{MonotonicNowUs, Stopwatch};
use crate::experimental::redline::base::v8_runtime::SyntaxChecker;
use crate::experimental::redline::copies::lib::__algorithm::remove_if::remove_if_24bf;
use crate::experimental::redline::copies::lib::__algorithm::sort::sort_e51e;
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_DataflowReducer_0, make_unique_ExpressionSimplifier_0, make_unique_ListTrimmer_0,
    make_unique_StatementRemover_0, make_unique_Truncator_0, make_unique_Unwrapper_0,
};
use crate::experimental::redline::core_::ast_builder::{Assign, ExprStmt, Num};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrowFunctionExpression, AssignmentExpression, AwaitExpression, BinaryExpression, BlockStatement,
    BreakStatement, CallExpression, ChainExpression, ClassBody, ClassExpression, ConditionalExpression, CountNodes,
    DoWhileStatement, EmptyStatement, Expression, ExpressionStatement, ForInStatement, ForOfStatement, ForStatement,
    FunctionData, FunctionDeclaration, FunctionExpression, Identifier, IfStatement, LabeledStatement,
    LogicalExpression, MemberExpression, NativeCallExpression, NewExpression, Node, ObjectExpression,
    PrivateIdentifier, Program, Property, PropertyDefinition, ReturnStatement, SequenceExpression, SpreadElement,
    Statement, StaticBlock, Super, SwitchCase, SwitchStatement, TaggedTemplateExpression, TemplateLiteral,
    ThrowStatement, TryStatement, UnaryExpression, VariableDeclaration, VariableDeclarator, WhileStatement,
    WithStatement, YieldExpression, assign_op, node_kind, property_kind, unary_op, variable_kind,
};
use crate::experimental::redline::fast::ast_visit::{
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_05214,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_4b007,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_eaeef,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_f57f2,
};
use crate::experimental::redline::fast::printer::{Print, PrintOptions};
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_Reducer;
use crate::lib::__split_buffer::{__Cr___split_buffer_03b59, __split_buffer__ConstructTransaction};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__tree_iterator_a2c5, __tree_node_2f8d};
use crate::lib::__utility::pair::__Cr_get_T_598_ee0ff;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Identifier_ptr_0287e, __Cr_vector_Node_ptr_bfb49,
    __Cr_vector_Slot_9e558, __Cr_vector_Statement_ptr_35b77, __Cr_vector_a38e9, vector_Binding_ptr,
    vector_ElementOfImplCorpusType, vector_Reducer_ptr, vector_SwitchCase_ptr, vector_VariableDeclarator_ptr,
    vector__ConstructTransaction, vector_const_Component_ptr, vector_string, vector_string_view,
    vector_unique_ptr_Reducer, vector_vector_Statement_ptr, vector_vector_Statement_ptr_ptr, vector_vector_usize,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::map::{__Cr_op_ne_T_T_c0603, __map_iterator, map_usize_vector_usize};
use crate::lib::string::basic_string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::unordered_set::{
    unordered_set_Statement_ptr, unordered_set_const_Identifier_ptr, unordered_set_usize,
    unordered_set_vector_Statement_ptr_ptr,
};

impl MinimizationHelper {
    // ---------------------------------------------------------------------------
    // MinimizationHelper

    pub unsafe fn ctor(
        this: *mut Self,
        tree: *mut Tree,
        oracle: *const __Cr_function_8eaa9<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) {
        (*this).tree_ = tree;
        (*this).oracle_ = oracle;
        (*this).checker_ = checker;
        (*this).options_ = options;
        (*this).reducer_ = std::ptr::null_mut::<Reducer>();
        (*this).result_ = MinimizationResult::new();
        (*this).start_us_ = MonotonicNowUs();
    }

    pub unsafe fn BudgetExhausted(this: *const Self) -> bool {
        if (*this).result_.tests >= (*(*this).options_).max_tests {
            return true;
        }
        if (*(*this).options_).max_time_ms != 0
            && MonotonicNowUs().wrapping_sub((*this).start_us_) / 1000 >= (*(*this).options_).max_time_ms
        {
            return true;
        }
        false
    }

    /// Prints the tree and asks the oracle whether the property still holds.
    /// Returns false without testing once the budget is exhausted.
    pub unsafe fn Test(this: *mut Self) -> bool {
        if Self::BudgetExhausted(this) {
            (*this).result_.budget_exhausted = true;
            return false;
        }
        rt::local!(source, basic_string<i8>);
        Print(source, Tree::root((*this).tree_) as *const Node, &PrintOptions::new());
        let _source = rt::guard(source);
        if !(*this).checker_.is_null() {
            rt::local!(message, basic_string<i8>);
            <basic_string<i8>>::ctor(message);
            let _message = rt::guard(message);
            if !SyntaxChecker::Accepts((*this).checker_, <basic_string<i8>>::to_string_view(source), message) {
                (*this).result_.syntax_rejected = (*this).result_.syntax_rejected.wrapping_add(1);
                if !(*this).reducer_.is_null() {
                    __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                        &raw mut (*Component::stats((*this).reducer_ as *mut Component)).invalid.base,
                        0,
                    );
                }
                return false;
            }
        }
        (*this).result_.tests = (*this).result_.tests.wrapping_add(1);
        let stopwatch = Stopwatch::new();
        let ok = <__Cr_function_8eaa9<*const basic_string<i8>>>::__Cr_call_T_const_a7ced((*this).oracle_, source);
        if !(*this).reducer_.is_null() {
            let stats = Component::stats((*this).reducer_ as *mut Component);
            __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).executed.base, 0);
            __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                &raw mut (*stats).time_us.base,
                Stopwatch::ElapsedUs(&raw const stopwatch),
            );
            if ok {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).succeeded.base, 0);
            } else {
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(&raw mut (*stats).failed.base, 0);
            }
        }
        if ok {
            (*this).result_.accepted = (*this).result_.accepted.wrapping_add(1);
        }
        ok
    }
}

// ---------------------------------------------------------------------------
// Tree helpers

pub unsafe fn local_Walk_Lambda_Node_ptr_Lambda_ref_95_b7991(node: *mut Node, f: *mut CollectStatementLists_Lambda) {
    if node.is_null() {
        return;
    }
    CollectStatementLists_Lambda::call(f, node);
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_05214(
        node,
        &mut Walk_Lambda_100::<CollectStatementLists_Lambda> { f },
    );
}

pub unsafe fn local_Walk_Lambda_Node_ptr_Lambda_ref_95_347af(
    node: *mut Node,
    f: *mut DataflowReducer_Parts_Lambda_342,
) {
    if node.is_null() {
        return;
    }
    DataflowReducer_Parts_Lambda_342::call(f, node);
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_eaeef(
        node,
        &mut Walk_Lambda_100::<DataflowReducer_Parts_Lambda_342> { f },
    );
}

pub unsafe fn local_Walk_Lambda_Node_ptr_Lambda_ref_95_77498(node: *mut Node, f: *mut ListTrimmer_Reduce_Lambda) {
    if node.is_null() {
        return;
    }
    ListTrimmer_Reduce_Lambda::call(f, node);
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_f57f2(
        node,
        &mut Walk_Lambda_100::<ListTrimmer_Reduce_Lambda> { f },
    );
}

pub unsafe fn local_Walk_Lambda_Node_ptr_Lambda_ref_95_139b9(
    node: *mut Node,
    f: *mut ExpressionSimplifier_CollectSlots_Lambda_853,
) {
    if node.is_null() {
        return;
    }
    ExpressionSimplifier_CollectSlots_Lambda_853::call(f, node);
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_4b007(
        node,
        &mut Walk_Lambda_100::<ExpressionSimplifier_CollectSlots_Lambda_853> { f },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Walk_Lambda_100<F> {
    pub f: *mut F,
}

impl Walk_Lambda_100<CollectStatementLists_Lambda> {
    #[inline]
    pub unsafe fn local_call_Node_ptr_ptr_const_66a85(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_b7991(*slot, (*this).f);
        }
    }
}

impl Walk_Lambda_100<DataflowReducer_Parts_Lambda_342> {
    #[inline]
    pub unsafe fn local_call_Node_ptr_ptr_const_17c6d(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_347af(*slot, (*this).f);
        }
    }
}

impl Walk_Lambda_100<ListTrimmer_Reduce_Lambda> {
    #[inline]
    pub unsafe fn local_call_Node_ptr_ptr_const_5da4c(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_77498(*slot, (*this).f);
        }
    }
}

impl Walk_Lambda_100<ExpressionSimplifier_CollectSlots_Lambda_853> {
    #[inline]
    pub unsafe fn local_call_Node_ptr_ptr_const_99ce7(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_139b9(*slot, (*this).f);
        }
    }
}

pub unsafe fn StatementListOf(node: *mut Node) -> *mut __Cr_vector_Statement_ptr_35b77 {
    match (*node).kind {
        node_kind::kProgram => &raw mut (*Node::Cast::<Program>(node)).body,
        node_kind::kBlockStatement => &raw mut (*Node::Cast::<BlockStatement>(node)).body,
        node_kind::kSwitchCase => &raw mut (*Node::Cast::<SwitchCase>(node)).consequent,
        node_kind::kStaticBlock => &raw mut (*Node::Cast::<StaticBlock>(node)).body,
        _ => std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>(),
    }
}

/// Every statement list reachable from `root`, outermost first.
pub unsafe fn CollectStatementLists(ret: *mut vector_vector_Statement_ptr_ptr, root: *mut Node) {
    *ret = vector_vector_Statement_ptr_ptr::new();
    let _lists = rt::guard(ret);
    let mut visit = CollectStatementLists_Lambda { lists: ret };
    local_Walk_Lambda_Node_ptr_Lambda_ref_95_b7991(root, &raw mut visit);
    core::mem::forget(_lists);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectStatementLists_Lambda {
    pub lists: *mut vector_vector_Statement_ptr_ptr,
}

impl CollectStatementLists_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        let list = StatementListOf(node);
        if !list.is_null() {
            vector_vector_Statement_ptr_ptr::__Cr_push_back_T_7444b((*this).lists, list);
        }
    }
}

/// The statements of a body: the block's statements or the statement itself.
pub unsafe fn BodyStatements(body: *mut Statement, out: *mut __Cr_vector_Statement_ptr_35b77) {
    if body.is_null() {
        return;
    }
    let block = Node::As::<BlockStatement, { BlockStatement::kKind }>(body as *mut Node);
    if !block.is_null() {
        __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
            out,
            __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(out)),
            __Cr_vector_Statement_ptr_35b77::begin(&raw mut (*block).body),
            __Cr_vector_Statement_ptr_35b77::end(&raw mut (*block).body),
        );
    } else {
        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(out, body);
    }
}

pub unsafe fn IsUnlabeledBreak(s: *const Statement) -> bool {
    let b = Node::As_const::<BreakStatement, { BreakStatement::kKind }>(s as *const Node);
    !b.is_null() && (*b).label.is_null()
}

/// Removes a contiguous range of a list, tests, and restores on failure.
/// Returns whether the removal was kept.
pub unsafe fn TryRemoveRange<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    begin: usize,
    end: usize,
    helper: *mut MinimizationHelper,
) -> bool
where
    __Cr_vector_a38e9<*mut T, allocator<*mut T>>: rt::Destroy,
    vector__ConstructTransaction<*mut T, allocator<*mut T>, __Cr_vector_a38e9<*mut T, allocator<*mut T>>>: rt::Destroy,
    __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_03b59<*mut T>>: rt::Destroy,
    __Cr___split_buffer_03b59<*mut T>: rt::Destroy,
{
    rt::local!(removed, __Cr_vector_a38e9<*mut T, allocator<*mut T>>);
    __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::__Cr_ctor_T_T_211_53e97(
        removed,
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__Cr_op_add_isize_const_972f5(begin as isize),
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__Cr_op_add_isize_const_972f5(end as isize),
    );
    let _removed = rt::guard(removed);
    __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::__Cr_erase_T_T_dadc1(
        list,
        __wrap_iter::<*const *mut T>::new_T_56(
            __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__Cr_op_add_isize_const_972f5(begin as isize),
        ),
        __wrap_iter::<*const *mut T>::new_T_56(
            __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__Cr_op_add_isize_const_972f5(end as isize),
        ),
    );
    if MinimizationHelper::Test(helper) {
        return true;
    }
    __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::__Cr_insert_T_T_T_542_c4e87(
        list,
        __wrap_iter::<*const *mut T>::new_T_56(
            __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(list).__Cr_op_add_isize_const_972f5(begin as isize),
        ),
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::begin(removed),
        __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::end(removed),
    );
    false
}

/// Delta-debugging style trimming of a list: tries to remove chunks of
/// halving size, from the end of the list (later elements rarely have
/// dependants). Never shrinks the list below `min_size`.
pub unsafe fn TrimList<T: Copy>(
    list: *mut __Cr_vector_a38e9<*mut T, allocator<*mut T>>,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32
where
    __Cr_vector_a38e9<*mut T, allocator<*mut T>>: rt::Destroy,
    vector__ConstructTransaction<*mut T, allocator<*mut T>, __Cr_vector_a38e9<*mut T, allocator<*mut T>>>: rt::Destroy,
    __split_buffer__ConstructTransaction<*mut T, allocator<*mut T>, __Cr___split_buffer_03b59<*mut T>>: rt::Destroy,
    __Cr___split_buffer_03b59<*mut T>: rt::Destroy,
{
    let mut accepted: i32 = 0;
    if __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(list) <= min_size {
        return 0;
    }
    let mut chunk = (__Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(list) / 2).max(1);
    while !MinimizationHelper::BudgetExhausted(helper) {
        let mut end = __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(list);
        while end > 0
            && __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(list) > min_size
            && !MinimizationHelper::BudgetExhausted(helper)
        {
            let mut begin: usize = if end > chunk { end.wrapping_sub(chunk) } else { 0 };
            // Respect the minimum size.
            if __Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(list).wrapping_sub(end.wrapping_sub(begin))
                < min_size
            {
                begin =
                    end.wrapping_sub(__Cr_vector_a38e9::<*mut T, allocator<*mut T>>::size(list).wrapping_sub(min_size));
            }
            if begin >= end {
                break;
            }
            if TryRemoveRange::<T>(list, begin, end, helper) {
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
pub unsafe fn TrimTrailing_Expression(
    list: *mut __Cr_vector_Expression_ptr_1a37f,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32 {
    let mut accepted: i32 = 0;
    while __Cr_vector_Expression_ptr_1a37f::size(list) > min_size && !MinimizationHelper::BudgetExhausted(helper) {
        let last = *__Cr_vector_Expression_ptr_1a37f::back(list);
        __Cr_vector_Expression_ptr_1a37f::__Cr_pop_back_a6347(list);
        if MinimizationHelper::Test(helper) {
            accepted = accepted.wrapping_add(1);
        } else {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(list, last);
            break;
        }
    }
    accepted
}

pub unsafe fn RemoveEmptyStatements(root: *mut Node) {
    {
        rt::local!(range_1, vector_vector_Statement_ptr_ptr);
        CollectStatementLists(range_1, root);
        let _range_1 = rt::guard(range_1);
        for list in rt::values(
            vector_vector_Statement_ptr_ptr::begin(range_1).__i_,
            vector_vector_Statement_ptr_ptr::end(range_1).__i_,
        ) {
            __Cr_vector_Statement_ptr_35b77::__Cr_erase_T_T_dadc1(
                list,
                __wrap_iter::<*const *mut Statement>::new_T_56(remove_if_24bf(
                    __Cr_vector_Statement_ptr_35b77::begin(list),
                    __Cr_vector_Statement_ptr_35b77::end(list),
                    RemoveEmptyStatements_Lambda { _empty: 0 },
                )),
                __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(list)),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RemoveEmptyStatements_Lambda {
    pub _empty: u8,
}

impl RemoveEmptyStatements_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut Statement) -> bool { (*s).base.Is::<{ EmptyStatement::kKind }>() }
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Truncator_vtable {
    pub destroy: unsafe fn(*mut Truncator),
    pub delete: unsafe fn(*mut Truncator),
    pub description: unsafe fn(*const Truncator) -> basic_string_view<i8, char_traits_i8>,
    pub Reduce: unsafe fn(*mut Truncator, *mut MinimizationHelper) -> i32,
}

pub static Truncator_VTABLE: rt::Const<(rt::VTable<Truncator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Truncator_vtable {
        destroy: Truncator::dtor,
        delete: |p0| unsafe {
            Truncator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        Reduce: Truncator::Reduce,
    },
},));

impl Truncator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"truncate".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"keep the shortest prefix of the top-level statements".as_ptr(),
                    __size_: 52,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const Truncator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let body = StatementListOf(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || __Cr_vector_Statement_ptr_35b77::size(body) < 2 {
            return 0;
        }
        rt::local!(all, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(all, body);
        let _all = rt::guard(all);
        // Invariant: the prefix of length `good` passes (the whole program
        // does), prefixes shorter than `lo` were tested and failed.
        let mut lo: usize = 0;
        let mut good = __Cr_vector_Statement_ptr_35b77::size(all);
        while lo < good && !MinimizationHelper::BudgetExhausted(helper) {
            let mid = lo.wrapping_add(good.wrapping_sub(lo) / 2);
            __Cr_vector_Statement_ptr_35b77::__Cr_assign_T_T_319_90273(
                body,
                __Cr_vector_Statement_ptr_35b77::begin_const(all),
                __Cr_vector_Statement_ptr_35b77::begin_const(all).__Cr_op_add_isize_const_3e81d(mid as isize),
            );
            if MinimizationHelper::Test(helper) {
                good = mid;
            } else {
                lo = mid.wrapping_add(1);
            }
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_assign_T_T_319_90273(
            body,
            __Cr_vector_Statement_ptr_35b77::begin_const(all),
            __Cr_vector_Statement_ptr_35b77::begin_const(all).__Cr_op_add_isize_const_3e81d(good as isize),
        );
        if good < __Cr_vector_Statement_ptr_35b77::size(all) { 1 } else { 0 }
    }
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer_vtable {
    pub destroy: unsafe fn(*mut DataflowReducer),
    pub delete: unsafe fn(*mut DataflowReducer),
    pub description: unsafe fn(*const DataflowReducer) -> basic_string_view<i8, char_traits_i8>,
    pub Reduce: unsafe fn(*mut DataflowReducer, *mut MinimizationHelper) -> i32,
}

pub static DataflowReducer_VTABLE: rt::Const<(rt::VTable<DataflowReducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DataflowReducer_vtable {
        destroy: DataflowReducer::dtor,
        delete: |p0| unsafe {
            DataflowReducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        Reduce: DataflowReducer::Reduce,
    },
},));

impl DataflowReducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"dataflow".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"remove top-level statements the rest of the program does not use".as_ptr(),
                    __size_: 64,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const DataflowReducer_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let body = StatementListOf(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || __Cr_vector_Statement_ptr_35b77::size(body) < 2 {
            return 0;
        }
        let mut parts = rt::room!(vector_vector_usize);
        Self::Parts(&raw mut parts, MinimizationHelper::tree(helper), body);
        let _parts = rt::guard(&raw mut parts);
        if vector_vector_usize::size(&raw const parts) < 2 {
            return 0;
        }
        // Later parts first: later statements rarely have dependants.
        sort_e51e(
            vector_vector_usize::begin(&raw mut parts),
            vector_vector_usize::end(&raw mut parts),
            DataflowReducer_Reduce_Lambda { _empty: 0 },
        );
        rt::local!(all, __Cr_vector_Statement_ptr_35b77);
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(all, body);
        let _all = rt::guard(all);
        rt::local!(removed, vector_bool);
        vector_bool::ctor_bool_ref(removed, __Cr_vector_Statement_ptr_35b77::size(all), &false);
        let _removed = rt::guard(removed);
        let mut accepted: i32 = 0;
        for part in
            rt::each(vector_vector_usize::begin(&raw mut parts).__i_, vector_vector_usize::end(&raw mut parts).__i_)
        {
            if MinimizationHelper::BudgetExhausted(helper) {
                break;
            }
            for index in rt::values(
                vector_ElementOfImplCorpusType::begin_const(part).__i_,
                vector_ElementOfImplCorpusType::end_const(part).__i_,
            ) {
                __bit_reference::<vector_bool>::op_assign(&mut vector_bool::op_index(removed, index), true);
            }
            Self::Assign(all, removed, body);
            if __Cr_vector_Statement_ptr_35b77::empty(body) {
                for index in rt::values(
                    vector_ElementOfImplCorpusType::begin_const(part).__i_,
                    vector_ElementOfImplCorpusType::end_const(part).__i_,
                ) {
                    __bit_reference::<vector_bool>::op_assign(&mut vector_bool::op_index(removed, index), false);
                }
                continue;
            }
            if MinimizationHelper::Test(helper) {
                accepted = accepted.wrapping_add(1);
                continue;
            }
            for index in rt::values(
                vector_ElementOfImplCorpusType::begin_const(part).__i_,
                vector_ElementOfImplCorpusType::end_const(part).__i_,
            ) {
                __bit_reference::<vector_bool>::op_assign(&mut vector_bool::op_index(removed, index), false);
            }
        }
        Self::Assign(all, removed, body);
        accepted
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer_Reduce_Lambda {
    pub _empty: u8,
}

impl DataflowReducer_Reduce_Lambda {
    #[inline]
    pub unsafe fn call_vector_usize_vector_usize(
        this: *const Self,
        a: *const vector_ElementOfImplCorpusType,
        b: *const vector_ElementOfImplCorpusType,
    ) -> bool {
        *vector_ElementOfImplCorpusType::back_const(a) > *vector_ElementOfImplCorpusType::back_const(b)
    }
}

impl DataflowReducer {
    #[inline]
    pub unsafe fn Assign(
        all: *const __Cr_vector_Statement_ptr_35b77,
        removed: *const vector_bool,
        body: *mut __Cr_vector_Statement_ptr_35b77,
    ) {
        __Cr_vector_Statement_ptr_35b77::__Cr_clear_b473f(body);
        let mut i: usize = 0;
        while i < __Cr_vector_Statement_ptr_35b77::size(all) {
            if !vector_bool::op_index_const(removed, i) {
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(
                    body,
                    *__Cr_vector_Statement_ptr_35b77::op_index_const(all, i),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    /// The connected parts of the def-use graph of the top-level statements,
    /// each as a sorted list of statement indices.
    #[inline]
    pub unsafe fn Parts(ret: *mut vector_vector_usize, tree: *mut Tree, body: *const __Cr_vector_Statement_ptr_35b77) {
        // Which top-level statement each node belongs to.
        let kNone: usize = usize::MAX;
        rt::local!(owner, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_T_653eb(owner, Tree::id_limit(tree) as usize, &raw const kNone);
        let _owner = rt::guard(owner);
        let mut i: usize = 0;
        while i < __Cr_vector_Statement_ptr_35b77::size(body) {
            let mut mark = DataflowReducer_Parts_Lambda_342 { owner, i: &raw mut i };
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_347af(
                *__Cr_vector_Statement_ptr_35b77::op_index_const(body, i) as *mut Node,
                &raw mut mark,
            );
            i = i.wrapping_add(1);
        }
        rt::local!(parent, vector_ElementOfImplCorpusType);
        vector_ElementOfImplCorpusType::__Cr_ctor_usize_62ca4(parent, __Cr_vector_Statement_ptr_35b77::size(body));
        let _parent = rt::guard(parent);
        let mut i: usize = 0;
        while i < vector_ElementOfImplCorpusType::size(parent) {
            *vector_ElementOfImplCorpusType::op_index(parent, i) = i;
            i = i.wrapping_add(1);
        }
        let find = DataflowReducer_Parts_Lambda_353 { parent };
        let mut scopes = ScopeAnalysis::Analyze(tree);
        let _scopes = rt::guard(&raw mut scopes);
        let owner_of = DataflowReducer_Parts_Lambda_362 { owner };
        let range_1 = ScopeAnalysis::bindings(scopes.op_arrow());
        let mut begin_1 = vector_Binding_ptr::begin_const(range_1);
        let end_1 = vector_Binding_ptr::end_const(range_1);
        while !__Cr_op_eq_T_T_1f82b::<*mut Binding>(begin_1, end_1) {
            'next: {
                let binding = *begin_1.op_deref() as *const Binding;
                let declared = DataflowReducer_Parts_Lambda_362::call(
                    &raw const owner_of,
                    &raw const (*(*binding).identifier).base.base,
                );
                if declared == kNone {
                    break 'next;
                }
                let mut begin_2 = __Cr_vector_Identifier_ptr_0287e::begin_const(&raw const (*binding).references);
                let end_2 = __Cr_vector_Identifier_ptr_0287e::end_const(&raw const (*binding).references);
                while !__Cr_op_eq_T_T_1f82b::<*mut Identifier>(begin_2, end_2) {
                    let reference = *begin_2.op_deref() as *const Identifier;
                    let used =
                        DataflowReducer_Parts_Lambda_362::call(&raw const owner_of, &raw const (*reference).base.base);
                    if used != kNone && used != declared {
                        *vector_ElementOfImplCorpusType::op_index(
                            parent,
                            DataflowReducer_Parts_Lambda_353::call(&raw const find, used),
                        ) = DataflowReducer_Parts_Lambda_353::call(&raw const find, declared);
                    }
                    __wrap_iter::<*const *mut Identifier>::__Cr_op_inc_9f5ff(&raw mut begin_2);
                }
            }
            __wrap_iter::<*const *mut Binding>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        rt::local!(by_root, map_usize_vector_usize);
        map_usize_vector_usize::ctor(by_root);
        let _by_root = rt::guard(by_root);
        let mut i: usize = 0;
        while i < __Cr_vector_Statement_ptr_35b77::size(body) {
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(
                map_usize_vector_usize::__Cr_op_index_usize_ref_faf33(
                    by_root,
                    &mut DataflowReducer_Parts_Lambda_353::call(&raw const find, i),
                ),
                i,
            );
            i = i.wrapping_add(1);
        }
        *ret = vector_vector_usize::new();
        let _parts = rt::guard(ret);
        vector_vector_usize::__Cr_reserve_usize_4df19(ret, map_usize_vector_usize::size(by_root));
        let mut begin_3 = map_usize_vector_usize::begin::<__tree_node_2f8d>(by_root);
        let end_3 = map_usize_vector_usize::end::<__tree_node_2f8d>(by_root);
        while __Cr_op_ne_T_T_c0603::<usize, vector_ElementOfImplCorpusType, __tree_node_2f8d>(begin_3, end_3) {
            let parts_2 = __map_iterator::<__tree_iterator_a2c5>::__Cr_op_deref_const_c8ca7(&raw const begin_3);
            let part = __Cr_get_T_598_ee0ff::<usize, vector_ElementOfImplCorpusType>(parts_2);
            vector_vector_usize::__Cr_push_back_T_5c91b(ret, part);
            __map_iterator::<__tree_iterator_a2c5>::op_inc(&raw mut begin_3);
        }
        core::mem::forget(_parts);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer_Parts_Lambda_342 {
    pub owner: *mut vector_ElementOfImplCorpusType,
    pub i: *mut usize,
}

impl DataflowReducer_Parts_Lambda_342 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        if ((*node).id as usize) < vector_ElementOfImplCorpusType::size((*this).owner) {
            *vector_ElementOfImplCorpusType::op_index((*this).owner, (*node).id as usize) = *(*this).i;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer_Parts_Lambda_353 {
    pub parent: *mut vector_ElementOfImplCorpusType,
}

impl DataflowReducer_Parts_Lambda_353 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut x: usize) -> usize {
        while *vector_ElementOfImplCorpusType::op_index((*this).parent, x) != x {
            *vector_ElementOfImplCorpusType::op_index((*this).parent, x) = *vector_ElementOfImplCorpusType::op_index(
                (*this).parent,
                *vector_ElementOfImplCorpusType::op_index((*this).parent, x),
            );
            x = *vector_ElementOfImplCorpusType::op_index((*this).parent, x);
        }
        x
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer_Parts_Lambda_362 {
    pub owner: *mut vector_ElementOfImplCorpusType,
}

impl DataflowReducer_Parts_Lambda_362 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) -> usize {
        if !node.is_null() && ((*node).id as usize) < vector_ElementOfImplCorpusType::size((*this).owner) {
            *vector_ElementOfImplCorpusType::op_index((*this).owner, (*node).id as usize)
        } else {
            usize::MAX
        }
    }
}

/// Removes statements: chunks first, then single statements, outermost
/// lists first. The workhorse; most of the size reduction comes from here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementRemover {
    pub base: Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementRemover_vtable {
    pub destroy: unsafe fn(*mut StatementRemover),
    pub delete: unsafe fn(*mut StatementRemover),
    pub description: unsafe fn(*const StatementRemover) -> basic_string_view<i8, char_traits_i8>,
    pub Reduce: unsafe fn(*mut StatementRemover, *mut MinimizationHelper) -> i32,
}

pub static StatementRemover_VTABLE: rt::Const<(rt::VTable<StatementRemover_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatementRemover_vtable {
        destroy: StatementRemover::dtor,
        delete: |p0| unsafe {
            StatementRemover::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        Reduce: StatementRemover::Reduce,
    },
},));

impl StatementRemover {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"statements".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"remove statements (chunks, then one by one)".as_ptr(),
                    __size_: 43,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const StatementRemover_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted = Self::PruneUnreferencedDeclarations(helper);
        let mut done = unordered_set_vector_Statement_ptr_ptr::new();
        let _done = rt::guard(&raw mut done);
        while !MinimizationHelper::BudgetExhausted(helper) {
            let mut list: *mut __Cr_vector_Statement_ptr_35b77 =
                std::ptr::null_mut::<__Cr_vector_Statement_ptr_35b77>();
            {
                rt::local!(range_1, vector_vector_Statement_ptr_ptr);
                CollectStatementLists(range_1, Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
                let _range_1 = rt::guard(range_1);
                for candidate in rt::values(
                    vector_vector_Statement_ptr_ptr::begin(range_1).__i_,
                    vector_vector_Statement_ptr_ptr::end(range_1).__i_,
                ) {
                    if unordered_set_vector_Statement_ptr_ptr::count(&raw const done, &raw const candidate) == 0 {
                        list = candidate;
                        break;
                    }
                }
            }
            if list.is_null() {
                break;
            }
            unordered_set_vector_Statement_ptr_ptr::__Cr_insert_T_f4005(&raw mut done, &raw const list);
            accepted = accepted.wrapping_add(TrimList::<Statement>(list, 0, helper));
        }
        accepted
    }

    /// Removes top-level VariableDeclaration statements whose bindings have
    /// zero references in one probe before TrimList runs.
    #[inline]
    pub unsafe fn PruneUnreferencedDeclarations(helper: *mut MinimizationHelper) -> i32 {
        if MinimizationHelper::BudgetExhausted(helper) {
            return 0;
        }
        let body = StatementListOf(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || __Cr_vector_Statement_ptr_35b77::size(body) < 2 {
            return 0;
        }
        let mut scopes = ScopeAnalysis::Analyze(MinimizationHelper::tree(helper));
        let _scopes = rt::guard(&raw mut scopes);
        let mut unreferenced = unordered_set_const_Identifier_ptr::new();
        let _unreferenced = rt::guard(&raw mut unreferenced);
        let range_1 = ScopeAnalysis::bindings(scopes.op_arrow());
        let mut begin_1 = vector_Binding_ptr::begin_const(range_1);
        let end_1 = vector_Binding_ptr::end_const(range_1);
        while !__Cr_op_eq_T_T_1f82b::<*mut Binding>(begin_1, end_1) {
            let binding = *begin_1.op_deref() as *const Binding;
            if __Cr_vector_Identifier_ptr_0287e::empty(&raw const (*binding).references)
                && !(*binding).identifier.is_null()
            {
                unordered_set_const_Identifier_ptr::__Cr_insert_T_84699(
                    &raw mut unreferenced,
                    &raw const (*binding).identifier as *const *const Identifier,
                );
            }
            __wrap_iter::<*const *mut Binding>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        if unordered_set_const_Identifier_ptr::empty(&raw const unreferenced) {
            return 0;
        }
        let mut kept = __Cr_vector_Statement_ptr_35b77::new();
        let _kept = rt::guard(&raw mut kept);
        __Cr_vector_Statement_ptr_35b77::__Cr_reserve_usize_4df19(
            &raw mut kept,
            __Cr_vector_Statement_ptr_35b77::size(body),
        );
        let mut removed_count: usize = 0;
        for stmt in rt::values(
            __Cr_vector_Statement_ptr_35b77::begin(body).__i_,
            __Cr_vector_Statement_ptr_35b77::end(body).__i_,
        ) {
            let decl = Node::As::<VariableDeclaration, { VariableDeclaration::kKind }>(stmt as *mut Node)
                as *const VariableDeclaration;
            let mut all_unreferenced =
                !decl.is_null() && !vector_VariableDeclarator_ptr::empty(&raw const (*decl).declarations);
            if all_unreferenced {
                let mut begin_3 = vector_VariableDeclarator_ptr::begin_const(&raw const (*decl).declarations);
                let end_3 = vector_VariableDeclarator_ptr::end_const(&raw const (*decl).declarations);
                while !__Cr_op_eq_T_T_1f82b::<*mut VariableDeclarator>(begin_3, end_3) {
                    let d = *begin_3.op_deref() as *const VariableDeclarator;
                    let id = if !(*d).target.is_null() {
                        Node::As::<Identifier, { Identifier::kKind }>((*d).target as *mut Node)
                    } else {
                        std::ptr::null_mut::<Identifier>()
                    } as *const Identifier;
                    if id.is_null()
                        || unordered_set_const_Identifier_ptr::count_Identifier_ptr_ref(
                            &raw const unreferenced,
                            &raw const id,
                        ) == 0
                    {
                        all_unreferenced = false;
                        break;
                    }
                    __wrap_iter::<*const *mut VariableDeclarator>::__Cr_op_inc_9f5ff(&raw mut begin_3);
                }
            }
            if all_unreferenced {
                removed_count = removed_count.wrapping_add(1);
            } else {
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut kept, stmt);
            }
        }
        if removed_count < 2 || __Cr_vector_Statement_ptr_35b77::empty(&raw const kept) {
            return 0;
        }
        let mut saved = __Cr_vector_Statement_ptr_35b77::__Cr_new_T_8c437(body);
        let _saved = rt::guard(&raw mut saved);
        __Cr_vector_Statement_ptr_35b77::__Cr_op_assign_T_3184f(body, &raw mut kept);
        if MinimizationHelper::Test(helper) {
            return 1;
        }
        __Cr_vector_Statement_ptr_35b77::__Cr_op_assign_T_3184f(body, &raw mut saved);
        0
    }
}

/// Replaces a compound statement by (parts of) its body: `if (c) { S }` by
/// `S`, a loop by its body, `try { S } catch {}` by `S`, an IIFE by its
/// statements, and so on. Exposes nested statements to StatementRemover.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unwrapper {
    pub base: Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Unwrapper_vtable {
    pub destroy: unsafe fn(*mut Unwrapper),
    pub delete: unsafe fn(*mut Unwrapper),
    pub description: unsafe fn(*const Unwrapper) -> basic_string_view<i8, char_traits_i8>,
    pub Reduce: unsafe fn(*mut Unwrapper, *mut MinimizationHelper) -> i32,
}

pub static Unwrapper_VTABLE: rt::Const<(rt::VTable<Unwrapper_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Unwrapper_vtable {
        destroy: Unwrapper::dtor,
        delete: |p0| unsafe {
            Unwrapper::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        Reduce: Unwrapper::Reduce,
    },
},));

impl Unwrapper {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"unwrap".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"replace blocks, ifs, loops, try, IIFEs by their bodies".as_ptr(),
                    __size_: 54,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const Unwrapper_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted: i32 = 0;
        let mut failed = unordered_set_Statement_ptr::new();
        let _failed = rt::guard(&raw mut failed);
        let mut progress = true;
        while progress && !MinimizationHelper::BudgetExhausted(helper) {
            progress = false;
            'restart: {
                {
                    rt::local!(range_1, vector_vector_Statement_ptr_ptr);
                    CollectStatementLists(range_1, Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
                    let _range_1 = rt::guard(range_1);
                    for list in rt::values(
                        vector_vector_Statement_ptr_ptr::begin(range_1).__i_,
                        vector_vector_Statement_ptr_ptr::end(range_1).__i_,
                    ) {
                        let mut i: usize = 0;
                        while i < __Cr_vector_Statement_ptr_35b77::size(list)
                            && !MinimizationHelper::BudgetExhausted(helper)
                        {
                            'next: {
                                let statement = *__Cr_vector_Statement_ptr_35b77::op_index(list, i);
                                if unordered_set_Statement_ptr::count(&raw const failed, &raw const statement) != 0 {
                                    break 'next;
                                }
                                let mut alternatives = vector_vector_Statement_ptr::new();
                                let _alternatives = rt::guard(&raw mut alternatives);
                                Self::Alternatives(MinimizationHelper::tree(helper), statement, &raw mut alternatives);
                                if vector_vector_Statement_ptr::empty(&raw const alternatives) {
                                    break 'next;
                                }
                                let mut kept = false;
                                for replacement in rt::each(
                                    vector_vector_Statement_ptr::begin(&raw mut alternatives).__i_,
                                    vector_vector_Statement_ptr::end(&raw mut alternatives).__i_,
                                ) {
                                    __Cr_vector_Statement_ptr_35b77::__Cr_erase_T_95407(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::new_T_56(
                                            __Cr_vector_Statement_ptr_35b77::begin(list)
                                                .__Cr_op_add_isize_const_972f5(i as isize),
                                        ),
                                    );
                                    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_3e311(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::new_T_56(
                                            __Cr_vector_Statement_ptr_35b77::begin(list)
                                                .__Cr_op_add_isize_const_972f5(i as isize),
                                        ),
                                        __Cr_vector_Statement_ptr_35b77::begin_const(replacement),
                                        __Cr_vector_Statement_ptr_35b77::end_const(replacement),
                                    );
                                    if MinimizationHelper::Test(helper) {
                                        kept = true;
                                        break;
                                    }
                                    __Cr_vector_Statement_ptr_35b77::__Cr_erase_T_T_dadc1(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::new_T_56(
                                            __Cr_vector_Statement_ptr_35b77::begin(list)
                                                .__Cr_op_add_isize_const_972f5(i as isize),
                                        ),
                                        __wrap_iter::<*const *mut Statement>::new_T_56(
                                            __Cr_vector_Statement_ptr_35b77::begin(list).__Cr_op_add_isize_const_972f5(
                                                i.wrapping_add(__Cr_vector_Statement_ptr_35b77::size(replacement))
                                                    as isize,
                                            ),
                                        ),
                                    );
                                    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_d1c23(
                                        list,
                                        __wrap_iter::<*const *mut Statement>::new_T_56(
                                            __Cr_vector_Statement_ptr_35b77::begin(list)
                                                .__Cr_op_add_isize_const_972f5(i as isize),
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
                                unordered_set_Statement_ptr::__Cr_insert_T_f4005(&raw mut failed, &raw const statement);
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
    pub unsafe fn Alternatives(tree: *mut Tree, statement: *mut Statement, out: *mut vector_vector_Statement_ptr) {
        match (*statement).base.kind {
            node_kind::kBlockStatement => {
                vector_vector_Statement_ptr::__Cr_push_back_T_eda07(
                    out,
                    &raw const (*Node::Cast::<BlockStatement>(statement as *mut Node)).body,
                );
            }
            node_kind::kIfStatement => {
                let n = Node::Cast::<IfStatement>(statement as *mut Node);
                vector_vector_Statement_ptr::__Cr_emplace_back_1091_22537(out);
                BodyStatements((*n).consequent, vector_vector_Statement_ptr::back(out));
                if !(*n).alternate.is_null() {
                    vector_vector_Statement_ptr::__Cr_emplace_back_1091_22537(out);
                    BodyStatements((*n).alternate, vector_vector_Statement_ptr::back(out));
                }
            }
            node_kind::kWhileStatement => {
                vector_vector_Statement_ptr::__Cr_emplace_back_1091_22537(out);
                BodyStatements(
                    (*Node::Cast::<WhileStatement>(statement as *mut Node)).body,
                    vector_vector_Statement_ptr::back(out),
                );
            }
            node_kind::kDoWhileStatement => {
                vector_vector_Statement_ptr::__Cr_emplace_back_1091_22537(out);
                BodyStatements(
                    (*Node::Cast::<DoWhileStatement>(statement as *mut Node)).body,
                    vector_vector_Statement_ptr::back(out),
                );
            }
            node_kind::kForStatement => {
                let n = Node::Cast::<ForStatement>(statement as *mut Node);
                vector_vector_Statement_ptr::__Cr_emplace_back_1091_22537(out);
                if !(*n).init.is_null() {
                    if (*(*n).init).IsStatement() {
                        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                            vector_vector_Statement_ptr::back(out),
                            (*n).init as *mut Statement,
                        );
                    } else if (*(*n).init).IsExpression() {
                        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                            vector_vector_Statement_ptr::back(out),
                            ExprStmt(tree, (*n).init as *mut Expression) as *mut Statement,
                        );
                    }
                }
                BodyStatements((*n).body, vector_vector_Statement_ptr::back(out));
            }
            node_kind::kForInStatement | node_kind::kForOfStatement => {
                let fi = Node::As::<ForInStatement, { ForInStatement::kKind }>(statement as *mut Node);
                let left: *mut Node;
                let right: *mut Expression;
                let body: *mut Statement;
                if !fi.is_null() {
                    left = (*fi).left;
                    right = (*fi).right;
                    body = (*fi).body;
                } else {
                    let fo = Node::Cast::<ForOfStatement>(statement as *mut Node);
                    left = (*fo).left;
                    right = (*fo).right;
                    body = (*fo).body;
                }
                vector_vector_Statement_ptr::__Cr_emplace_back_1091_22537(out);
                // Keep the data flow: bind the loop variable to the iterated value.
                let decl = Node::As::<VariableDeclaration, { VariableDeclaration::kKind }>(left);
                if !decl.is_null() {
                    if vector_VariableDeclarator_ptr::size(&raw const (*decl).declarations) == 1
                        && (**vector_VariableDeclarator_ptr::op_index(&raw mut (*decl).declarations, 0)).init.is_null()
                    {
                        let bound = Tree::New_VariableDeclaration(tree, -1, -1);
                        (*bound).declaration_kind = if (*decl).declaration_kind == variable_kind::kConst {
                            variable_kind::kLet
                        } else {
                            (*decl).declaration_kind
                        };
                        let declarator = Tree::New_VariableDeclarator(tree, -1, -1);
                        (*declarator).target =
                            (**vector_VariableDeclarator_ptr::op_index(&raw mut (*decl).declarations, 0)).target;
                        (*declarator).init = right;
                        vector_VariableDeclarator_ptr::__Cr_push_back_T_7444b(
                            &raw mut (*bound).declarations,
                            declarator,
                        );
                        __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                            vector_vector_Statement_ptr::back(out),
                            bound as *mut Statement,
                        );
                    }
                } else if (*left).IsExpression() {
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_780bf(
                        vector_vector_Statement_ptr::back(out),
                        ExprStmt(
                            tree,
                            Assign(tree, left as *mut Expression, right, assign_op::kAssign) as *mut Expression,
                        ) as *mut Statement,
                    );
                }
                BodyStatements(body, vector_vector_Statement_ptr::back(out));
            }
            node_kind::kTryStatement => {
                let n = Node::Cast::<TryStatement>(statement as *mut Node);
                vector_vector_Statement_ptr::emplace_back_vector_Statement_ptr_ref(out, &raw mut (*(*n).block).body);
                if !(*n).finalizer.is_null() {
                    __Cr_vector_Statement_ptr_35b77::__Cr_insert_T_T_T_542_c4e87(
                        vector_vector_Statement_ptr::back(out),
                        __wrap_iter::<*const *mut Statement>::new_T_56(__Cr_vector_Statement_ptr_35b77::end(
                            vector_vector_Statement_ptr::back(out),
                        )),
                        __Cr_vector_Statement_ptr_35b77::begin(&raw mut (*(*n).finalizer).body),
                        __Cr_vector_Statement_ptr_35b77::end(&raw mut (*(*n).finalizer).body),
                    );
                }
                if !(*n).handler.is_null()
                    && !__Cr_vector_Statement_ptr_35b77::empty(&raw const (*(*(*n).handler).body).body)
                {
                    vector_vector_Statement_ptr::emplace_back_vector_Statement_ptr_ref(
                        out,
                        &raw mut (*(*(*n).handler).body).body,
                    );
                }
            }
            node_kind::kLabeledStatement => {
                vector_vector_Statement_ptr::__Cr_emplace_back_1091_22537(out);
                BodyStatements(
                    (*Node::Cast::<LabeledStatement>(statement as *mut Node)).body,
                    vector_vector_Statement_ptr::back(out),
                );
            }
            node_kind::kWithStatement => {
                vector_vector_Statement_ptr::__Cr_emplace_back_1091_22537(out);
                BodyStatements(
                    (*Node::Cast::<WithStatement>(statement as *mut Node)).body,
                    vector_vector_Statement_ptr::back(out),
                );
            }
            node_kind::kSwitchStatement => {
                let n = Node::Cast::<SwitchStatement>(statement as *mut Node);
                vector_vector_Statement_ptr::__Cr_emplace_back_1091_22537(out);
                for c in rt::values(
                    vector_SwitchCase_ptr::begin(&raw mut (*n).cases).__i_,
                    vector_SwitchCase_ptr::end(&raw mut (*n).cases).__i_,
                ) {
                    for s in rt::values(
                        __Cr_vector_Statement_ptr_35b77::begin(&raw mut (*c).consequent).__i_,
                        __Cr_vector_Statement_ptr_35b77::end(&raw mut (*c).consequent).__i_,
                    ) {
                        if !IsUnlabeledBreak(s) {
                            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(
                                vector_vector_Statement_ptr::back(out),
                                s,
                            );
                        }
                    }
                }
            }
            node_kind::kExpressionStatement => {
                // IIFE: (function () { S })() or (() => { S })().
                let expression = (*Node::Cast::<ExpressionStatement>(statement as *mut Node)).expression;
                let call = Node::As::<CallExpression, { CallExpression::kKind }>(expression as *mut Node);
                if call.is_null() || !__Cr_vector_Expression_ptr_1a37f::empty(&raw const (*call).arguments) {
                    return;
                }
                let mut fn_: *mut FunctionData = std::ptr::null_mut::<FunctionData>();
                let f = Node::As::<FunctionExpression, { FunctionExpression::kKind }>((*call).callee as *mut Node);
                if !f.is_null() {
                    fn_ = if f.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*f).base_FunctionData
                    };
                }
                let a = Node::As::<ArrowFunctionExpression, { ArrowFunctionExpression::kKind }>(
                    (*call).callee as *mut Node,
                );
                if !a.is_null() {
                    fn_ = if a.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*a).base_FunctionData
                    };
                }
                if fn_.is_null()
                    || (*fn_).body.is_null()
                    || !__Cr_vector_Expression_ptr_1a37f::empty(&raw const (*fn_).params)
                {
                    return;
                }
                vector_vector_Statement_ptr::emplace_back_vector_Statement_ptr_ref(out, &raw mut (*(*fn_).body).body);
            }
            _ => {}
        }
    }
}

/// Shortens lists that are not statement lists: call arguments, array
/// elements, object properties, class members, declarators, parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTrimmer {
    pub base: Reducer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTrimmer_vtable {
    pub destroy: unsafe fn(*mut ListTrimmer),
    pub delete: unsafe fn(*mut ListTrimmer),
    pub description: unsafe fn(*const ListTrimmer) -> basic_string_view<i8, char_traits_i8>,
    pub Reduce: unsafe fn(*mut ListTrimmer, *mut MinimizationHelper) -> i32,
}

pub static ListTrimmer_VTABLE: rt::Const<(rt::VTable<ListTrimmer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ListTrimmer_vtable {
        destroy: ListTrimmer::dtor,
        delete: |p0| unsafe {
            ListTrimmer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
        Reduce: ListTrimmer::Reduce,
    },
},));

impl ListTrimmer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"lists".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"drop call arguments, array elements, properties, parameters".as_ptr(),
                    __size_: 59,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const ListTrimmer_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted: i32 = 0;
        let mut visit = ListTrimmer_Reduce_Lambda { helper, accepted: &raw mut accepted };
        local_Walk_Lambda_Node_ptr_Lambda_ref_95_77498(
            Tree::root(MinimizationHelper::tree(helper)) as *mut Node,
            &raw mut visit,
        );
        accepted
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListTrimmer_Reduce_Lambda {
    pub helper: *mut MinimizationHelper,
    pub accepted: *mut i32,
}

impl ListTrimmer_Reduce_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        if MinimizationHelper::BudgetExhausted((*this).helper) {
            return;
        }
        match (*node).kind {
            node_kind::kCallExpression => {
                let v_1 =
                    TrimList::<Expression>(&raw mut (*Node::Cast::<CallExpression>(node)).arguments, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_1);
            }
            node_kind::kNewExpression => {
                let v_2 =
                    TrimList::<Expression>(&raw mut (*Node::Cast::<NewExpression>(node)).arguments, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_2);
            }
            node_kind::kArrayExpression => {
                let v_3 =
                    TrimList::<Expression>(&raw mut (*Node::Cast::<ArrayExpression>(node)).elements, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_3);
            }
            node_kind::kObjectExpression => {
                let v_4 =
                    TrimList::<Node>(&raw mut (*Node::Cast::<ObjectExpression>(node)).properties, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_4);
            }
            node_kind::kClassBody => {
                let v_5 = TrimList::<Node>(&raw mut (*Node::Cast::<ClassBody>(node)).members, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_5);
            }
            node_kind::kVariableDeclaration => {
                let v_6 = TrimList::<VariableDeclarator>(
                    &raw mut (*Node::Cast::<VariableDeclaration>(node)).declarations,
                    1,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_6);
            }
            node_kind::kSequenceExpression => {
                let v_7 = TrimList::<Expression>(
                    &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                    1,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_7);
            }
            node_kind::kSwitchStatement => {
                let v_8 =
                    TrimList::<SwitchCase>(&raw mut (*Node::Cast::<SwitchStatement>(node)).cases, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_8);
            }
            node_kind::kFunctionDeclaration => {
                let v_9 = TrimTrailing_Expression(
                    &raw mut (*Node::Cast::<FunctionDeclaration>(node)).base_FunctionData.params,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_9);
            }
            node_kind::kFunctionExpression => {
                let v_10 = TrimTrailing_Expression(
                    &raw mut (*Node::Cast::<FunctionExpression>(node)).base_FunctionData.params,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_10);
            }
            node_kind::kArrowFunctionExpression => {
                let v_11 = TrimTrailing_Expression(
                    &raw mut (*Node::Cast::<ArrowFunctionExpression>(node)).base_FunctionData.params,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_11);
            }
            _ => {}
        }
    }
}

pub static kExpressionsMaxCallArguments: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_kExpressionsMaxCallArguments() {
    Tunable::ctor(
        kExpressionsMaxCallArguments.p(),
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"minimizer.expressions.max_call_arguments".as_ptr(),
            __size_: 40,
            _of: std::marker::PhantomData,
        },
        2.0,
        0.0,
        8.0,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"leading arguments of a call or `new` that are tried as its replacement (the callee always is)"
                .as_ptr(),
            __size_: 93,
            _of: std::marker::PhantomData,
        },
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier_vtable {
    pub destroy: unsafe fn(*mut ExpressionSimplifier),
    pub delete: unsafe fn(*mut ExpressionSimplifier),
    pub description: unsafe fn(*const ExpressionSimplifier) -> basic_string_view<i8, char_traits_i8>,
    pub Reduce: unsafe fn(*mut ExpressionSimplifier, *mut MinimizationHelper) -> i32,
}

pub static ExpressionSimplifier_VTABLE: rt::Const<(rt::VTable<ExpressionSimplifier_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ExpressionSimplifier_vtable {
            destroy: ExpressionSimplifier::dtor,
            delete: |p0| unsafe {
                ExpressionSimplifier::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            description: |p0| unsafe { Reducer::description(p0 as *const Reducer) },
            Reduce: ExpressionSimplifier::Reduce,
        },
    },));

impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Reducer::dtor(this as *mut Reducer); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"expressions".as_ptr(), rt::zeroed!(allocator<i8>));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"replace expressions by an operand or a constant".as_ptr(),
                    __size_: 47,
                    _of: std::marker::PhantomData,
                },
            );
        }
        (*this).base.base.vptr = &raw const ExpressionSimplifier_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let mut accepted: i32 = 0;
        // (slot, alternative index) pairs that were already rejected.
        let mut failed = unordered_set_usize::new();
        let _failed = rt::guard(&raw mut failed);
        let mut progress = true;
        while progress && !MinimizationHelper::BudgetExhausted(helper) {
            progress = false;
            let mut slots = rt::room!(__Cr_vector_Slot_9e558);
            Self::CollectSlots(&raw mut slots, Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
            let _slots = rt::guard(&raw mut slots);
            for s in rt::each(
                __Cr_vector_Slot_9e558::begin(&raw mut slots).__i_,
                __Cr_vector_Slot_9e558::end(&raw mut slots).__i_,
            ) {
                if MinimizationHelper::BudgetExhausted(helper) {
                    break;
                }
                let slot = (*s).field;
                let current = *slot as *mut Expression;
                if Self::IsAtomic(current) {
                    continue;
                }
                // A loop condition is only ever replaced by a falsy constant: any
                // other replacement risks turning the loop into an infinite one.
                let mut alternatives = rt::room!(__Cr_vector_Expression_ptr_1a37f);
                if (*s).loop_test {
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        &raw mut alternatives,
                        initializer_list::<*mut Expression> {
                            __begin_: &[Num(MinimizationHelper::tree(helper), 0.0) as *mut Expression]
                                as *const [*mut Expression; 1]
                                as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                } else {
                    Self::Alternatives(&raw mut alternatives, MinimizationHelper::tree(helper), current);
                }
                let _alternatives = rt::guard(&raw mut alternatives);
                let mut alt: usize = 0;
                'outer: while alt < __Cr_vector_Expression_ptr_1a37f::size(&raw const alternatives) {
                    'next: {
                        // Slots are 8-byte aligned pointers; 4 bits hold the index of
                        // any alternative (at most max_call_arguments + 3 of them).
                        let key = (slot as usize).wrapping_mul(16).wrapping_add(alt);
                        if unordered_set_usize::count_usize_ref(&raw const failed, &raw const key) != 0 {
                            break 'next;
                        }
                        *slot = *__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut alternatives, alt) as *mut Node;
                        if MinimizationHelper::Test(helper) {
                            accepted = accepted.wrapping_add(1);
                            progress = true;
                            break 'outer;
                        }
                        *slot = current as *mut Node;
                        unordered_set_usize::__Cr_insert_usize_ref_a9a43(&raw mut failed, &raw const key);
                    }
                    alt = alt.wrapping_add(1);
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
    pub unsafe fn IsAtomic(e: *const Expression) -> bool {
        match (*e).base.kind {
            node_kind::kIdentifier
            | node_kind::kNullLiteral
            | node_kind::kBooleanLiteral
            | node_kind::kNumericLiteral
            | node_kind::kBigIntLiteral
            | node_kind::kStringLiteral
            | node_kind::kRegExpLiteral
            | node_kind::kThisExpression
            | node_kind::kSuper
            | node_kind::kPrivateIdentifier
            | node_kind::kMetaProperty
            | node_kind::kTemplateLiteral => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn IsValueOperand(e: *const Expression) -> bool {
        !e.is_null()
            && !(*e).base.Is::<{ SpreadElement::kKind }>()
            && !(*e).base.Is::<{ Super::kKind }>()
            && !(*e).base.Is::<{ PrivateIdentifier::kKind }>()
            && !Node::IsPattern(e as *const Node)
    }
}

/// An expression slot in value position. `loop_test` marks the condition of
/// a loop, which must only be replaced by something that terminates it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier_Slot {
    pub field: *mut *mut Node,
    pub loop_test: bool,
}

impl ExpressionSimplifier {
    /// Slots holding an expression in value position whose replacement by an
    /// arbitrary expression keeps the program syntactically valid.
    #[inline]
    pub unsafe fn CollectSlots(ret: *mut __Cr_vector_Slot_9e558, root: *mut Node) {
        *ret = __Cr_vector_Slot_9e558::new();
        let _slots = rt::guard(ret);
        let mut add = ExpressionSimplifier_CollectSlots_Lambda_838 { slots: ret };
        let mut add_loop_test = ExpressionSimplifier_CollectSlots_Lambda_843 { slots: ret };
        let mut add_list = ExpressionSimplifier_CollectSlots_Lambda_848 { add: &raw mut add };
        let mut visit = ExpressionSimplifier_CollectSlots_Lambda_853 {
            add: &raw mut add,
            add_loop_test: &raw mut add_loop_test,
            add_list: &raw mut add_list,
        };
        local_Walk_Lambda_Node_ptr_Lambda_ref_95_139b9(root, &raw mut visit);
        core::mem::forget(_slots);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier_CollectSlots_Lambda_838 {
    pub slots: *mut __Cr_vector_Slot_9e558,
}

impl ExpressionSimplifier_CollectSlots_Lambda_838 {
    #[inline]
    pub unsafe fn call_Expression(this: *const Self, field: *mut *mut Expression) {
        if ExpressionSimplifier::IsValueOperand(*field) {
            __Cr_vector_Slot_9e558::__Cr_push_back_T_780bf(
                (*this).slots,
                ExpressionSimplifier_Slot { field: field as *mut *mut Node, loop_test: false },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier_CollectSlots_Lambda_843 {
    pub slots: *mut __Cr_vector_Slot_9e558,
}

impl ExpressionSimplifier_CollectSlots_Lambda_843 {
    #[inline]
    pub unsafe fn call_Expression(this: *const Self, field: *mut *mut Expression) {
        if ExpressionSimplifier::IsValueOperand(*field) {
            __Cr_vector_Slot_9e558::__Cr_push_back_T_780bf(
                (*this).slots,
                ExpressionSimplifier_Slot { field: field as *mut *mut Node, loop_test: true },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier_CollectSlots_Lambda_848 {
    pub add: *mut ExpressionSimplifier_CollectSlots_Lambda_838,
}

impl ExpressionSimplifier_CollectSlots_Lambda_848 {
    #[inline]
    pub unsafe fn call(this: *const Self, list: *mut __Cr_vector_Expression_ptr_1a37f) {
        for e in rt::each(
            __Cr_vector_Expression_ptr_1a37f::begin(list).__i_,
            __Cr_vector_Expression_ptr_1a37f::end(list).__i_,
        ) {
            ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, e);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier_CollectSlots_Lambda_853 {
    pub add: *mut ExpressionSimplifier_CollectSlots_Lambda_838,
    pub add_loop_test: *mut ExpressionSimplifier_CollectSlots_Lambda_843,
    pub add_list: *mut ExpressionSimplifier_CollectSlots_Lambda_848,
}

impl ExpressionSimplifier_CollectSlots_Lambda_853 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        match (*node).kind {
            node_kind::kExpressionStatement => {
                let n = Node::Cast::<ExpressionStatement>(node);
                if !(*n).is_directive {
                    ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                        (*this).add,
                        &raw mut (*n).expression,
                    );
                }
            }
            node_kind::kVariableDeclarator => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<VariableDeclarator>(node)).init,
                );
            }
            node_kind::kReturnStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<ReturnStatement>(node)).argument,
                );
            }
            node_kind::kThrowStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<ThrowStatement>(node)).argument,
                );
            }
            node_kind::kIfStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<IfStatement>(node)).test,
                );
            }
            node_kind::kWhileStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_843::call_Expression(
                    (*this).add_loop_test,
                    &raw mut (*Node::Cast::<WhileStatement>(node)).test,
                );
            }
            node_kind::kDoWhileStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_843::call_Expression(
                    (*this).add_loop_test,
                    &raw mut (*Node::Cast::<DoWhileStatement>(node)).test,
                );
            }
            node_kind::kForStatement => {
                // The update expression is deliberately left alone: `i++` -> `0`
                // is an infinite loop whenever the test still depends on `i`.
                ExpressionSimplifier_CollectSlots_Lambda_843::call_Expression(
                    (*this).add_loop_test,
                    &raw mut (*Node::Cast::<ForStatement>(node)).test,
                );
            }
            node_kind::kForInStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<ForInStatement>(node)).right,
                );
            }
            node_kind::kForOfStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<ForOfStatement>(node)).right,
                );
            }
            node_kind::kSwitchStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<SwitchStatement>(node)).discriminant,
                );
            }
            node_kind::kSwitchCase => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<SwitchCase>(node)).test,
                );
            }
            node_kind::kCallExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast::<CallExpression>(node)).arguments,
                );
            }
            node_kind::kNewExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast::<NewExpression>(node)).arguments,
                );
            }
            node_kind::kNativeCallExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast::<NativeCallExpression>(node)).arguments,
                );
            }
            node_kind::kBinaryExpression => {
                let n = Node::Cast::<BinaryExpression>(node);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).left);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).right);
            }
            node_kind::kLogicalExpression => {
                let n = Node::Cast::<LogicalExpression>(node);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).left);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).right);
            }
            node_kind::kAssignmentExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<AssignmentExpression>(node)).right,
                );
            }
            node_kind::kUnaryExpression => {
                let n = Node::Cast::<UnaryExpression>(node);
                if (*n).op != unary_op::kDelete {
                    ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).argument);
                }
            }
            node_kind::kMemberExpression => {
                let n = Node::Cast::<MemberExpression>(node);
                if (*n).computed {
                    ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).property);
                }
            }
            node_kind::kConditionalExpression => {
                let n = Node::Cast::<ConditionalExpression>(node);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).test);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).consequent);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).alternate);
            }
            node_kind::kArrayExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast::<ArrayExpression>(node)).elements,
                );
            }
            node_kind::kObjectExpression => {
                let range_1 = &raw mut (*Node::Cast::<ObjectExpression>(node)).properties;
                for member in rt::values(
                    __Cr_vector_Node_ptr_bfb49::begin(range_1).__i_,
                    __Cr_vector_Node_ptr_bfb49::end(range_1).__i_,
                ) {
                    let property = Node::As::<Property, { Property::kKind }>(member);
                    if property.is_null()
                        || (*property).property_kind != property_kind::kInit
                        || (*property).shorthand
                        || (*property).method
                    {
                        continue;
                    }
                    ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                        (*this).add,
                        &raw mut (*property).value,
                    );
                    if (*property).computed {
                        ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                            (*this).add,
                            &raw mut (*property).key,
                        );
                    }
                }
            }
            node_kind::kSpreadElement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<SpreadElement>(node)).argument,
                );
            }
            node_kind::kAwaitExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<AwaitExpression>(node)).argument,
                );
            }
            node_kind::kYieldExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<YieldExpression>(node)).argument,
                );
            }
            node_kind::kSequenceExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast::<SequenceExpression>(node)).expressions,
                );
            }
            node_kind::kTemplateLiteral => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast::<TemplateLiteral>(node)).expressions,
                );
            }
            node_kind::kArrowFunctionExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<ArrowFunctionExpression>(node)).base_FunctionData.expression_body,
                );
            }
            node_kind::kPropertyDefinition => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast::<PropertyDefinition>(node)).value,
                );
            }
            _ => {}
        }
    }
}

impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn Alternatives(ret: *mut __Cr_vector_Expression_ptr_1a37f, tree: *mut Tree, e: *mut Expression) {
        *ret = __Cr_vector_Expression_ptr_1a37f::new();
        let _out = rt::guard(ret);
        let operand = ExpressionSimplifier_Alternatives_Lambda { out: ret };
        match (*e).base.kind {
            node_kind::kBinaryExpression => {
                let n = Node::Cast::<BinaryExpression>(e as *mut Node);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).left);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).right);
            }
            node_kind::kLogicalExpression => {
                let n = Node::Cast::<LogicalExpression>(e as *mut Node);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).left);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).right);
            }
            node_kind::kConditionalExpression => {
                let n = Node::Cast::<ConditionalExpression>(e as *mut Node);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).consequent);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).alternate);
            }
            node_kind::kCallExpression => {
                let n = Node::Cast::<CallExpression>(e as *mut Node);
                let max_args = Tunable::AsInt(kExpressionsMaxCallArguments.p()) as usize;
                let mut i: usize = 0;
                while i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).arguments) && i < max_args {
                    ExpressionSimplifier_Alternatives_Lambda::call(
                        &raw const operand,
                        *__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).arguments, i),
                    );
                    i = i.wrapping_add(1);
                }
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).callee);
            }
            node_kind::kNewExpression => {
                let n = Node::Cast::<NewExpression>(e as *mut Node);
                let max_args = Tunable::AsInt(kExpressionsMaxCallArguments.p()) as usize;
                let mut i: usize = 0;
                while i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*n).arguments) && i < max_args {
                    ExpressionSimplifier_Alternatives_Lambda::call(
                        &raw const operand,
                        *__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*n).arguments, i),
                    );
                    i = i.wrapping_add(1);
                }
            }
            node_kind::kMemberExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast::<MemberExpression>(e as *mut Node)).object,
                );
            }
            node_kind::kUnaryExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast::<UnaryExpression>(e as *mut Node)).argument,
                );
            }
            node_kind::kAwaitExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast::<AwaitExpression>(e as *mut Node)).argument,
                );
            }
            node_kind::kYieldExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast::<YieldExpression>(e as *mut Node)).argument,
                );
            }
            node_kind::kAssignmentExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast::<AssignmentExpression>(e as *mut Node)).right,
                );
            }
            node_kind::kSequenceExpression => {
                let n = Node::Cast::<SequenceExpression>(e as *mut Node);
                if !__Cr_vector_Expression_ptr_1a37f::empty(&raw const (*n).expressions) {
                    ExpressionSimplifier_Alternatives_Lambda::call(
                        &raw const operand,
                        *__Cr_vector_Expression_ptr_1a37f::back(&raw mut (*n).expressions),
                    );
                }
            }
            node_kind::kChainExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast::<ChainExpression>(e as *mut Node)).expression,
                );
            }
            node_kind::kTaggedTemplateExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast::<TaggedTemplateExpression>(e as *mut Node)).quasi as *mut Expression,
                );
            }
            _ => {}
        }
        if !(*e).base.Is::<{ FunctionExpression::kKind }>()
            && !(*e).base.Is::<{ ArrowFunctionExpression::kKind }>()
            && !(*e).base.Is::<{ ClassExpression::kKind }>()
        {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(ret, Num(tree, 0.0) as *mut Expression);
        }
        core::mem::forget(_out);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier_Alternatives_Lambda {
    pub out: *mut __Cr_vector_Expression_ptr_1a37f,
}

impl ExpressionSimplifier_Alternatives_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *mut Expression) {
        if ExpressionSimplifier::IsValueOperand(candidate) {
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b((*this).out, candidate);
        }
    }
}

impl Minimizer {
    // ---------------------------------------------------------------------------
    // Minimizer

    pub unsafe fn ctor(this: *mut Self, options: MinimizerOptions) {
        (*this).options_ = options;
        Self::CreateDefaultReducers(&raw mut (*this).reducers_);
    }

    pub unsafe fn dtor(this: *mut Self) { vector_unique_ptr_Reducer::__Cr_dtor_8eda8(&raw mut (*this).reducers_); }

    /// Every reducer (the components), in registration order.
    pub unsafe fn CreateDefaultReducers(ret: *mut vector_unique_ptr_Reducer) {
        *ret = vector_unique_ptr_Reducer::new();
        let _reducers = rt::guard(ret);
        vector_unique_ptr_Reducer::__Cr_push_back_T_73067(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::__Cr_new_T_192_5224d::<StatementRemover>(
                &mut rt::scoped(make_unique_StatementRemover_0()).0,
            ))
            .0,
        );
        vector_unique_ptr_Reducer::__Cr_push_back_T_73067(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::__Cr_new_T_192_5224d::<Unwrapper>(
                &mut rt::scoped(make_unique_Unwrapper_0()).0,
            ))
            .0,
        );
        vector_unique_ptr_Reducer::__Cr_push_back_T_73067(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::__Cr_new_T_192_5224d::<ListTrimmer>(
                &mut rt::scoped(make_unique_ListTrimmer_0()).0,
            ))
            .0,
        );
        vector_unique_ptr_Reducer::__Cr_push_back_T_73067(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::__Cr_new_T_192_5224d::<ExpressionSimplifier>(
                &mut rt::scoped(make_unique_ExpressionSimplifier_0()).0,
            ))
            .0,
        );
        // Not in the default order (see DefaultOrder): on crash reproducers they
        // reach the same result as `statements` with 5-12% more tests. Enable
        // them with stages.minimize.reducers or `minimize --reducer=`.
        vector_unique_ptr_Reducer::__Cr_push_back_T_73067(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::__Cr_new_T_192_5224d::<Truncator>(
                &mut rt::scoped(make_unique_Truncator_0()).0,
            ))
            .0,
        );
        vector_unique_ptr_Reducer::__Cr_push_back_T_73067(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::__Cr_new_T_192_5224d::<DataflowReducer>(
                &mut rt::scoped(make_unique_DataflowReducer_0()).0,
            ))
            .0,
        );
        core::mem::forget(_reducers);
    }

    /// The reducers Minimize() runs when no order is configured, in order.
    pub unsafe fn DefaultOrder() -> *const vector_string_view {
        // Never deleted: no destructor runs when the process exits.
        if Minimizer_DefaultOrder_kOrder_guard.begin() {
            *Minimizer_DefaultOrder_kOrder.start() = {
                let p_1 = rt::operator_new(size_of::<vector_string_view>()) as *mut vector_string_view;
                let t_2: [basic_string_view<i8, char_traits_i8>; 4] = [
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"statements".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"unwrap".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"lists".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"expressions".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                ];
                vector_string_view::__Cr_ctor_T_494ed(
                    p_1,
                    initializer_list_string_view {
                        __begin_: &raw const t_2 as *const basic_string_view<i8, char_traits_i8>,
                        __size_: 4,
                    },
                );
                p_1
            };
            Minimizer_DefaultOrder_kOrder_guard.end();
        }
        *Minimizer_DefaultOrder_kOrder.p()
    }
}

/// Never deleted: no destructor runs when the process exits.
pub static Minimizer_DefaultOrder_kOrder: rt::Late<*const vector_string_view> = rt::Late::zeroed();

pub static Minimizer_DefaultOrder_kOrder_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Minimizer {
    pub unsafe fn Find(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> *mut Reducer {
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(&raw const (*this).reducers_).__i_,
            vector_unique_ptr_Reducer::end_const(&raw const (*this).reducers_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1(
                name,
                <basic_string<i8>>::to_string_view(Component::name((*reducer).op_arrow() as *const Component)),
            ) {
                return (*reducer).get();
            }
        }
        std::ptr::null_mut::<Reducer>()
    }

    pub unsafe fn Names(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::new();
        let _names = rt::guard(ret);
        vector_string::__Cr_reserve_usize_4df19(ret, vector_unique_ptr_Reducer::size(&raw const (*this).reducers_));
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(&raw const (*this).reducers_).__i_,
            vector_unique_ptr_Reducer::end_const(&raw const (*this).reducers_).__i_,
        ) {
            vector_string::__Cr_push_back_string_ref_ccded(
                ret,
                Component::name((*reducer).op_arrow() as *const Component),
            );
        }
        core::mem::forget(_names);
    }

    pub unsafe fn Components(ret: *mut vector_const_Component_ptr, this: *const Self) {
        *ret = vector_const_Component_ptr::new();
        let _components = rt::guard(ret);
        vector_const_Component_ptr::__Cr_reserve_usize_4df19(
            ret,
            vector_unique_ptr_Reducer::size(&raw const (*this).reducers_),
        );
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(&raw const (*this).reducers_).__i_,
            vector_unique_ptr_Reducer::end_const(&raw const (*this).reducers_).__i_,
        ) {
            vector_const_Component_ptr::__Cr_push_back_T_780bf(ret, (*reducer).get() as *const Component);
        }
        core::mem::forget(_components);
    }

    /// Minimizes `tree` in place with all reducers. `checker` (optional)
    /// filters candidates the V8 parser rejects before they reach the oracle.
    pub unsafe fn Minimize(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const __Cr_function_8eaa9<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
    ) -> MinimizationResult {
        Self::Minimize_MinimizerOptions_ref(this, tree, oracle, checker, &raw const (*this).options_)
    }

    pub unsafe fn Minimize_MinimizerOptions_ref(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const __Cr_function_8eaa9<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) -> MinimizationResult {
        let mut reducers = vector_Reducer_ptr::new();
        let _reducers = rt::guard(&raw mut reducers);
        let range_1 = Self::DefaultOrder();
        for name in
            rt::values(vector_string_view::begin_const(range_1).__i_, vector_string_view::end_const(range_1).__i_)
        {
            vector_Reducer_ptr::__Cr_push_back_T_780bf(&raw mut reducers, Self::Find(this, name));
        }
        Self::MinimizeWith_MinimizerOptions_ref(this, &raw const reducers, tree, oracle, checker, options)
    }

    /// Same with an explicit reducer sequence.
    pub unsafe fn MinimizeWith(
        this: *const Self,
        reducers: *const vector_Reducer_ptr,
        tree: *mut Tree,
        oracle: *const __Cr_function_8eaa9<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
    ) -> MinimizationResult {
        Self::MinimizeWith_MinimizerOptions_ref(this, reducers, tree, oracle, checker, &raw const (*this).options_)
    }

    pub unsafe fn MinimizeWith_MinimizerOptions_ref(
        this: *const Self,
        reducers: *const vector_Reducer_ptr,
        tree: *mut Tree,
        oracle: *const __Cr_function_8eaa9<*const basic_string<i8>>,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) -> MinimizationResult {
        let stopwatch = Stopwatch::new();
        rt::local!(helper, MinimizationHelper);
        MinimizationHelper::ctor(helper, tree, oracle, checker, options);
        (*MinimizationHelper::mutable_result(helper)).nodes_before = CountNodes(Tree::root(tree) as *const Node);
        let mut last_changer: i32 = -1;
        let mut round: i32 = 0;
        while round < (*options).max_rounds {
            let mut accepted: i32 = 0;
            let mut fixed_point = false;
            let mut i: usize = 0;
            while i < vector_Reducer_ptr::size(reducers) {
                if last_changer == i as i32 {
                    fixed_point = true;
                    break;
                }
                if MinimizationHelper::BudgetExhausted(helper) {
                    break;
                }
                let reducer = *vector_Reducer_ptr::op_index_const(reducers, i);
                MinimizationHelper::set_reducer(helper, reducer);
                __Cr___atomic_base_b8bb1::<usize>::__Cr_op_post_inc_i32_120d6(
                    &raw mut (*Component::stats(reducer as *mut Component)).invocations.base,
                    0,
                );
                let n: i32 = ((**(reducer as *const *const Reducer_vtable)).Reduce)(reducer, helper);
                __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
                    &raw mut (*Component::stats(reducer as *mut Component)).produced.base,
                    n as usize,
                );
                accepted = accepted.wrapping_add(n);
                if n > 0 {
                    last_changer = i as i32;
                }
                i = i.wrapping_add(1);
            }
            if fixed_point || accepted == 0 || MinimizationHelper::BudgetExhausted(helper) {
                break;
            }
            round = round.wrapping_add(1);
        }
        // Semantically neutral clean-up that needs no test.
        RemoveEmptyStatements(Tree::root(tree) as *mut Node);
        let mut result = *MinimizationHelper::result(helper);
        result.nodes_after = CountNodes(Tree::root(tree) as *const Node);
        result.time_us = Stopwatch::ElapsedUs(&raw const stopwatch);
        result.budget_exhausted = MinimizationHelper::BudgetExhausted(helper);
        result
    }
}

impl MinimizerOptions {
    /// The test budget for a program that executes in exec_time_us.
    pub unsafe fn TestsFor(this: *const Self, exec_time_us: usize) -> i32 {
        if (*this).target_time_ms == 0 || exec_time_us == 0 {
            return (*this).max_tests;
        }
        let affordable: usize = rt::div((*this).target_time_ms.wrapping_mul(1000), exec_time_us);
        let tests: i32 = if affordable > (*this).max_tests as usize { (*this).max_tests } else { affordable as i32 };
        tests.max((*this).min_tests.min((*this).max_tests))
    }

    /// These options with max_tests replaced by TestsFor(exec_time_us).
    pub unsafe fn ForProgram(this: *const Self, exec_time_us: usize) -> Self {
        let mut scaled = *this;
        scaled.max_tests = Self::TestsFor(this, exec_time_us);
        scaled
    }
}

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
    pub tree_: *mut Tree,
    pub oracle_: *const __Cr_function_8eaa9<*const basic_string<i8>>,
    pub checker_: *mut SyntaxChecker,
    pub options_: *const MinimizerOptions,
    pub reducer_: *mut Reducer,
    pub result_: MinimizationResult,
    pub start_us_: usize,
}

impl MinimizationHelper {
    #[inline]
    pub unsafe fn tree(this: *mut Self) -> *mut Tree { (*this).tree_ }

    #[inline]
    pub unsafe fn set_reducer(this: *mut Self, reducer: *mut Reducer) { (*this).reducer_ = reducer; }

    #[inline]
    pub unsafe fn result(this: *const Self) -> *const MinimizationResult { &raw const (*this).result_ }

    #[inline]
    pub unsafe fn mutable_result(this: *mut Self) -> *mut MinimizationResult { &raw mut (*this).result_ }
}

/// One minimization strategy (statement removal, block unwrapping, ...).
/// Reducers are Components: `redline minimize --reducer=NAME` runs one alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reducer {
    pub base: Component,
    pub description_: basic_string_view<i8, char_traits_i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reducer_vtable {
    pub destroy: unsafe fn(*mut Reducer),
    pub delete: unsafe fn(*mut Reducer),
    pub description: unsafe fn(*const Reducer) -> basic_string_view<i8, char_traits_i8>,
    pub Reduce: unsafe fn(*mut Reducer, *mut MinimizationHelper) -> i32,
}

pub static Reducer_VTABLE: rt::Const<(rt::VTable<Reducer_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Reducer_vtable {
        destroy: Reducer::dtor,
        delete: |p0| unsafe {
            Reducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        description: Reducer::description,
        Reduce: |p0, p1| rt::pure_virtual(),
    },
},));

impl Reducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Component::dtor(this as *mut Component); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        name: *mut basic_string<i8>,
        description: basic_string_view<i8, char_traits_i8>,
    ) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            Component::ctor(this as *mut Component, t_1.live());
        }
        (*this).base.vptr = &raw const Reducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).description_ = description;
    }

    #[inline]
    pub unsafe fn description(this: *const Self) -> basic_string_view<i8, char_traits_i8> { (*this).description_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Minimizer {
    pub options_: MinimizerOptions,
    pub reducers_: vector_unique_ptr_Reducer,
}

impl rt::Destroy for Minimizer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Minimizer) { Minimizer::dtor(this) }
}

impl Minimizer {
    #[inline]
    pub unsafe fn reducers(this: *const Self) -> *const vector_unique_ptr_Reducer { &raw const (*this).reducers_ }
}
