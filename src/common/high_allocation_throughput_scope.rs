// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/high-allocation-throughput-scope.h

use crate::include::v8_platform::{HighAllocationThroughputObserver, Platform};
use rt::{Place as _, Ptr, Text as _};

/// Scope that notifies embedder's observer about entering sections with high
/// throughput of malloc/free operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HighAllocationThroughputScope {
    pub observer: Ptr<HighAllocationThroughputObserver>,
}

#[cfg(not(feature = "libv8.so"))]
impl HighAllocationThroughputScope {
    #[inline]
    pub unsafe fn new(platform: Ptr<Platform>) -> Self {
        let this = Self { observer: platform.get_high_allocation_throughput_observer() };
        this.observer.leave_section();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.observer.enter_section(); }
}

impl rt::Destroy for HighAllocationThroughputScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HighAllocationThroughputScope) { HighAllocationThroughputScope::destroy(&*this) }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/common/high_allocation_throughput_scope.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
