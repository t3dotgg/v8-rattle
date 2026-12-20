//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/support/c11.h

use crate::lib::__atomic::memory_order::memory_order;
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_4cd1b;

pub unsafe fn __cxx_atomic_fetch_add_isize(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
    __delta: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_add_u32(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<u32>,
    __delta: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_add(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_isize(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
    __delta: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_sub_u32(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<u32>,
    __delta: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_sub(&raw mut (*__a).__a_value, __delta, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_isize(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_u8(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<u8>,
    __pattern: u8,
    __order: memory_order,
) -> u8 {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_and_u32(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<u32>,
    __pattern: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_and(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_isize(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_u8(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<u8>,
    __pattern: u8,
    __order: memory_order,
) -> u8 {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_or_u32(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<u32>,
    __pattern: u32,
    __order: memory_order,
) -> u32 {
    rt::atomic_fetch_or(&raw mut (*__a).__a_value, __pattern, __order as i32)
}

pub unsafe fn __cxx_atomic_fetch_xor_isize(
    __a: *mut __Cr___cxx_atomic_base_impl_4cd1b<isize>,
    __pattern: isize,
    __order: memory_order,
) -> isize {
    rt::atomic_fetch_xor(&raw mut (*__a).__a_value, __pattern, __order as i32)
}
