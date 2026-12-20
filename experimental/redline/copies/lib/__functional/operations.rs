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

use crate::experimental::redline::corpus::corpus::RarityState_Entry;
use crate::lib::__functional::operations::{__Cr_less_755af, equal_to_string_view};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

impl equal_to_string_view {
    #[inline]
    pub unsafe fn call_string_view_ref(
        self,
        __x: basic_string_view<i8, char_traits_i8>,
        __y: basic_string_view<i8, char_traits_i8>,
    ) -> bool {
        op_eq_i8_char_traits_i8_1(__x, __y)
    }
}

impl __Cr_less_755af<RarityState_Entry> {
    #[inline]
    pub unsafe fn call_Entry_ref(self, __x: RarityState_Entry, __y: RarityState_Entry) -> bool { __x.op_lt(__y) }
}
