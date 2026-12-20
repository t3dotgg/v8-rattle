// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find.h

use crate::include::v8_local_handle::Local_Context;
use crate::include::v8_persistent_handle::{Global_Context, PersistentBase_Context};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::copies::lib::__algorithm::unwrap_iter::{__rewrap_iter_a1d4, __unwrap_iter_bcc3};
use crate::test_::common::copies::lib::__algorithm::find_if::{__find_if_0b99, __find_if_const_string_ptr_d895};
use crate::test_::common::copies::lib::__algorithm::unwrap_iter::{__rewrap_iter_4cd7, __unwrap_iter_8ce5};
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_Global_Context_ptr;

// generic implementation
#[inline]
pub unsafe fn __find_generic_const_string_ptr_6678(
    __first: *const string,
    __last: *const string,
    __value: *const string,
    __proj: *mut __identity,
) -> *const string {
    __find_if_const_string_ptr_d895(
        __first,
        __last,
        &mut __find_generic_const_string_ptr_6678_Lambda { __value },
        __proj,
    )
}

#[inline]
pub unsafe fn __find_generic_2fd1(
    __first: *mut Global_Context,
    __last: *mut Global_Context,
    __value: *const Local_Context,
    __proj: *mut __identity,
) -> *mut Global_Context {
    __find_if_0b99(__first, __last, &mut __find_generic_2fd1_Lambda { __value }, __proj)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_2fd1_Lambda {
    pub __value: *const Local_Context,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __find_generic_const_string_ptr_6678_Lambda {
    pub __value: *const string,
}

impl __find_generic_const_string_ptr_6678_Lambda {
    #[inline]
    pub unsafe fn call_string_ref(this: *const Self, __val: *const string) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__val, (*this).__value)
    }
}

impl __find_generic_2fd1_Lambda {
    #[inline]
    pub unsafe fn call_Global_Context_ref(this: *const Self, __val: *mut Global_Context) -> bool {
        PersistentBase_Context::op_eq_Context(__val as *const PersistentBase_Context, (*this).__value)
    }
}

#[inline]
pub unsafe fn __find_const_string_ptr_30fa(
    __first: *const string,
    __last: *const string,
    __value: *const string,
    __proj: *mut __identity,
) -> *const string {
    __find_generic_const_string_ptr_6678(__first, __last, __value, __proj)
}

#[inline]
pub unsafe fn __find_0557(
    __first: *mut Global_Context,
    __last: *mut Global_Context,
    __value: *const Local_Context,
    __proj: *mut __identity,
) -> *mut Global_Context {
    __find_generic_2fd1(__first, __last, __value, __proj)
}

// public API
#[inline]
pub unsafe fn find_583e(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
    __value: *const string,
) -> __wrap_iter_const_string_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_a1d4(
        __first,
        __find_const_string_ptr_30fa(__unwrap_iter_bcc3(__first), __unwrap_iter_bcc3(__last), __value, &raw mut proj),
    )
}

#[inline]
pub unsafe fn find_6101(
    __first: __wrap_iter_Global_Context_ptr,
    __last: __wrap_iter_Global_Context_ptr,
    __value: *const Local_Context,
) -> __wrap_iter_Global_Context_ptr {
    let mut proj = rt::room!(__identity);
    __rewrap_iter_4cd7(
        __first,
        __find_0557(__unwrap_iter_8ce5(__first), __unwrap_iter_8ce5(__last), __value, &raw mut proj),
    )
}
