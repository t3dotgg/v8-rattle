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

use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result___wrap_iter_const_i8_ptr_i8_ptr {
    pub __in_: __wrap_iter_const_i8_ptr,
    pub __out_: *mut i8,
}
