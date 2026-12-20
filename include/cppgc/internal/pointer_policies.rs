// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/pointer-policies.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::v8_source_location::SourceLocation;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DijkstraWriteBarrierPolicy {
    pub _empty: u8,
}

pub trait AssigningBarrier_2: Sized {
    unsafe fn assigning_barrier(slot: *const rt::c_void, value: *const rt::c_void);
}

#[cfg(feature = "tests")]
impl AssigningBarrier_2 for DijkstraWriteBarrierPolicy {
    #[inline(always)]
    unsafe fn assigning_barrier(slot: *const rt::c_void, value: *const rt::c_void) {
        DijkstraWriteBarrierPolicy::assigning_barrier_compressed(slot, value)
    }
}

pub trait AssigningBarrier<T>: Sized {
    unsafe fn assigning_barrier(slot: *const rt::c_void, storage: T);
}

#[cfg(feature = "unittests")]
impl AssigningBarrier<RawPointer> for DijkstraWriteBarrierPolicy {
    #[inline(always)]
    unsafe fn assigning_barrier(slot: *const rt::c_void, storage: RawPointer) {
        DijkstraWriteBarrierPolicy::assigning_barrier_raw_pointer(slot, storage)
    }
}

#[cfg(feature = "unittests")]
impl AssigningBarrier<CompressedPointer> for DijkstraWriteBarrierPolicy {
    #[inline(always)]
    unsafe fn assigning_barrier(slot: *const rt::c_void, storage: CompressedPointer) {
        DijkstraWriteBarrierPolicy::assigning_barrier_compressed_pointer(slot, storage)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierPolicy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameThreadEnabledCheckingPolicyBase {
    pub heap: *const HeapBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisabledCheckingPolicy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeepLocationPolicy {
    pub location: SourceLocation,
}

impl KeepLocationPolicy {
    #[inline]
    pub unsafe fn location(self) -> SourceLocation { self.location }

    #[inline]
    pub unsafe fn new() -> Self { Self { location: SourceLocation::new() } }

    #[inline]
    pub unsafe fn with_location(location: SourceLocation) -> Self { Self { location } }

    /// When used in a CrossThreadPersistent the object could already be poisoned
    /// (e.g. when stored on a remote heap). In that case we would get an ASAN
    /// error when the local heap invokes this method before the remote heap runs
    /// the destructor.
    #[inline]
    pub unsafe fn location_from_gc(self) -> SourceLocation { self.location }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongPersistentPolicy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakPersistentPolicy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongCrossThreadPersistentPolicy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCrossThreadPersistentPolicy {
    pub _empty: u8,
}
