// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/pointer-policies.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::internal::write_barrier::WriteBarrier;

impl DijkstraWriteBarrierPolicy {
    #[inline(always)]
    pub unsafe fn AssigningBarrier_1(slot: *const rt::c_void, value: *const rt::c_void) {
        if WriteBarrier::IsEnabled() {
            WriteBarrier::CombinedWriteBarrierSlow_1(slot);
        }
    }

    #[inline(always)]
    pub unsafe fn AssigningBarrier_1_RawPointer(slot: *const rt::c_void, storage: RawPointer) {
        if WriteBarrier::IsEnabled() {
            WriteBarrier::CombinedWriteBarrierSlow_1(slot);
        }
    }

    #[inline(always)]
    pub unsafe fn AssigningBarrier_0_CompressedPointer(slot: *const rt::c_void, storage: CompressedPointer) {
        if WriteBarrier::IsEnabled() {
            WriteBarrier::CombinedWriteBarrierSlow_0(slot);
        }
    }
}
