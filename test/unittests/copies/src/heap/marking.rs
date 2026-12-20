// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/marking-inl.h

use crate::src::base::atomicops::SeqCst_MemoryFence;
use crate::src::common::globals::access_mode;
use crate::src::heap::marking::MarkingBitmap;

impl MarkingBitmap {
    #[inline]
    pub unsafe fn Clear_0(this: *mut Self) {
        Self::ClearCellRangeRelaxed_0(this, 0, Self::kCellsCount as u32);
        // This fence prevents re-ordering of publishing stores with the mark-bit
        // setting stores.
        SeqCst_MemoryFence();
    }

    /// Sets all bits in the range [start_index, end_index). If the access is
    /// atomic, the cells at the boundary of the range are updated with atomic
    /// compare and swap operation. The inner cells are updated with relaxed write.
    #[inline]
    pub unsafe fn SetRange_1(this: *mut Self, start_index: u32, mut end_index: u32) {
        if start_index >= end_index {
            return;
        }
        end_index = end_index.wrapping_sub(1);
        let start_cell_index = Self::IndexToCell(start_index);
        let start_index_mask = Self::IndexInCellMask(start_index);
        let end_cell_index = Self::IndexToCell(end_index);
        let end_index_mask = Self::IndexInCellMask(end_index);
        if start_cell_index != end_cell_index {
            // Firstly, fill all bits from the start address to the end of the first
            // cell with 1s.
            Self::SetBitsInCell_1(this, start_cell_index, !start_index_mask.wrapping_sub(1));
            // Then fill all in between cells with 1s.
            Self::SetCellRangeRelaxed_1(this, start_cell_index.wrapping_add(1), end_cell_index);
            // Finally, fill all bits until the end address in the last cell with 1s.
            Self::SetBitsInCell_1(this, end_cell_index, end_index_mask | end_index_mask.wrapping_sub(1));
        } else {
            Self::SetBitsInCell_1(
                this,
                start_cell_index,
                end_index_mask | end_index_mask.wrapping_sub(start_index_mask),
            );
        }
        if 1 == access_mode::ATOMIC {
            // This fence prevents re-ordering of publishing stores with the mark-bit
            // setting stores.
            SeqCst_MemoryFence();
        }
    }
}
