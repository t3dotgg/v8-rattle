// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/base/internal/spinlock_wait.h

use crate::imports::AbslInternalSpinLockWake;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7};

// SpinLockWait() waits until it can perform one of several transitions from
// "from" to "to".  It returns when it performs a transition where done==true.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpinLockWaitTransition {
    pub from: u32,
    pub to: u32,
    pub done: bool,
}

#[inline]
pub unsafe fn SpinLockWake(w: *mut __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>, all: bool) {
    AbslInternalSpinLockWake(w, all);
}
