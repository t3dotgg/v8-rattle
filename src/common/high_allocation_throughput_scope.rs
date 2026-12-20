// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/high-allocation-throughput-scope.h

use crate::include::v8_platform::{HighAllocationThroughputObserver, Platform};

/// *
/// Scope that notifies embedder's observer about entering sections with high
/// throughput of malloc/free operations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HighAllocationThroughputScope {
    pub observer_: *mut HighAllocationThroughputObserver,
}

impl rt::Destroy for HighAllocationThroughputScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut HighAllocationThroughputScope) { HighAllocationThroughputScope::dtor(this) }
}

impl HighAllocationThroughputScope {
    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self {
        let this = Self { observer_: Platform::GetHighAllocationThroughputObserver(platform) };
        HighAllocationThroughputObserver::LeaveSection(this.observer_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { HighAllocationThroughputObserver::EnterSection((*this).observer_); }
}
