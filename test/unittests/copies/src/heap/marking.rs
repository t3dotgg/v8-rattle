// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-inl.h

use crate::src::base::atomicops::seq_cst_memory_fence;
use crate::src::heap::marking::MarkingBitmap;
use rt::{Place as _, Ptr, Text as _};

impl MarkingBitmap {
    #[inline]
    pub unsafe fn clear_atomic(&self) {
        self.clear_cell_range_relaxed(0, Self::CELLS_COUNT as u32);
        // This fence prevents re-ordering of publishing stores with the mark-bit
        // setting stores.
        seq_cst_memory_fence();
    }
}
