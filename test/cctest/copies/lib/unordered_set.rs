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

use crate::lib::unordered_set::{UnorderedSetIsize, UnorderedSetU32};
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for UnorderedSetIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetIsize) { UnorderedSetIsize::destroy(&*this) }
}

impl rt::Destroy for UnorderedSetU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetU32) { UnorderedSetU32::destroy(&*this) }
}
