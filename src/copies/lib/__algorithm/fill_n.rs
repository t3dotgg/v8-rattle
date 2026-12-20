//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill_n.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::regex::sub_match;
use crate::src::flags::flags::FlagValue;
use crate::src::heap::cppgc_internal::free_list::FreeList_Entry;
use crate::src::wasm::value_type::ValueType;

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n_5f3d(
    mut __first: __wrap_iter<*mut *mut FreeList_Entry>,
    mut __n: isize,
    __value: *const *mut rt::c_void,
) -> __wrap_iter<*mut *mut FreeList_Entry> {
    while __n > 0 {
        *__first.op_deref() = std::ptr::null_mut::<FreeList_Entry>();
        __wrap_iter::<*mut *mut FreeList_Entry>::__Cr_op_inc_0be8d(&raw mut __first);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n___wrap_iter_u8_ptr_isize_i32_0(
    mut __first: __wrap_iter<*mut u8>,
    mut __n: isize,
    __value: *const i32,
) -> __wrap_iter<*mut u8> {
    while __n > 0 {
        *__first.op_deref() = *__value as u8;
        __wrap_iter::<*mut u8>::__Cr_op_inc_0be8d(&raw mut __first);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_atomic_u32_ptr_f387(
    mut __first: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    mut __n: u32,
    __value: *const FlagValue<i32>,
) -> *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>> {
    while __n > 0 {
        __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::op_assign(__first, (*__value).to_i32() as u32);
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_csub_match_ptr_f5f7(
    mut __first: *mut sub_match<*const i8>,
    mut __n: usize,
    __value: *const sub_match<*const i8>,
) -> *mut sub_match<*const i8> {
    while __n > 0 {
        sub_match::<*const i8>::op_assign(__first, __value);
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_ptr_i32_i32_0(mut __first: *mut u8, mut __n: i32, __value: *const i32) -> *mut u8 {
    while __n > 0 {
        *__first = *__value as u8;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_ptr_isize_i32_0(mut __first: *mut u8, mut __n: isize, __value: *const i32) -> *mut u8 {
    while __n > 0 {
        *__first = *__value as u8;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u8_ptr_u32_i32_0(mut __first: *mut u8, mut __n: u32, __value: *const i32) -> *mut u8 {
    while __n > 0 {
        *__first = *__value as u8;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u32_ptr_i32_i32_0(mut __first: *mut u32, mut __n: i32, __value: *const i32) -> *mut u32 {
    while __n > 0 {
        *__first = *__value as u32;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_u32_ptr_u32_i32_0(mut __first: *mut u32, mut __n: u32, __value: *const i32) -> *mut u32 {
    while __n > 0 {
        *__first = *__value as u32;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_usize_ptr_i32_i32_0(mut __first: *mut usize, mut __n: i32, __value: *const i32) -> *mut usize {
    while __n > 0 {
        *__first = *__value as usize;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_usize_ptr_isize_i32_0(
    mut __first: *mut usize,
    mut __n: isize,
    __value: *const i32,
) -> *mut usize {
    while __n > 0 {
        *__first = *__value as usize;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn __fill_n_ValueType_ptr_u32_ValueType_0(
    mut __first: *mut ValueType,
    mut __n: u32,
    __value: *const ValueType,
) -> *mut ValueType {
    while __n > 0 {
        *__first = *__value;
        __first = __first.add(1);
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn fill_n_atomic_u32_ptr_u32_FlagValue_i32(
    __first: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    __n: u32,
    __value: *const FlagValue<i32>,
) -> *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>> {
    __fill_n_atomic_u32_ptr_f387(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_csub_match_ptr_usize_csub_match(
    __first: *mut sub_match<*const i8>,
    __n: usize,
    __value: *const sub_match<*const i8>,
) -> *mut sub_match<*const i8> {
    __fill_n_csub_match_ptr_f5f7(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_u8_ptr_i32_i32(__first: *mut u8, __n: i32, __value: *const i32) -> *mut u8 {
    __fill_n_u8_ptr_i32_i32_0(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_u8_ptr_u32_i32(__first: *mut u8, __n: u32, __value: *const i32) -> *mut u8 {
    __fill_n_u8_ptr_u32_i32_0(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_u32_ptr_i32_i32(__first: *mut u32, __n: i32, __value: *const i32) -> *mut u32 {
    __fill_n_u32_ptr_i32_i32_0(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_u32_ptr_u32_i32(__first: *mut u32, __n: u32, __value: *const i32) -> *mut u32 {
    __fill_n_u32_ptr_u32_i32_0(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_usize_ptr_i32_i32(__first: *mut usize, __n: i32, __value: *const i32) -> *mut usize {
    __fill_n_usize_ptr_i32_i32_0(__first, __n, __value)
}

#[inline]
pub unsafe fn fill_n_ValueType_ptr_u32_ValueType(
    __first: *mut ValueType,
    __n: u32,
    __value: *const ValueType,
) -> *mut ValueType {
    __fill_n_ValueType_ptr_u32_ValueType_0(__first, __n, __value)
}
