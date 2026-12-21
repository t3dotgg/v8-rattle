// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/pending-allocations.cc, src/heap/pending-allocations.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::src::base::logging::check_ne;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::heap::heap::Heap;
use rt::{Place as _, Ptr, Text as _};

/// YoungPendingAllocations tracks potentially uninitialized memory regions in
/// the young generation. This is the current active LAB and a single large
/// object for the main thread.
///
/// Concurrent marking threads query this data via versioned
/// snapshots to check if a young object's allocation is currently in progress
/// without requiring lock acquisition on every access.
///
/// Background compiler threads also query this data (via
/// Heap::is_pending_allocation) to check for pending allocations, but query it
/// directly (synchronizing via mutex) without using the version mechanism.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPendingAllocations {
    pub heap: Ptr<Heap>,
    pub mutex: Mutex,
    pub top: usize,
    pub limit: usize,
    pub large_object: usize,
    pub version: atomic<usize, __atomic_base<usize>>,
}

impl YoungPendingAllocations {
    #[inline]
    pub unsafe fn destroy(&self) { self.mutex.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPendingAllocationsSnapshot {
    pub top: usize,
    pub limit: usize,
    pub large_object: usize,
    pub version: usize,
}

impl YoungPendingAllocationsSnapshot {
    #[inline]
    pub unsafe fn contains(&self, addr: usize) -> bool {
        if self.top <= addr && addr < self.limit {
            return true;
        }
        if self.large_object == addr {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { top: NULL_ADDRESS, limit: NULL_ADDRESS, large_object: NULL_ADDRESS, version: 0 }
    }
}

impl YoungPendingAllocations {
    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        self.m().heap = heap;
        self.mutex.construct();
        self.m().top = NULL_ADDRESS;
        self.m().limit = NULL_ADDRESS;
        self.m().large_object = NULL_ADDRESS;
        self.m().version = atomic::<usize, __atomic_base<usize>>::from_value(1);
    }

    #[inline]
    pub unsafe fn update_snapshot_if_outdated(&self, snapshot: Ptr<YoungPendingAllocationsSnapshot>) {
        if self.version.load(MEMORY_ORDER_ACQUIRE) != snapshot.version {
            self.update_snapshot(snapshot);
        }
    }
}

impl rt::Destroy for YoungPendingAllocations {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungPendingAllocations) { YoungPendingAllocations::destroy(&*this) }
}

impl YoungPendingAllocations {
    pub unsafe fn contains_synchronized(&self, addr: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        YoungPendingAllocationsSnapshot {
            top: self.top,
            limit: self.limit,
            large_object: self.large_object,
            version: 0,
        }
        .contains(addr)
    }

    pub unsafe fn update_lab(&self, top: usize, limit: usize) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Avoid version field increment when nothing changes. This helps avoid the
        // slow path in concurrent markers but also ABA on 32-bit platforms.
        if self.top == top && self.limit == limit {
            return;
        }
        self.m().top = top;
        self.m().limit = limit;
        self.bump_version();
    }

    pub unsafe fn remove_lab(&self) { self.update_lab(NULL_ADDRESS, NULL_ADDRESS); }

    pub unsafe fn update_large_object(&self, addr: usize) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        // Avoid version field increment when nothing changes. This helps avoid the
        // slow path in concurrent markers but also ABA on 32-bit platforms.
        if self.large_object == addr {
            return;
        }
        self.m().large_object = addr;
        self.bump_version();
    }

    pub unsafe fn remove_large_object(&self) { self.update_large_object(NULL_ADDRESS); }

    pub unsafe fn update_snapshot(&self, snapshot: Ptr<YoungPendingAllocationsSnapshot>) {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        snapshot.m().top = self.top;
        snapshot.m().limit = self.limit;
        snapshot.m().large_object = self.large_object;
        snapshot.m().version = self.version.load(MEMORY_ORDER_ACQUIRE);
    }

    pub unsafe fn reset_version(&self) {
        // DCHECK_IMPLIES(v8_flags.concurrent_marking, heap->concurrent_marking()->is_stopped());
        rt::dcheck!(self.top == NULL_ADDRESS);
        rt::dcheck!(self.limit == NULL_ADDRESS);
        rt::dcheck!(self.large_object == NULL_ADDRESS);
        self.version.exchange(1, MEMORY_ORDER_ACQ_REL);
    }

    pub unsafe fn bump_version(&self) {
        // Only concurrent markers use the version mechanism, so the version is only
        // updated during incremental marking.
        if self.is_marking() {
            check_ne!(
                self.version.load(MEMORY_ORDER_RELAXED),
                usize::MAX,
                c"version_.load(std::memory_order_relaxed) != std::numeric_limits<uintptr_t>::max()"
            );
            self.version.fetch_add(1, MEMORY_ORDER_ACQ_REL);
        }
    }

    pub unsafe fn is_marking(&self) -> bool { self.heap.isolate().isolate_data_mut().is_marking() }
}
