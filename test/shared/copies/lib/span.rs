// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::include::v8_local_handle::Local_String_;
use crate::lib::span::span_i8;
use crate::src::copies::lib::span::span_const_Local_String_;
use crate::test_::shared::copies::lib::array::array_i8_512;

impl span_const_Local_String_ {
    #[inline]
    pub unsafe fn new() -> Self { Self { __data_: std::ptr::null::<Local_String_>(), __size_: 0 } }
}

impl span_i8 {
    #[inline]
    pub unsafe fn new_i8_512(__arr: *mut array_i8_512) -> Self {
        Self { __data_: array_i8_512::data(__arr), __size_: 512 }
    }
}
