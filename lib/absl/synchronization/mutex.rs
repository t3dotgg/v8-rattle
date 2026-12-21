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

use crate::imports::{construct_with_duration, lock, unlock, wait_common};
use crate::lib::absl::synchronization::internal::kernel_timeout::KernelTimeout;
use crate::lib::absl::time::time::Duration;
use crate::lib::atomic::{__atomic_base, atomic};
use rt::{Place as _, Ptr, Text as _};

// -----------------------------------------------------------------------------
// Mutex
// -----------------------------------------------------------------------------
//
// A `Mutex` is a non-reentrant (aka non-recursive) Mutually Exclusive lock
// on some resource, typically a variable or data structure with associated
// invariants. Proper usage of mutexes prevents concurrent access by different
// threads to the same resource.
//
// A `Mutex` has two basic operations: `Mutex::lock()` and `Mutex::unlock()`.
// The `lock()` operation *acquires* a `Mutex` (in a state known as an
// *exclusive* -- or *write* -- lock), and the `unlock()` operation *releases* a
// Mutex. During the span of time between the lock() and unlock() operations,
// a mutex is said to be *held*. By design, all mutexes support exclusive/write
// locks, as this is the most common way to use a mutex.
//
// Mutex operations are only allowed under certain conditions; otherwise an
// operation is "invalid", and disallowed by the API. The conditions concern
// both the current state of the mutex and the identity of the threads that
// are performing the operations.
//
// The `Mutex` state machine for basic lock/unlock operations is quite simple:
//
// |                | lock()                 | unlock() |
// |----------------+------------------------+----------|
// | Free           | Exclusive              | invalid  |
// | Exclusive      | blocks, then exclusive | Free     |
//
// The full conditions are as follows.
//
// * Calls to `unlock()` require that the mutex be held, and must be made in the
//   same thread that performed the corresponding `lock()` operation which
//   acquired the mutex; otherwise the call is invalid.
//
// * The mutex being non-reentrant (or non-recursive) means that a call to
//   `lock()` or `try_lock()` must not be made in a thread that already holds
//   the mutex; such a call is invalid.
//
// * In other words, the state of being "held" has both a temporal component
//   (from `lock()` until `unlock()`) as well as a thread identity component:
//   the mutex is held *by a particular thread*.
//
// An "invalid" operation has undefined behavior. The `Mutex` implementation
// is allowed to do anything on an invalid call, including, but not limited to,
// crashing with a useful error message, silently succeeding, or corrupting
// data structures. In debug mode, the implementation may crash with a useful
// error message.
//
// `Mutex` is not guaranteed to be "fair" in prioritizing waiting threads; it
// is, however, approximately fair over long periods, and starvation-free for
// threads at the same priority.
//
// The lock/unlock primitives are now annotated with lock annotations
// defined in (base/thread_annotations.h). When writing multi-threaded code,
// you should use lock annotations whenever possible to document your lock
// synchronization policy. Besides acting as documentation, these annotations
// also help compilers or static analysis tools to identify and warn about
// issues that could potentially result in race conditions and deadlocks.
//
// For more information about the lock annotations, please see
// [Thread Safety
// Analysis](http://clang.llvm.org/docs/ThreadSafetyAnalysis.html) in the Clang
// documentation.
//
// See also `MutexLock`, below, for scoped `Mutex` acquisition.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex {
    /// The Mutex state.
    pub mu: atomic<isize, __atomic_base<isize>>,
}

// -----------------------------------------------------------------------------
// Mutex RAII Wrappers
// -----------------------------------------------------------------------------

/// MutexLock
///
/// `MutexLock` is a helper class, which acquires and releases a `Mutex` via
/// RAII.
///
/// Example:
///
/// Class Foo {
///  public:
///   Foo::bar* Baz() {
///     MutexLock lock(mu);
///     ...
///     return bar;
///   }
///
/// private:
///   Mutex mu;
/// };
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLock {
    pub mu: Ptr<Mutex>,
}

impl MutexLock {
    // Constructors

    /// Calls `mu.lock()` and returns when that call returns. That is, `mu` is
    /// guaranteed to be locked when this object is constructed.
    #[inline]
    pub unsafe fn construct(&self, mu: Ptr<Mutex>) {
        self.m().mu = mu;
        lock(self.mu.raw());
    }

    #[inline]
    pub unsafe fn destroy(&self) { unlock(self.mu.raw()); }
}

impl rt::Destroy for MutexLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexLock) { MutexLock::destroy(&*this) }
}

/// -----------------------------------------------------------------------------
/// CondVar
/// -----------------------------------------------------------------------------
///
/// A condition variable, reflecting state evaluated separately outside of the
/// `Mutex` object, which can be signaled to wake callers.
/// This class is not normally needed; use `Mutex` member functions such as
/// `Mutex::Await()` and intrinsic `Condition` abstractions. In rare cases
/// with many threads and many conditions, `CondVar` may be faster.
///
/// The implementation may deliver signals to any condition variable at
/// any time, even when no call to `signal()` or `signal_all()` is made; as a
/// result, upon being awoken, you must check the logical condition you have
/// been waiting upon.
///
/// Examples:
///
/// Usage for a thread waiting for some condition C protected by mutex mu:
///       mu.Lock();
///       while (!C) { cv->wait(&mu); }        // releases and reacquires mu
///       //  C holds; process data
///       mu.unlock();
///
/// Usage to wake T is:
///       mu.Lock();
///       // process data, possibly establishing C
///       if (C) { cv->signal(); }
///       mu.unlock();
///
/// If C may be useful to more than one waiter, use `signal_all()` instead of
/// `signal()`.
///
/// With this implementation it is efficient to use `signal()/SignalAll()` inside
/// the locked region; this usage can make reasoning about your program easier.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CondVar {
    /// Condition variable state.
    pub cv: atomic<isize, __atomic_base<isize>>,
}

impl CondVar {
    /// CondVar::wait()
    ///
    /// Atomically releases a `Mutex` and blocks on this condition variable.
    /// Waits until awakened by a call to `signal()` or `signal_all()` (or a
    /// spurious wakeup), then reacquires the `Mutex` and returns.
    ///
    /// Requires and ensures that the current thread holds the `Mutex`.
    #[inline]
    pub unsafe fn wait(&self, mu: Ptr<Mutex>) {
        wait_common(self.p().raw(), mu.raw(), rt::same_bytes(KernelTimeout::never()));
    }

    /// CondVar::wait_with_timeout()
    ///
    /// Atomically releases a `Mutex` and blocks on this condition variable.
    /// Waits until awakened by a call to `signal()` or `signal_all()` (or a
    /// spurious wakeup), or until the timeout has expired, then reacquires
    /// the `Mutex` and returns.
    ///
    /// Returns true if the timeout has expired without this `CondVar`
    /// being signalled in any manner. If both the timeout has expired
    /// and this `CondVar` has been signalled, the implementation is free
    /// to return `true` or `false`.
    ///
    /// Requires and ensures that the current thread holds the `Mutex`.
    #[inline]
    pub unsafe fn wait_with_timeout(&self, mu: Ptr<Mutex>, timeout: Duration) -> bool {
        wait_common(
            self.p().raw(),
            mu.raw(),
            rt::same_bytes::<KernelTimeout, usize>({
                rt::local!(v, KernelTimeout);
                construct_with_duration(v.raw(), timeout);
                *v
            }),
        )
    }
}

impl Mutex {
    /// Creates a `Mutex` that is not held by anyone. This constructor is
    /// typically used for Mutexes allocated on the heap or the stack.
    ///
    /// To create `Mutex` instances with static storage duration
    /// (e.g. a namespace-scoped or global variable), see
    /// `Mutex::Mutex(absl::kConstInit)` below instead.
    #[inline]
    pub unsafe fn new() -> Self { Self { mu: atomic::from_value(0) } }
}

impl CondVar {
    /// A `CondVar` allocated on the heap or on the stack can use the this
    /// constructor.
    #[inline]
    pub unsafe fn new() -> Self { Self { cv: atomic::from_value(0) } }
}

// When in debug mode, and when the feature has been enabled globally, the
// implementation will keep track of lock ordering and complain (or optionally
// crash) if a cycle is detected in the acquired-before graph.

/// Possible modes of operation for the deadlock detector in debug mode.
pub type OnDeadlockCycle = i32;
pub mod on_deadlock_cycle {
    /// Neither report on nor attempt to track cycles in lock ordering
    pub const IGNORE: i32 = 0;
    /// Report lock cycles to stderr when detected
    pub const REPORT: i32 = 1;
    /// Report lock cycles to stderr when detected, then abort
    pub const ABORT: i32 = 2;
}
