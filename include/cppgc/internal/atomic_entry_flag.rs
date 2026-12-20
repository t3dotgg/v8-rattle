// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/atomic-entry-flag.h

use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};

/// A flag which provides a fast check whether a scope may be entered on the
/// current thread, without needing to access thread-local storage or mutex.  Can
/// have false positives (i.e., spuriously report that it might be entered), so
/// it is expected that this will be used in tandem with a precise check that the
/// scope is in fact entered on that thread.
///
/// Example:
///   g_frobnicating_flag.might_be_entered() &&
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
    pub entries: atomic<i32, AtomicBaseTrue<i32>>,
}

impl AtomicEntryFlag {
    #[inline]
    pub unsafe fn enter(this: *mut Self) {
        AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).entries.base, 1, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn exit(this: *mut Self) {
        AtomicBaseTrue::<i32>::fetch_sub(&raw mut (*this).entries.base, 1, MEMORY_ORDER_RELAXED);
    }

    /// Returns false only if the current thread is not between a call to Enter
    /// and a call to Exit. Returns true if this thread or another thread may
    /// currently be in the scope guarded by this flag.
    #[inline]
    pub unsafe fn might_be_entered(this: *const Self) -> bool {
        __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
            &raw const (*this).entries.base.base,
            MEMORY_ORDER_RELAXED,
        ) != 0
    }
}
