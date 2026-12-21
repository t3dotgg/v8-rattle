// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/pointer-policies.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::{AssigningBarrier, AssigningBarrierWithValue};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DijkstraWriteBarrierPolicy {
    pub _empty: u8,
}

#[cfg(feature = "tests")]
rt::forward!(DijkstraWriteBarrierPolicy as AssigningBarrierWithValue: assigning_barrier(slot: Ptr<rt::c_void>, value: Ptr<rt::c_void>) = Self::assigning_barrier_compressed);
#[cfg(feature = "unittests")]
rt::forward!(DijkstraWriteBarrierPolicy as AssigningBarrier<RawPointer>: assigning_barrier(slot: Ptr<rt::c_void>, storage: RawPointer) = Self::assigning_barrier_raw_pointer);
#[cfg(feature = "unittests")]
rt::forward!(DijkstraWriteBarrierPolicy as AssigningBarrier<CompressedPointer>: assigning_barrier(slot: Ptr<rt::c_void>, storage: CompressedPointer) = Self::assigning_barrier_compressed_pointer);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierPolicy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameThreadEnabledCheckingPolicyBase {
    pub heap: Ptr<HeapBase>,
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
    #[cfg_attr(sanitizer, sanitize(address = "off"))]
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
