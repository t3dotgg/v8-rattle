// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::lib::__iterator::ostreambuf_iterator::ostreambuf_iterator_i8;
use crate::lib::string::string;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_i8_ptr_i8_ptr {
    pub __in_: *const i8,
    pub __out_: *mut i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_i8_ptr_fb73 {
    pub __in_: *const i8,
    pub __out_: ostreambuf_iterator_i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_string_ptr_string_ptr {
    pub __in_: *const string,
    pub __out_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_string_ptr_ptr_string_ptr_ptr {
    pub __in_: *mut *mut string,
    pub __out_: *mut *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_string_ptr_string_ptr {
    pub __in_: *mut string,
    pub __out_: *mut string,
}
