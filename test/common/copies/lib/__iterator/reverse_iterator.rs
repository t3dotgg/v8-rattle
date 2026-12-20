// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::test_::common::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Environment_ptr_ptr, __wrap_iter_TestInfo_ptr_ptr, __wrap_iter_TestSuite_ptr_ptr,
    op_eq___wrap_iter_Environment_ptr_ptr_ref, op_eq___wrap_iter_TestInfo_ptr_ptr_ref,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Environment, TestInfo, TestSuite};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_const_i8_ptr {
    pub current: __wrap_iter_const_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_Environment_ptr_ptr {
    pub current: __wrap_iter_Environment_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_TestInfo_ptr_ptr {
    pub current: __wrap_iter_TestInfo_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_TestSuite_ptr_ptr {
    pub current: __wrap_iter_TestSuite_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_TestInfo_ptr_ptr {
    pub current: *mut *mut TestInfo,
}

impl reverse_iterator___wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_const_i8_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_Environment_ptr_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_TestInfo_ptr_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_TestSuite_ptr_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TestInfo) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_Environment_ptr_ptr { self.current }
}

impl reverse_iterator___wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_TestInfo_ptr_ptr { self.current }
}

impl reverse_iterator_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut *mut TestInfo { self.current }
}

impl reverse_iterator___wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const i8 {
        let mut tmp = self.current;
        (*__wrap_iter_const_i8_ptr::op_dec(&raw mut tmp)).__Cr_op_deref_const_ec9da()
    }
}

impl reverse_iterator___wrap_iter_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Environment {
        let mut tmp = self.current;
        (*__wrap_iter_Environment_ptr_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut TestInfo {
        let mut tmp = self.current;
        (*__wrap_iter_TestInfo_ptr_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut TestSuite {
        let mut tmp = self.current;
        (*__wrap_iter_TestSuite_ptr_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut TestInfo {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator___wrap_iter_Environment_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_Environment_ptr_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_TestInfo_ptr_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_TestInfo_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

#[inline]
pub unsafe fn op_eq_f2a0(
    __x: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
    __y: reverse_iterator___wrap_iter_TestInfo_ptr_ptr,
) -> bool {
    op_eq___wrap_iter_TestInfo_ptr_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_efcd(
    __x: reverse_iterator___wrap_iter_Environment_ptr_ptr,
    __y: reverse_iterator___wrap_iter_Environment_ptr_ptr,
) -> bool {
    !op_eq___wrap_iter_Environment_ptr_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_TestInfo_ptr_ptr_cd0f(
    __x: reverse_iterator_TestInfo_ptr_ptr,
    __y: reverse_iterator_TestInfo_ptr_ptr,
) -> bool {
    __x.base() != __y.base()
}
