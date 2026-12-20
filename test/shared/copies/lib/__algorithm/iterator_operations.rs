//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iterator_operations.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::distance::distance_i8_ptr;
use crate::lib::__iterator::next::next_i8_ptr_0;
use crate::test_::shared::copies::lib::__algorithm::iter_swap::iter_swap_i8_ptr_i8_ptr;
use crate::test_::shared::copies::lib::__iterator::next::next_const_u32_ptr_0;
use crate::test_::shared::copies::lib::__iterator::prev::prev_i8_ptr_0;

impl _IterOps__ClassicAlgPolicy {
    // distance
    #[inline]
    pub unsafe fn distance_i8_ptr(__first: *mut i8, __last: *mut i8) -> isize { distance_i8_ptr(__first, __last) }

    // iter_move
    #[inline]
    pub unsafe fn __Cr___iter_move_i8_ptr_ref_0_i8_ptr_ref_117_57b1b(__i: *mut i8) -> *mut i8 { __i }

    // iter_swap
    #[inline]
    pub unsafe fn __Cr_iter_swap_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_i8_ptr_ref_137_f917a(__a: *mut i8, __b: *mut i8) {
        iter_swap_i8_ptr_i8_ptr(__a, __b);
    }

    // next
    #[inline]
    pub unsafe fn __Cr_next_i8_ptr_i8_ptr_i8_ptr_143_53e8d(p1: *mut i8, __last: *mut i8) -> *mut i8 { __last }

    #[inline]
    pub unsafe fn next_i8_ptr_ref(__it: *mut i8, __n: isize) -> *mut i8 { next_i8_ptr_0(__it, __n) }

    #[inline]
    pub unsafe fn next_u32_ptr_ref(__it: *const u32, __n: isize) -> *const u32 { next_const_u32_ptr_0(__it, __n) }

    // prev
    #[inline]
    pub unsafe fn prev_i8_ptr_ref(__iter: *mut i8, __n: isize) -> *mut i8 { prev_i8_ptr_0(__iter, __n) }
}
