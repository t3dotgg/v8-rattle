// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/minimizer/minimizer.cc, experimental/redline/minimizer/minimizer.h

use crate::experimental::redline::base::time_util::{MonotonicNowUs, Stopwatch};
use crate::experimental::redline::base::v8_runtime::SyntaxChecker;
use crate::experimental::redline::copies::lib::__algorithm::remove_if::remove_if_24bf;
use crate::experimental::redline::copies::lib::__algorithm::sort::sort_e51e;
use crate::experimental::redline::copies::lib::__functional::function::__Cr_function_fn_59488;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Binding_ptr_ptr, __wrap_iter_const_Expression_ptr_ptr, __wrap_iter_const_Identifier_ptr_ptr,
    __wrap_iter_const_Node_ptr_ptr, __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_const_SwitchCase_ptr_ptr,
    __wrap_iter_const_VariableDeclarator_ptr_ptr, op_eq___wrap_iter_const_Binding_ptr_ptr_ref,
    op_eq___wrap_iter_const_Identifier_ptr_ptr_ref, op_eq___wrap_iter_const_VariableDeclarator_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__memory::unique_ptr::{
    make_unique_DataflowReducer_0, make_unique_ExpressionSimplifier_0, make_unique_ListTrimmer_0,
    make_unique_StatementRemover_0, make_unique_Truncator_0, make_unique_Unwrapper_0, unique_ptr_Reducer,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    get_0_const_usize_vector_usize, get_1_const_usize_vector_usize,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    __Cr_vector_Slot_9e558, vector_Binding_ptr, vector_Expression_ptr, vector_Identifier_ptr, vector_Node_ptr,
    vector_Reducer_ptr, vector_Statement_ptr, vector_SwitchCase_ptr, vector_VariableDeclarator_ptr,
    vector_const_Component_ptr, vector_unique_ptr_Reducer, vector_vector_Statement_ptr,
    vector_vector_Statement_ptr_ptr, vector_vector_usize,
};
use crate::experimental::redline::copies::lib::initializer_list::initializer_list_Expression_ptr;
use crate::experimental::redline::copies::lib::map::{
    __map_iterator_f24c, map_usize_vector_usize, op_ne___map_iterator_f24c_ref,
};
use crate::experimental::redline::copies::lib::unordered_set::{
    unordered_set_Statement_ptr, unordered_set_const_Identifier_ptr, unordered_set_vector_Statement_ptr_ptr,
};
use crate::experimental::redline::core_::ast_builder::{Assign, ExprStmt, Num};
use crate::experimental::redline::core_::component::{Component, ComponentStats};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::fast::ast::{
    CountNodes, Expression, FunctionData, Identifier, Node, Statement, VariableDeclaration, VariableDeclarator,
    assign_op, node_kind, property_kind, unary_op, variable_kind,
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
use crate::lib::__atomic::atomic::__atomic_base_usize_1;
use crate::lib::__bit_reference::__bit_reference_vector_bool_1;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__vector::vector::{vector_string, vector_usize};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::initializer_list::initializer_list_string_view;
use crate::lib::string::string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::lib::unordered_set::unordered_set_usize;
use crate::src::copies::lib::__utility::pair::pair_const_usize_vector_usize;
use crate::src::copies::lib::__vector::vector::vector_string_view;

impl MinimizationHelper {
    pub unsafe fn ctor(
        this: *mut Self,
        tree: *mut Tree,
        oracle: *const __Cr_function_fn_59488,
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

    pub unsafe fn Test(this: *mut Self) -> bool {
        if Self::BudgetExhausted(this) {
            (*this).result_.budget_exhausted = true;
            return false;
        }
        let mut source = rt::room!(string);
        Print(&raw mut source, Tree::root((*this).tree_) as *const Node, &PrintOptions::new());
        let _source = rt::guard(&raw mut source);
        if !(*this).checker_.is_null() {
            let mut message = rt::room!(string);
            string::ctor(&raw mut message);
            let _message = rt::guard(&raw mut message);
            if !SyntaxChecker::Accepts((*this).checker_, string::to_string_view(&raw const source), &raw mut message) {
                (*this).result_.syntax_rejected = (*this).result_.syntax_rejected.wrapping_add(1);
                if !(*this).reducer_.is_null() {
                    __atomic_base_usize_1::op_post_inc(
                        &raw mut (*Component::stats((*this).reducer_ as *mut Component)).invalid.base,
                        0,
                    );
                }
                return false;
            }
        }
        (*this).result_.tests = (*this).result_.tests.wrapping_add(1);
        let stopwatch = Stopwatch::new();
        let ok = __Cr_function_fn_59488::call((*this).oracle_, &raw const source);
        if !(*this).reducer_.is_null() {
            let stats: *mut ComponentStats = Component::stats((*this).reducer_ as *mut Component);
            __atomic_base_usize_1::op_post_inc(&raw mut (*stats).executed.base, 0);
            __atomic_base_usize_1::op_add_assign(
                &raw mut (*stats).time_us.base,
                Stopwatch::ElapsedUs(&raw const stopwatch),
            );
            if ok {
                __atomic_base_usize_1::op_post_inc(&raw mut (*stats).succeeded.base, 0);
            } else {
                __atomic_base_usize_1::op_post_inc(&raw mut (*stats).failed.base, 0);
            }
        }
        if ok {
            (*this).result_.accepted = (*this).result_.accepted.wrapping_add(1);
        }
        ok
    }
}

pub unsafe fn local_Walk_Lambda_Node_ptr_Lambda_ref_95_b7991(node: *mut Node, f: *mut CollectStatementLists_Lambda) {
    if node.is_null() {
        return;
    }
    CollectStatementLists_Lambda::call(f, node);
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_05214(node, &mut local_Walk_Lambda_Lambda_100_050bc { f });
}

pub unsafe fn local_Walk_Lambda_Node_ptr_Lambda_ref_95_347af(
    node: *mut Node,
    f: *mut DataflowReducer_Parts_Lambda_342,
) {
    if node.is_null() {
        return;
    }
    DataflowReducer_Parts_Lambda_342::call(f, node);
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_eaeef(node, &mut local_Walk_Lambda_Lambda_100_05f9b { f });
}

pub unsafe fn local_Walk_Lambda_Node_ptr_Lambda_ref_95_77498(node: *mut Node, f: *mut ListTrimmer_Reduce_Lambda) {
    if node.is_null() {
        return;
    }
    ListTrimmer_Reduce_Lambda::call(f, node);
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_f57f2(node, &mut local_Walk_Lambda_Lambda_100_31b6a { f });
}

pub unsafe fn local_Walk_Lambda_Node_ptr_Lambda_ref_95_139b9(
    node: *mut Node,
    f: *mut ExpressionSimplifier_CollectSlots_Lambda_853,
) {
    if node.is_null() {
        return;
    }
    ExpressionSimplifier_CollectSlots_Lambda_853::call(f, node);
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_4b007(node, &mut local_Walk_Lambda_Lambda_100_71eb9 { f });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_Walk_Lambda_Lambda_100_05f9b {
    pub f: *mut DataflowReducer_Parts_Lambda_342,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_Walk_Lambda_Lambda_100_71eb9 {
    pub f: *mut ExpressionSimplifier_CollectSlots_Lambda_853,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_Walk_Lambda_Lambda_100_050bc {
    pub f: *mut CollectStatementLists_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct local_Walk_Lambda_Lambda_100_31b6a {
    pub f: *mut ListTrimmer_Reduce_Lambda,
}

impl local_Walk_Lambda_Lambda_100_050bc {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_b7991(*slot, (*this).f);
        }
    }
}

impl local_Walk_Lambda_Lambda_100_05f9b {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_347af(*slot, (*this).f);
        }
    }
}

impl local_Walk_Lambda_Lambda_100_31b6a {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_77498(*slot, (*this).f);
        }
    }
}

impl local_Walk_Lambda_Lambda_100_71eb9 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_139b9(*slot, (*this).f);
        }
    }
}

pub unsafe fn StatementListOf(node: *mut Node) -> *mut vector_Statement_ptr {
    match (*node).kind {
        node_kind::kProgram => &raw mut (*Node::Cast_Program(node)).body,
        node_kind::kBlockStatement => &raw mut (*Node::Cast_BlockStatement(node)).body,
        node_kind::kSwitchCase => &raw mut (*Node::Cast_SwitchCase(node)).consequent,
        node_kind::kStaticBlock => &raw mut (*Node::Cast_StaticBlock(node)).body,
        _ => std::ptr::null_mut::<vector_Statement_ptr>(),
    }
}

// Every statement list reachable from `root`, outermost first.
pub unsafe fn CollectStatementLists(ret: *mut vector_vector_Statement_ptr_ptr, root: *mut Node) {
    *ret = vector_vector_Statement_ptr_ptr::new();
    let _lists = rt::guard(ret);
    let mut visit = CollectStatementLists_Lambda { lists: ret };
    local_Walk_Lambda_Node_ptr_Lambda_ref_95_b7991(root, &raw mut visit);
    _lists.forget();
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
            vector_vector_Statement_ptr_ptr::push_back((*this).lists, &raw const list);
        }
    }
}

// The statements of a body: the block's statements or the statement itself.
pub unsafe fn BodyStatements(body: *mut Statement, out: *mut vector_Statement_ptr) {
    if body.is_null() {
        return;
    }
    let block = Node::As_BlockStatement(body as *mut Node);
    if !block.is_null() {
        vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
            out,
            __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::end(out)),
            vector_Statement_ptr::begin(&raw mut (*block).body),
            vector_Statement_ptr::end(&raw mut (*block).body),
        );
    } else {
        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(out, &raw const body);
    }
}

pub unsafe fn IsUnlabeledBreak(s: *const Statement) -> bool {
    let b = Node::As_BreakStatement(s as *const Node);
    !b.is_null() && (*b).label.is_null()
}

// Removes a contiguous range of a list, tests, and restores on failure.
// Returns whether the removal was kept.
pub unsafe fn TryRemoveRange_Expression(
    list: *mut vector_Expression_ptr,
    begin: usize,
    end: usize,
    helper: *mut MinimizationHelper,
) -> bool {
    let mut removed = rt::room!(vector_Expression_ptr);
    vector_Expression_ptr::ctor___wrap_iter_Expression_ptr_ptr_0(
        &raw mut removed,
        vector_Expression_ptr::begin(list).op_add(begin as isize),
        vector_Expression_ptr::begin(list).op_add(end as isize),
    );
    let _removed = rt::guard(&raw mut removed);
    vector_Expression_ptr::erase___wrap_iter_const_Expression_ptr_ptr(
        list,
        __wrap_iter_const_Expression_ptr_ptr::new_Expression_ptr_ptr_0(
            vector_Expression_ptr::begin(list).op_add(begin as isize),
        ),
        __wrap_iter_const_Expression_ptr_ptr::new_Expression_ptr_ptr_0(
            vector_Expression_ptr::begin(list).op_add(end as isize),
        ),
    );
    if MinimizationHelper::Test(helper) {
        return true;
    }
    vector_Expression_ptr::insert___wrap_iter_Expression_ptr_ptr_0(
        list,
        __wrap_iter_const_Expression_ptr_ptr::new_Expression_ptr_ptr_0(
            vector_Expression_ptr::begin(list).op_add(begin as isize),
        ),
        vector_Expression_ptr::begin(&raw mut removed),
        vector_Expression_ptr::end(&raw mut removed),
    );
    false
}

pub unsafe fn TryRemoveRange_Node(
    list: *mut vector_Node_ptr,
    begin: usize,
    end: usize,
    helper: *mut MinimizationHelper,
) -> bool {
    let mut removed = rt::room!(vector_Node_ptr);
    vector_Node_ptr::ctor___wrap_iter_Node_ptr_ptr_0(
        &raw mut removed,
        vector_Node_ptr::begin(list).op_add(begin as isize),
        vector_Node_ptr::begin(list).op_add(end as isize),
    );
    let _removed = rt::guard(&raw mut removed);
    vector_Node_ptr::erase___wrap_iter_const_Node_ptr_ptr(
        list,
        __wrap_iter_const_Node_ptr_ptr::new_Node_ptr_ptr_0(vector_Node_ptr::begin(list).op_add(begin as isize)),
        __wrap_iter_const_Node_ptr_ptr::new_Node_ptr_ptr_0(vector_Node_ptr::begin(list).op_add(end as isize)),
    );
    if MinimizationHelper::Test(helper) {
        return true;
    }
    vector_Node_ptr::insert___wrap_iter_Node_ptr_ptr_0(
        list,
        __wrap_iter_const_Node_ptr_ptr::new_Node_ptr_ptr_0(vector_Node_ptr::begin(list).op_add(begin as isize)),
        vector_Node_ptr::begin(&raw mut removed),
        vector_Node_ptr::end(&raw mut removed),
    );
    false
}

pub unsafe fn TryRemoveRange_Statement(
    list: *mut vector_Statement_ptr,
    begin: usize,
    end: usize,
    helper: *mut MinimizationHelper,
) -> bool {
    let mut removed = rt::room!(vector_Statement_ptr);
    vector_Statement_ptr::ctor___wrap_iter_Statement_ptr_ptr_0(
        &raw mut removed,
        vector_Statement_ptr::begin(list).op_add(begin as isize),
        vector_Statement_ptr::begin(list).op_add(end as isize),
    );
    let _removed = rt::guard(&raw mut removed);
    vector_Statement_ptr::erase___wrap_iter_const_Statement_ptr_ptr(
        list,
        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
            vector_Statement_ptr::begin(list).op_add(begin as isize),
        ),
        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
            vector_Statement_ptr::begin(list).op_add(end as isize),
        ),
    );
    if MinimizationHelper::Test(helper) {
        return true;
    }
    vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
        list,
        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
            vector_Statement_ptr::begin(list).op_add(begin as isize),
        ),
        vector_Statement_ptr::begin(&raw mut removed),
        vector_Statement_ptr::end(&raw mut removed),
    );
    false
}

pub unsafe fn TryRemoveRange_SwitchCase(
    list: *mut vector_SwitchCase_ptr,
    begin: usize,
    end: usize,
    helper: *mut MinimizationHelper,
) -> bool {
    let mut removed = rt::room!(vector_SwitchCase_ptr);
    vector_SwitchCase_ptr::ctor___wrap_iter_SwitchCase_ptr_ptr_0(
        &raw mut removed,
        vector_SwitchCase_ptr::begin(list).op_add(begin as isize),
        vector_SwitchCase_ptr::begin(list).op_add(end as isize),
    );
    let _removed = rt::guard(&raw mut removed);
    vector_SwitchCase_ptr::erase(
        list,
        __wrap_iter_const_SwitchCase_ptr_ptr::new_SwitchCase_ptr_ptr_0(
            vector_SwitchCase_ptr::begin(list).op_add(begin as isize),
        ),
        __wrap_iter_const_SwitchCase_ptr_ptr::new_SwitchCase_ptr_ptr_0(
            vector_SwitchCase_ptr::begin(list).op_add(end as isize),
        ),
    );
    if MinimizationHelper::Test(helper) {
        return true;
    }
    vector_SwitchCase_ptr::insert___wrap_iter_SwitchCase_ptr_ptr_0(
        list,
        __wrap_iter_const_SwitchCase_ptr_ptr::new_SwitchCase_ptr_ptr_0(
            vector_SwitchCase_ptr::begin(list).op_add(begin as isize),
        ),
        vector_SwitchCase_ptr::begin(&raw mut removed),
        vector_SwitchCase_ptr::end(&raw mut removed),
    );
    false
}

pub unsafe fn TryRemoveRange_VariableDeclarator(
    list: *mut vector_VariableDeclarator_ptr,
    begin: usize,
    end: usize,
    helper: *mut MinimizationHelper,
) -> bool {
    let mut removed = rt::room!(vector_VariableDeclarator_ptr);
    vector_VariableDeclarator_ptr::ctor_9ef1(
        &raw mut removed,
        vector_VariableDeclarator_ptr::begin(list).op_add(begin as isize),
        vector_VariableDeclarator_ptr::begin(list).op_add(end as isize),
    );
    let _removed = rt::guard(&raw mut removed);
    vector_VariableDeclarator_ptr::erase(
        list,
        __wrap_iter_const_VariableDeclarator_ptr_ptr::new_VariableDeclarator_ptr_ptr_0(
            vector_VariableDeclarator_ptr::begin(list).op_add(begin as isize),
        ),
        __wrap_iter_const_VariableDeclarator_ptr_ptr::new_VariableDeclarator_ptr_ptr_0(
            vector_VariableDeclarator_ptr::begin(list).op_add(end as isize),
        ),
    );
    if MinimizationHelper::Test(helper) {
        return true;
    }
    vector_VariableDeclarator_ptr::insert_152c(
        list,
        __wrap_iter_const_VariableDeclarator_ptr_ptr::new_VariableDeclarator_ptr_ptr_0(
            vector_VariableDeclarator_ptr::begin(list).op_add(begin as isize),
        ),
        vector_VariableDeclarator_ptr::begin(&raw mut removed),
        vector_VariableDeclarator_ptr::end(&raw mut removed),
    );
    false
}

// Delta-debugging style trimming of a list: tries to remove chunks of
// halving size, from the end of the list (later elements rarely have
// dependants). Never shrinks the list below `min_size`.
pub unsafe fn TrimList_Expression(
    list: *mut vector_Expression_ptr,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32 {
    let mut accepted: i32 = 0;
    if vector_Expression_ptr::size(list) <= min_size {
        return 0;
    }
    let mut chunk: usize = (vector_Expression_ptr::size(list) / 2).max(1);
    while !MinimizationHelper::BudgetExhausted(helper) {
        let mut end = vector_Expression_ptr::size(list);
        while end > 0 && vector_Expression_ptr::size(list) > min_size && !MinimizationHelper::BudgetExhausted(helper) {
            let mut begin: usize = if end > chunk { end.wrapping_sub(chunk) } else { 0 };
            // Respect the minimum size.
            if vector_Expression_ptr::size(list).wrapping_sub(end.wrapping_sub(begin)) < min_size {
                begin = end.wrapping_sub(vector_Expression_ptr::size(list).wrapping_sub(min_size));
            }
            if begin >= end {
                break;
            }
            if TryRemoveRange_Expression(list, begin, end, helper) {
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

pub unsafe fn TrimList_Node(list: *mut vector_Node_ptr, min_size: usize, helper: *mut MinimizationHelper) -> i32 {
    let mut accepted: i32 = 0;
    if vector_Node_ptr::size(list) <= min_size {
        return 0;
    }
    let mut chunk: usize = (vector_Node_ptr::size(list) / 2).max(1);
    while !MinimizationHelper::BudgetExhausted(helper) {
        let mut end = vector_Node_ptr::size(list);
        while end > 0 && vector_Node_ptr::size(list) > min_size && !MinimizationHelper::BudgetExhausted(helper) {
            let mut begin: usize = if end > chunk { end.wrapping_sub(chunk) } else { 0 };
            // Respect the minimum size.
            if vector_Node_ptr::size(list).wrapping_sub(end.wrapping_sub(begin)) < min_size {
                begin = end.wrapping_sub(vector_Node_ptr::size(list).wrapping_sub(min_size));
            }
            if begin >= end {
                break;
            }
            if TryRemoveRange_Node(list, begin, end, helper) {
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

pub unsafe fn TrimList_Statement(
    list: *mut vector_Statement_ptr,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32 {
    let mut accepted: i32 = 0;
    if vector_Statement_ptr::size(list) <= min_size {
        return 0;
    }
    let mut chunk: usize = (vector_Statement_ptr::size(list) / 2).max(1);
    while !MinimizationHelper::BudgetExhausted(helper) {
        let mut end = vector_Statement_ptr::size(list);
        while end > 0 && vector_Statement_ptr::size(list) > min_size && !MinimizationHelper::BudgetExhausted(helper) {
            let mut begin: usize = if end > chunk { end.wrapping_sub(chunk) } else { 0 };
            // Respect the minimum size.
            if vector_Statement_ptr::size(list).wrapping_sub(end.wrapping_sub(begin)) < min_size {
                begin = end.wrapping_sub(vector_Statement_ptr::size(list).wrapping_sub(min_size));
            }
            if begin >= end {
                break;
            }
            if TryRemoveRange_Statement(list, begin, end, helper) {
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

pub unsafe fn TrimList_SwitchCase(
    list: *mut vector_SwitchCase_ptr,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32 {
    let mut accepted: i32 = 0;
    if vector_SwitchCase_ptr::size(list) <= min_size {
        return 0;
    }
    let mut chunk: usize = (vector_SwitchCase_ptr::size(list) / 2).max(1);
    while !MinimizationHelper::BudgetExhausted(helper) {
        let mut end = vector_SwitchCase_ptr::size(list);
        while end > 0 && vector_SwitchCase_ptr::size(list) > min_size && !MinimizationHelper::BudgetExhausted(helper) {
            let mut begin: usize = if end > chunk { end.wrapping_sub(chunk) } else { 0 };
            // Respect the minimum size.
            if vector_SwitchCase_ptr::size(list).wrapping_sub(end.wrapping_sub(begin)) < min_size {
                begin = end.wrapping_sub(vector_SwitchCase_ptr::size(list).wrapping_sub(min_size));
            }
            if begin >= end {
                break;
            }
            if TryRemoveRange_SwitchCase(list, begin, end, helper) {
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

pub unsafe fn TrimList_VariableDeclarator(
    list: *mut vector_VariableDeclarator_ptr,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32 {
    let mut accepted: i32 = 0;
    if vector_VariableDeclarator_ptr::size(list) <= min_size {
        return 0;
    }
    let mut chunk: usize = (vector_VariableDeclarator_ptr::size(list) / 2).max(1);
    while !MinimizationHelper::BudgetExhausted(helper) {
        let mut end = vector_VariableDeclarator_ptr::size(list);
        while end > 0
            && vector_VariableDeclarator_ptr::size(list) > min_size
            && !MinimizationHelper::BudgetExhausted(helper)
        {
            let mut begin: usize = if end > chunk { end.wrapping_sub(chunk) } else { 0 };
            // Respect the minimum size.
            if vector_VariableDeclarator_ptr::size(list).wrapping_sub(end.wrapping_sub(begin)) < min_size {
                begin = end.wrapping_sub(vector_VariableDeclarator_ptr::size(list).wrapping_sub(min_size));
            }
            if begin >= end {
                break;
            }
            if TryRemoveRange_VariableDeclarator(list, begin, end, helper) {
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

// Removes trailing elements one at a time until the oracle objects.
pub unsafe fn TrimTrailing_Expression(
    list: *mut vector_Expression_ptr,
    min_size: usize,
    helper: *mut MinimizationHelper,
) -> i32 {
    let mut accepted: i32 = 0;
    while vector_Expression_ptr::size(list) > min_size && !MinimizationHelper::BudgetExhausted(helper) {
        let last = *vector_Expression_ptr::back(list);
        vector_Expression_ptr::pop_back(list);
        if MinimizationHelper::Test(helper) {
            accepted = accepted.wrapping_add(1);
        } else {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_0c8e0(list, &raw const last);
            break;
        }
    }
    accepted
}

pub unsafe fn RemoveEmptyStatements(root: *mut Node) {
    {
        let mut range_1 = rt::room!(vector_vector_Statement_ptr_ptr);
        CollectStatementLists(&raw mut range_1, root);
        let ___range2 = rt::guard(&raw mut range_1);
        for list in rt::values(
            vector_vector_Statement_ptr_ptr::begin(&raw mut range_1).__i_,
            vector_vector_Statement_ptr_ptr::end(&raw mut range_1).__i_,
        ) {
            vector_Statement_ptr::erase___wrap_iter_const_Statement_ptr_ptr(
                list,
                __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(remove_if_24bf(
                    vector_Statement_ptr::begin(list),
                    vector_Statement_ptr::end(list),
                    RemoveEmptyStatements_Lambda { _empty: 0 },
                )),
                __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::end(list)),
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
    pub unsafe fn call(this: *const Self, s: *mut Statement) -> bool { (*s).base.Is_EmptyStatement() }
}

// Keeps the shortest prefix of the top-level statements that still passes
// the oracle: what comes after the point where the preserved property is
// reached goes away in about log2(N) tests (binary search on the prefix
// length). Works with any oracle. Runs before `statements`, which then
// works on the shorter program.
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
    pub description: unsafe fn(*const Truncator) -> string_view,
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
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"truncate".as_ptr(), rt::zeroed!(allocator_i8));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                string_view { __data_: c"keep the shortest prefix of the top-level statements".as_ptr(), __size_: 52 },
            );
        }
        (*this).base.base.vptr = &raw const Truncator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let body = StatementListOf(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || vector_Statement_ptr::size(body) < 2 {
            return 0;
        }
        let mut all = rt::room!(vector_Statement_ptr);
        vector_Statement_ptr::ctor(&raw mut all, body);
        let _all = rt::guard(&raw mut all);
        // Invariant: the prefix of length `good` passes (the whole program
        // does), prefixes shorter than `lo` were tested and failed.
        let mut lo: usize = 0;
        let mut good = vector_Statement_ptr::size(&raw const all);
        while lo < good && !MinimizationHelper::BudgetExhausted(helper) {
            let mid: usize = lo.wrapping_add(good.wrapping_sub(lo) / 2);
            vector_Statement_ptr::assign_0695(
                body,
                vector_Statement_ptr::begin_const(&raw const all),
                vector_Statement_ptr::begin_const(&raw const all).op_add(mid as isize),
            );
            if MinimizationHelper::Test(helper) {
                good = mid;
            } else {
                lo = mid.wrapping_add(1);
            }
        }
        vector_Statement_ptr::assign_0695(
            body,
            vector_Statement_ptr::begin_const(&raw const all),
            vector_Statement_ptr::begin_const(&raw const all).op_add(good as isize),
        );
        if good < vector_Statement_ptr::size(&raw const all) { 1 } else { 0 }
    }
}

// Removes the parts of the program that the rest does not use: the
// top-level statements form a graph in which two statements are connected
// when one references a binding the other declares (scope analysis
// resolves every identifier). Each connected part that does not contain
// every statement is removed with one test. Side effects through globals,
// prototypes or getters can connect statements that share no binding, so
// the graph only proposes the cut; the oracle decides.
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
    pub description: unsafe fn(*const DataflowReducer) -> string_view,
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
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"dataflow".as_ptr(), rt::zeroed!(allocator_i8));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                string_view {
                    __data_: c"remove top-level statements the rest of the program does not use".as_ptr(),
                    __size_: 64,
                },
            );
        }
        (*this).base.base.vptr = &raw const DataflowReducer_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn Reduce(this: *mut Self, helper: *mut MinimizationHelper) -> i32 {
        let body = StatementListOf(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || vector_Statement_ptr::size(body) < 2 {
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
        let mut all = rt::room!(vector_Statement_ptr);
        vector_Statement_ptr::ctor(&raw mut all, body);
        let _all = rt::guard(&raw mut all);
        let mut removed = rt::room!(vector_bool);
        vector_bool::ctor_bool_ref(&raw mut removed, vector_Statement_ptr::size(&raw const all), &false);
        let _removed = rt::guard(&raw mut removed);
        let mut accepted: i32 = 0;
        for part in
            rt::each(vector_vector_usize::begin(&raw mut parts).__i_, vector_vector_usize::end(&raw mut parts).__i_)
        {
            if MinimizationHelper::BudgetExhausted(helper) {
                break;
            }
            for index in rt::values(vector_usize::begin_const(part).__i_, vector_usize::end_const(part).__i_) {
                __bit_reference_vector_bool_1::op_assign(&mut vector_bool::op_index(&raw mut removed, index), true);
            }
            Self::Assign(&raw const all, &raw const removed, body);
            if vector_Statement_ptr::empty(body) {
                for index in rt::values(vector_usize::begin_const(part).__i_, vector_usize::end_const(part).__i_) {
                    __bit_reference_vector_bool_1::op_assign(
                        &mut vector_bool::op_index(&raw mut removed, index),
                        false,
                    );
                }
                continue;
            }
            if MinimizationHelper::Test(helper) {
                accepted = accepted.wrapping_add(1);
                continue;
            }
            for index in rt::values(vector_usize::begin_const(part).__i_, vector_usize::end_const(part).__i_) {
                __bit_reference_vector_bool_1::op_assign(&mut vector_bool::op_index(&raw mut removed, index), false);
            }
        }
        Self::Assign(&raw const all, &raw const removed, body);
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
        a: *const vector_usize,
        b: *const vector_usize,
    ) -> bool {
        *vector_usize::back_const(a) > *vector_usize::back_const(b)
    }
}

impl DataflowReducer {
    #[inline]
    pub unsafe fn Assign(
        all: *const vector_Statement_ptr,
        removed: *const vector_bool,
        body: *mut vector_Statement_ptr,
    ) {
        vector_Statement_ptr::clear(body);
        let mut i: usize = 0;
        while i < vector_Statement_ptr::size(all) {
            if !vector_bool::op_index_const(removed, i) {
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(
                    body,
                    vector_Statement_ptr::op_index_const(all, i),
                );
            }
            i = i.wrapping_add(1);
        }
    }

    // The connected parts of the def-use graph of the top-level statements,
    // each as a sorted list of statement indices.
    #[inline]
    pub unsafe fn Parts(ret: *mut vector_vector_usize, tree: *mut Tree, body: *const vector_Statement_ptr) {
        // Which top-level statement each node belongs to.
        let kNone: usize = usize::MAX;
        let mut owner = rt::room!(vector_usize);
        vector_usize::__Cr_ctor_usize_usize_ref_ea1cd(&raw mut owner, Tree::id_limit(tree) as usize, &raw const kNone);
        let _owner = rt::guard(&raw mut owner);
        let mut i: usize = 0;
        while i < vector_Statement_ptr::size(body) {
            let mut mark = DataflowReducer_Parts_Lambda_342 { owner: &raw mut owner, i: &raw mut i };
            local_Walk_Lambda_Node_ptr_Lambda_ref_95_347af(
                *vector_Statement_ptr::op_index_const(body, i) as *mut Node,
                &raw mut mark,
            );
            i = i.wrapping_add(1);
        }
        let mut parent = rt::room!(vector_usize);
        vector_usize::ctor(&raw mut parent, vector_Statement_ptr::size(body));
        let _parent = rt::guard(&raw mut parent);
        let mut i: usize = 0;
        while i < vector_usize::__Cr_size_const_9a6d6(&raw const parent) {
            *vector_usize::__Cr_op_index_usize_9ebea(&raw mut parent, i) = i;
            i = i.wrapping_add(1);
        }
        let find = DataflowReducer_Parts_Lambda_353 { parent: &raw mut parent };
        let mut scopes = ScopeAnalysis::Analyze(tree);
        let _scopes = rt::guard(&raw mut scopes);
        let owner_of = DataflowReducer_Parts_Lambda_362 { owner: &raw mut owner };
        let range_1: *const vector_Binding_ptr = ScopeAnalysis::bindings(scopes.op_arrow());
        let mut begin_1 = vector_Binding_ptr::begin_const(range_1);
        let end_1 = vector_Binding_ptr::end_const(range_1);
        while !op_eq___wrap_iter_const_Binding_ptr_ptr_ref(begin_1, end_1) {
            'next: {
                let binding = *begin_1.op_deref() as *const Binding;
                let declared = DataflowReducer_Parts_Lambda_362::call(
                    &raw const owner_of,
                    &raw const (*(*binding).identifier).base.base,
                );
                if declared == kNone {
                    break 'next;
                }
                let range_2: *const vector_Identifier_ptr = &raw const (*binding).references;
                let mut begin_2 = vector_Identifier_ptr::begin_const(range_2);
                let end_2 = vector_Identifier_ptr::end_const(range_2);
                while !op_eq___wrap_iter_const_Identifier_ptr_ptr_ref(begin_2, end_2) {
                    let reference = *begin_2.op_deref() as *const Identifier;
                    let used =
                        DataflowReducer_Parts_Lambda_362::call(&raw const owner_of, &raw const (*reference).base.base);
                    if used != kNone && used != declared {
                        *vector_usize::__Cr_op_index_usize_9ebea(
                            &raw mut parent,
                            DataflowReducer_Parts_Lambda_353::call(&raw const find, used),
                        ) = DataflowReducer_Parts_Lambda_353::call(&raw const find, declared);
                    }
                    __wrap_iter_const_Identifier_ptr_ptr::op_inc(&raw mut begin_2);
                }
            }
            __wrap_iter_const_Binding_ptr_ptr::op_inc(&raw mut begin_1);
        }
        let mut by_root = rt::room!(map_usize_vector_usize);
        map_usize_vector_usize::ctor(&raw mut by_root);
        let _by_root = rt::guard(&raw mut by_root);
        let mut i: usize = 0;
        while i < vector_Statement_ptr::size(body) {
            vector_usize::__Cr_push_back_usize_ref_dd770(
                map_usize_vector_usize::op_index(
                    &raw mut by_root,
                    &mut DataflowReducer_Parts_Lambda_353::call(&raw const find, i),
                ),
                &raw const i,
            );
            i = i.wrapping_add(1);
        }
        *ret = vector_vector_usize::new();
        let _parts = rt::guard(ret);
        vector_vector_usize::reserve(ret, map_usize_vector_usize::size(&raw const by_root));
        let mut begin_3 = map_usize_vector_usize::begin(&raw mut by_root);
        let end_3 = map_usize_vector_usize::end(&raw mut by_root);
        while op_ne___map_iterator_f24c_ref(begin_3, end_3) {
            let parts_2: *mut pair_const_usize_vector_usize = __map_iterator_f24c::op_deref(&raw const begin_3);
            let root: *const usize = get_0_const_usize_vector_usize(parts_2);
            let part: *mut vector_usize = get_1_const_usize_vector_usize(parts_2);
            vector_vector_usize::push_back(ret, part);
            __map_iterator_f24c::op_inc(&raw mut begin_3);
        }
        _parts.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer_Parts_Lambda_342 {
    pub owner: *mut vector_usize,
    pub i: *mut usize,
}

impl DataflowReducer_Parts_Lambda_342 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) {
        if ((*node).id as usize) < vector_usize::__Cr_size_const_9a6d6((*this).owner) {
            *vector_usize::__Cr_op_index_usize_9ebea((*this).owner, (*node).id as usize) = *(*this).i;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer_Parts_Lambda_353 {
    pub parent: *mut vector_usize,
}

impl DataflowReducer_Parts_Lambda_353 {
    #[inline]
    pub unsafe fn call(this: *const Self, mut x: usize) -> usize {
        while *vector_usize::__Cr_op_index_usize_9ebea((*this).parent, x) != x {
            *vector_usize::__Cr_op_index_usize_9ebea((*this).parent, x) = *vector_usize::__Cr_op_index_usize_9ebea(
                (*this).parent,
                *vector_usize::__Cr_op_index_usize_9ebea((*this).parent, x),
            );
            x = *vector_usize::__Cr_op_index_usize_9ebea((*this).parent, x);
        }
        x
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataflowReducer_Parts_Lambda_362 {
    pub owner: *mut vector_usize,
}

impl DataflowReducer_Parts_Lambda_362 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *const Node) -> usize {
        if !node.is_null() && ((*node).id as usize) < vector_usize::__Cr_size_const_9a6d6((*this).owner) {
            *vector_usize::__Cr_op_index_usize_9ebea((*this).owner, (*node).id as usize)
        } else {
            usize::MAX
        }
    }
}

// Removes statements: chunks first, then single statements, outermost
// lists first. The workhorse; most of the size reduction comes from here.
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
    pub description: unsafe fn(*const StatementRemover) -> string_view,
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
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"statements".as_ptr(), rt::zeroed!(allocator_i8));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                string_view { __data_: c"remove statements (chunks, then one by one)".as_ptr(), __size_: 43 },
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
            let mut list: *mut vector_Statement_ptr = std::ptr::null_mut::<vector_Statement_ptr>();
            {
                let mut range_1 = rt::room!(vector_vector_Statement_ptr_ptr);
                CollectStatementLists(&raw mut range_1, Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
                let ___range3 = rt::guard(&raw mut range_1);
                for candidate in rt::values(
                    vector_vector_Statement_ptr_ptr::begin(&raw mut range_1).__i_,
                    vector_vector_Statement_ptr_ptr::end(&raw mut range_1).__i_,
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
            unordered_set_vector_Statement_ptr_ptr::insert(&raw mut done, &raw const list);
            accepted = accepted.wrapping_add(TrimList_Statement(list, 0, helper));
        }
        accepted
    }

    // Removes top-level VariableDeclaration statements whose bindings have
    // zero references in one probe before TrimList runs.
    #[inline]
    pub unsafe fn PruneUnreferencedDeclarations(helper: *mut MinimizationHelper) -> i32 {
        if MinimizationHelper::BudgetExhausted(helper) {
            return 0;
        }
        let body = StatementListOf(Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
        if body.is_null() || vector_Statement_ptr::size(body) < 2 {
            return 0;
        }
        let mut scopes = ScopeAnalysis::Analyze(MinimizationHelper::tree(helper));
        let _scopes = rt::guard(&raw mut scopes);
        let mut unreferenced = unordered_set_const_Identifier_ptr::new();
        let _unreferenced = rt::guard(&raw mut unreferenced);
        let range_1: *const vector_Binding_ptr = ScopeAnalysis::bindings(scopes.op_arrow());
        let mut begin_1 = vector_Binding_ptr::begin_const(range_1);
        let end_1 = vector_Binding_ptr::end_const(range_1);
        while !op_eq___wrap_iter_const_Binding_ptr_ptr_ref(begin_1, end_1) {
            let binding = *begin_1.op_deref() as *const Binding;
            if vector_Identifier_ptr::empty(&raw const (*binding).references) && !(*binding).identifier.is_null() {
                unordered_set_const_Identifier_ptr::insert(
                    &raw mut unreferenced,
                    &raw const (*binding).identifier as *const *const Identifier,
                );
            }
            __wrap_iter_const_Binding_ptr_ptr::op_inc(&raw mut begin_1);
        }
        if unordered_set_const_Identifier_ptr::empty(&raw const unreferenced) {
            return 0;
        }
        let mut kept = vector_Statement_ptr::new();
        let _kept = rt::guard(&raw mut kept);
        vector_Statement_ptr::reserve(&raw mut kept, vector_Statement_ptr::size(body));
        let mut removed_count: usize = 0;
        let range_2: *mut vector_Statement_ptr = body;
        for stmt in rt::values(vector_Statement_ptr::begin(range_2).__i_, vector_Statement_ptr::end(range_2).__i_) {
            let decl = Node::As_VariableDeclaration(stmt as *mut Node) as *const VariableDeclaration;
            let mut all_unreferenced: bool =
                !decl.is_null() && !vector_VariableDeclarator_ptr::empty(&raw const (*decl).declarations);
            if all_unreferenced {
                let range_3: *const vector_VariableDeclarator_ptr = &raw const (*decl).declarations;
                let mut begin_3 = vector_VariableDeclarator_ptr::begin_const(range_3);
                let end_3 = vector_VariableDeclarator_ptr::end_const(range_3);
                while !op_eq___wrap_iter_const_VariableDeclarator_ptr_ptr_ref(begin_3, end_3) {
                    let d = *begin_3.op_deref() as *const VariableDeclarator;
                    let id = if !(*d).target.is_null() {
                        Node::As_Identifier((*d).target as *mut Node)
                    } else {
                        std::ptr::null_mut::<Identifier>()
                    } as *const Identifier;
                    if id.is_null()
                        || unordered_set_const_Identifier_ptr::count(&raw const unreferenced, &raw const id) == 0
                    {
                        all_unreferenced = false;
                        break;
                    }
                    __wrap_iter_const_VariableDeclarator_ptr_ptr::op_inc(&raw mut begin_3);
                }
            }
            if all_unreferenced {
                removed_count = removed_count.wrapping_add(1);
            } else {
                vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(&raw mut kept, &raw const stmt);
            }
        }
        if removed_count < 2 || vector_Statement_ptr::empty(&raw const kept) {
            return 0;
        }
        let mut saved = vector_Statement_ptr::new_vector_Statement_ptr_ref(body);
        let _saved = rt::guard(&raw mut saved);
        vector_Statement_ptr::op_assign(body, &raw mut kept);
        if MinimizationHelper::Test(helper) {
            return 1;
        }
        vector_Statement_ptr::op_assign(body, &raw mut saved);
        0
    }
}

// Replaces a compound statement by (parts of) its body: `if (c) { S }` by
// `S`, a loop by its body, `try { S } catch {}` by `S`, an IIFE by its
// statements, and so on. Exposes nested statements to StatementRemover.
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
    pub description: unsafe fn(*const Unwrapper) -> string_view,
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
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"unwrap".as_ptr(), rt::zeroed!(allocator_i8));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                string_view {
                    __data_: c"replace blocks, ifs, loops, try, IIFEs by their bodies".as_ptr(),
                    __size_: 54,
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
        let mut progress: bool = true;
        while progress && !MinimizationHelper::BudgetExhausted(helper) {
            progress = false;
            'restart: {
                {
                    let mut range_1 = rt::room!(vector_vector_Statement_ptr_ptr);
                    CollectStatementLists(&raw mut range_1, Tree::root(MinimizationHelper::tree(helper)) as *mut Node);
                    let ___range3 = rt::guard(&raw mut range_1);
                    for list in rt::values(
                        vector_vector_Statement_ptr_ptr::begin(&raw mut range_1).__i_,
                        vector_vector_Statement_ptr_ptr::end(&raw mut range_1).__i_,
                    ) {
                        let mut i: usize = 0;
                        while i < vector_Statement_ptr::size(list) && !MinimizationHelper::BudgetExhausted(helper) {
                            'next: {
                                let statement = *vector_Statement_ptr::op_index(list, i);
                                if unordered_set_Statement_ptr::count(&raw const failed, &raw const statement) != 0 {
                                    break 'next;
                                }
                                let mut alternatives = vector_vector_Statement_ptr::new();
                                let _alternatives = rt::guard(&raw mut alternatives);
                                Self::Alternatives(MinimizationHelper::tree(helper), statement, &raw mut alternatives);
                                if vector_vector_Statement_ptr::empty(&raw const alternatives) {
                                    break 'next;
                                }
                                let mut kept: bool = false;
                                for replacement in rt::each(
                                    vector_vector_Statement_ptr::begin(&raw mut alternatives).__i_,
                                    vector_vector_Statement_ptr::end(&raw mut alternatives).__i_,
                                ) {
                                    vector_Statement_ptr::erase(
                                        list,
                                        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
                                            vector_Statement_ptr::begin(list).op_add(i as isize),
                                        ),
                                    );
                                    vector_Statement_ptr::insert_4efc(
                                        list,
                                        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
                                            vector_Statement_ptr::begin(list).op_add(i as isize),
                                        ),
                                        vector_Statement_ptr::begin_const(replacement),
                                        vector_Statement_ptr::end_const(replacement),
                                    );
                                    if MinimizationHelper::Test(helper) {
                                        kept = true;
                                        break;
                                    }
                                    vector_Statement_ptr::erase___wrap_iter_const_Statement_ptr_ptr(
                                        list,
                                        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
                                            vector_Statement_ptr::begin(list).op_add(i as isize),
                                        ),
                                        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(
                                            vector_Statement_ptr::begin(list).op_add(
                                                i.wrapping_add(vector_Statement_ptr::size(replacement)) as isize,
                                            ),
                                        ),
                                    );
                                    vector_Statement_ptr::__Cr_insert___wrap_iter_const_Statement_ptr_ptr_Statement_p_ce35f(list, __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::begin(list).op_add(i as isize)), &raw const statement);
                                }
                                if kept {
                                    accepted = accepted.wrapping_add(1);
                                    progress = true;
                                    // The list and the nested lists changed: start over.
                                    break 'restart;
                                }
                                unordered_set_Statement_ptr::insert(&raw mut failed, &raw const statement);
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
                vector_vector_Statement_ptr::__Cr_push_back_vector_Statement_ptr_ref_6fd5a(
                    out,
                    &raw const (*Node::Cast_BlockStatement(statement as *mut Node)).body,
                );
            }
            node_kind::kIfStatement => {
                let n = Node::Cast_IfStatement(statement as *mut Node);
                vector_vector_Statement_ptr::emplace_back(out);
                BodyStatements((*n).consequent, vector_vector_Statement_ptr::back(out));
                if !(*n).alternate.is_null() {
                    vector_vector_Statement_ptr::emplace_back(out);
                    BodyStatements((*n).alternate, vector_vector_Statement_ptr::back(out));
                }
            }
            node_kind::kWhileStatement => {
                vector_vector_Statement_ptr::emplace_back(out);
                BodyStatements(
                    (*Node::Cast_WhileStatement(statement as *mut Node)).body,
                    vector_vector_Statement_ptr::back(out),
                );
            }
            node_kind::kDoWhileStatement => {
                vector_vector_Statement_ptr::emplace_back(out);
                BodyStatements(
                    (*Node::Cast_DoWhileStatement(statement as *mut Node)).body,
                    vector_vector_Statement_ptr::back(out),
                );
            }
            node_kind::kForStatement => {
                let n = Node::Cast_ForStatement(statement as *mut Node);
                vector_vector_Statement_ptr::emplace_back(out);
                if !(*n).init.is_null() {
                    if (*(*n).init).IsStatement() {
                        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                            vector_vector_Statement_ptr::back(out),
                            &mut ((*n).init as *mut Statement),
                        );
                    } else if (*(*n).init).IsExpression() {
                        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                            vector_vector_Statement_ptr::back(out),
                            &mut (ExprStmt(tree, (*n).init as *mut Expression) as *mut Statement),
                        );
                    }
                }
                BodyStatements((*n).body, vector_vector_Statement_ptr::back(out));
            }
            node_kind::kForInStatement | node_kind::kForOfStatement => {
                let mut left = std::ptr::null_mut::<Node>();
                let mut right = std::ptr::null_mut::<Expression>();
                let mut body = std::ptr::null_mut::<Statement>();
                let fi = Node::As_ForInStatement(statement as *mut Node);
                if !fi.is_null() {
                    left = (*fi).left;
                    right = (*fi).right;
                    body = (*fi).body;
                } else {
                    let fo = Node::Cast_ForOfStatement(statement as *mut Node);
                    left = (*fo).left;
                    right = (*fo).right;
                    body = (*fo).body;
                }
                vector_vector_Statement_ptr::emplace_back(out);
                // Keep the data flow: bind the loop variable to the iterated value.
                let decl = Node::As_VariableDeclaration(left);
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
                        vector_VariableDeclarator_ptr::push_back(&raw mut (*bound).declarations, &raw const declarator);
                        vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                            vector_vector_Statement_ptr::back(out),
                            &mut (bound as *mut Statement),
                        );
                    }
                } else if (*left).IsExpression() {
                    vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_2c45e(
                        vector_vector_Statement_ptr::back(out),
                        &mut (ExprStmt(
                            tree,
                            Assign(tree, left as *mut Expression, right, assign_op::kAssign) as *mut Expression,
                        ) as *mut Statement),
                    );
                }
                BodyStatements(body, vector_vector_Statement_ptr::back(out));
            }
            node_kind::kTryStatement => {
                let n = Node::Cast_TryStatement(statement as *mut Node);
                vector_vector_Statement_ptr::__Cr_emplace_back_vector_Statement_ptr_ref_vector_Statement_ptr_ref_1084_b3872(out, &raw mut (*(*n).block).body);
                if !(*n).finalizer.is_null() {
                    vector_Statement_ptr::insert___wrap_iter_Statement_ptr_ptr_0(
                        vector_vector_Statement_ptr::back(out),
                        __wrap_iter_const_Statement_ptr_ptr::new_Statement_ptr_ptr_0(vector_Statement_ptr::end(
                            vector_vector_Statement_ptr::back(out),
                        )),
                        vector_Statement_ptr::begin(&raw mut (*(*n).finalizer).body),
                        vector_Statement_ptr::end(&raw mut (*(*n).finalizer).body),
                    );
                }
                if !(*n).handler.is_null() && !vector_Statement_ptr::empty(&raw const (*(*(*n).handler).body).body) {
                    vector_vector_Statement_ptr::__Cr_emplace_back_vector_Statement_ptr_ref_vector_Statement_ptr_ref_1084_b3872(out, &raw mut (*(*(*n).handler).body).body);
                }
            }
            node_kind::kLabeledStatement => {
                vector_vector_Statement_ptr::emplace_back(out);
                BodyStatements(
                    (*Node::Cast_LabeledStatement(statement as *mut Node)).body,
                    vector_vector_Statement_ptr::back(out),
                );
            }
            node_kind::kWithStatement => {
                vector_vector_Statement_ptr::emplace_back(out);
                BodyStatements(
                    (*Node::Cast_WithStatement(statement as *mut Node)).body,
                    vector_vector_Statement_ptr::back(out),
                );
            }
            node_kind::kSwitchStatement => {
                let n = Node::Cast_SwitchStatement(statement as *mut Node);
                vector_vector_Statement_ptr::emplace_back(out);
                let range_1: *mut vector_SwitchCase_ptr = &raw mut (*n).cases;
                for c in
                    rt::values(vector_SwitchCase_ptr::begin(range_1).__i_, vector_SwitchCase_ptr::end(range_1).__i_)
                {
                    let range_2: *mut vector_Statement_ptr = &raw mut (*c).consequent;
                    for s in
                        rt::values(vector_Statement_ptr::begin(range_2).__i_, vector_Statement_ptr::end(range_2).__i_)
                    {
                        if !IsUnlabeledBreak(s) {
                            vector_Statement_ptr::__Cr_push_back_Statement_ptr_ref_7ac48(
                                vector_vector_Statement_ptr::back(out),
                                &raw const s,
                            );
                        }
                    }
                }
            }
            node_kind::kExpressionStatement => {
                // IIFE: (function () { S })() or (() => { S })().
                let expression = (*Node::Cast_ExpressionStatement(statement as *mut Node)).expression;
                let call = Node::As_CallExpression(expression as *mut Node);
                if call.is_null() || !vector_Expression_ptr::empty(&raw const (*call).arguments) {
                    return;
                }
                let mut fn_: *mut FunctionData = std::ptr::null_mut::<FunctionData>();
                let f = Node::As_FunctionExpression((*call).callee as *mut Node);
                if !f.is_null() {
                    fn_ = if f.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*f).base_FunctionData
                    };
                }
                let a = Node::As_ArrowFunctionExpression((*call).callee as *mut Node);
                if !a.is_null() {
                    fn_ = if a.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*a).base_FunctionData
                    };
                }
                if fn_.is_null() || (*fn_).body.is_null() || !vector_Expression_ptr::empty(&raw const (*fn_).params) {
                    return;
                }
                vector_vector_Statement_ptr::__Cr_emplace_back_vector_Statement_ptr_ref_vector_Statement_ptr_ref_1084_b3872(out, &raw mut (*(*fn_).body).body);
            }
            _ => {}
        }
    }
}

// Shortens lists that are not statement lists: call arguments, array
// elements, object properties, class members, declarators, parameters.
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
    pub description: unsafe fn(*const ListTrimmer) -> string_view,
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
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"lists".as_ptr(), rt::zeroed!(allocator_i8));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                string_view {
                    __data_: c"drop call arguments, array elements, properties, parameters".as_ptr(),
                    __size_: 59,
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
                let v_1 = TrimList_Expression(&raw mut (*Node::Cast_CallExpression(node)).arguments, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_1);
            }
            node_kind::kNewExpression => {
                let v_2 = TrimList_Expression(&raw mut (*Node::Cast_NewExpression(node)).arguments, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_2);
            }
            node_kind::kArrayExpression => {
                let v_3 = TrimList_Expression(&raw mut (*Node::Cast_ArrayExpression(node)).elements, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_3);
            }
            node_kind::kObjectExpression => {
                let v_4 = TrimList_Node(&raw mut (*Node::Cast_ObjectExpression(node)).properties, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_4);
            }
            node_kind::kClassBody => {
                let v_5 = TrimList_Node(&raw mut (*Node::Cast_ClassBody(node)).members, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_5);
            }
            node_kind::kVariableDeclaration => {
                let v_6 = TrimList_VariableDeclarator(
                    &raw mut (*Node::Cast_VariableDeclaration(node)).declarations,
                    1,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_6);
            }
            node_kind::kSequenceExpression => {
                let v_7 =
                    TrimList_Expression(&raw mut (*Node::Cast_SequenceExpression(node)).expressions, 1, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_7);
            }
            node_kind::kSwitchStatement => {
                let v_8 = TrimList_SwitchCase(&raw mut (*Node::Cast_SwitchStatement(node)).cases, 0, (*this).helper);
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_8);
            }
            node_kind::kFunctionDeclaration => {
                let v_9 = TrimTrailing_Expression(
                    &raw mut (*Node::Cast_FunctionDeclaration(node)).base_FunctionData.params,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_9);
            }
            node_kind::kFunctionExpression => {
                let v_10 = TrimTrailing_Expression(
                    &raw mut (*Node::Cast_FunctionExpression(node)).base_FunctionData.params,
                    0,
                    (*this).helper,
                );
                *(*this).accepted = (*(*this).accepted).wrapping_add(v_10);
            }
            node_kind::kArrowFunctionExpression => {
                let v_11 = TrimTrailing_Expression(
                    &raw mut (*Node::Cast_ArrowFunctionExpression(node)).base_FunctionData.params,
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
        string_view { __data_: c"minimizer.expressions.max_call_arguments".as_ptr(), __size_: 40 },
        2.0,
        0.0,
        8.0,
        string_view {
            __data_: c"leading arguments of a call or `new` that are tried as its replacement (the callee always is)"
                .as_ptr(),
            __size_: 93,
        },
    );
}

// Replaces expressions by one of their operands or by a constant:
// `a + f(b)` -> `a`, `f(b)` -> `b`, `o.p.q` -> `o.p`, `x ? y : z` -> `y`,
// anything -> `0` / `undefined`.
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
    pub description: unsafe fn(*const ExpressionSimplifier) -> string_view,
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
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), c"expressions".as_ptr(), rt::zeroed!(allocator_i8));
            Reducer::ctor(
                this as *mut Reducer,
                t_1.live(),
                string_view { __data_: c"replace expressions by an operand or a constant".as_ptr(), __size_: 47 },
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
        let mut progress: bool = true;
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
                let mut alternatives = rt::room!(vector_Expression_ptr);
                if (*s).loop_test {
                    vector_Expression_ptr::ctor_initializer_list_Expression_ptr(
                        &raw mut alternatives,
                        initializer_list_Expression_ptr {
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
                'outer: while alt < vector_Expression_ptr::size(&raw const alternatives) {
                    'next: {
                        // Slots are 8-byte aligned pointers; 4 bits hold the index of
                        // any alternative (at most max_call_arguments + 3 of them).
                        let key: usize = (slot as usize).wrapping_mul(16).wrapping_add(alt);
                        if unordered_set_usize::count(&raw const failed, &raw const key) != 0 {
                            break 'next;
                        }
                        *slot = *vector_Expression_ptr::op_index(&raw mut alternatives, alt) as *mut Node;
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
            && !(*e).base.Is_SpreadElement()
            && !(*e).base.Is_Super()
            && !(*e).base.Is_PrivateIdentifier()
            && !Node::IsPattern(e as *const Node)
    }
}

// An expression slot in value position. `loop_test` marks the condition of
// a loop, which must only be replaced by something that terminates it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier_Slot {
    pub field: *mut *mut Node,
    pub loop_test: bool,
}

impl ExpressionSimplifier {
    // Slots holding an expression in value position whose replacement by an
    // arbitrary expression keeps the program syntactically valid.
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
        _slots.forget();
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
            __Cr_vector_Slot_9e558::push_back(
                (*this).slots,
                &mut ExpressionSimplifier_Slot { field: field as *mut *mut Node, loop_test: false },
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
            __Cr_vector_Slot_9e558::push_back(
                (*this).slots,
                &mut ExpressionSimplifier_Slot { field: field as *mut *mut Node, loop_test: true },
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
    pub unsafe fn call(this: *const Self, list: *mut vector_Expression_ptr) {
        for e in rt::each(vector_Expression_ptr::begin(list).__i_, vector_Expression_ptr::end(list).__i_) {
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
                let n = Node::Cast_ExpressionStatement(node);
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
                    &raw mut (*Node::Cast_VariableDeclarator(node)).init,
                );
            }
            node_kind::kReturnStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_ReturnStatement(node)).argument,
                );
            }
            node_kind::kThrowStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_ThrowStatement(node)).argument,
                );
            }
            node_kind::kIfStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_IfStatement(node)).test,
                );
            }
            node_kind::kWhileStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_843::call_Expression(
                    (*this).add_loop_test,
                    &raw mut (*Node::Cast_WhileStatement(node)).test,
                );
            }
            node_kind::kDoWhileStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_843::call_Expression(
                    (*this).add_loop_test,
                    &raw mut (*Node::Cast_DoWhileStatement(node)).test,
                );
            }
            node_kind::kForStatement => {
                // The update expression is deliberately left alone: `i++` -> `0`
                // is an infinite loop whenever the test still depends on `i`.
                ExpressionSimplifier_CollectSlots_Lambda_843::call_Expression(
                    (*this).add_loop_test,
                    &raw mut (*Node::Cast_ForStatement(node)).test,
                );
            }
            node_kind::kForInStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_ForInStatement(node)).right,
                );
            }
            node_kind::kForOfStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_ForOfStatement(node)).right,
                );
            }
            node_kind::kSwitchStatement => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_SwitchStatement(node)).discriminant,
                );
            }
            node_kind::kSwitchCase => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_SwitchCase(node)).test,
                );
            }
            node_kind::kCallExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast_CallExpression(node)).arguments,
                );
            }
            node_kind::kNewExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast_NewExpression(node)).arguments,
                );
            }
            node_kind::kNativeCallExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast_NativeCallExpression(node)).arguments,
                );
            }
            node_kind::kBinaryExpression => {
                let n = Node::Cast_BinaryExpression(node);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).left);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).right);
            }
            node_kind::kLogicalExpression => {
                let n = Node::Cast_LogicalExpression(node);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).left);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).right);
            }
            node_kind::kAssignmentExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_AssignmentExpression(node)).right,
                );
            }
            node_kind::kUnaryExpression => {
                let n = Node::Cast_UnaryExpression(node);
                if (*n).op != unary_op::kDelete {
                    ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).argument);
                }
            }
            node_kind::kMemberExpression => {
                let n = Node::Cast_MemberExpression(node);
                if (*n).computed {
                    ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).property);
                }
            }
            node_kind::kConditionalExpression => {
                let n = Node::Cast_ConditionalExpression(node);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).test);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).consequent);
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression((*this).add, &raw mut (*n).alternate);
            }
            node_kind::kArrayExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast_ArrayExpression(node)).elements,
                );
            }
            node_kind::kObjectExpression => {
                let range_1: *mut vector_Node_ptr = &raw mut (*Node::Cast_ObjectExpression(node)).properties;
                for member in rt::values(vector_Node_ptr::begin(range_1).__i_, vector_Node_ptr::end(range_1).__i_) {
                    let property = Node::As_Property(member);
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
                    &raw mut (*Node::Cast_SpreadElement(node)).argument,
                );
            }
            node_kind::kAwaitExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_AwaitExpression(node)).argument,
                );
            }
            node_kind::kYieldExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_YieldExpression(node)).argument,
                );
            }
            node_kind::kSequenceExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast_SequenceExpression(node)).expressions,
                );
            }
            node_kind::kTemplateLiteral => {
                ExpressionSimplifier_CollectSlots_Lambda_848::call(
                    (*this).add_list,
                    &raw mut (*Node::Cast_TemplateLiteral(node)).expressions,
                );
            }
            node_kind::kArrowFunctionExpression => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_ArrowFunctionExpression(node)).base_FunctionData.expression_body,
                );
            }
            node_kind::kPropertyDefinition => {
                ExpressionSimplifier_CollectSlots_Lambda_838::call_Expression(
                    (*this).add,
                    &raw mut (*Node::Cast_PropertyDefinition(node)).value,
                );
            }
            _ => {}
        }
    }
}

impl ExpressionSimplifier {
    #[inline]
    pub unsafe fn Alternatives(ret: *mut vector_Expression_ptr, tree: *mut Tree, e: *mut Expression) {
        *ret = vector_Expression_ptr::new();
        let _out = rt::guard(ret);
        let operand = ExpressionSimplifier_Alternatives_Lambda { out: ret };
        match (*e).base.kind {
            node_kind::kBinaryExpression => {
                let n = Node::Cast_BinaryExpression(e as *mut Node);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).left);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).right);
            }
            node_kind::kLogicalExpression => {
                let n = Node::Cast_LogicalExpression(e as *mut Node);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).left);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).right);
            }
            node_kind::kConditionalExpression => {
                let n = Node::Cast_ConditionalExpression(e as *mut Node);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).consequent);
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).alternate);
            }
            node_kind::kCallExpression => {
                let n = Node::Cast_CallExpression(e as *mut Node);
                let max_args = Tunable::AsInt(kExpressionsMaxCallArguments.p()) as usize;
                let mut i: usize = 0;
                while i < vector_Expression_ptr::size(&raw const (*n).arguments) && i < max_args {
                    ExpressionSimplifier_Alternatives_Lambda::call(
                        &raw const operand,
                        *vector_Expression_ptr::op_index(&raw mut (*n).arguments, i),
                    );
                    i = i.wrapping_add(1);
                }
                ExpressionSimplifier_Alternatives_Lambda::call(&raw const operand, (*n).callee);
            }
            node_kind::kNewExpression => {
                let n = Node::Cast_NewExpression(e as *mut Node);
                let max_args = Tunable::AsInt(kExpressionsMaxCallArguments.p()) as usize;
                let mut i: usize = 0;
                while i < vector_Expression_ptr::size(&raw const (*n).arguments) && i < max_args {
                    ExpressionSimplifier_Alternatives_Lambda::call(
                        &raw const operand,
                        *vector_Expression_ptr::op_index(&raw mut (*n).arguments, i),
                    );
                    i = i.wrapping_add(1);
                }
            }
            node_kind::kMemberExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast_MemberExpression(e as *mut Node)).object,
                );
            }
            node_kind::kUnaryExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast_UnaryExpression(e as *mut Node)).argument,
                );
            }
            node_kind::kAwaitExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast_AwaitExpression(e as *mut Node)).argument,
                );
            }
            node_kind::kYieldExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast_YieldExpression(e as *mut Node)).argument,
                );
            }
            node_kind::kAssignmentExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast_AssignmentExpression(e as *mut Node)).right,
                );
            }
            node_kind::kSequenceExpression => {
                let n = Node::Cast_SequenceExpression(e as *mut Node);
                if !vector_Expression_ptr::empty(&raw const (*n).expressions) {
                    ExpressionSimplifier_Alternatives_Lambda::call(
                        &raw const operand,
                        *vector_Expression_ptr::back(&raw mut (*n).expressions),
                    );
                }
            }
            node_kind::kChainExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast_ChainExpression(e as *mut Node)).expression,
                );
            }
            node_kind::kTaggedTemplateExpression => {
                ExpressionSimplifier_Alternatives_Lambda::call(
                    &raw const operand,
                    (*Node::Cast_TaggedTemplateExpression(e as *mut Node)).quasi as *mut Expression,
                );
            }
            _ => {}
        }
        if !(*e).base.Is_FunctionExpression()
            && !(*e).base.Is_ArrowFunctionExpression()
            && !(*e).base.Is_ClassExpression()
        {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_1345f(
                ret,
                &mut (Num(tree, 0.0) as *mut Expression),
            );
        }
        _out.forget();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionSimplifier_Alternatives_Lambda {
    pub out: *mut vector_Expression_ptr,
}

impl ExpressionSimplifier_Alternatives_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, candidate: *mut Expression) {
        if ExpressionSimplifier::IsValueOperand(candidate) {
            vector_Expression_ptr::__Cr_push_back_Expression_ptr_ref_0c8e0((*this).out, &raw const candidate);
        }
    }
}

impl Minimizer {
    pub unsafe fn ctor(this: *mut Self, options: MinimizerOptions) {
        (*this).options_ = options;
        Self::CreateDefaultReducers(&raw mut (*this).reducers_);
    }

    pub unsafe fn dtor(this: *mut Self) { vector_unique_ptr_Reducer::dtor(&raw mut (*this).reducers_); }

    // static
    pub unsafe fn CreateDefaultReducers(ret: *mut vector_unique_ptr_Reducer) {
        *ret = vector_unique_ptr_Reducer::new();
        let _reducers = rt::guard(ret);
        vector_unique_ptr_Reducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::new_StatementRemover_2497(
                &mut rt::scoped(make_unique_StatementRemover_0()).0,
            ))
            .0,
        );
        vector_unique_ptr_Reducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::new_Unwrapper_2001(&mut rt::scoped(make_unique_Unwrapper_0()).0)).0,
        );
        vector_unique_ptr_Reducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::new_ListTrimmer_5a6d(&mut rt::scoped(make_unique_ListTrimmer_0()).0)).0,
        );
        vector_unique_ptr_Reducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::new_ae59(&mut rt::scoped(make_unique_ExpressionSimplifier_0()).0)).0,
        );
        // Not in the default order (see DefaultOrder): on crash reproducers they
        // reach the same result as `statements` with 5-12% more tests. Enable
        // them with stages.minimize.reducers or `minimize --reducer=`.
        vector_unique_ptr_Reducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::new_Truncator_9d01(&mut rt::scoped(make_unique_Truncator_0()).0)).0,
        );
        vector_unique_ptr_Reducer::push_back(
            ret,
            &mut rt::scoped(unique_ptr_Reducer::new_DataflowReducer_6059(
                &mut rt::scoped(make_unique_DataflowReducer_0()).0,
            ))
            .0,
        );
        _reducers.forget();
    }

    // static
    pub unsafe fn DefaultOrder() -> *const vector_string_view {
        // Never deleted: no destructor runs when the process exits.
        if Minimizer_DefaultOrder_kOrder_guard.begin() {
            *Minimizer_DefaultOrder_kOrder.start() = {
                let p_1 = rt::operator_new(size_of::<vector_string_view>()) as *mut vector_string_view;
                let t_2: [string_view; 4] = [
                    string_view { __data_: c"statements".as_ptr(), __size_: 10 },
                    string_view { __data_: c"unwrap".as_ptr(), __size_: 6 },
                    string_view { __data_: c"lists".as_ptr(), __size_: 5 },
                    string_view { __data_: c"expressions".as_ptr(), __size_: 11 },
                ];
                vector_string_view::ctor_initializer_list_string_view(
                    p_1,
                    initializer_list_string_view { __begin_: &raw const t_2 as *const string_view, __size_: 4 },
                );
                p_1
            };
            Minimizer_DefaultOrder_kOrder_guard.end();
        }
        *Minimizer_DefaultOrder_kOrder.p()
    }
}

// Never deleted: no destructor runs when the process exits.
pub static Minimizer_DefaultOrder_kOrder: rt::Late<*const vector_string_view> = rt::Late::zeroed();

pub static Minimizer_DefaultOrder_kOrder_guard: rt::StaticGuard = rt::StaticGuard::new();

impl Minimizer {
    pub unsafe fn Find(this: *const Self, name: string_view) -> *mut Reducer {
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(&raw const (*this).reducers_).__i_,
            vector_unique_ptr_Reducer::end_const(&raw const (*this).reducers_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1(
                name,
                string::to_string_view(Component::name((*reducer).op_arrow() as *const Component)),
            ) {
                return (*reducer).get();
            }
        }
        std::ptr::null_mut::<Reducer>()
    }

    pub unsafe fn Names(ret: *mut vector_string, this: *const Self) {
        *ret = vector_string::__Cr_new_5aa64();
        let _names = rt::guard(ret);
        vector_string::__Cr_reserve_usize_5c159(ret, vector_unique_ptr_Reducer::size(&raw const (*this).reducers_));
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(&raw const (*this).reducers_).__i_,
            vector_unique_ptr_Reducer::end_const(&raw const (*this).reducers_).__i_,
        ) {
            vector_string::__Cr_push_back_string_ref_ccded(
                ret,
                Component::name((*reducer).op_arrow() as *const Component),
            );
        }
        _names.forget();
    }

    pub unsafe fn Components(ret: *mut vector_const_Component_ptr, this: *const Self) {
        *ret = vector_const_Component_ptr::new();
        let _components = rt::guard(ret);
        vector_const_Component_ptr::reserve(ret, vector_unique_ptr_Reducer::size(&raw const (*this).reducers_));
        for reducer in rt::each(
            vector_unique_ptr_Reducer::begin_const(&raw const (*this).reducers_).__i_,
            vector_unique_ptr_Reducer::end_const(&raw const (*this).reducers_).__i_,
        ) {
            vector_const_Component_ptr::push_back(ret, &mut ((*reducer).get() as *const Component));
        }
        _components.forget();
    }

    pub unsafe fn Minimize(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const __Cr_function_fn_59488,
        checker: *mut SyntaxChecker,
    ) -> MinimizationResult {
        Self::Minimize_MinimizerOptions_ref(this, tree, oracle, checker, &raw const (*this).options_)
    }

    pub unsafe fn Minimize_MinimizerOptions_ref(
        this: *const Self,
        tree: *mut Tree,
        oracle: *const __Cr_function_fn_59488,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) -> MinimizationResult {
        let mut reducers = vector_Reducer_ptr::new();
        let _reducers = rt::guard(&raw mut reducers);
        let range_1: *const vector_string_view = Self::DefaultOrder();
        for name in
            rt::values(vector_string_view::begin_const(range_1).__i_, vector_string_view::end_const(range_1).__i_)
        {
            vector_Reducer_ptr::__Cr_push_back_Reducer_ptr_ref_9a472(&raw mut reducers, &mut Self::Find(this, name));
        }
        Self::MinimizeWith_MinimizerOptions_ref(this, &raw const reducers, tree, oracle, checker, options)
    }

    pub unsafe fn MinimizeWith(
        this: *const Self,
        reducers: *const vector_Reducer_ptr,
        tree: *mut Tree,
        oracle: *const __Cr_function_fn_59488,
        checker: *mut SyntaxChecker,
    ) -> MinimizationResult {
        Self::MinimizeWith_MinimizerOptions_ref(this, reducers, tree, oracle, checker, &raw const (*this).options_)
    }

    pub unsafe fn MinimizeWith_MinimizerOptions_ref(
        this: *const Self,
        reducers: *const vector_Reducer_ptr,
        tree: *mut Tree,
        oracle: *const __Cr_function_fn_59488,
        checker: *mut SyntaxChecker,
        options: *const MinimizerOptions,
    ) -> MinimizationResult {
        let stopwatch = Stopwatch::new();
        let mut helper = rt::room!(MinimizationHelper);
        MinimizationHelper::ctor(&raw mut helper, tree, oracle, checker, options);
        (*MinimizationHelper::mutable_result(&raw mut helper)).nodes_before =
            CountNodes(Tree::root(tree) as *const Node);
        let mut last_changer: i32 = -1;
        let mut round: i32 = 0;
        while round < (*options).max_rounds {
            let mut accepted: i32 = 0;
            let mut fixed_point: bool = false;
            let mut i: usize = 0;
            while i < vector_Reducer_ptr::size(reducers) {
                if last_changer == i as i32 {
                    fixed_point = true;
                    break;
                }
                if MinimizationHelper::BudgetExhausted(&raw const helper) {
                    break;
                }
                let reducer = *vector_Reducer_ptr::op_index(reducers, i);
                MinimizationHelper::set_reducer(&raw mut helper, reducer);
                __atomic_base_usize_1::op_post_inc(
                    &raw mut (*Component::stats(reducer as *mut Component)).invocations.base,
                    0,
                );
                let n: i32 = ((**(reducer as *const *const Reducer_vtable)).Reduce)(reducer, &raw mut helper);
                __atomic_base_usize_1::op_add_assign(
                    &raw mut (*Component::stats(reducer as *mut Component)).produced.base,
                    n as usize,
                );
                accepted = accepted.wrapping_add(n);
                if n > 0 {
                    last_changer = i as i32;
                }
                i = i.wrapping_add(1);
            }
            if fixed_point || accepted == 0 || MinimizationHelper::BudgetExhausted(&raw const helper) {
                break;
            }
            round = round.wrapping_add(1);
        }
        // Semantically neutral clean-up that needs no test.
        RemoveEmptyStatements(Tree::root(tree) as *mut Node);
        let mut result = *MinimizationHelper::result(&raw const helper);
        result.nodes_after = CountNodes(Tree::root(tree) as *const Node);
        result.time_us = Stopwatch::ElapsedUs(&raw const stopwatch);
        result.budget_exhausted = MinimizationHelper::BudgetExhausted(&raw const helper);
        result
    }
}

impl MinimizerOptions {
    pub unsafe fn TestsFor(this: *const Self, exec_time_us: usize) -> i32 {
        if (*this).target_time_ms == 0 || exec_time_us == 0 {
            return (*this).max_tests;
        }
        let affordable: usize = rt::div((*this).target_time_ms.wrapping_mul(1000), exec_time_us);
        let tests: i32 = if affordable > (*this).max_tests as usize { (*this).max_tests } else { affordable as i32 };
        tests.max((*this).min_tests.min((*this).max_tests))
    }

    pub unsafe fn ForProgram(this: *const Self, exec_time_us: usize) -> Self {
        let mut scaled = *this;
        scaled.max_tests = Self::TestsFor(this, exec_time_us);
        scaled
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimizerOptions {
    // Oracle calls per minimization. Executions are the expensive part, so
    // this bounds the cost of adding one program to the corpus.
    pub max_tests: i32,
    // Wall-clock bound per minimization (0 = none).
    pub max_time_ms: usize,
    // Passes over all reducers (a pass that changes nothing ends early).
    pub max_rounds: i32,
    // Adaptive budget: a program's test budget is max_tests scaled down so
    // that about target_time_ms are spent (each probe costs one execution
    // of a program about as slow as the original), but never below
    // min_tests. 0 disables the scaling.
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
    pub tests: i32,
    pub accepted: i32,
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

// Shared state of one minimization: the tree, the oracle, the budget and
// the statistics. Reducers edit the tree and call Test(); on a false return
// they must undo their edit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MinimizationHelper {
    pub tree_: *mut Tree,
    pub oracle_: *const __Cr_function_fn_59488,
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

// One minimization strategy (statement removal, block unwrapping, ...).
// Reducers are Components: `redline minimize --reducer=NAME` runs one alone.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reducer {
    pub base: Component,
    pub description_: string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Reducer_vtable {
    pub destroy: unsafe fn(*mut Reducer),
    pub delete: unsafe fn(*mut Reducer),
    pub description: unsafe fn(*const Reducer) -> string_view,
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
    pub unsafe fn ctor(this: *mut Self, name: *mut string, description: string_view) {
        {
            rt::temp!(t_1, string);
            string::__Cr_ctor_string_ref_c350e(t_1.p(), name);
            Component::ctor(this as *mut Component, t_1.live());
        }
        (*this).base.vptr = &raw const Reducer_VTABLE.0.0.slots as *const rt::Table;
        (*this).description_ = description;
    }

    #[inline]
    pub unsafe fn description(this: *const Self) -> string_view { (*this).description_ }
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
