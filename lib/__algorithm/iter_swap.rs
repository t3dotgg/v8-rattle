//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/iter_swap.h

use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__utility::pair::{__Cr_swap_T_T_510_c58d7, __Cr_swap_T_T_510_deef5, pair};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::deque::__deque_iterator;
use crate::lib::string::{basic_string, swap_i8_char_traits_i8_allocator_i8};
#[cfg(feature = "v8")]
use crate::src::objects::slots::{UnalignedSlot, swap};

#[inline]
pub unsafe fn __Cr_iter_swap_T_T_23_5e72f<T: Copy>(__a: *mut T, __b: *mut T) { __Cr_swap_T_T_41_4e003::<T>(__a, __b); }

#[inline]
pub unsafe fn __Cr_iter_swap_T_T_23_054df<T: Copy>(
    __a: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
    __b: __deque_iterator<*mut T, *mut *mut T, *mut *mut *mut T>,
) {
    __Cr_swap_T_T_41_4e003::<*mut T>(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn __Cr_iter_swap_T_T_23_d5067<T: Copy>(__a: __wrap_iter<*mut T>, __b: __wrap_iter<*mut T>) {
    __Cr_swap_T_T_41_4e003::<T>(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn __Cr_iter_swap_T_T_23_3e1c9<T: Copy, U: Copy>(
    __a: __wrap_iter<*mut pair<T, U>>,
    __b: __wrap_iter<*mut pair<T, U>>,
) {
    __Cr_swap_T_T_510_c58d7::<T, U>(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn iter_swap___wrap_iter_string_ptr(
    __a: __wrap_iter<*mut basic_string<i8>>,
    __b: __wrap_iter<*mut basic_string<i8>>,
) {
    swap_i8_char_traits_i8_allocator_i8(__a.op_deref(), __b.op_deref());
}

#[inline]
pub unsafe fn __Cr_iter_swap_T_T_23_bb119<T: Copy, U: Copy>(__a: *mut pair<T, U>, __b: *mut pair<T, U>) {
    __Cr_swap_T_T_510_c58d7::<T, U>(__a, __b);
}

#[inline]
pub unsafe fn __Cr_iter_swap_T_T_23_2014f<T: Copy>(
    __a: *mut pair<basic_string<i8>, *mut T>,
    __b: *mut pair<basic_string<i8>, *mut T>,
) {
    __Cr_swap_T_T_510_deef5::<T>(__a, __b);
}

#[inline]
pub unsafe fn iter_swap_string_ptr(__a: *mut basic_string<i8>, __b: *mut basic_string<i8>) {
    swap_i8_char_traits_i8_allocator_i8(__a, __b);
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn __Cr_iter_swap_T_T_23_e5445<T: Copy>(__a: UnalignedSlot<T>, __b: UnalignedSlot<T>) {
    swap::<T>(__a.op_deref(), __b.op_deref());
}
