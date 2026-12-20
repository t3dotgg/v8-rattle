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

use crate::lib::__functional::operations::__Cr_equal_to_ba65a;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::{basic_string, op_eq_i8_char_traits_i8_allocator_i8_string_ref};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

impl __Cr_equal_to_ba65a {
    #[inline]
    pub unsafe fn call_string_ref_string_ref(self, __t: *const basic_string<i8>, __u: *const basic_string<i8>) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__t, __u)
    }

    #[inline]
    pub unsafe fn call_string_view_ref_string_ref(
        self,
        __t: basic_string_view<i8, char_traits_i8>,
        __u: *const basic_string<i8>,
    ) -> bool {
        op_eq_i8_char_traits_i8_1(__t, <basic_string<i8>>::to_string_view(__u))
    }
}
