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
use crate::src::d8::d8::Worker;
use rt::{Place as _, Ptr, Text as _};

impl SetWorker {
    #[inline]
    pub unsafe fn erase_value_worker(&self, __k: Ptr<shared_ptr<Worker>>) -> usize {
        self.__tree.__erase_unique_2::<shared_ptr<Worker>>(__k)
    }
}
