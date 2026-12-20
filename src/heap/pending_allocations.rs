// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/pending-allocations.cc, src/heap/pending-allocations.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::Dtor;
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::src::base::logging::{cmp_ne_impl_usize, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::heap::heap::Heap;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::concurrent_marking::Construct;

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
    pub heap: *mut Heap,
    pub mutex: Mutex,
    pub top: usize,
    pub limit: usize,
    pub large_object: usize,
    pub version: atomic<usize, AtomicBaseTrue<usize>>,
}

impl YoungPendingAllocations {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Mutex::destroy(&raw mut (*this).mutex); }
}

rt::forward!(YoungPendingAllocations as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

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
    pub unsafe fn contains(this: *const Self, addr: usize) -> bool {
        if (*this).top <= addr && addr < (*this).limit {
            return true;
        }
        if (*this).large_object == addr {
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
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        (*this).heap = heap;
        Mutex::construct(&raw mut (*this).mutex);
        (*this).top = NULL_ADDRESS;
        (*this).limit = NULL_ADDRESS;
        (*this).large_object = NULL_ADDRESS;
        (*this).version = atomic::from_value(1);
    }

    #[inline]
    pub unsafe fn update_snapshot_if_outdated(this: *const Self, snapshot: *mut YoungPendingAllocationsSnapshot) {
        if __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).version.base.base,
            MEMORY_ORDER_ACQUIRE,
        ) != (*snapshot).version
        {
            Self::update_snapshot(this, snapshot);
        }
    }
}

impl rt::Destroy for YoungPendingAllocations {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungPendingAllocations) { YoungPendingAllocations::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(YoungPendingAllocations as Construct<Heap>: construct(this: *mut Self, heap: *mut Heap) = Self::construct);

impl YoungPendingAllocations {
    pub unsafe fn contains_synchronized(this: *const Self, addr: usize) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        YoungPendingAllocationsSnapshot::contains(
            &YoungPendingAllocationsSnapshot {
                top: (*this).top,
                limit: (*this).limit,
                large_object: (*this).large_object,
                version: 0,
            },
            addr,
        )
    }

    pub unsafe fn update_lab(this: *mut Self, top: usize, limit: usize) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Avoid version field increment when nothing changes. This helps avoid the
        // slow path in concurrent markers but also ABA on 32-bit platforms.
        if (*this).top == top && (*this).limit == limit {
            return;
        }
        (*this).top = top;
        (*this).limit = limit;
        Self::bump_version(this);
    }

    pub unsafe fn remove_lab(this: *mut Self) { Self::update_lab(this, NULL_ADDRESS, NULL_ADDRESS); }

    pub unsafe fn update_large_object(this: *mut Self, addr: usize) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        // Avoid version field increment when nothing changes. This helps avoid the
        // slow path in concurrent markers but also ABA on 32-bit platforms.
        if (*this).large_object == addr {
            return;
        }
        (*this).large_object = addr;
        Self::bump_version(this);
    }

    pub unsafe fn remove_large_object(this: *mut Self) { Self::update_large_object(this, NULL_ADDRESS); }

    pub unsafe fn update_snapshot(this: *const Self, snapshot: *mut YoungPendingAllocationsSnapshot) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).mutex));
        (*snapshot).top = (*this).top;
        (*snapshot).limit = (*this).limit;
        (*snapshot).large_object = (*this).large_object;
        (*snapshot).version = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
            &raw const (*this).version.base.base,
            MEMORY_ORDER_ACQUIRE,
        );
    }

    pub unsafe fn reset_version(this: *mut Self) {
        // DCHECK_IMPLIES(v8_flags.concurrent_marking, heap->concurrent_marking()->is_stopped());
        rt::dcheck!((*this).top == NULL_ADDRESS);
        rt::dcheck!((*this).limit == NULL_ADDRESS);
        rt::dcheck!((*this).large_object == NULL_ADDRESS);
        __atomic_base::exchange(&raw mut (*this).version.base.base, 1, MEMORY_ORDER_ACQ_REL);
    }

    pub unsafe fn bump_version(this: *mut Self) {
        // Only concurrent markers use the version mechanism, so the version is only
        // updated during incremental marking.
        if Self::is_marking(this) {
            let _cmp = cmp_ne_impl_usize(
                __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load_usize(
                    &raw const (*this).version.base.base,
                    MEMORY_ORDER_RELAXED,
                ),
                usize::MAX,
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"version_.load(std::memory_order_relaxed) != std::numeric_limits<uintptr_t>::max()"
            );
            AtomicBaseTrue::fetch_add(&raw mut (*this).version.base, 1, MEMORY_ORDER_ACQ_REL);
        }
    }

    pub unsafe fn is_marking(this: *const Self) -> bool {
        IsolateData::is_marking(Isolate::isolate_data_mut(Heap::isolate((*this).heap)))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/pending_allocations.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
