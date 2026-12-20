//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/unique_lock.h

use crate::lib::__mutex::unique_lock::unique_lock_mutex;

impl rt::Destroy for unique_lock_mutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut unique_lock_mutex) { unique_lock_mutex::dtor(this) }
}
