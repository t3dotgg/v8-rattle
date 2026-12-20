// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/prev.h

use crate::lib::__iterator::advance::{
    __Cr_advance_WriteIterator_isize_isize_0_WriteIterator_ref_isize_65_3bfcf,
    __Cr_advance_WriteIterator_isize_isize_0_WriteIterator_ref_isize_65_c1628, advance_0141, advance_0740,
    advance_11c7, advance_89ac, advance_Case_ptr_isize_isize_0, advance_Tree_ptr_ptr_isize_isize_0,
    advance_UseInterval_ptr_isize_isize_0, advance_b4b0, advance_ba17, advance_const_i8_ptr_isize_isize_0,
    advance_d557,
};
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::backend::register_allocator::UseInterval;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_CaseInfo_ptr, __wrap_iter_WasmExport_ptr};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_3e30, __tree_const_iterator_Segment_007c, __tree_const_iterator_Segment_0c68,
};
use crate::src::regexp::regexp_ast::Tree;
use crate::src::sandbox::segmented_table::{
    SegmentedTable_6649_WriteIterator, SegmentedTable_JSDispatchEntry_536870912_WriteIterator,
};

#[inline]
pub unsafe fn prev_const_i8_ptr_0_isize(mut __x: *const i8, __n: isize) -> *const i8 {
    advance_const_i8_ptr_isize_isize_0(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev_f987(mut __x: __tree_const_iterator_Segment_0c68, __n: isize) -> __tree_const_iterator_Segment_0c68 {
    advance_ba17(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev_98b1(mut __x: __tree_const_iterator_Segment_007c, __n: isize) -> __tree_const_iterator_Segment_007c {
    advance_0740(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev_3df1(mut __x: __tree_const_iterator_3e30, __n: isize) -> __tree_const_iterator_3e30 {
    advance_b4b0(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev___wrap_iter_CaseInfo_ptr_0(
    mut __x: __wrap_iter_CaseInfo_ptr,
    __n: isize,
) -> __wrap_iter_CaseInfo_ptr {
    advance_89ac(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev___wrap_iter_WasmExport_ptr_0(
    mut __x: __wrap_iter_WasmExport_ptr,
    __n: isize,
) -> __wrap_iter_WasmExport_ptr {
    advance_d557(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn __Cr_prev_WriteIterator_0_WriteIterator_isize_32_44297(
    mut __x: SegmentedTable_JSDispatchEntry_536870912_WriteIterator,
    __n: isize,
) -> SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    __Cr_advance_WriteIterator_isize_isize_0_WriteIterator_ref_isize_65_3bfcf(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn __Cr_prev_WriteIterator_0_WriteIterator_isize_32_ded61(
    mut __x: SegmentedTable_6649_WriteIterator,
    __n: isize,
) -> SegmentedTable_6649_WriteIterator {
    __Cr_advance_WriteIterator_isize_isize_0_WriteIterator_ref_isize_65_c1628(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev_Instruction_ptr_ptr_0(mut __x: *mut *mut Instruction, __n: isize) -> *mut *mut Instruction {
    advance_11c7(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev_UseInterval_ptr_0_isize(mut __x: *mut UseInterval, __n: isize) -> *mut UseInterval {
    advance_UseInterval_ptr_isize_isize_0(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev_const_Block_ptr_ptr_0_isize(mut __x: *const *mut Block, __n: isize) -> *const *mut Block {
    advance_0141(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev_Case_ptr_0(mut __x: *mut SwitchOp_Case, __n: isize) -> *mut SwitchOp_Case {
    advance_Case_ptr_isize_isize_0(&raw mut __x, __n.wrapping_neg());
    __x
}

#[inline]
pub unsafe fn prev_Tree_ptr_ptr_0(mut __x: *mut *mut Tree, __n: isize) -> *mut *mut Tree {
    advance_Tree_ptr_ptr_isize_isize_0(&raw mut __x, __n.wrapping_neg());
    __x
}

// LWG 3197
// It is unclear what the implications of "BidirectionalIterator" in the standard are.
// However, calling std::prev(non-bidi-iterator) is obviously an error and we should catch it at compile time.
#[inline]
pub unsafe fn prev_const_i8_ptr_0(__it: *const i8) -> *const i8 { prev_const_i8_ptr_0_isize(__it, 1) }

#[inline]
pub unsafe fn prev_2cf7(__it: __tree_const_iterator_3e30) -> __tree_const_iterator_3e30 { prev_3df1(__it, 1) }

#[inline]
pub unsafe fn __Cr_prev_WriteIterator_0_WriteIterator_41_5dcc1(
    __it: SegmentedTable_JSDispatchEntry_536870912_WriteIterator,
) -> SegmentedTable_JSDispatchEntry_536870912_WriteIterator {
    __Cr_prev_WriteIterator_0_WriteIterator_isize_32_44297(__it, 1)
}

#[inline]
pub unsafe fn __Cr_prev_WriteIterator_0_WriteIterator_41_9361c(
    __it: SegmentedTable_6649_WriteIterator,
) -> SegmentedTable_6649_WriteIterator {
    __Cr_prev_WriteIterator_0_WriteIterator_isize_32_ded61(__it, 1)
}

#[inline]
pub unsafe fn prev_UseInterval_ptr_0(__it: *mut UseInterval) -> *mut UseInterval {
    prev_UseInterval_ptr_0_isize(__it, 1)
}

#[inline]
pub unsafe fn prev_const_Block_ptr_ptr_0(__it: *const *mut Block) -> *const *mut Block {
    prev_const_Block_ptr_ptr_0_isize(__it, 1)
}
