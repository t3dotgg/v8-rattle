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
// Each active thread has an ThreadIdentity that may represent the thread in
// various level interfaces.  ThreadIdentity objects are never deallocated.
// When a thread terminates, its ThreadIdentity object may be reused for a
// thread created later.
//
// From third_party/abseil-cpp/absl/base/internal/thread_identity.h
// What libv8.so has in another form than lib/absl/base/internal/thread_identity.rs, or alone.

use super::*;
use crate::lib::atomic::__cxx_atomic_base_impl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerState {
    pub bound_schedulable: AtomicPtr<*mut rt::c_void, __cxx_atomic_base_impl<*mut rt::c_void>>,
    /// Storage space for a SpinLock, which is created through a placement new to
    /// break a dependency cycle.
    pub association_lock_word: u32,
    pub scheduling_disabled_depth: atomic<i32, AtomicBaseTrue<i32>>,
    pub potentially_blocking_depth: i32,
    pub schedule_next_state: u32,
    /// When true, current thread is unlocking a mutex and actively waking a
    /// thread that was previously waiting, but that lock has yet more waiters.
    /// Used to signal to schedulers that work being woken should get an
    /// elevated priority.
    pub waking_designated_waker: bool,
}
