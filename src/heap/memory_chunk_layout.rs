// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-chunk-layout.h

use crate::src::base::build_config::kRegularPageSize;
use crate::src::base::macros::RoundUp_usize;
use crate::src::common::globals::{AllocationSpace, CODE_SPACE, IsAnyCodeSpace, kCodeAlignment, kDoubleSize};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::instruction_stream::InstructionStream;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkLayout {
    pub _empty: u8,
}

impl MemoryChunkLayout {
    // Code pages have padding on the first page for code alignment, so the
    // ObjectStartOffset will not be page aligned.
    #[inline]
    pub unsafe fn ObjectStartOffsetInCodePage() -> isize {
        // The instruction stream data (so after the header) should be aligned to
        // kCodeAlignment.
        RoundUp_usize(size_of::<MemoryChunk>() + InstructionStream::kHeaderSize as usize, kCodeAlignment)
            .wrapping_sub(InstructionStream::kHeaderSize as usize) as isize
    }

    #[inline]
    pub unsafe fn AllocatableMemoryInCodePage() -> usize {
        (kRegularPageSize as isize).wrapping_sub(Self::ObjectStartOffsetInCodePage()) as usize
    }

    #[inline]
    pub unsafe fn ObjectStartOffsetInDataPage() -> usize {
        RoundUp_usize(size_of::<MemoryChunk>(), kDoubleSize as isize)
    }

    #[inline]
    pub unsafe fn AllocatableMemoryInDataPage() -> usize {
        let kAllocatableMemoryInDataPage: usize = 0x3fff0;
        kAllocatableMemoryInDataPage
    }

    #[inline]
    pub unsafe fn ObjectStartOffsetInMemoryChunk(space: AllocationSpace) -> usize {
        if IsAnyCodeSpace(space) {
            return Self::ObjectStartOffsetInCodePage() as usize;
        }
        // Read-only pages use the same layout as regular pages.
        Self::ObjectStartOffsetInDataPage()
    }

    #[inline]
    pub unsafe fn AllocatableMemoryInMemoryChunk(space: AllocationSpace) -> usize {
        if space as i32 == CODE_SPACE as i32 {
            return Self::AllocatableMemoryInCodePage();
        }
        // Read-only pages use the same layout as regular pages.
        Self::AllocatableMemoryInDataPage()
    }

    #[inline]
    pub unsafe fn MaxRegularCodeObjectSize() -> i32 {
        let kMaxRegularCodeObjectSize: i32 = 131048;
        kMaxRegularCodeObjectSize
    }
}
