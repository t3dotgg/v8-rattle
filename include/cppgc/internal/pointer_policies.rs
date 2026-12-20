// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/pointer-policies.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DijkstraWriteBarrierPolicy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NoWriteBarrierPolicy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SameThreadEnabledCheckingPolicyBase {
    pub heap_: *const HeapBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DisabledCheckingPolicy {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct KeepLocationPolicy {
    pub location_: SourceLocation,
}

impl KeepLocationPolicy {
    #[inline]
    pub unsafe fn Location(self) -> SourceLocation { self.location_ }

    #[inline]
    pub unsafe fn new() -> Self { Self { location_: SourceLocation::new() } }

    #[inline]
    pub unsafe fn new_SourceLocation(location: SourceLocation) -> Self { Self { location_: location } }

    /// When used in a CrossThreadPersistent the object could already be poisoned
    /// (e.g. when stored on a remote heap). In that case we would get an ASAN
    /// error when the local heap invokes this method before the remote heap runs
    /// the destructor.
    #[inline]
    pub unsafe fn LocationFromGC(self) -> SourceLocation { self.location_ }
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
