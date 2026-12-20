// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/identity.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __identity {
    pub _empty: u8,
}

impl __identity {
    #[inline]
    pub unsafe fn call<T: Copy>(self, __t: T) -> T { __t }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct identity {
    pub _empty: u8,
}

impl identity {
    #[inline]
    pub unsafe fn call<_Tp: Copy>(self, __t: _Tp) -> _Tp { __t }
}
