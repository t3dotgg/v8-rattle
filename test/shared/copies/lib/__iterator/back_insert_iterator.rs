// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/back_insert_iterator.h

use crate::lib::__format::buffer::__output_buffer_i8;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator___output_buffer_i8 {
    pub container: *mut __output_buffer_i8,
}

impl back_insert_iterator___output_buffer_i8 {
    #[inline]
    pub unsafe fn new(__x: *mut __output_buffer_i8) -> Self { Self { container: __x } }

    #[inline]
    pub unsafe fn __Cr_op_assign_i8_ref_af69e(this: *mut Self, __value: i8) -> *mut Self {
        __output_buffer_i8::push_back((*this).container, __value);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_i8_ref_4f3fa(this: *mut Self, __value: i8) -> *mut Self {
        __output_buffer_i8::push_back((*this).container, __value);
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self { *this }

    #[inline]
    pub unsafe fn __get_container(self) -> *mut __output_buffer_i8 { self.container }
}
