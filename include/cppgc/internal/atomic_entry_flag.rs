// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/atomic-entry-flag.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;

/// A flag which provides a fast check whether a scope may be entered on the
/// current thread, without needing to access thread-local storage or mutex.  Can
/// have false positives (i.e., spuriously report that it might be entered), so
/// it is expected that this will be used in tandem with a precise check that the
/// scope is in fact entered on that thread.
///
/// Example:
///   g_frobnicating_flag.MightBeEntered() &&
///   ThreadLocalFrobnicator().IsFrobnicating()
///
/// Relaxed atomic operations are sufficient, since:
/// - all accesses remain atomic
/// - each thread must observe its own operations in order
/// - no thread ever exits the flag more times than it enters (if used correctly)
/// And so if a thread observes zero, it must be because it has observed an equal
/// number of exits as entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicEntryFlag {
    pub entries_: atomic_i32,
}

impl AtomicEntryFlag {
    #[inline]
    pub unsafe fn Enter(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<i32>::fetch_add(&raw mut (*this).entries_.base, 1, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn Exit(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<i32>::fetch_sub(&raw mut (*this).entries_.base, 1, memory_order_relaxed);
    }

    /// Returns false only if the current thread is not between a call to Enter
    /// and a call to Exit. Returns true if this thread or another thread may
    /// currently be in the scope guarded by this flag.
    #[inline]
    pub unsafe fn MightBeEntered(this: *const Self) -> bool {
        <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).entries_.base.base,
            memory_order_relaxed,
        ) != 0
    }
}
