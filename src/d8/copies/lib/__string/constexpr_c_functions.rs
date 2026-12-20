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
use crate::src::d8::async_hooks_wrapper::AsyncContext;

#[inline]
pub unsafe fn __constexpr_memmove_AsyncContext_ptr_5a4f(
    __dest: *mut *mut AsyncContext,
    __src: *mut *mut AsyncContext,
    __n: __element_count,
) -> *mut *mut AsyncContext {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut AsyncContext>()),
    );
    __dest
}
