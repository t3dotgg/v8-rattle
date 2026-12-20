// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/scope_guard.h

use crate::src::copies::lib::streambuf::streambuf_sputc_Lambda;
use crate::src::copies::lib::string::u16string___annotate_new_size;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __scope_guard_Lambda {
    pub __func_: streambuf_sputc_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __scope_guard___annotate_new_size {
    pub __func_: u16string___annotate_new_size,
}

impl rt::Destroy for __scope_guard___annotate_new_size {
    #[inline(always)]
    unsafe fn destroy(this: *mut __scope_guard___annotate_new_size) { __scope_guard___annotate_new_size::dtor(this) }
}

impl __scope_guard_Lambda {
    #[inline]
    pub unsafe fn new(__func: streambuf_sputc_Lambda) -> Self { Self { __func_: __func } }
}

impl __scope_guard___annotate_new_size {
    #[inline]
    pub unsafe fn new(__func: u16string___annotate_new_size) -> Self { Self { __func_: __func } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { u16string___annotate_new_size::call(&raw mut (*this).__func_); }
}

#[inline]
pub unsafe fn __make_scope_guard_Lambda(ret: *mut __scope_guard_Lambda, __func: streambuf_sputc_Lambda) {
    *ret = __scope_guard_Lambda::new(__func);
}

#[inline]
pub unsafe fn __make_scope_guard___annotate_new_size(
    ret: *mut __scope_guard___annotate_new_size,
    __func: u16string___annotate_new_size,
) {
    *ret = __scope_guard___annotate_new_size::new(__func);
}
