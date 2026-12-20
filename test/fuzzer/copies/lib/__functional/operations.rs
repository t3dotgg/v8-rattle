// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/operations.h

use crate::lib::__functional::operations::not_equal_to;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};

impl not_equal_to {
    #[inline]
    pub unsafe fn call_i32_ref_i32_ref(self, __t: i32, __u: i32) -> bool { __t != __u }

    #[inline]
    pub unsafe fn call_string_ref_string_ref(self, __t: *const basic_string<i8>, __u: *const basic_string<i8>) -> bool {
        !op_eq_i8_char_traits_i8_allocator_i8_string_ref(__t, __u)
    }
}
