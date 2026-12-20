// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/pending-allocations.cc, src/heap/pending-allocations.h

use crate::include::v8_internal::kNullAddress;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_acquire, memory_order_relaxed};
use crate::src::base::logging::{CmpNEImpl_usize_usize, V8_Fatal};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::heap::heap::Heap;

impl YoungPendingAllocations {
    pub unsafe fn ContainsSynchronized(this: *const Self, addr: usize) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        YoungPendingAllocations_Snapshot::Contains(
            &YoungPendingAllocations_Snapshot {
                top: (*this).top_,
                limit: (*this).limit_,
                large_object: (*this).large_object_,
                version: 0,
            },
            addr,
        )
    }

    pub unsafe fn UpdateLab(this: *mut Self, top: usize, limit: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // Avoid version_ field increment when nothing changes. This helps avoid the
        // slow path in concurrent markers but also ABA on 32-bit platforms.
        if (*this).top_ == top && (*this).limit_ == limit {
            return;
        }
        (*this).top_ = top;
        (*this).limit_ = limit;
        Self::BumpVersion(this);
    }

    pub unsafe fn RemoveLab(this: *mut Self) { Self::UpdateLab(this, kNullAddress, kNullAddress); }

    pub unsafe fn UpdateLargeObject(this: *mut Self, addr: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // Avoid version_ field increment when nothing changes. This helps avoid the
        // slow path in concurrent markers but also ABA on 32-bit platforms.
        if (*this).large_object_ == addr {
            return;
        }
        (*this).large_object_ = addr;
        Self::BumpVersion(this);
    }

    pub unsafe fn RemoveLargeObject(this: *mut Self) { Self::UpdateLargeObject(this, kNullAddress); }

    pub unsafe fn UpdateSnapshot(this: *const Self, snapshot: *mut YoungPendingAllocations_Snapshot) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*(this as *mut Self)).mutex_));
        (*snapshot).top = (*this).top_;
        (*snapshot).limit = (*this).limit_;
        (*snapshot).large_object = (*this).large_object_;
        (*snapshot).version = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).version_.base.base,
            memory_order_acquire,
        );
    }

    pub unsafe fn ResetVersion(this: *mut Self) {
        __atomic_base_usize_0::exchange(&raw mut (*this).version_.base.base, 1, memory_order_acq_rel);
    }

    pub unsafe fn BumpVersion(this: *mut Self) {
        // Only concurrent markers use the version mechanism, so the version is only
        // updated during incremental marking.
        if Self::is_marking(this) {
            let _cmp = CmpNEImpl_usize_usize(
                __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                    &raw const (*this).version_.base.base,
                    memory_order_relaxed,
                ),
                usize::MAX,
            );
            rt::check!(
                _cmp,
                V8_Fatal,
                c"version_.load(std::memory_order_relaxed) != std::numeric_limits<uintptr_t>::max()"
            );
            __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(&raw mut (*this).version_.base, 1, memory_order_acq_rel);
        }
    }

    pub unsafe fn is_marking(this: *const Self) -> bool {
        IsolateData::is_marking(Isolate::isolate_data(Heap::isolate((*this).heap_)))
    }
}

/// YoungPendingAllocations tracks potentially uninitialized memory regions in
/// the young generation. This is the current active LAB and a single large
/// object for the main thread.
///
/// Concurrent marking threads query this data via versioned
/// snapshots to check if a young object's allocation is currently in progress
/// without requiring lock acquisition on every access.
///
/// Background compiler threads also query this data (via
/// Heap::IsPendingAllocation) to check for pending allocations, but query it
/// directly (synchronizing via mutex) without using the version mechanism.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPendingAllocations {
    pub heap_: *mut Heap,
    pub mutex_: Mutex,
    pub top_: usize,
    pub limit_: usize,
    pub large_object_: usize,
    pub version_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
}

impl rt::Destroy for YoungPendingAllocations {
    #[inline(always)]
    unsafe fn destroy(this: *mut YoungPendingAllocations) { YoungPendingAllocations::dtor(this) }
}

impl YoungPendingAllocations {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Mutex::dtor(&raw mut (*this).mutex_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YoungPendingAllocations_Snapshot {
    pub top: usize,
    pub limit: usize,
    pub large_object: usize,
    pub version: usize,
}

impl YoungPendingAllocations_Snapshot {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { top: kNullAddress, limit: kNullAddress, large_object: kNullAddress, version: 0 }
    }

    #[inline]
    pub unsafe fn Contains(this: *const Self, addr: usize) -> bool {
        if (*this).top <= addr && addr < (*this).limit {
            return true;
        }
        if (*this).large_object == addr {
            return true;
        }
        false
    }
}

impl YoungPendingAllocations {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        (*this).heap_ = heap;
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).top_ = kNullAddress;
        (*this).limit_ = kNullAddress;
        (*this).large_object_ = kNullAddress;
        (*this).version_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(1);
    }

    #[inline]
    pub unsafe fn UpdateSnapshotIfOutdated(this: *const Self, snapshot: *mut YoungPendingAllocations_Snapshot) {
        if __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).version_.base.base,
            memory_order_acquire,
        ) != (*snapshot).version
        {
            Self::UpdateSnapshot(this, snapshot);
        }
    }
}
