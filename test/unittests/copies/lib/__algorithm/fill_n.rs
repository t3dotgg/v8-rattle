//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill_n.h

use crate::lib::__bit_reference::{__Cr___specialized_algorithm_ab251, __bit_iterator_vector_bool_0};
use crate::opaque::__single_iterator;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n_u32_ptr_isize_i32_0(mut __first: *mut u32, mut __n: isize, __value: *const i32) -> *mut u32 {
    while __n > 0 {
        *__first = *__value as u32;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_e5bd(
    mut __first: *mut NonTrivial_i32,
    mut __n: usize,
    __value: *const NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    while __n > 0 {
        NonTrivial_i32::local_op_assign_NonTrivial_i32_ref_f0727(__first, __value);
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_14be(
    __first: __bit_iterator_vector_bool_0,
    __n: u32,
    __value: *const i32,
) -> __bit_iterator_vector_bool_0 {
    __Cr___specialized_algorithm_ab251::<__single_iterator<__bit_iterator_vector_bool_0>>::call_u32_i32(
        __first, __n, __value,
    )
}

#[inline]
pub unsafe fn fill_n_0ba8(
    __first: __bit_iterator_vector_bool_0,
    __n: u32,
    __value: *const i32,
) -> __bit_iterator_vector_bool_0 {
    __fill_n_14be(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_e446(
    __first: *mut NonTrivial_i32,
    __n: usize,
    __value: *const NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __fill_n_e5bd(__first, __n, __value)
}
