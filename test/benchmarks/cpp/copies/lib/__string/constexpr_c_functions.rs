//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h

use crate::lib::__utility::element_count::__element_count;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::BigO;

#[inline]
pub unsafe fn __constexpr_memmove_BigO_const_BigO(
    __dest: *mut BigO,
    __src: *const BigO,
    __n: __element_count,
) -> *mut BigO {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<BigO>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_isize_const_isize(
    __dest: *mut isize,
    __src: *const isize,
    __n: __element_count,
) -> *mut isize {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<isize>()));
    __dest
}
