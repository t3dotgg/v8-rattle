// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::lib::__iterator::reverse_iterator::{__Cr_reverse_iterator_WriteIterator_0a7da, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__ranges::transform_view::transform_view___iterator;
use crate::lib::__tree::{__tree_const_iterator_Segment_007c, __tree_const_iterator_e8ab, __tree_iterator_a99e};
use crate::lib::__utility::pair::pair;
use crate::lib::map::{__map_const_iterator, __map_iterator};
use crate::src::ast::ast::CaseClause;
use crate::src::codegen::background_merge_task::BackgroundMergeTask_NewCompiledDataForCachedSfi;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::code_memory_access::ThreadIsolation_JitAllocation;
use crate::src::compiler::turboshaft::graph::{Graph, Graph_OpIndexIterator, Graph_OperationIterator};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::operations::Operation;
use crate::src::maglev::maglev_assembler::RepeatIterator_Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_ir::{
    CallBuiltin_stack_args_Lambda, CallWithSpread_args_no_spread_Lambda, ConstructWithSpread_args_no_spread_Lambda,
    Input,
};
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::segmented_table::SegmentedTable_WriteIterator;

impl reverse_iterator<transform_view___iterator<CallBuiltin_stack_args_Lambda>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_44529(self) -> Input {
        let mut tmp = self.current;
        (*transform_view___iterator::<CallBuiltin_stack_args_Lambda>::op_dec(&raw mut tmp))
            .ranges_op_deref_const_024fd()
    }
}

impl reverse_iterator<transform_view___iterator<CallWithSpread_args_no_spread_Lambda>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_0b921(self) -> Input {
        let mut tmp = self.current;
        (*transform_view___iterator::<CallWithSpread_args_no_spread_Lambda>::op_dec(&raw mut tmp))
            .ranges_op_deref_const_1564e()
    }
}

impl reverse_iterator<transform_view___iterator<ConstructWithSpread_args_no_spread_Lambda>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_cf6be(self) -> Input {
        let mut tmp = self.current;
        (*transform_view___iterator::<ConstructWithSpread_args_no_spread_Lambda>::op_dec(&raw mut tmp))
            .ranges_op_deref_const_97f99()
    }
}

impl __Cr_reverse_iterator_WriteIterator_0a7da {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_e2245(self) -> *mut JSDispatchEntry {
        let mut tmp = self.current;
        (*SegmentedTable_WriteIterator::<JSDispatchEntry, 536870912>::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator<Graph_OpIndexIterator> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_cc376(self) -> OpIndex {
        let mut tmp = self.current;
        (*Graph_OpIndexIterator::op_dec(&raw mut tmp)).op_deref()
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_f389a(this: *mut Self) -> *mut Self {
        Graph_OpIndexIterator::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator<Graph_OperationIterator<*const Graph>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_f9a7f(self) -> *const Operation {
        let mut tmp = self.current;
        Graph_OperationIterator::<*const Graph>::turboshaft_op_deref_5e513(
            Graph_OperationIterator::<*const Graph>::turboshaft_op_dec_9baa0(&raw mut tmp),
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_d49d6(this: *mut Self) -> *mut Self {
        Graph_OperationIterator::<*const Graph>::turboshaft_op_dec_9baa0(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator<Graph_OperationIterator<*mut Graph>> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_6a984(self) -> *mut Operation {
        let mut tmp = self.current;
        Graph_OperationIterator::<*mut Graph>::turboshaft_op_deref_5b53e(
            Graph_OperationIterator::<*mut Graph>::turboshaft_op_dec_e6319(&raw mut tmp),
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_79e9a(this: *mut Self) -> *mut Self {
        Graph_OperationIterator::<*mut Graph>::turboshaft_op_dec_e6319(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator<RepeatIterator_Register> {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_bd78f(self) -> Register {
        let mut tmp = self.current;
        (*RepeatIterator_Register::op_dec(&raw mut tmp)).op_deref()
    }

    #[inline]
    pub unsafe fn __Cr_op_inc_5e3d2(this: *mut Self) -> *mut Self {
        RepeatIterator_Register::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator<__map_const_iterator<__tree_const_iterator_e8ab>> {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_9a5ec(self) -> *const pair<i32, *mut CaseClause> {
        let mut tmp = self.current;
        __map_const_iterator::<__tree_const_iterator_e8ab>::op_dec(&raw mut tmp);
        __map_const_iterator::<__tree_const_iterator_e8ab>::__Cr_op_arrow_const_d574b(&raw const tmp)
    }
}

impl reverse_iterator<__map_iterator<__tree_iterator_a99e>> {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_0c0de(self) -> *mut pair<usize, ThreadIsolation_JitAllocation> {
        let mut tmp = self.current;
        __map_iterator::<__tree_iterator_a99e>::__Cr_op_dec_14cbf(&raw mut tmp);
        __map_iterator::<__tree_iterator_a99e>::__Cr_op_arrow_const_f7497(&raw const tmp)
    }
}

impl reverse_iterator<__tree_const_iterator_Segment_007c> {
    #[inline]
    pub unsafe fn __Cr_op_post_inc_i32_a9c24(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        __tree_const_iterator_Segment_007c::op_dec(&raw mut (*this).current);
        tmp
    }
}

impl reverse_iterator<__wrap_iter<*mut BackgroundMergeTask_NewCompiledDataForCachedSfi>> {
    #[inline]
    pub unsafe fn __Cr_op_post_inc_i32_fbd27(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        __wrap_iter::<*mut BackgroundMergeTask_NewCompiledDataForCachedSfi>::__Cr_op_dec_62b7f(
            &raw mut (*this).current,
        );
        tmp
    }
}

impl reverse_iterator<*const *mut BasicBlock> {
    #[inline]
    pub unsafe fn __Cr_op_dec_bd158(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.add(1);
        this
    }
}

#[inline]
pub unsafe fn op_ne_OpIndexIterator_OpIndexIterator(
    __x: reverse_iterator<Graph_OpIndexIterator>,
    __y: reverse_iterator<Graph_OpIndexIterator>,
) -> bool {
    __x.base().op_ne(__y.base())
}

#[inline]
pub unsafe fn op_ne_3a39(
    __x: reverse_iterator<RepeatIterator_Register>,
    __y: reverse_iterator<RepeatIterator_Register>,
) -> bool {
    __x.base().op_ne(__y.base())
}
