//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__condition_variable/condition_variable.h

use crate::imports::wait_with_lk;
use crate::lib::condition_variable::condition_variable;
use crate::test_::common::copies::lib::mutex::unique_lock;

impl condition_variable {
    #[inline]
    pub unsafe fn wait(this: *mut Self, __lk: *mut unique_lock, __pred: impl Fn() -> bool + Copy) {
        while !__pred() {
            wait_with_lk(this, __lk);
        }
    }
}
