//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::lib::__utility::pair::pair_i32_i32;
use crate::lib::__utility::swap::__Cr_swap_i32_i32_ref_i32_ref_41_ae0a1;
use crate::src::copies::lib::__iterator::wrap_iter::__wrap_iter_i32_ptr;
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::test_::common::copies::lib::__iterator::wrap_iter::{__wrap_iter_EditType_ptr, __wrap_iter_TestInfo_ptr_ptr};
use crate::test_::common::copies::lib::__utility::pair::{swap_i32_i32_0, swap_u32_u32_0};
use crate::test_::common::copies::lib::__utility::swap::{swap_EditType, swap_Entry, swap_TestInfo_ptr};
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

#[inline]
pub unsafe fn iter_swap_a4da(__a: __wrap_iter_i32_ptr, __b: __wrap_iter_i32_ptr) {
    __Cr_swap_i32_i32_ref_i32_ref_41_ae0a1(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_8ac0(__a: __wrap_iter_TestInfo_ptr_ptr, __b: __wrap_iter_TestInfo_ptr_ptr) {
    swap_TestInfo_ptr(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_2232(__a: __wrap_iter_EditType_ptr, __b: __wrap_iter_EditType_ptr) {
    swap_EditType(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_pair_i32_i32_ptr_5a70(__a: *mut pair_i32_i32, __b: *mut pair_i32_i32) {
    swap_i32_i32_0(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_pair_u32_u32_ptr_6a3e(__a: *mut pair_u32_u32, __b: *mut pair_u32_u32) {
    swap_u32_u32_0(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_Entry_ptr_Entry_ptr(
    __a: *mut InstructionStatistics_Entry,
    __b: *mut InstructionStatistics_Entry,
) {
    swap_Entry(__a, __b);
}
