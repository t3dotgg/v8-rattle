// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base-page-inl.h, src/heap/base-page.cc, src/heap/base-page.h
// What libv8.so has in another form than src/heap/base_page.rs, or alone.

use super::*;

/// Base class for all pages of any size or type on the heap.
///
/// For the purpose of the V8 sandbox the a page always resides in trusted
/// memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePage {
    /// If the chunk needs to remember its memory reservation, it is stored here.
    pub reservation: VirtualMemory,
    /// Byte allocated on the page, which includes all objects on the page and the
    /// linear allocation area.
    pub allocated_bytes: usize,
    /// Freed memory that was not added to the free list.
    pub wasted_memory: usize,
    /// Assuming the initial allocation on a page is sequential, count highest
    /// number of bytes ever allocated on the page.
    pub high_water_mark: atomic<isize, AtomicBaseTrue<isize>>,
    /// Overall size of the chunk, including the header and guards.
    pub size: usize,
    pub area_end: usize,
    // The most accessed fields start at heap and end at
    // MutablePage::slot_set. See MutablePage::MutablePage() for details.
    /// The heap this chunk belongs to. May be null for read-only chunks.
    pub heap: *mut Heap,
    /// Start and end of allocatable memory on this chunk.
    pub area_start: usize,
    /// The space owning this memory chunk.
    pub owner: AtomicPtr<*mut BaseSpace, __cxx_atomic_base_impl<*mut BaseSpace>>,
    pub flags: u32,
}

impl BasePage {
    #[inline]
    pub unsafe fn set_owner(this: *mut Self, space: *mut BaseSpace) {
        AtomicPtr::<*mut BaseSpace, __cxx_atomic_base_impl<*mut BaseSpace>>::assign(&raw mut (*this).owner, space);
    }
}

impl BasePage {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        space: *mut BaseSpace,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: *mut VirtualMemory,
        executability: Executability,
    ) {
        VirtualMemory::construct_move(&raw mut (*this).reservation, reservation);
        (*this).allocated_bytes = area_end.wrapping_sub(area_start);
        (*this).wasted_memory = 0;
        (*this).high_water_mark = atomic::<isize, AtomicBaseTrue<isize>>::from_d(
            area_start.wrapping_sub(MemoryChunk::address(MemoryChunk::from_address(area_start))) as isize,
        );
        (*this).size = chunk_size;
        (*this).area_end = area_end;
        (*this).heap = heap;
        (*this).area_start = area_start;
        (*this).owner = AtomicPtr::<*mut BaseSpace, __cxx_atomic_base_impl<*mut BaseSpace>>::from_d(space);
        (*this).flags = 0;
        (*this).flags = <BitField<bool, 4, 1>>::update::<{ <BitField<bool, 4, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_4 }, 0>(
            (*this).flags,
            matches!(executability, Executability::EXECUTABLE),
        );
        // Executable chunks are also trusted as they contain machine code and live
        // outside the sandbox (when it is enabled). While mostly symbolic, this is
        // needed for two reasons:
        // 1. We have the invariant that IsTrustedObject(obj) implies
        //    IsTrustedSpaceObject(obj), where IsTrustedSpaceObject checks the
        //   MemoryChunk::IS_TRUSTED flag on the host chunk. As InstructionStream
        //   objects are trusted, their host chunks must also be marked as such.
        // 2. References between trusted objects must use the TRUSTED_TO_TRUSTED
        //    remembered set. However, that will only be used if both the host
        //    and the value chunk are marked as IS_TRUSTED.
        (*this).flags =
            <BitField<bool, 12, 1>>::update::<{ <BitField<bool, 12, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_12 }, 0>(
                (*this).flags,
                is_any_trusted_space(BaseSpace::identity(Self::owner(this)))
                    || matches!(executability, Executability::EXECUTABLE),
            );
        // "Trusted" chunks should never be located inside the sandbox as they
        // couldn't be trusted in that case.
        (*this).flags = <BitField<bool, 13, 1>>::update::<
            { <BitField<bool, 13, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_13 },
            0,
        >((*this).flags, is_any_writable_shared_space(BaseSpace::identity(Self::owner(this))));
    }
}
