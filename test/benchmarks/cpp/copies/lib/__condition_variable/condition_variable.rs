//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__condition_variable/condition_variable.h

use crate::imports::wait_unique_lock_mutex_ref;
use crate::lib::__condition_variable::condition_variable::condition_variable;
use crate::lib::__mutex::unique_lock::unique_lock_mutex;
use crate::third_party::google_benchmark_chrome::src::src::mutex::Barrier_createBarrier_Lambda;

impl condition_variable {
    #[inline]
    pub unsafe fn wait_Lambda(this: *mut Self, __lk: *mut unique_lock_mutex, __pred: Barrier_createBarrier_Lambda) {
        while !Barrier_createBarrier_Lambda::call(&raw const __pred) {
            wait_unique_lock_mutex_ref(this, __lk);
        }
    }
}
