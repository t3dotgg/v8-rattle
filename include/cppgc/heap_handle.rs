// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-handle.h

/// *
/// Opaque handle used for additional heap APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapHandle {
    pub is_incremental_marking_in_progress_: bool,
    pub is_young_generation_enabled_: bool,
}

impl HeapHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { is_incremental_marking_in_progress_: false, is_young_generation_enabled_: false }
    }

    #[inline(always)]
    pub unsafe fn is_incremental_marking_in_progress(this: *const Self) -> bool {
        (*this).is_incremental_marking_in_progress_
    }

    #[inline(always)]
    pub unsafe fn is_young_generation_enabled(this: *const Self) -> bool { (*this).is_young_generation_enabled_ }
}
