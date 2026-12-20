//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_string_ptr};
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::copies::lib::__algorithm::iter_swap::iter_swap_22dd;
use crate::src::copies::lib::__utility::pair::pair_u32_u32;
use crate::test_::common::copies::lib::__algorithm::iter_swap::{
    iter_swap_2232, iter_swap_8ac0, iter_swap_Entry_ptr_Entry_ptr, iter_swap_pair_i32_i32_ptr_5a70,
    iter_swap_pair_u32_u32_ptr_6a3e,
};
use crate::test_::common::copies::lib::__iterator::advance::advance_31ac;
use crate::test_::common::copies::lib::__iterator::distance::distance___wrap_iter_TestInfo_ptr_ptr;
use crate::test_::common::copies::lib::__iterator::next::next___wrap_iter_TestInfo_ptr_ptr_0;
use crate::test_::common::copies::lib::__iterator::prev::prev___wrap_iter_TestInfo_ptr_ptr_0;
use crate::test_::common::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_TestInfo_ptr_ptr, reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{__wrap_iter_EditType_ptr, __wrap_iter_TestInfo_ptr_ptr};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestInfo;
use crate::tools::wasm::module_inspector::InstructionStatistics_Entry;

impl _IterOps__ClassicAlgPolicy {
    // advance
    #[inline]
    pub unsafe fn advance_b697(__iter: *mut __wrap_iter_TestInfo_ptr_ptr, __count: isize) {
        advance_31ac(__iter, __count);
    }

    // distance
    #[inline]
    pub unsafe fn distance___wrap_iter_TestInfo_ptr_ptr(
        __first: __wrap_iter_TestInfo_ptr_ptr,
        __last: __wrap_iter_TestInfo_ptr_ptr,
    ) -> isize {
        distance___wrap_iter_TestInfo_ptr_ptr(__first, __last)
    }

    // iter_move
    #[inline]
    pub unsafe fn __iter_move_08fc(__i: __wrap_iter_TestInfo_ptr_ptr) -> *mut *mut TestInfo { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_pair_i32_i32_ptr_ref_0(__i: *mut pair_i32_i32) -> *mut pair_i32_i32 { __i }

    #[inline]
    pub unsafe fn __iter_move_pair_i32_i32_ptr_0(__i: *mut pair_i32_i32) -> *mut pair_i32_i32 { __i }

    #[inline]
    pub unsafe fn __iter_move_pair_u32_u32_ptr_ref_0(__i: *mut pair_u32_u32) -> *mut pair_u32_u32 { __i }

    #[inline]
    pub unsafe fn __iter_move_pair_u32_u32_ptr_0(__i: *mut pair_u32_u32) -> *mut pair_u32_u32 { __i }

    #[inline]
    pub unsafe fn __iter_move_84d8(__i: reverse_iterator___wrap_iter_TestInfo_ptr_ptr) -> *mut *mut TestInfo {
        __i.op_deref()
    }

    #[inline]
    pub unsafe fn __iter_move_4484(__i: reverse_iterator_TestInfo_ptr_ptr) -> *mut *mut TestInfo { __i.op_deref() }

    #[inline]
    pub unsafe fn __iter_move_TestInfo_ptr_ptr_ref_0(__i: *mut *mut TestInfo) -> *mut *mut TestInfo { __i }

    #[inline]
    pub unsafe fn __iter_move_Global_Context_ptr_ref_0(__i: *mut Global_Context) -> *mut Global_Context { __i }

    #[inline]
    pub unsafe fn __Cr___iter_move_Entry_ptr_ref_0_Entry_ptr_ref_117_d7525(
        __i: *mut InstructionStatistics_Entry,
    ) -> *mut InstructionStatistics_Entry {
        __i
    }

    #[inline]
    pub unsafe fn __Cr___iter_move_Entry_ptr_0_Entry_ptr_ref_117_46a60(
        __i: *mut InstructionStatistics_Entry,
    ) -> *mut InstructionStatistics_Entry {
        __i
    }

    // iter_swap
    #[inline]
    pub unsafe fn iter_swap_b369(__a: __wrap_iter_string_ptr, __b: __wrap_iter_string_ptr) { iter_swap_22dd(__a, __b); }

    #[inline]
    pub unsafe fn iter_swap_548e(__a: __wrap_iter_TestInfo_ptr_ptr, __b: __wrap_iter_TestInfo_ptr_ptr) {
        iter_swap_8ac0(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_e13b(__a: __wrap_iter_EditType_ptr, __b: __wrap_iter_EditType_ptr) {
        iter_swap_2232(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_d8fe(__a: *mut pair_i32_i32, __b: *mut pair_i32_i32) {
        iter_swap_pair_i32_i32_ptr_5a70(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_5922(__a: *mut pair_i32_i32, __b: *mut pair_i32_i32) {
        iter_swap_pair_i32_i32_ptr_5a70(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_b1d7(__a: *mut pair_u32_u32, __b: *mut pair_u32_u32) {
        iter_swap_pair_u32_u32_ptr_6a3e(__a, __b);
    }

    #[inline]
    pub unsafe fn iter_swap_2088(__a: *mut pair_u32_u32, __b: *mut pair_u32_u32) {
        iter_swap_pair_u32_u32_ptr_6a3e(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_Entry_ptr_ref_137_df66c(
        __a: *mut InstructionStatistics_Entry,
        __b: *mut InstructionStatistics_Entry,
    ) {
        iter_swap_Entry_ptr_Entry_ptr(__a, __b);
    }

    #[inline]
    pub unsafe fn __Cr_iter_swap_Entry_ptr_ref_Entry_ptr_Entry_ptr_ref_Entry_ptr_ref_137_570c8(
        __a: *mut InstructionStatistics_Entry,
        __b: *mut InstructionStatistics_Entry,
    ) {
        iter_swap_Entry_ptr_Entry_ptr(__a, __b);
    }

    // next
    #[inline]
    pub unsafe fn next___wrap_iter_TestInfo_ptr_ptr(
        p1: __wrap_iter_TestInfo_ptr_ptr,
        __last: __wrap_iter_TestInfo_ptr_ptr,
    ) -> __wrap_iter_TestInfo_ptr_ptr {
        __last
    }

    #[inline]
    pub unsafe fn next_pair_i32_i32_ptr(p1: *mut pair_i32_i32, __last: *mut pair_i32_i32) -> *mut pair_i32_i32 {
        __last
    }

    #[inline]
    pub unsafe fn next_pair_u32_u32_ptr(p1: *mut pair_u32_u32, __last: *mut pair_u32_u32) -> *mut pair_u32_u32 {
        __last
    }

    #[inline]
    pub unsafe fn __Cr_next_Entry_ptr_Entry_ptr_Entry_ptr_143_2b6d6(
        p1: *mut InstructionStatistics_Entry,
        __last: *mut InstructionStatistics_Entry,
    ) -> *mut InstructionStatistics_Entry {
        __last
    }

    #[inline]
    pub unsafe fn next___wrap_iter_TestInfo_ptr_ptr_ref(
        __it: __wrap_iter_TestInfo_ptr_ptr,
        __n: isize,
    ) -> __wrap_iter_TestInfo_ptr_ptr {
        next___wrap_iter_TestInfo_ptr_ptr_0(__it, __n)
    }

    // prev
    #[inline]
    pub unsafe fn prev___wrap_iter_TestInfo_ptr_ptr_ref(
        __iter: __wrap_iter_TestInfo_ptr_ptr,
        __n: isize,
    ) -> __wrap_iter_TestInfo_ptr_ptr {
        prev___wrap_iter_TestInfo_ptr_ptr_0(__iter, __n)
    }

    #[inline]
    pub unsafe fn __advance_to___wrap_iter_const_i8_ptr(
        __first: *mut __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
    ) {
        *__first = __last;
    }
}
