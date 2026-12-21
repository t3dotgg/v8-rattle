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

use crate::lib::atomic::{AtomicBool, AtomicPerThreadSynchState, AtomicPtr, AtomicWaitState, __atomic_base, atomic};
use crate::opaque::{SynchLocksHeld, SynchWaitParams};
use rt::{Place as _, Ptr, Text as _};

/// Used by the implementation of absl::Mutex and absl::CondVar.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerThreadSynch {
    /// Circular waiter queue; initialized to 0.
    pub next: Ptr<PerThreadSynch>,
    /// If non-zero, all entries in Mutex queue
    /// up to and including "skip" have same
    /// condition as this, and will be woken later
    pub skip: Ptr<PerThreadSynch>,
    /// if false while on mutex queue, a mutex unlocker
    /// is using this PerThreadSynch as a terminator.  Its
    /// skip field must not be filled in because the loop
    /// might then skip over the terminator.
    pub may_skip: bool,
    /// This thread is to be woken from a Mutex.
    pub wake: bool,
    /// If "x" is on a waiter list for a mutex, "x->cond_waiter" is true iff the
    /// waiter is waiting on the mutex as part of a CV Wait or Mutex Await.
    ///
    /// The value of "x->cond_waiter" is meaningless if "x" is not on a
    /// Mutex waiter list.
    pub cond_waiter: bool,
    /// Valid at head of Mutex waiter queue;
    /// true if UnlockSlow could be searching
    /// for a waiter to wake.  Used for an optimization
    /// in enqueue().  true is always a valid value.
    /// Can be reset to false when the unlocker or any
    /// writer releases the lock, or a reader fully
    /// releases the lock.  It may not be set to false
    /// by a reader that decrements the count to
    /// non-zero. protected by mutex spinlock
    pub maybe_unlocking: bool,
    /// If true, try to proceed even in the face
    /// of broken invariants.  This is used within
    /// fatal signal handlers to improve the
    /// chances of debug logging information being
    /// output successfully.
    pub suppress_fatal_errors: bool,
    /// Priority of thread (updated every so often).
    pub priority: i32,
    pub state: AtomicPerThreadSynchState,
    /// The wait parameters of the current wait.  waitp is null if the
    /// thread is not waiting. Transitions from null to non-null must
    /// occur before the enqueue commit point (state = kQueued in
    /// enqueue() and CondVarEnqueue()). Transitions from non-null to
    /// null must occur after the wait is finished (state = kAvailable in
    /// Mutex::Block() and CondVar::wait_common()). This field may be
    /// changed only by the thread that describes this PerThreadSynch.  A
    /// special case is Fer(), which calls enqueue() on another thread,
    /// but with an identical SynchWaitParams pointer, thus leaving the
    /// pointer unchanged.
    pub waitp: Ptr<SynchWaitParams>,
    /// Number of readers in mutex.
    pub readers: isize,
    /// When priority will next be read (cycles).
    pub next_priority_read_cycles: isize,
    /// Locks held; used during deadlock detection.
    /// Allocated in Synch_GetAllLocks() and freed in ReclaimThreadIdentity().
    pub all_locks: Ptr<SynchLocksHeld>,
}

/// State values:
///   kAvailable: This PerThreadSynch is available.
///   kQueued: This PerThreadSynch is unavailable, it's currently queued on a
///            Mutex or CondVar waistlist.
///
/// Transitions from kQueued to kAvailable require a release
/// barrier. This is needed as a waiter may use "state" to
/// independently observe that it's no longer queued.
///
/// Transitions from kAvailable to kQueued require no barrier, they
/// are externally ordered by the Mutex.
pub type PerThreadSynchState = u32;
impl PerThreadSynch {
    pub const AVAILABLE: PerThreadSynchState = 0;
    pub const QUEUED: PerThreadSynchState = 1;
}

/// The instances of this class are allocated in NewThreadIdentity() with an
/// alignment of PerThreadSynch::kAlignment and never destroyed. Initialization
/// should happen in OneTimeInitThreadIdentity().
///
/// Instances may be reused by new threads - fields should be reset in
/// ResetThreadIdentityBetweenReuse().
///
/// NOTE: The layout of fields in this structure is critical, please do not
///       add, remove, or modify the field placements without fully auditing the
///       layout.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadIdentity {
    /// Must be the first member.  The Mutex implementation requires that
    /// the PerThreadSynch object associated with each thread is
    /// PerThreadSynch::kAlignment aligned.  We provide this alignment on
    /// ThreadIdentity itself.
    pub per_thread_synch: PerThreadSynch,
    /// Private: Reserved for use in Gloop
    pub scheduler_state: SchedulerState,
    pub wait_state: AtomicWaitState,
    pub padding: [i8; 64 - ThreadIdentity::TO_BE_PADDED_SIZE],
    /// Private: Reserved for absl::synchronization_internal::Waiter.
    pub waiter_state: WaiterState,
    /// Used by PerThreadSem::{Get,Set}ThreadBlockedCounter().
    pub blocked_count_ptr: Ptr<atomic<i32, __atomic_base<i32>>>,
    /// The following variables are mostly read/written just by the
    /// thread itself.  The only exception is that these are read by
    /// a ticker thread as a hint.
    /// Tick counter, incremented once per second.
    pub ticker: atomic<i32, __atomic_base<i32>>,
    /// Ticker value when thread started waiting.
    pub wait_start: atomic<i32, __atomic_base<i32>>,
    /// Has thread become idle yet?
    pub is_idle: AtomicBool,
    /// For tracking depth of __cxa_guard_acquire.  This used to recognize heap
    /// allocations for function static objects.
    pub static_initialization_depth: i32,
    pub next: Ptr<ThreadIdentity>,
}
const _: () = assert!(64 >= ThreadIdentity::TO_BE_PADDED_SIZE);

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SchedulerState {
    pub bound_schedulable: AtomicPtr<Ptr<rt::c_void>>,
    /// Storage space for a SpinLock, which is created through a placement new to
    /// break a dependency cycle.
    pub association_lock_word: u32,
    pub scheduling_disabled_depth: atomic<i32, __atomic_base<i32>>,
    pub potentially_blocking_depth: i32,
    pub schedule_next_state: u32,
    /// When true, current thread is unlocking a mutex and actively waking a
    /// thread that was previously waiting, but that lock has yet more waiters.
    /// Used to signal to schedulers that work being woken should get an
    /// elevated priority.
    pub waking_designated_waker: bool,
}

/// For worker threads that may not be doing any interesting user work, this
/// tracks the current state of the worker. This is used to handle those
/// threads differently e.g. when printing stacktraces.
///
/// It should only be written to by the thread itself.
///
/// Note that this is different from the mutex idle bit - threads running user
/// work can be waiting but still be active.
///
/// Note: not all parts of the code-base may maintain this field correctly and
/// therefore this field should only be used to improve debugging/monitoring.
///
/// Put it here to reuse some of the padding space.
pub type WaitState = u8;
pub mod wait_state {
    pub const ACTIVE: u8 = 0;
    pub const WAITING_FOR_WORK: u8 = 1;
}

/// Private: Reserved for absl::synchronization_internal::Waiter.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct WaiterState {
    pub data: [i8; 256],
}

impl ThreadIdentity {
    /// Add a padding such that scheduler_state is on a different cache line than
    /// waiter state.  We use padding here, so that the size of the structure does
    /// not substantially grow due to the added padding.
    pub const TO_BE_PADDED_SIZE: usize = size_of::<SchedulerState>() + size_of::<AtomicWaitState>();
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../embed/lib/absl/base/internal/thread_identity.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
