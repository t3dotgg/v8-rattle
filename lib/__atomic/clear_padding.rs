//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/clear_padding.h

use crate::lib::__atomic::support::c11::{
    __cxx_atomic_compare_exchange_strong_fn_Lambda, __cxx_atomic_compare_exchange_strong_u32_Lambda,
    __cxx_atomic_compare_exchange_strong_u8_Lambda, __cxx_atomic_compare_exchange_weak_HashtablezInfo_ptr_Lambda,
};
use crate::lib::__optional::optional::optional_string;
use crate::lib::string_view::string_view;
use crate::lib::third_party::abseil_cpp::absl::strings::cord::Cord;
use crate::third_party::abseil_cpp::absl::container::internal::hashtablez_sampler::HashtablezInfo;

#[inline]
pub unsafe fn __clear_padding_if_needed_HashtablezInfo_ptr_0(
    __obj: *mut *mut HashtablezInfo,
) -> *mut *mut HashtablezInfo {
    __obj
}

#[inline]
pub unsafe fn __clear_padding_if_needed_bool_0(__obj: *mut bool) -> *mut bool { __obj }

#[inline]
pub unsafe fn __clear_padding_if_needed_i32_0(__obj: *mut i32) -> *mut i32 { __obj }

#[inline]
pub unsafe fn __clear_padding_if_needed_isize_0(__obj: *mut isize) -> *mut isize { __obj }

#[inline]
pub unsafe fn __clear_padding_if_needed_u32_0(__obj: *mut u32) -> *mut u32 { __obj }

#[inline]
pub unsafe fn __clear_padding_if_needed_usize_0(__obj: *mut usize) -> *mut usize { __obj }

#[inline]
pub unsafe fn __clear_padding_if_needed_fn_0(
    __obj: *mut Option<unsafe fn(*const HashtablezInfo)>,
) -> *mut Option<unsafe fn(*const HashtablezInfo)> {
    __obj
}

// clang fails to inline the function when the memory order is a constant
#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_b353(
    __expected: *mut *mut HashtablezInfo,
    __value: *mut HashtablezInfo,
    __cas_func: *mut __cxx_atomic_compare_exchange_weak_HashtablezInfo_ptr_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_weak_HashtablezInfo_ptr_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_fn_fn_Lambda_0(
    __expected: *mut Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
    __value: Option<unsafe fn(*mut optional_string, string_view, *const Cord)>,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_fn_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_fn_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_u8_u8_Lambda_0(
    __expected: *mut u8,
    __value: u8,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_u8_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_u8_Lambda::call(__cas_func, __expected, __value)
}

#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding_u32_u32_Lambda_0(
    __expected: *mut u32,
    __value: u32,
    __cas_func: *mut __cxx_atomic_compare_exchange_strong_u32_Lambda,
) -> bool {
    __cxx_atomic_compare_exchange_strong_u32_Lambda::call(__cas_func, __expected, __value)
}
