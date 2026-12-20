// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/high-allocation-throughput-scope.h
// What libv8.so has in another form than src/common/high_allocation_throughput_scope.rs, or alone.

use super::*;
use crate::include::v8_platform::{HighAllocationThroughputObserverVtable, PlatformVtable};

impl HighAllocationThroughputScope {
    #[inline]
    pub unsafe fn new(platform: *mut Platform) -> Self {
        let this = Self {
            observer: ((**(platform as *const *const PlatformVtable)).get_high_allocation_throughput_observer)(
                platform,
            ),
        };
        ((**(this.observer as *const *const HighAllocationThroughputObserverVtable)).leave_section)(this.observer);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ((**((*this).observer as *const *const HighAllocationThroughputObserverVtable)).enter_section)(
            (*this).observer,
        );
    }
}
