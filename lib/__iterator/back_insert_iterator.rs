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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::string::basic_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator<_Container> {
    pub container: *mut _Container,
}

impl<_Container: Copy> back_insert_iterator<_Container> {
    #[inline]
    pub unsafe fn new(__x: *mut _Container) -> Self { Self { container: __x } }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

impl back_insert_iterator<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_op_assign_i8_ref_99c2d(this: *mut Self, __value: i8) -> *mut Self {
        <basic_string<i8>>::push_back((*this).container, __value);
        this
    }
}

impl<T: Copy> back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: T) -> *mut Self
    where
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_push_back_T_7444b((*this).container, __value);
        this
    }
}

#[inline]
pub unsafe fn back_inserter<_Container: Copy>(__x: *mut _Container) -> back_insert_iterator<_Container> {
    back_insert_iterator::<_Container>::new(__x)
}
