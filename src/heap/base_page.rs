// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base-page-inl.h, src/heap/base-page.cc, src/heap/base-page.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::src::base::bit_field::{
    BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_10, BIT_FIELD_SHIFT_11, BIT_FIELD_SHIFT_12,
    BIT_FIELD_SHIFT_13, BIT_FIELD_SHIFT_14, BIT_FIELD_SHIFT_15, BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_2,
    BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BIT_FIELD_SHIFT_5, BIT_FIELD_SHIFT_6, BIT_FIELD_SHIFT_7, BIT_FIELD_SHIFT_8,
    BIT_FIELD_SHIFT_9, BitField,
};
use crate::src::common::globals::{AllocationSpace, Executability, is_any_trusted_space, is_any_writable_shared_space};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::{HashMemoryChunk, MemoryChunk};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::allocation::VirtualMemory;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::sandbox::sandbox::outside_sandbox};

#[cfg(not(feature = "libv8.so"))]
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
    pub high_water_mark: atomic<isize, __atomic_base<isize>>,
    /// Overall size of the chunk, including the header and guards.
    pub size: usize,
    pub area_end: usize,
    // The most accessed fields start at heap and end at
    // MutablePage::slot_set. See MutablePage::MutablePage() for details.
    /// The heap this chunk belongs to. May be null for read-only chunks.
    pub heap: Ptr<Heap>,
    /// Start and end of allocatable memory on this chunk.
    pub area_start: usize,
    /// The space owning this memory chunk.
    pub owner: AtomicPtr<Ptr<BaseSpace>>,
    pub flags: u32,
}

impl BasePage {
    #[inline]
    pub unsafe fn is_read_only_page(&self) -> bool {
        <BitField<bool, 15, 1>>::decode::<{ <BitField<bool, 15, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_mutable_page(&self) -> bool { !self.is_read_only_page() }

    #[inline]
    pub unsafe fn is_large_page(&self) -> bool {
        let large = self.is_large();
        rt::dcheck!(!large || self.is_mutable_page());
        large
    }

    #[inline]
    pub unsafe fn is_normal_page(&self) -> bool { self.is_mutable_page() && !self.is_large_page() }

    #[inline]
    pub unsafe fn chunk_address(&self) -> usize { self.chunk().address() }

    pub unsafe fn chunk_address_raw(p0: *const Self) -> usize { (*p0).chunk_address() }

    #[inline]
    pub unsafe fn metadata_address(&self) -> usize { self.p().raw() as usize }

    /// Returns the offset of a given address to this page.
    #[inline]
    pub unsafe fn offset(&self, a: usize) -> usize { (*self.chunk()).offset(a) }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn set_size(&self, size: usize) { self.m().size = size; }

    #[inline]
    pub unsafe fn area_start(&self) -> usize { self.area_start }

    #[inline]
    pub unsafe fn area_end(&self) -> usize { self.area_end }

    #[inline]
    pub unsafe fn set_area_end(&self, area_end: usize) { self.m().area_end = area_end; }

    #[inline]
    pub unsafe fn area_size(&self) -> usize { self.area_end().wrapping_sub(self.area_start()) }

    #[inline]
    // DCHECK_NOT_NULL(heap);
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }

    /// Gets the page's owner or null if the page has been detached from relevant
    /// spaces.
    #[inline]
    pub unsafe fn owner(&self) -> Ptr<BaseSpace> { self.owner.to_value() }

    #[inline]
    pub unsafe fn set_owner(&self, space: Ptr<BaseSpace>) { self.owner.assign(space); }

    #[inline]
    pub unsafe fn contains(&self, addr: usize) -> bool { addr >= self.area_start() && addr < self.area_end() }

    /// Checks whether |addr| can be a limit of addresses in this page. It's a
    /// limit if it's in the page, or if it's just after the last byte of the page.
    #[inline]
    pub unsafe fn contains_limit(&self, addr: usize) -> bool { addr >= self.area_start() && addr <= self.area_end() }

    #[inline]
    pub unsafe fn wasted_memory(&self) -> usize { self.wasted_memory }

    #[inline]
    pub unsafe fn add_wasted_memory(&self, waste: usize) {
        self.m().wasted_memory = self.wasted_memory.wrapping_add(waste);
    }

    #[inline]
    pub unsafe fn allocated_bytes(&self) -> usize { self.allocated_bytes }

    #[inline]
    pub unsafe fn high_water_mark(&self) -> usize {
        self.chunk_address().wrapping_add(self.high_water_mark.to_value() as usize)
    }

    #[inline]
    pub unsafe fn reserved_memory(&self) -> Ptr<VirtualMemory> { self.reservation.p() }

    #[inline]
    pub unsafe fn reset_allocation_statistics(&self) {
        self.m().allocated_bytes = self.area_size();
        self.m().wasted_memory = 0;
    }

    #[inline]
    pub unsafe fn increase_allocated_bytes(&self, bytes: usize) {
        rt::dcheck!(bytes <= self.area_size());
        self.m().allocated_bytes = self.allocated_bytes.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn decrease_allocated_bytes(&self, bytes: usize) {
        rt::dcheck!(bytes <= self.area_size());
        rt::dcheck!(self.allocated_bytes() >= bytes);
        self.m().allocated_bytes = self.allocated_bytes.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn chunk_mut(&self) -> Ptr<MemoryChunk> { MemoryChunk::from_address(self.area_start()) }

    pub unsafe fn chunk_raw(p0: *mut Self) -> *mut MemoryChunk { (*p0).chunk_mut().raw() }

    #[inline]
    pub unsafe fn chunk(&self) -> Ptr<MemoryChunk> { MemoryChunk::from_address(self.area_start()) }

    #[inline]
    pub unsafe fn is_pinned_for_testing(&self) -> bool {
        let is_pinned = <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(self.flags);
        rt::dcheck!(!is_pinned || !self.is_forced_evacuation_candidate_for_testing());
        is_pinned
    }

    #[inline]
    pub unsafe fn set_is_pinned_for_testing(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 0, 1>>::update::<{ <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_is_unregistered(&self) {
        // Metadata will be re-initialized before being reused.
        // DCHECK(!is_unregistered());
        self.m().flags =
            <BitField<bool, 1, 1>>::update::<{ <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn set_is_pre_freed(&self) {
        // Metadata will be re-initialized before being reused.
        // DCHECK(!is_pre_freed());
        self.m().flags =
            <BitField<bool, 2, 1>>::update::<{ <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn is_large(&self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(self.flags)
    }

    pub unsafe fn is_large_raw(p0: *const Self) -> bool { (*p0).is_large() }

    #[inline]
    pub unsafe fn set_is_large(&self) {
        // Metadata will be re-initialized before being reused.
        rt::dcheck!(!self.is_large());
        self.m().flags =
            <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn is_executable(&self) -> bool {
        <BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>(self.flags)
    }

    pub unsafe fn is_executable_raw(p0: *const Self) -> bool { (*p0).is_executable() }

    #[inline]
    pub unsafe fn will_be_promoted(&self) -> bool {
        <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>(self.flags)
    }

    pub unsafe fn will_be_promoted_raw(p0: *const Self) -> bool { (*p0).will_be_promoted() }

    #[inline]
    pub unsafe fn set_will_be_promoted(&self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !self.will_be_promoted());
        self.m().flags =
            <BitField<bool, 5, 1>>::update::<{ <BitField<bool, 5, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_5 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn is_quarantined(&self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_is_quarantined(&self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !self.is_quarantined());
        self.m().flags =
            <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_6 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn is_evacuation_candidate(&self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn evacuation_was_aborted(&self) -> bool {
        let value = <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>(self.flags);
        // Aborted pages are either evacuation candidates or new space pages.
        rt::dcheck!(
            !value || (self.is_evacuation_candidate() || matches!(self.owner().identity(), AllocationSpace::NEW_SPACE))
        );
        value
    }

    #[inline]
    pub unsafe fn set_evacuation_was_aborted(&self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !self.evacuation_was_aborted());
        self.m().flags =
            <BitField<bool, 8, 1>>::update::<{ <BitField<bool, 8, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_8 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn never_evacuate(&self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn never_allocate_on_chunk(&self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_never_allocate_on_chunk(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 10, 1>>::update::<{ <BitField<bool, 10, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_10 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn can_allocate_on_chunk(&self) -> bool {
        !self.is_evacuation_candidate() && !self.never_allocate_on_chunk()
    }

    #[inline]
    pub unsafe fn is_forced_evacuation_candidate_for_testing(&self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn set_forced_evacuation_candidate_for_testing(&self, value: bool) {
        self.m().flags =
            <BitField<bool, 11, 1>>::update::<{ <BitField<bool, 11, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_11 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn is_trusted(&self) -> bool {
        <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_writable_shared(&self) -> bool {
        <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>(self.flags)
    }

    #[inline]
    pub unsafe fn is_black_allocated(&self) -> bool {
        let black_allocated = <BitField<bool, 16, 1>>::decode::<{ <BitField<bool, 16, 1>>::MASK_BOOL }>(self.flags);
        // DCHECK_IMPLIES(black_allocated, v8_flags.black_allocated_pages);
        black_allocated
    }

    #[inline]
    pub unsafe fn set_is_evacuation_candidate(&self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !self.is_evacuation_candidate());
        self.m().flags =
            <BitField<bool, 7, 1>>::update::<{ <BitField<bool, 7, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_7 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn set_never_evacuate(&self) {
        self.m().flags =
            <BitField<bool, 9, 1>>::update::<{ <BitField<bool, 9, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_9 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn set_is_sealed_ro_space(&self) {
        // DCHECK(!IsSealedReadOnlySpaceField::decode(flags));
        self.m().flags =
            <BitField<bool, 14, 1>>::update::<{ <BitField<bool, 14, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_14 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn set_is_read_only_page(&self) {
        // DCHECK(!IsReadOnlyPageField::decode(flags));
        self.m().flags =
            <BitField<bool, 15, 1>>::update::<{ <BitField<bool, 15, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_15 }>(
                self.flags, true,
            );
    }

    #[inline]
    pub unsafe fn set_is_black_allocated(&self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !self.is_black_allocated());
        self.m().flags =
            <BitField<bool, 16, 1>>::update::<{ <BitField<bool, 16, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_16 }>(
                self.flags, value,
            );
    }

    #[inline]
    pub unsafe fn heap_offset() -> isize { offset_of!(Self, heap) as isize }

    #[inline]
    pub unsafe fn area_start_offset() -> isize { offset_of!(Self, area_start) as isize }

    #[inline]
    pub unsafe fn flags_offset() -> isize { offset_of!(Self, flags) as isize }
}

/// Define special hash function for chunk pointers, to be used with std data
/// structures, e.g.
/// std::unordered_set<BasePage*, base::hash<BasePage*>
/// This hash function discards the trailing zero bits (chunk alignment).
/// Notice that, when pointer compression is enabled, it also discards the
/// cage base.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashBasePage_2 {
    pub _empty: u8,
}

impl HashBasePage_2 {
    #[inline(always)]
    pub unsafe fn call(self, chunk_metadata: Ptr<BasePage>) -> usize {
        rt::zeroed!(HashMemoryChunk).call(chunk_metadata.chunk())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashBasePage {
    pub _empty: u8,
}

impl HashBasePage {
    #[inline(always)]
    pub unsafe fn call(self, chunk_metadata: Ptr<BasePage>) -> usize {
        rt::zeroed!(HashBasePage_2).call(chunk_metadata)
    }
}

impl BasePage {
    // Include the non-inl header before the rest of the headers.

    /// Only correct if the pointer is in the first kPageSize of the MemoryChunk.
    /// This is not necessarily the case for large objects.
    #[inline(always)]
    pub unsafe fn from_address(a: usize) -> Ptr<Self> { MemoryChunk::from_address(a).metadata() }

    #[inline(always)]
    pub unsafe fn from_address_isolate(i: Ptr<Isolate>, a: usize) -> Ptr<Self> {
        MemoryChunk::from_address(a).metadata_with_isolate_mut(i)
    }

    /// Objects pointers always point within the first kPageSize, so these calls
    /// are always correct.
    #[inline(always)]
    pub unsafe fn from_heap_object(o: TaggedHeapObject) -> Ptr<Self> { Self::from_address(o.base.ptr()) }

    #[inline(always)]
    pub unsafe fn from_heap_object_isolate(i: Ptr<Isolate>, o: TaggedHeapObject) -> Ptr<Self> {
        Self::from_address_isolate(i, o.base.ptr())
    }

    pub unsafe fn from_heap_object_raw(p0: *const Isolate, p1: TaggedHeapObject) -> *mut Self {
        Self::from_heap_object_isolate(Ptr::new(p0), p1).raw()
    }

    /// Updates the high-water mark of the page that corresponds to `mark`. Can be
    /// passed a limit which points one byte past the current page.
    #[inline(always)]
    pub unsafe fn update_high_water_mark(mark: usize) {
        if mark == NULL_ADDRESS {
            return;
        }
        // Need to subtract one from the mark because when a chunk is full the
        // top points to the next address after the chunk, which effectively belongs
        // to another chunk. See the comment to
        // NormalPage::from_allocation_area_address.
        let chunk = Self::from_address_isolate(Isolate::Current(), mark - 1);
        let new_mark = mark.wrapping_sub(chunk.chunk_address()) as isize;
        let mut old_mark = chunk.high_water_mark.load(MEMORY_ORDER_RELAXED);
        while new_mark > old_mark
            && !chunk.high_water_mark.compare_exchange_weak(old_mark.p(), new_mark, MEMORY_ORDER_ACQ_REL)
        {}
    }

    #[inline]
    pub unsafe fn is_writable(&self) -> bool {
        let is_sealed_ro = <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>(self.flags);
        !is_sealed_ro
    }

    /// Gets the chunk's allocation space, potentially dealing with a null
    /// `owner()` (like read-only chunks have).
    #[inline]
    pub unsafe fn owner_identity(&self) -> AllocationSpace {
        if self.owner().is_null() {
            return AllocationSpace::RO_SPACE;
        }
        self.owner().identity()
    }

    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        space: Ptr<BaseSpace>,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: Ptr<VirtualMemory>,
        executability: Executability,
    ) {
        self.reservation.construct_move(reservation);
        self.m().allocated_bytes = area_end.wrapping_sub(area_start);
        self.m().wasted_memory = 0;
        self.m().high_water_mark = atomic::<isize, __atomic_base<isize>>::from_value(
            area_start.wrapping_sub(MemoryChunk::from_address(area_start).address()) as isize,
        );
        self.m().size = chunk_size;
        self.m().area_end = area_end;
        self.m().heap = heap;
        self.m().area_start = area_start;
        self.m().owner = AtomicPtr::from_value(space);
        self.m().flags = 0;
        self.m().flags = <BitField<bool, 4, 1>>::update::<
            { <BitField<bool, 4, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_4 },
        >(self.flags, matches!(executability, Executability::EXECUTABLE));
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
        self.m().flags =
            <BitField<bool, 12, 1>>::update::<{ <BitField<bool, 12, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_12 }>(
                self.flags,
                is_any_trusted_space(self.owner().identity()) || matches!(executability, Executability::EXECUTABLE),
            );
        // "Trusted" chunks should never be located inside the sandbox as they
        // couldn't be trusted in that case.
        rt::dcheck!(!self.is_trusted() || outside_sandbox(self.chunk_address()));
        self.m().flags = <BitField<bool, 13, 1>>::update::<
            { <BitField<bool, 13, 1>>::MASK_BOOL },
            0,
            { BIT_FIELD_SHIFT_13 },
        >(self.flags, is_any_writable_shared_space(self.owner().identity()));
    }

    pub unsafe fn destroy(&self) {
        MemoryChunk::clear_metadata_pointer(self.p());
        self.reservation.destroy();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/base_page.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
