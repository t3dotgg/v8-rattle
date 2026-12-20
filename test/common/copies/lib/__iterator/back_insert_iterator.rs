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

use crate::lib::__vector::vector::vector_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator_vector_usize {
    pub container: *mut vector_usize,
}

impl back_insert_iterator_vector_usize {
    #[inline]
    pub unsafe fn new(__x: *mut vector_usize) -> Self { Self { container: __x } }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const usize) -> *mut Self {
        vector_usize::__Cr_push_back_usize_ref_dd770((*this).container, __value);
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

#[inline]
pub unsafe fn back_inserter_vector_usize(__x: *mut vector_usize) -> back_insert_iterator_vector_usize {
    back_insert_iterator_vector_usize::new(__x)
}
