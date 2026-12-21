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
    pub unsafe fn new(platform: Ptr<Platform>) -> Self {
        let this = Self {
            observer: Ptr::new(((*platform.cast::<Ptr<PlatformVtable>>()).get_high_allocation_throughput_observer)(
                platform.raw(),
            )),
        };
        ((*this.observer.cast::<Ptr<HighAllocationThroughputObserverVtable>>()).leave_section)(this.observer.raw());
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        ((*self.observer.cast::<Ptr<HighAllocationThroughputObserverVtable>>()).enter_section)(self.observer.raw());
    }
}
