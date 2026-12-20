//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/char_traits.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __char_traits_base_u32_u32_4294967295 {
    pub _empty: u8,
}

impl __char_traits_base_u32_u32_4294967295 {
    #[inline]
    pub unsafe fn eq(__lhs: u32, __rhs: u32) -> bool { __lhs == __rhs }
}
