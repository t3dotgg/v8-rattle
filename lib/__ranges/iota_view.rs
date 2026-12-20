// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/iota_view.h

use crate::imports::__libcpp_verbose_abort_87ddb;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iota_view_i32_i32 {
    pub __value_: i32,
    pub __bound_sentinel_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct iota_view_i32_i32___iterator {
    pub __value_: i32,
}

impl iota_view_i32_i32___iterator {
    #[inline]
    pub unsafe fn new(__value: i32) -> Self { Self { __value_: __value } }

    #[inline]
    pub unsafe fn op_deref(self) -> i32 { self.__value_ }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__value_ = (*this).__value_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__value_ = (*this).__value_.wrapping_sub(1);
        this
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__value_ = (*this).__value_.wrapping_add(__n as i32);
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: iota_view_i32_i32___iterator, __y: iota_view_i32_i32___iterator) -> bool {
    __x.__value_ == __y.__value_
}

#[inline]
pub unsafe fn op_sub(__x: iota_view_i32_i32___iterator, __y: iota_view_i32_i32___iterator) -> isize {
    (__x.__value_ as isize).wrapping_sub(__y.__value_ as isize)
}

impl iota_view_i32_i32 {
    #[inline]
    pub unsafe fn new(__value: i32, __bound_sentinel: i32) -> Self {
        let this = Self { __value_: __value, __bound_sentinel_: __bound_sentinel };
        // Validate the precondition if possible.
        rt::check!(this.__value_ <= this.__bound_sentinel_, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"iota_view.h:328: libc++ Hardening assertion bool(__value_ <= __bound_sentinel_) failed: iota_view: bound must be reachable from value\n".as_ptr()));
        this
    }

    #[inline]
    pub unsafe fn begin(self) -> iota_view_i32_i32___iterator { iota_view_i32_i32___iterator::new(self.__value_) }

    #[inline]
    pub unsafe fn end(self) -> iota_view_i32_i32___iterator {
        iota_view_i32_i32___iterator::new(self.__bound_sentinel_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref(self, __start: i32, __bound_sentinel: i32) -> iota_view_i32_i32 {
        iota_view_i32_i32::new(__start, __bound_sentinel)
    }

    #[inline]
    pub unsafe fn call_i32_i32_ref(self, __start: i32, __bound_sentinel: i32) -> iota_view_i32_i32 {
        iota_view_i32_i32::new(__start, __bound_sentinel)
    }

    #[inline]
    pub unsafe fn call_i32_i32(self, __start: i32, __bound_sentinel: i32) -> iota_view_i32_i32 {
        iota_view_i32_i32::new(__start, __bound_sentinel)
    }
}

pub const iota: __fn = __fn { _empty: 0 };
