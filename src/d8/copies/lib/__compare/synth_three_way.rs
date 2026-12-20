//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/synth_three_way.h

use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__compare::synth_three_way::Lambda;
use crate::lib::string::{basic_string, op_cmp_i8_char_traits_i8_allocator_i8_string_ref};

impl Lambda {
    #[inline]
    pub unsafe fn call_string_string(
        this: *const Self,
        __t: *const basic_string<i8>,
        __u: *const basic_string<i8>,
    ) -> strong_ordering {
        op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__t, __u)
    }
}
