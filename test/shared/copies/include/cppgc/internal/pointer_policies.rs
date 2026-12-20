// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/pointer-policies.h

use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::internal::write_barrier::WriteBarrier;

impl DijkstraWriteBarrierPolicy {
    #[inline(always)]
    pub unsafe fn AssigningBarrier_0(slot: *const rt::c_void, value: *const rt::c_void) {
        if WriteBarrier::IsEnabled() {
            WriteBarrier::CombinedWriteBarrierSlow_0(slot);
        }
    }
}
