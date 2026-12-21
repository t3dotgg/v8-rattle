// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-chunk-layout.h

use crate::src::base::build_config::REGULAR_PAGE_SIZE;
use crate::src::base::macros::round_up_usize;
use crate::src::common::globals::{
    AllocationSpace, CODE_ALIGNMENT, DOUBLE_SIZE, MAX_REGULAR_HEAP_OBJECT_SIZE, is_any_code_space,
};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::objects::instruction_stream::InstructionStream;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemoryChunkLayout {
    pub _empty: u8,
}

impl MemoryChunkLayout {
    /// Code pages have padding on the first page for code alignment, so the
    /// ObjectStartOffset will not be page aligned.
    #[inline]
    pub unsafe fn object_start_offset_in_code_page() -> isize {
        // The instruction stream data (so after the header) should be aligned to
        // CODE_ALIGNMENT.
        round_up_usize(size_of::<MemoryChunk>() + InstructionStream::HEADER_SIZE as usize, CODE_ALIGNMENT)
            .wrapping_sub(InstructionStream::HEADER_SIZE as usize) as isize
    }

    #[inline]
    pub unsafe fn allocatable_memory_in_code_page() -> usize {
        (REGULAR_PAGE_SIZE as isize).wrapping_sub(Self::object_start_offset_in_code_page()) as usize
    }

    #[inline]
    pub unsafe fn object_start_offset_in_data_page() -> usize {
        round_up_usize(size_of::<MemoryChunk>(), DOUBLE_SIZE as isize)
    }

    #[inline]
    pub unsafe fn allocatable_memory_in_data_page() -> usize {
        let allocatable_memory_in_data_page: usize = 0x3fff0;
        const {
            assert!(
                MAX_REGULAR_HEAP_OBJECT_SIZE as usize
                    <= REGULAR_PAGE_SIZE as usize
                        - ((size_of::<MemoryChunk>() + (DOUBLE_SIZE as usize).wrapping_sub(1))
                            & -(DOUBLE_SIZE as isize) as usize)
            )
        };
        allocatable_memory_in_data_page
    }

    #[inline]
    pub unsafe fn object_start_offset_in_memory_chunk(space: AllocationSpace) -> usize {
        if is_any_code_space(space) {
            return Self::object_start_offset_in_code_page() as usize;
        }
        // Read-only pages use the same layout as regular pages.
        Self::object_start_offset_in_data_page()
    }

    #[inline]
    pub unsafe fn allocatable_memory_in_memory_chunk(space: AllocationSpace) -> usize {
        rt::dcheck!(!matches!(space, AllocationSpace::CODE_LO_SPACE));
        if matches!(space, AllocationSpace::CODE_SPACE) {
            return Self::allocatable_memory_in_code_page();
        }
        // Read-only pages use the same layout as regular pages.
        Self::allocatable_memory_in_data_page()
    }

    #[inline]
    pub unsafe fn max_regular_code_object_size() -> i32 {
        let max_regular_code_object_size: i32 = 131048;
        max_regular_code_object_size
    }
}
