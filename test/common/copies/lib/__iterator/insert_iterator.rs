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
use crate::lib::__iterator::insert_iterator::{insert_iterator, insert_iterator_vector_string};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::unordered_set::unordered_set_string;

impl insert_iterator<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr> {
    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_f2372(this: *mut Self, __value: *mut string) -> *mut Self {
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
    pub unsafe fn __Cr_op_assign_string_ref_3f12e(this: *mut Self, __value: *mut string) -> *mut Self {
        (*this).iter = vector_string::__Cr_insert___wrap_iter_const_string_ptr_string_ref_39802(
            (*this).container,
            __wrap_iter::<*const string>::new_T_56((*this).iter),
            __value,
        );
        __wrap_iter::<*mut string>::__Cr_op_inc_0be8d(&raw mut (*this).iter);
        this
    }
}
