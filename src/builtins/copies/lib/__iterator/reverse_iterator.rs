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

use crate::src::builtins::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_pair_const_i8_ptr_i32_ptr, op_eq};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::copies::lib::__utility::pair::pair_const_i8_ptr_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_const_Register_ptr {
    pub current: *const Register,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_const_XMMRegister_ptr {
    pub current: *const XMMRegister,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_b256 {
    pub current: __wrap_iter_const_pair_const_i8_ptr_i32_ptr,
}

impl reverse_iterator_const_Register_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Register) -> Self { Self { current: __x } }
}

impl reverse_iterator_const_XMMRegister_ptr {
    #[inline]
    pub unsafe fn new(__x: *const XMMRegister) -> Self { Self { current: __x } }
}

impl reverse_iterator_b256 {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_const_pair_const_i8_ptr_i32_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_const_Register_ptr {
    #[inline]
    pub unsafe fn base(self) -> *const Register { self.current }
}

impl reverse_iterator_const_XMMRegister_ptr {
    #[inline]
    pub unsafe fn base(self) -> *const XMMRegister { self.current }
}

impl reverse_iterator_b256 {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_const_pair_const_i8_ptr_i32_ptr { self.current }
}

impl reverse_iterator_const_Register_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Register {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_const_XMMRegister_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const XMMRegister {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_b256 {
    #[inline]
    pub unsafe fn op_deref(self) -> *const pair_const_i8_ptr_i32 {
        let mut tmp = self.current;
        (*__wrap_iter_const_pair_const_i8_ptr_i32_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator_const_Register_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_const_XMMRegister_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_b256 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_const_pair_const_i8_ptr_i32_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

#[inline]
pub unsafe fn op_ne_15b9(__x: reverse_iterator_const_Register_ptr, __y: reverse_iterator_const_Register_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_06b1(
    __x: reverse_iterator_const_XMMRegister_ptr,
    __y: reverse_iterator_const_XMMRegister_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_842f(__x: reverse_iterator_b256, __y: reverse_iterator_b256) -> bool {
    !op_eq(__x.base(), __y.base())
}
