//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/char_traits.h

use crate::lib::__string::char_traits::__char_traits_base;

impl __char_traits_base<u32, u32> {
    #[inline]
    pub unsafe fn eq_u32(__lhs: u32, __rhs: u32) -> bool { __lhs == __rhs }
}
