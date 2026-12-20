//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill_n.h

use crate::lib::__bit_reference::{__bit_iterator_vector_bool_0, __specialized_algorithm___fill_n_105e};
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::lib::__utility::convert_to_integral::{
    __Cr___convert_to_integral_usize_33f73, __convert_to_integral, __convert_to_integral_u32,
};
use crate::src::copies::lib::__hash_table::__hash_node_base_1f8b;
use crate::src::copies::lib::__iterator::wrap_iter::{__Cr___wrap_iter_u16_ptr_d44c5, __wrap_iter_u8_ptr};
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;

#[inline]
pub unsafe fn __fill_n_i32_ptr_usize_i32_0(mut __first: *mut i32, mut __n: usize, __value: *const i32) -> *mut i32 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_d5fc(
    mut __first: *mut *mut __hash_node_base_1f8b,
    mut __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base_1f8b {
    while __n > 0 {
        *__first = std::ptr::null_mut::<__hash_node_base_1f8b>();
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n___wrap_iter_i8_ptr_isize_i8_0(
    mut __first: __wrap_iter_i8_ptr,
    mut __n: isize,
    __value: *const i8,
) -> __wrap_iter_i8_ptr {
    while __n > 0 {
        *__first.__Cr_op_deref_const_31ed8() = *__value;
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n___wrap_iter_u8_ptr_isize_u8_0(
    mut __first: __wrap_iter_u8_ptr,
    mut __n: isize,
    __value: *const u8,
) -> __wrap_iter_u8_ptr {
    while __n > 0 {
        *__first.op_deref() = *__value;
        __wrap_iter_u8_ptr::op_inc(&raw mut __first);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n___wrap_iter_u16_ptr_isize_u16_0(
    mut __first: __Cr___wrap_iter_u16_ptr_d44c5,
    mut __n: isize,
    __value: *const u16,
) -> __Cr___wrap_iter_u16_ptr_d44c5 {
    while __n > 0 {
        *__first.op_deref() = *__value;
        __Cr___wrap_iter_u16_ptr_d44c5::op_inc(&raw mut __first);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_ptr_i32_u8_0(mut __first: *mut u8, mut __n: i32, __value: *const u8) -> *mut u8 {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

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
pub unsafe fn __fill_n_u16_ptr_i32_u16_0(mut __first: *mut u16, mut __n: i32, __value: *const u16) -> *mut u16 {
    while __n > 0 {
        *__first = *__value;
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
    __specialized_algorithm___fill_n_105e::call_u32_i32(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_i32_ptr_usize_i32(__first: *mut i32, __n: usize, __value: *const i32) -> *mut i32 {
    __fill_n_i32_ptr_usize_i32_0(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_0ba8(
    __first: __bit_iterator_vector_bool_0,
    __n: u32,
    __value: *const i32,
) -> __bit_iterator_vector_bool_0 {
    __fill_n_14be(__first, __convert_to_integral_u32(__n), __value)
}

#[inline]
pub unsafe fn fill_n_7552(
    __first: *mut *mut __hash_node_base_1f8b,
    __n: usize,
    __value: *const *mut rt::c_void,
) -> *mut *mut __hash_node_base_1f8b {
    __fill_n_d5fc(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}

#[inline]
pub unsafe fn fill_n_u8_ptr_i32_u8(__first: *mut u8, __n: i32, __value: *const u8) -> *mut u8 {
    __fill_n_u8_ptr_i32_u8_0(__first, __convert_to_integral(__n), __value)
}

#[inline]
pub unsafe fn fill_n_u16_ptr_i32_u16(__first: *mut u16, __n: i32, __value: *const u16) -> *mut u16 {
    __fill_n_u16_ptr_i32_u16_0(__first, __convert_to_integral(__n), __value)
}

#[inline]
pub unsafe fn fill_n_e446(
    __first: *mut NonTrivial_i32,
    __n: usize,
    __value: *const NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __fill_n_e5bd(__first, __Cr___convert_to_integral_usize_33f73(__n), __value)
}
