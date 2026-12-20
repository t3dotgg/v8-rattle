//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/integral_constant.h

use crate::lib::__type_traits::integral_constant::{false_type, true_type};

impl false_type {
    #[inline]
    pub unsafe fn __Cr_to_bool_const_7d5b0(self) -> bool { false }
}

impl true_type {
    #[inline]
    pub unsafe fn __Cr_to_bool_const_fffb3(self) -> bool { true }
}
