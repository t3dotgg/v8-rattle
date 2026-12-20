//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::lib::string::string___rep;
use crate::src::base::platform::platform::OS_SharedLibraryAddress;
use crate::src::base::platform::platform_linux::MemoryRegion;
use crate::third_party::abseil_cpp::absl::container::inlined_vector::Payloads;

#[inline]
pub unsafe fn swap_const_Payloads_ptr(__x: *mut *const Payloads, __y: *mut *const Payloads) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_void_ptr(__x: *mut *const rt::c_void, __y: *mut *const rt::c_void) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_i32_i32_ref_i32_ref_41_69029(__x: *mut i32, __y: *mut i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn __Cr_swap_i32_i32_ref_i32_ref_41_ae0a1(__x: *mut i32, __y: *mut i32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap___rep(__x: *mut string___rep, __y: *mut string___rep) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_u32(__x: *mut u32, __y: *mut u32) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_usize_ptr(__x: *mut *mut usize, __y: *mut *mut usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_usize(__x: *mut usize, __y: *mut usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MemoryRegion_ptr(__x: *mut *mut MemoryRegion, __y: *mut *mut MemoryRegion) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SharedLibraryAddress_ptr(
    __x: *mut *mut OS_SharedLibraryAddress,
    __y: *mut *mut OS_SharedLibraryAddress,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
