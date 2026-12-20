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
// -----------------------------------------------------------------------------
// mutex.h
// -----------------------------------------------------------------------------
//
// This header file defines a `Mutex` -- a mutually exclusive lock -- and the
// most common type of synchronization primitive for facilitating locks on
// shared resources. A mutex is used to prevent multiple threads from accessing
// and/or writing to a shared resource concurrently.
//
// Unlike a `std::mutex`, the Abseil `Mutex` provides the following additional
// features:
//   * Conditional predicates intrinsic to the `Mutex` object
//   * Shared/reader locks, in addition to standard exclusive/writer locks
//   * Deadlock detection and debug support.
//
// The following helper classes are also defined within this file:
//
//  MutexLock - An RAII wrapper to acquire and release a `Mutex` for exclusive/
//              write access within the current scope.
//
//  ReaderMutexLock
//            - An RAII wrapper to acquire and release a `Mutex` for shared/read
//              access within the current scope.
//
//  WriterMutexLock
//            - Effectively an alias for `MutexLock` above, designed for use in
//              distinguishing reader and writer locks within code.
//
// In addition to simple mutex locks, this file also defines ways to perform
// locking under certain conditions.
//
//  Condition - (Preferred) Used to wait for a particular predicate that
//              depends on state protected by the `Mutex` to become true.
//  CondVar   - A lower-level variant of `Condition` that relies on
//              application code to explicitly signal the `CondVar` when
//              a condition has been met.
//
// See below for more information on using `Condition` or `CondVar`.
//
// Mutexes and mutex behavior can be quite complicated. The information within
// this header file is limited, as a result. Please consult the Mutex guide for
// more complete information and examples.
//
// From third_party/abseil-cpp/absl/synchronization/mutex.h

use crate::imports::{WaitCommon, absl_lock, absl_unlock, ctor_Duration};
use crate::lib::__atomic::atomic::atomic_isize;
use crate::lib::third_party::abseil_cpp::absl::synchronization::internal::kernel_timeout::KernelTimeout;
use crate::lib::third_party::abseil_cpp::absl::time::time::Duration;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex {
    pub mu_: atomic_isize,
}

// MutexLock
//
// `MutexLock` is a helper class, which acquires and releases a `Mutex` via
// RAII.
//
// Example:
//
// Class Foo {
//  public:
//   Foo::Bar* Baz() {
//     MutexLock lock(mu_);
//     ...
//     return bar;
//   }
//
// private:
//   Mutex mu_;
// };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLock {
    pub mu_: *mut Mutex,
}

impl rt::Destroy for MutexLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexLock) { MutexLock::dtor(this) }
}

impl MutexLock {
    // Calls `mu.lock()` and returns when that call returns. That is, `mu` is
    // guaranteed to be locked when this object is constructed.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mu: *mut Mutex) {
        (*this).mu_ = mu;
        absl_lock((*this).mu_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { absl_unlock((*this).mu_); }
}

// -----------------------------------------------------------------------------
// CondVar
// -----------------------------------------------------------------------------
//
// A condition variable, reflecting state evaluated separately outside of the
// `Mutex` object, which can be signaled to wake callers.
// This class is not normally needed; use `Mutex` member functions such as
// `Mutex::Await()` and intrinsic `Condition` abstractions. In rare cases
// with many threads and many conditions, `CondVar` may be faster.
//
// The implementation may deliver signals to any condition variable at
// any time, even when no call to `Signal()` or `SignalAll()` is made; as a
// result, upon being awoken, you must check the logical condition you have
// been waiting upon.
//
// Examples:
//
// Usage for a thread waiting for some condition C protected by mutex mu:
//       mu.Lock();
//       while (!C) { cv->Wait(&mu); }        // releases and reacquires mu
//       //  C holds; process data
//       mu.Unlock();
//
// Usage to wake T is:
//       mu.Lock();
//       // process data, possibly establishing C
//       if (C) { cv->Signal(); }
//       mu.Unlock();
//
// If C may be useful to more than one waiter, use `SignalAll()` instead of
// `Signal()`.
//
// With this implementation it is efficient to use `Signal()/SignalAll()` inside
// the locked region; this usage can make reasoning about your program easier.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CondVar {
    pub cv_: atomic_isize,
}

impl CondVar {
    // CondVar::Wait()
    //
    // Atomically releases a `Mutex` and blocks on this condition variable.
    // Waits until awakened by a call to `Signal()` or `SignalAll()` (or a
    // spurious wakeup), then reacquires the `Mutex` and returns.
    //
    // Requires and ensures that the current thread holds the `Mutex`.
    #[inline]
    pub unsafe fn Wait(this: *mut Self, mu: *mut Mutex) {
        WaitCommon(this, mu, rt::same_bytes(KernelTimeout::Never()));
    }

    // CondVar::WaitWithTimeout()
    //
    // Atomically releases a `Mutex` and blocks on this condition variable.
    // Waits until awakened by a call to `Signal()` or `SignalAll()` (or a
    // spurious wakeup), or until the timeout has expired, then reacquires
    // the `Mutex` and returns.
    //
    // Returns true if the timeout has expired without this `CondVar`
    // being signalled in any manner. If both the timeout has expired
    // and this `CondVar` has been signalled, the implementation is free
    // to return `true` or `false`.
    //
    // Requires and ensures that the current thread holds the `Mutex`.
    #[inline]
    pub unsafe fn WaitWithTimeout(this: *mut Self, mu: *mut Mutex, timeout: Duration) -> bool {
        WaitCommon(
            this,
            mu,
            rt::same_bytes::<KernelTimeout, usize>({
                rt::local!(v_1, KernelTimeout);
                ctor_Duration(v_1, timeout);
                *v_1
            }),
        )
    }
}

impl Mutex {
    #[inline]
    pub unsafe fn new() -> Self { Self { mu_: atomic_isize::__Cr_new_T_c444d(0) } }
}

impl CondVar {
    #[inline]
    pub unsafe fn new() -> Self { Self { cv_: atomic_isize::__Cr_new_T_c444d(0) } }
}

// Possible modes of operation for the deadlock detector in debug mode.
pub type OnDeadlockCycle = i32;
pub mod on_deadlock_cycle {
    pub const kIgnore: i32 = 0;
    pub const kReport: i32 = 1;
    pub const kAbort: i32 = 2;
}
