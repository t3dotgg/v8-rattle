// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/move_iterator.h

use crate::lib::__iterator::iter_move::iter_move;
use crate::lib::__iterator::move_iterator::move_iterator_string_ptr;
use crate::lib::string::string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct move_iterator_TestSuite_ptr_ptr {
    pub __current_: *mut *mut TestSuite,
}

impl move_iterator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_e7b19(__i: *mut string) -> Self { Self { __current_: __i } }
}

impl move_iterator_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn new(__i: *mut *mut TestSuite) -> Self { Self { __current_: __i } }
}

impl move_iterator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_35694(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__current_ = (*this).__current_.add(1);
        this
    }
}

impl move_iterator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_base_const_ce728(this: *const Self) -> *const *mut string { &raw const (*this).__current_ }
}

impl move_iterator_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut *mut TestSuite { &raw const (*this).__current_ }
}

impl move_iterator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_56146(this: *const Self) -> *mut string {
        iter_move.__iter_move_call_string_ptr_ref_string_ptr_ref_const_73_47c94((*this).__current_)
    }
}

impl move_iterator_TestSuite_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut *mut TestSuite {
        iter_move.call_TestSuite_ptr_ptr_ref((*this).__current_)
    }
}

#[inline]
pub unsafe fn op_sub_string_ptr_string_ptr(
    __x: *const move_iterator_string_ptr,
    __y: *const move_iterator_string_ptr,
) -> isize {
    rt::ptr_diff(
        *move_iterator_string_ptr::__Cr_base_const_ce728(__x),
        *move_iterator_string_ptr::__Cr_base_const_ce728(__y),
    )
}

#[inline]
pub unsafe fn op_sub_e1ab(
    __x: *const move_iterator_TestSuite_ptr_ptr,
    __y: *const move_iterator_TestSuite_ptr_ptr,
) -> isize {
    rt::ptr_diff(*move_iterator_TestSuite_ptr_ptr::base(__x), *move_iterator_TestSuite_ptr_ptr::base(__y))
}
