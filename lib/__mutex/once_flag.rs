//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/once_flag.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct once_flag {
    pub __state_: usize,
}

impl once_flag {
    #[inline]
    pub unsafe fn new() -> Self { Self { __state_: Self::_Unset } }

    pub const _Unset: usize = 0;

    pub const _Complete: usize = !0;
}
