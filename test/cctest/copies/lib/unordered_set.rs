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

use crate::lib::unordered_set::UnorderedSetIsize;

impl rt::Destroy for UnorderedSetIsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetIsize) { UnorderedSetIsize::destroy(this) }
}
