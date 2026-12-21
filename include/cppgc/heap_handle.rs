// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/heap-handle.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Opaque handle used for additional heap APIs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapHandle {
    pub is_incremental_marking_in_progress: bool,
    pub is_young_generation_enabled: bool,
}

impl HeapHandle {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { is_incremental_marking_in_progress: false, is_young_generation_enabled: false }
    }

    #[inline(always)]
    pub unsafe fn is_incremental_marking_in_progress(&self) -> bool { self.is_incremental_marking_in_progress }

    #[inline(always)]
    pub unsafe fn is_young_generation_enabled(&self) -> bool { self.is_young_generation_enabled }
}
