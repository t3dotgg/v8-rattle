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

use crate::lib::__hash_table::__hash_const_iterator___hash_node_string_void_ptr_ptr;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::unordered_set::unordered_set_string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct insert_iterator_unordered_set_string {
    pub container: *mut unordered_set_string,
    pub iter: __hash_const_iterator___hash_node_string_void_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct insert_iterator_vector_string {
    pub container: *mut vector_string,
    pub iter: __wrap_iter_string_ptr,
}

impl insert_iterator_unordered_set_string {
    #[inline]
    pub unsafe fn new(
        __x: *mut unordered_set_string,
        __i: __hash_const_iterator___hash_node_string_void_ptr_ptr,
    ) -> Self {
        Self { container: __x, iter: __i }
    }
}

impl insert_iterator_vector_string {
    #[inline]
    pub unsafe fn new(__x: *mut vector_string, __i: __wrap_iter_string_ptr) -> Self {
        Self { container: __x, iter: __i }
    }
}

impl insert_iterator_unordered_set_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut string) -> *mut Self {
        (*this).iter = unordered_set_string::insert___hash_const_iterator___hash_node_string_void_ptr_ptr(
            (*this).container,
            (*this).iter,
            __value,
        );
        __hash_const_iterator___hash_node_string_void_ptr_ptr::op_inc(&raw mut (*this).iter);
        this
    }
}

impl insert_iterator_vector_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __value: *mut string) -> *mut Self {
        (*this).iter = vector_string::__Cr_insert___wrap_iter_const_string_ptr_string_ref_39802(
            (*this).container,
            __wrap_iter_const_string_ptr::__Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_54648((*this).iter),
            __value,
        );
        __wrap_iter_string_ptr::__Cr_op_inc_949d8(&raw mut (*this).iter);
        this
    }
}

impl insert_iterator_unordered_set_string {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl insert_iterator_vector_string {
    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

#[inline]
pub unsafe fn inserter_unordered_set_string(
    __x: *mut unordered_set_string,
    __i: __hash_const_iterator___hash_node_string_void_ptr_ptr,
) -> insert_iterator_unordered_set_string {
    insert_iterator_unordered_set_string::new(__x, __i)
}

#[inline]
pub unsafe fn inserter_vector_string(
    __x: *mut vector_string,
    __i: __wrap_iter_string_ptr,
) -> insert_iterator_vector_string {
    insert_iterator_vector_string::new(__x, __i)
}
