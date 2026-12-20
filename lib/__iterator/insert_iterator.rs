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

use crate::lib::__hash_table::{__hash_const_iterator, __hash_node_string_void_ptr};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::__tree_const_iterator_6c4e;
use crate::lib::set::set_HeapObjectHeader_ptr;
use crate::lib::string::{basic_string, string___short};
use crate::lib::unordered_set::unordered_set_string;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct insert_iterator<_Container, T = __wrap_iter<*mut basic_string<i8, char_traits_i8, string___short>>> {
    pub container: *mut _Container,
    pub iter: T,
}

pub type insert_iterator_unordered_set_string =
    insert_iterator<unordered_set_string, __hash_const_iterator<*mut __hash_node_string_void_ptr>>;

impl<_Container: Copy, T: Copy> insert_iterator<_Container, T> {
    #[inline]
    pub unsafe fn new(__x: *mut _Container, __i: T) -> Self { Self { container: __x, iter: __i } }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }
}

impl insert_iterator<set_HeapObjectHeader_ptr, __tree_const_iterator_6c4e> {
    #[inline]
    pub unsafe fn op_assign_HeapObjectHeader_ptr_ref(
        this: *mut Self,
        __value: *const *mut HeapObjectHeader,
    ) -> *mut Self {
        (*this).iter =
            set_HeapObjectHeader_ptr::insert___tree_const_iterator_6c4e((*this).container, (*this).iter, __value);
        __tree_const_iterator_6c4e::op_inc(&raw mut (*this).iter);
        this
    }
}

#[inline]
pub unsafe fn inserter<_Container: Copy, T: Copy>(__x: *mut _Container, __i: T) -> insert_iterator<_Container, T> {
    insert_iterator::<_Container, T>::new(__x, __i)
}
