//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Variable_ptr, __wrap_iter_pair_Slot_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::swap_Slot_Statement_ptr_0;
use crate::experimental::redline::copies::lib::__utility::swap::{swap_Variable, swap_const_Tunable_ptr};
use crate::experimental::redline::copies::lib::__vector::swap::swap_usize_allocator_usize;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::lib::__vector::vector::vector_usize;

#[inline]
pub unsafe fn iter_swap_Tunable_ptr_ptr_Tunable_ptr_ptr(__a: *mut *const Tunable, __b: *mut *const Tunable) {
    swap_const_Tunable_ptr(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_8699(__a: __wrap_iter_Variable_ptr, __b: __wrap_iter_Variable_ptr) {
    swap_Variable(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_3127(
    __a: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __b: __wrap_iter_pair_Slot_Statement_ptr_ptr,
) {
    swap_Slot_Statement_ptr_0(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap_vector_usize_ptr_b06f(__a: *mut vector_usize, __b: *mut vector_usize) {
    swap_usize_allocator_usize(__a, __b);
}
