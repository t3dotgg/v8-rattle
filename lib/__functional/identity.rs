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
    pub unsafe fn __Cr_call_i8_ref_i8_ref_const_29_465be(self, __t: *const i8) -> *const i8 { __t }

    #[inline]
    pub unsafe fn __Cr_call_i8_ref_i8_ref_const_29_18904(self, __t: *const i8) -> *const i8 { __t }

    #[inline]
    pub unsafe fn __Cr_call_i32_ref_i32_ref_const_29_d2084(self, __t: *const i32) -> *const i32 { __t }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct identity {
    pub _empty: u8,
}
