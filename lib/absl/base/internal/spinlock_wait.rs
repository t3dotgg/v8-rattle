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

use crate::imports::absl_internal_spin_lock_wake;
use crate::lib::atomic::{__atomic_base, atomic};
use rt::{Place as _, Ptr, Text as _};

/// spin_lock_wait() waits until it can perform one of several transitions from
/// "from" to "to".  It returns when it performs a transition where done==true.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpinLockWaitTransition {
    pub from: u32,
    pub to: u32,
    pub done: bool,
}

/// If possible, wake some thread that has called SpinLockDelay(w, ...). If `all`
/// is true, wake all such threads. On some systems, this may be a no-op; on
/// those systems, threads calling SpinLockDelay() will always wake eventually
/// even if spin_lock_wake() is never called.
#[inline]
pub unsafe fn spin_lock_wake(w: Ptr<atomic<u32, __atomic_base<u32>>>, all: bool) {
    absl_internal_spin_lock_wake(w.raw(), all);
}
