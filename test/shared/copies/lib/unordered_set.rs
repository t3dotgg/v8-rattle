// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::lib::unordered_set::unordered_set_u32;

impl rt::Destroy for unordered_set_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_u32) { unordered_set_u32::__Cr_dtor_eee2f(this) }
}
