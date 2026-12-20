// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/insert_iterator.h

use crate::src::copies::lib::__tree::__tree_const_iterator_6c4e;
use crate::src::copies::lib::set::set_HeapObjectHeader_ptr;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct insert_iterator_set_HeapObjectHeader_ptr {
    pub container: *mut set_HeapObjectHeader_ptr,
    pub iter: __tree_const_iterator_6c4e,
}

impl insert_iterator_set_HeapObjectHeader_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut set_HeapObjectHeader_ptr, __i: __tree_const_iterator_6c4e) -> Self {
        Self { container: __x, iter: __i }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *const *mut HeapObjectHeader) -> *mut Self {
        (*this).iter =
            set_HeapObjectHeader_ptr::insert___tree_const_iterator_6c4e((*this).container, (*this).iter, __value);
        __tree_const_iterator_6c4e::op_inc(&raw mut (*this).iter);
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

#[inline]
pub unsafe fn inserter_set_HeapObjectHeader_ptr(
    __x: *mut set_HeapObjectHeader_ptr,
    __i: __tree_const_iterator_6c4e,
) -> insert_iterator_set_HeapObjectHeader_ptr {
    insert_iterator_set_HeapObjectHeader_ptr::new(__x, __i)
}
