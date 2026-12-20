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

use crate::lib::streambuf::{
    streambuf_sbumpc_Lambda, streambuf_sgetc_Lambda, streambuf_uflow_Lambda, streambuf_xsgetn_Lambda,
    streambuf_xsputn_Lambda,
};
use crate::lib::string::{string___annotate_new_size, wstring___annotate_new_size};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___scope_guard_Lambda_800d1 {
    pub __func_: streambuf_sbumpc_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___scope_guard_Lambda_3c269 {
    pub __func_: streambuf_sgetc_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___scope_guard_Lambda_e0c2b {
    pub __func_: streambuf_xsgetn_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___scope_guard_Lambda_2b792 {
    pub __func_: streambuf_uflow_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___scope_guard_Lambda_504d0 {
    pub __func_: streambuf_xsputn_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___scope_guard___annotate_new_size_e0b5f {
    pub __func_: string___annotate_new_size,
}

impl rt::Destroy for __Cr___scope_guard___annotate_new_size_e0b5f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___scope_guard___annotate_new_size_e0b5f) {
        __Cr___scope_guard___annotate_new_size_e0b5f::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___scope_guard___annotate_new_size_b3044 {
    pub __func_: wstring___annotate_new_size,
}

impl rt::Destroy for __Cr___scope_guard___annotate_new_size_b3044 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___scope_guard___annotate_new_size_b3044) {
        __Cr___scope_guard___annotate_new_size_b3044::dtor(this)
    }
}

impl __Cr___scope_guard_Lambda_800d1 {
    #[inline]
    pub unsafe fn new(__func: streambuf_sbumpc_Lambda) -> Self { Self { __func_: __func } }
}

impl __Cr___scope_guard_Lambda_3c269 {
    #[inline]
    pub unsafe fn new(__func: streambuf_sgetc_Lambda) -> Self { Self { __func_: __func } }
}

impl __Cr___scope_guard_Lambda_e0c2b {
    #[inline]
    pub unsafe fn new(__func: streambuf_xsgetn_Lambda) -> Self { Self { __func_: __func } }
}

impl __Cr___scope_guard_Lambda_2b792 {
    #[inline]
    pub unsafe fn new(__func: streambuf_uflow_Lambda) -> Self { Self { __func_: __func } }
}

impl __Cr___scope_guard_Lambda_504d0 {
    #[inline]
    pub unsafe fn new(__func: streambuf_xsputn_Lambda) -> Self { Self { __func_: __func } }
}

impl __Cr___scope_guard___annotate_new_size_e0b5f {
    #[inline]
    pub unsafe fn new(__func: string___annotate_new_size) -> Self { Self { __func_: __func } }
}

impl __Cr___scope_guard___annotate_new_size_b3044 {
    #[inline]
    pub unsafe fn new(__func: wstring___annotate_new_size) -> Self { Self { __func_: __func } }
}

impl __Cr___scope_guard___annotate_new_size_e0b5f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string___annotate_new_size::call(&raw mut (*this).__func_); }
}

impl __Cr___scope_guard___annotate_new_size_b3044 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { wstring___annotate_new_size::call(&raw mut (*this).__func_); }
}

#[inline]
pub unsafe fn __Cr___make_scope_guard_Lambda_Lambda_49_6b926(
    ret: *mut __Cr___scope_guard_Lambda_800d1,
    __func: streambuf_sbumpc_Lambda,
) {
    *ret = __Cr___scope_guard_Lambda_800d1::new(__func);
}

#[inline]
pub unsafe fn __Cr___make_scope_guard_Lambda_Lambda_49_cfa9b(
    ret: *mut __Cr___scope_guard_Lambda_3c269,
    __func: streambuf_sgetc_Lambda,
) {
    *ret = __Cr___scope_guard_Lambda_3c269::new(__func);
}

#[inline]
pub unsafe fn __Cr___make_scope_guard_Lambda_Lambda_49_bb9a7(
    ret: *mut __Cr___scope_guard_Lambda_e0c2b,
    __func: streambuf_xsgetn_Lambda,
) {
    *ret = __Cr___scope_guard_Lambda_e0c2b::new(__func);
}

#[inline]
pub unsafe fn __Cr___make_scope_guard_Lambda_Lambda_49_89991(
    ret: *mut __Cr___scope_guard_Lambda_2b792,
    __func: streambuf_uflow_Lambda,
) {
    *ret = __Cr___scope_guard_Lambda_2b792::new(__func);
}

#[inline]
pub unsafe fn __Cr___make_scope_guard_Lambda_Lambda_49_985b9(
    ret: *mut __Cr___scope_guard_Lambda_504d0,
    __func: streambuf_xsputn_Lambda,
) {
    *ret = __Cr___scope_guard_Lambda_504d0::new(__func);
}

#[inline]
pub unsafe fn __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_401f7(
    ret: *mut __Cr___scope_guard___annotate_new_size_e0b5f,
    __func: string___annotate_new_size,
) {
    *ret = __Cr___scope_guard___annotate_new_size_e0b5f::new(__func);
}

#[inline]
pub unsafe fn __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_deee6(
    ret: *mut __Cr___scope_guard___annotate_new_size_b3044,
    __func: wstring___annotate_new_size,
) {
    *ret = __Cr___scope_guard___annotate_new_size_b3044::new(__func);
}
