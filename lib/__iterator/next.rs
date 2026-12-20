// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/next.h

use crate::include::v8_unwinder::MemoryRange;
use crate::lib::__iterator::advance::{
    __Cr_advance_const_u16_ptr_isize_isize_0_u16_ptr_ref_isize_65_4a2b2,
    __Cr_advance_const_u16_ptr_isize_isize_0_u16_ptr_ref_isize_65_7a8d1, advance, advance_0111, advance_0141,
    advance_0c39, advance_11c7, advance_1698, advance_171c, advance_180a, advance_1fee, advance_434f, advance_4644,
    advance_4b20, advance_53f3, advance_540f, advance_5567, advance_56e5, advance_5797, advance_714b, advance_7199,
    advance_8201, advance_89ac, advance_8b58, advance_9429, advance_984d, advance_Case_ptr_isize_isize_0,
    advance_LiveRange_ptr_ptr_isize_isize_0, advance_Node_ptr_ptr_isize_isize_0, advance_Tree_ptr_ptr_isize_isize_0,
    advance_UseInterval_ptr_isize_isize_0, advance_WasmCode_ptr_ptr_isize_isize_0,
    advance___wrap_iter_i8_ptr_isize_isize_0, advance___wrap_iter_u8_ptr_isize_isize_0, advance_a505, advance_a57c,
    advance_ac92, advance_b46a, advance_b4b0, advance_bcb1, advance_bec4, advance_c88b, advance_ca51, advance_cac5,
    advance_const_i8_ptr_isize_isize_0, advance_const_u8_ptr_isize_isize_0, advance_d557, advance_e2a2, advance_e9c9,
    advance_eda2, advance_edd9, advance_fe87, advance_i8_ptr_isize_isize_0, advance_iterator_isize_isize_0,
    advance_u8_ptr_isize_isize_0,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::backend::register_allocator::{LiveRange, UseInterval};
use crate::src::compiler::bytecode_analysis::LoopInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__iterator::move_iterator::{
    move_iterator_02cd, move_iterator_1808, move_iterator_9eee, move_iterator___wrap_iter_PooledPage_ptr,
    move_iterator___wrap_iter_unique_ptr_Task_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_0d59, __wrap_iter_545b, __wrap_iter_56e2, __wrap_iter_6549,
    __wrap_iter_AddressRegion_ptr, __wrap_iter_BasePage_ptr_ptr, __wrap_iter_CaseInfo_ptr,
    __wrap_iter_SpillSlotInfo_ptr, __wrap_iter_Tagged_HeapObject_ptr, __wrap_iter_WasmCompilationUnit_ptr,
    __wrap_iter_WasmExport_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_pair_i32_i32_ptr,
    __wrap_iter_const_u8_ptr, __wrap_iter_const_usize_ptr, __wrap_iter_ed40, __wrap_iter_u8_ptr,
};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_238d, __tree_const_iterator_3e30, __tree_const_iterator_5034, __tree_const_iterator_6c4e,
    __tree_const_iterator_7fff, __tree_const_iterator_AddressRegion_518b, __tree_const_iterator_String16_d93e,
    __tree_const_iterator_dbcb,
};
use crate::src::copies::lib::__utility::pair::pair_i32_Node_ptr;
use crate::src::copies::lib::deque::__deque_iterator_fe89;
use crate::src::copies::lib::map::__map_const_iterator_ad15;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::raw_hash_set_FlatHashSetPolicy_i32_iterator;
use crate::src::regexp::regexp_ast::Tree;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData_BuiltinLookupEntry;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::third_party::abseil_cpp::absl::container::internal::btree::btree_iterator_d9da;

#[inline]
pub unsafe fn next_cc47(mut __x: btree_iterator_d9da, __n: isize) -> btree_iterator_d9da {
    advance_4644(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_iterator_0(
    mut __x: raw_hash_set_FlatHashSetPolicy_i32_iterator,
    __n: isize,
) -> raw_hash_set_FlatHashSetPolicy_i32_iterator {
    advance_iterator_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_i8_ptr_0(mut __x: *mut i8, __n: isize) -> *mut i8 {
    advance_i8_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_const_i8_ptr_0(mut __x: *const i8, __n: isize) -> *const i8 {
    advance_const_i8_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn __Cr_next_const_u16_ptr_0_u16_ptr_isize_28_bbbea(mut __x: *const u16, __n: isize) -> *const u16 {
    __Cr_advance_const_u16_ptr_isize_isize_0_u16_ptr_ref_isize_65_4a2b2(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_const_u8_ptr_0(mut __x: *const u8, __n: isize) -> *const u8 {
    advance_const_u8_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn __Cr_next_const_u16_ptr_0_u16_ptr_isize_28_30df5(mut __x: *const u16, __n: isize) -> *const u16 {
    __Cr_advance_const_u16_ptr_isize_isize_0_u16_ptr_ref_isize_65_7a8d1(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_const_MemoryRange_ptr_0(mut __x: *const MemoryRange, __n: isize) -> *const MemoryRange {
    advance_fe87(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_const_BuiltinLookupEntry_ptr_0(
    mut __x: *const EmbeddedData_BuiltinLookupEntry,
    __n: isize,
) -> *const EmbeddedData_BuiltinLookupEntry {
    advance_cac5(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_0973(mut __x: __deque_iterator_fe89, __n: isize) -> __deque_iterator_fe89 {
    advance_ca51(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_8b09(mut __x: __map_const_iterator_ad15, __n: isize) -> __map_const_iterator_ad15 {
    advance_714b(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_d067(mut __x: __tree_const_iterator_5034, __n: isize) -> __tree_const_iterator_5034 {
    advance_8201(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_bce2(mut __x: __tree_const_iterator_6c4e, __n: isize) -> __tree_const_iterator_6c4e {
    advance_eda2(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_7fe4(mut __x: __tree_const_iterator_238d, __n: isize) -> __tree_const_iterator_238d {
    advance_edd9(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_8bf9(mut __x: __tree_const_iterator_7fff, __n: isize) -> __tree_const_iterator_7fff {
    advance_8b58(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_fc77(mut __x: __tree_const_iterator_dbcb, __n: isize) -> __tree_const_iterator_dbcb {
    advance_e9c9(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_ae99(
    mut __x: __tree_const_iterator_AddressRegion_518b,
    __n: isize,
) -> __tree_const_iterator_AddressRegion_518b {
    advance_c88b(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_d044(mut __x: __tree_const_iterator_3e30, __n: isize) -> __tree_const_iterator_3e30 {
    advance_b4b0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_139e(
    mut __x: __tree_const_iterator_String16_d93e,
    __n: isize,
) -> __tree_const_iterator_String16_d93e {
    advance_984d(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_i8_ptr_0(mut __x: __wrap_iter_i8_ptr, __n: isize) -> __wrap_iter_i8_ptr {
    advance___wrap_iter_i8_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_const_i8_ptr_0(
    mut __x: __wrap_iter_const_i8_ptr,
    __n: isize,
) -> __wrap_iter_const_i8_ptr {
    advance_a505(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_const_i32_ptr_0(
    mut __x: __wrap_iter_const_i32_ptr,
    __n: isize,
) -> __wrap_iter_const_i32_ptr {
    advance_bec4(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_725b(mut __x: __wrap_iter_56e2, __n: isize) -> __wrap_iter_56e2 {
    advance_0111(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_9e0f(mut __x: __wrap_iter_const_pair_i32_i32_ptr, __n: isize) -> __wrap_iter_const_pair_i32_i32_ptr {
    advance_1698(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_2d51(mut __x: __wrap_iter_6549, __n: isize) -> __wrap_iter_6549 {
    advance_9429(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_const_u8_ptr_0(
    mut __x: __wrap_iter_const_u8_ptr,
    __n: isize,
) -> __wrap_iter_const_u8_ptr {
    advance_5567(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_const_usize_ptr_0(
    mut __x: __wrap_iter_const_usize_ptr,
    __n: isize,
) -> __wrap_iter_const_usize_ptr {
    advance_bcb1(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_const_u16_ptr_0(
    mut __x: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __n: isize,
) -> __Cr___wrap_iter_const_u16_ptr_b8fd7 {
    advance_171c(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_BasePage_ptr_ptr_0(
    mut __x: __wrap_iter_BasePage_ptr_ptr,
    __n: isize,
) -> __wrap_iter_BasePage_ptr_ptr {
    advance_540f(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_6b25(mut __x: __wrap_iter_0d59, __n: isize) -> __wrap_iter_0d59 {
    advance_e2a2(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_100f(mut __x: __wrap_iter_ed40, __n: isize) -> __wrap_iter_ed40 {
    advance_5797(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_7535(mut __x: __wrap_iter_545b, __n: isize) -> __wrap_iter_545b {
    advance_7199(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_u8_ptr_0(mut __x: __wrap_iter_u8_ptr, __n: isize) -> __wrap_iter_u8_ptr {
    advance___wrap_iter_u8_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_AddressRegion_ptr_0(
    mut __x: __wrap_iter_AddressRegion_ptr,
    __n: isize,
) -> __wrap_iter_AddressRegion_ptr {
    advance_56e5(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_5312(mut __x: __wrap_iter_Tagged_HeapObject_ptr, __n: isize) -> __wrap_iter_Tagged_HeapObject_ptr {
    advance_53f3(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_CaseInfo_ptr_0(
    mut __x: __wrap_iter_CaseInfo_ptr,
    __n: isize,
) -> __wrap_iter_CaseInfo_ptr {
    advance_89ac(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_SpillSlotInfo_ptr_0(
    mut __x: __wrap_iter_SpillSlotInfo_ptr,
    __n: isize,
) -> __wrap_iter_SpillSlotInfo_ptr {
    advance_434f(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_cc22(
    mut __x: __wrap_iter_WasmCompilationUnit_ptr,
    __n: isize,
) -> __wrap_iter_WasmCompilationUnit_ptr {
    advance_180a(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_WasmExport_ptr_0(
    mut __x: __wrap_iter_WasmExport_ptr,
    __n: isize,
) -> __wrap_iter_WasmExport_ptr {
    advance_d557(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_6cba(
    mut __x: move_iterator___wrap_iter_unique_ptr_Task_ptr,
    __n: isize,
) -> move_iterator___wrap_iter_unique_ptr_Task_ptr {
    advance_a57c(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_ed31(mut __x: move_iterator_1808, __n: isize) -> move_iterator_1808 {
    advance_4b20(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_74a6(
    mut __x: move_iterator___wrap_iter_PooledPage_ptr,
    __n: isize,
) -> move_iterator___wrap_iter_PooledPage_ptr {
    advance_ac92(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_5edb(mut __x: move_iterator_9eee, __n: isize) -> move_iterator_9eee {
    advance_0c39(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_5603(mut __x: move_iterator_02cd, __n: isize) -> move_iterator_02cd {
    advance_1fee(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_pair_i32_Node_ptr_ptr_0(mut __x: *mut pair_i32_Node_ptr, __n: isize) -> *mut pair_i32_Node_ptr {
    advance_b46a(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_u8_ptr_0(mut __x: *mut u8, __n: isize) -> *mut u8 {
    advance_u8_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_Instruction_ptr_ptr_0(mut __x: *mut *mut Instruction, __n: isize) -> *mut *mut Instruction {
    advance_11c7(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_LiveRange_ptr_ptr_0(mut __x: *mut *mut LiveRange, __n: isize) -> *mut *mut LiveRange {
    advance_LiveRange_ptr_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_Node_ptr_ptr_0(mut __x: *mut *mut Node, __n: isize) -> *mut *mut Node {
    advance_Node_ptr_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_UseInterval_ptr_0(mut __x: *mut UseInterval, __n: isize) -> *mut UseInterval {
    advance_UseInterval_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_const_Block_ptr_ptr_0(mut __x: *const *mut Block, __n: isize) -> *const *mut Block {
    advance_0141(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_Case_ptr_0(mut __x: *mut SwitchOp_Case, __n: isize) -> *mut SwitchOp_Case {
    advance_Case_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_Tree_ptr_ptr_0(mut __x: *mut *mut Tree, __n: isize) -> *mut *mut Tree {
    advance_Tree_ptr_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_WasmCode_ptr_ptr_0(mut __x: *mut *mut WasmCode, __n: isize) -> *mut *mut WasmCode {
    advance_WasmCode_ptr_ptr_isize_isize_0(&raw mut __x, __n);
    __x
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __next {
    pub _empty: u8,
}

impl __next {
    #[inline]
    pub unsafe fn call_i32_ptr_i32_ptr(self, mut __x: *mut i32, __bound_sentinel: *mut i32) -> *mut i32 {
        advance.call_i32_ptr_i32_ptr(&raw mut __x, __bound_sentinel);
        __x
    }

    #[inline]
    pub unsafe fn call_LoopInfo_ptr_LoopInfo_ptr(
        self,
        mut __x: *mut LoopInfo,
        __bound_sentinel: *mut LoopInfo,
    ) -> *mut LoopInfo {
        advance.call_LoopInfo_ptr_LoopInfo_ptr(&raw mut __x, __bound_sentinel);
        __x
    }
}

pub const next: __next = __next { _empty: 0 };
