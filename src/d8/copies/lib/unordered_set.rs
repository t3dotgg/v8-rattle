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

use crate::lib::unordered_set::UnorderedSetWorker;
use rt::{Place as _, Ptr, Text as _};

impl UnorderedSetWorker {
    #[inline]
    pub unsafe fn swap(&self, __u: Ptr<Self>) { self.__table.swap(__u.__table.p()); }
}

impl rt::Destroy for UnorderedSetWorker {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedSetWorker) { UnorderedSetWorker::destroy_2(&*this) }
}
