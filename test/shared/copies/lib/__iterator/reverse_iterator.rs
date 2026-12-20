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

use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_i8_ptr_ref;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::test_::shared::copies::lib::__iterator::wrap_iter::{__wrap_iter_vector_i32_ptr, op_eq};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_i8_ptr {
    pub current: __wrap_iter_i8_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_vector_i32_ptr {
    pub current: __wrap_iter_vector_i32_ptr,
}

impl reverse_iterator___wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_i8_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_vector_i32_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_vector_i32_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_i8_ptr { self.current }
}

impl reverse_iterator___wrap_iter_vector_i32_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_vector_i32_ptr { self.current }
}

impl reverse_iterator___wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut i8 {
        let mut tmp = self.current;
        (*__wrap_iter_i8_ptr::op_dec(&raw mut tmp)).__Cr_op_deref_const_31ed8()
    }
}

impl reverse_iterator___wrap_iter_vector_i32_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut vector_i32 {
        let mut tmp = self.current;
        (*__wrap_iter_vector_i32_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_i8_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_vector_i32_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_vector_i32_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { Self::new(self.current.__Cr_op_add_isize_const_25494(__n)) }
}

#[inline]
pub unsafe fn op_eq_2d6a(__x: reverse_iterator___wrap_iter_i8_ptr, __y: reverse_iterator___wrap_iter_i8_ptr) -> bool {
    op_eq___wrap_iter_i8_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_3ef9(
    __x: reverse_iterator___wrap_iter_vector_i32_ptr,
    __y: reverse_iterator___wrap_iter_vector_i32_ptr,
) -> bool {
    !op_eq(__x.base(), __y.base())
}
