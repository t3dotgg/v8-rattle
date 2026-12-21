// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/partition_alloc/src/partition_alloc/spinning_mutex.h

use crate::lib::atomic::{__atomic_base, atomic};
use rt::{Place as _, Ptr, Text as _};

/// The behavior of this class depends on platform support:
/// 1. When platform supports is available:
///
/// Simple spinning lock. It will spin in user space a set number of times before
/// going into the kernel to sleep.
///
/// This is intended to give "the best of both worlds" between a SpinLock and
/// base::Lock:
/// - SpinLock: Inlined fast path, no external function calls, just
///   compare-and-swap. Short waits do not go into the kernel. Good behavior in
///   low contention cases.
/// - base::Lock: Good behavior in case of contention.
///
/// We don't rely on base::Lock which we could make spin (by calling try() in a
/// loop), as performance is below a custom spinlock as seen on high-level
/// benchmarks. Instead this implements a simple non-recursive mutex on top of:
/// - Linux   : futex()
/// - Windows : SRWLock
/// - MacOS   : os_unfair_lock
/// - POSIX   : pthread_mutex_trylock()
///
/// The main difference between this and a libc implementation is that it only
/// supports the simplest path: private (to a process), non-recursive mutexes
/// with no priority inheritance, no timed waits.
///
/// As an interesting side-effect to be used in the allocator, this code does not
/// make any allocations, locks are small with a constexpr constructor and no
/// destructor.
///
/// 2. Otherwise: This is a simple SpinLock, in the sense that it does not have
///    any awareness of other threads' behavior.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpinningMutex {
    pub state: atomic<i32, __atomic_base<i32>>,
}
