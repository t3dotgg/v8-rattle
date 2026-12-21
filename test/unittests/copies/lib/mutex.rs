//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/unique_lock.h

use crate::test_::common::copies::lib::mutex::unique_lock;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for unique_lock {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_lock) { unique_lock::destroy(&*this) }
}
