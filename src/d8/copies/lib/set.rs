// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/set

use crate::lib::memory::shared_ptr;
use crate::lib::set::SetWorker;
use crate::lib::tree::TreeWorker;
use crate::src::d8::d8::Worker;

impl SetWorker {
    #[inline]
    pub unsafe fn erase_k_worker(this: *mut Self, __k: *const shared_ptr<Worker>) -> usize {
        TreeWorker::__erase_unique_3::<shared_ptr<Worker>>(&raw mut (*this).__tree, __k)
    }
}
