// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/pointer-policies.h

use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::internal::write_barrier::WriteBarrier;
use rt::{Place as _, Ptr, Text as _};

impl DijkstraWriteBarrierPolicy {
    #[inline(always)]
    pub unsafe fn assigning_barrier_compressed(slot: Ptr<rt::c_void>, value: Ptr<rt::c_void>) {
        if WriteBarrier::is_enabled() {
            WriteBarrier::combined_write_barrier_slow_compressed(slot);
        }
    }
}
