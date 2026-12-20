// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/scoped-modification.h

use crate::test_::unittests::copies::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducer_ec23_PeelingStatus;

// Set `*ptr` to `new_value` while the scope is active, reset to the previous
// value upon destruction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedModification_PeelingStatus {
    pub ptr_: *mut LoopPeelingReducer_ec23_PeelingStatus,
    pub old_value_: LoopPeelingReducer_ec23_PeelingStatus,
}

impl rt::Destroy for ScopedModification_PeelingStatus {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedModification_PeelingStatus) { ScopedModification_PeelingStatus::dtor(this) }
}

impl ScopedModification_PeelingStatus {
    #[inline]
    pub unsafe fn new(
        ptr: *mut LoopPeelingReducer_ec23_PeelingStatus,
        new_value: LoopPeelingReducer_ec23_PeelingStatus,
    ) -> Self {
        let this = Self { ptr_: ptr, old_value_: *ptr };
        *ptr = new_value;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).ptr_ = (*this).old_value_; }
}
