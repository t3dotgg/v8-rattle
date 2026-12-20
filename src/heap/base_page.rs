// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base-page-inl.h, src/heap/base-page.cc, src/heap/base-page.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::atomic::{
    AtomicBaseTrue, AtomicPtr, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl,
    atomic,
};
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
    pub owner: AtomicPtr<*mut BaseSpace>,
    pub flags: u32,
}

impl BasePage {
    #[inline]
    pub unsafe fn is_read_only_page(this: *const Self) -> bool {
        <BitField<bool, 15, 1>>::decode::<{ <BitField<bool, 15, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn is_mutable_page(this: *const Self) -> bool { !Self::is_read_only_page(this) }

    #[inline]
    pub unsafe fn is_large_page(this: *const Self) -> bool {
        let large = Self::is_large(this);
        rt::dcheck!(!large || Self::is_mutable_page(this));
        large
    }

    #[inline]
    pub unsafe fn is_normal_page(this: *const Self) -> bool {
        Self::is_mutable_page(this) && !Self::is_large_page(this)
    }

    #[inline]
    pub unsafe fn chunk_address(this: *const Self) -> usize { MemoryChunk::address(Self::chunk(this)) }

    #[inline]
    pub unsafe fn metadata_address(this: *const Self) -> usize { this as usize }

    /// Returns the offset of a given address to this page.
    #[inline]
    pub unsafe fn offset(this: *const Self, a: usize) -> usize { MemoryChunk::offset(Self::chunk(this), a) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: usize) { (*this).size = size; }

    #[inline]
    pub unsafe fn area_start(this: *const Self) -> usize { (*this).area_start }

    #[inline]
    pub unsafe fn area_end(this: *const Self) -> usize { (*this).area_end }

    #[inline]
    pub unsafe fn set_area_end(this: *mut Self, area_end: usize) { (*this).area_end = area_end; }

    #[inline]
    pub unsafe fn area_size(this: *const Self) -> usize { Self::area_end(this).wrapping_sub(Self::area_start(this)) }

    #[inline]
    // DCHECK_NOT_NULL(heap);
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap }

    /// Gets the page's owner or null if the page has been detached from relevant
    /// spaces.
    #[inline]
    pub unsafe fn owner(this: *const Self) -> *mut BaseSpace {
        __atomic_base::<*mut BaseSpace, __cxx_atomic_base_impl<*mut BaseSpace>>::to_value(&raw const (*this).owner.base)
    }

    #[inline]
    pub unsafe fn set_owner(this: *mut Self, space: *mut BaseSpace) {
        AtomicPtr::assign(&raw mut (*this).owner, space);
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, addr: usize) -> bool {
        addr >= Self::area_start(this) && addr < Self::area_end(this)
    }

    /// Checks whether |addr| can be a limit of addresses in this page. It's a
    /// limit if it's in the page, or if it's just after the last byte of the page.
    #[inline]
    pub unsafe fn contains_limit(this: *const Self, addr: usize) -> bool {
        addr >= Self::area_start(this) && addr <= Self::area_end(this)
    }

    #[inline]
    pub unsafe fn wasted_memory(this: *const Self) -> usize { (*this).wasted_memory }

    #[inline]
    pub unsafe fn add_wasted_memory(this: *mut Self, waste: usize) {
        (*this).wasted_memory = (*this).wasted_memory.wrapping_add(waste);
    }

    #[inline]
    pub unsafe fn allocated_bytes(this: *const Self) -> usize { (*this).allocated_bytes }

    #[inline]
    pub unsafe fn high_water_mark(this: *const Self) -> usize {
        Self::chunk_address(this)
            .wrapping_add(__atomic_base::to_value(&raw const (*this).high_water_mark.base.base) as usize)
    }

    #[inline]
    pub unsafe fn reserved_memory(this: *mut Self) -> *mut VirtualMemory { &raw mut (*this).reservation }

    #[inline]
    pub unsafe fn reset_allocation_statistics(this: *mut Self) {
        (*this).allocated_bytes = Self::area_size(this);
        (*this).wasted_memory = 0;
    }

    #[inline]
    pub unsafe fn increase_allocated_bytes(this: *mut Self, bytes: usize) {
        rt::dcheck!(bytes <= Self::area_size(this));
        (*this).allocated_bytes = (*this).allocated_bytes.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn decrease_allocated_bytes(this: *mut Self, bytes: usize) {
        rt::dcheck!(bytes <= Self::area_size(this));
        rt::dcheck!(Self::allocated_bytes(this) >= bytes);
        (*this).allocated_bytes = (*this).allocated_bytes.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn chunk_mut(this: *mut Self) -> *mut MemoryChunk { MemoryChunk::from_address(Self::area_start(this)) }

    #[inline]
    pub unsafe fn chunk(this: *const Self) -> *const MemoryChunk { MemoryChunk::from_address(Self::area_start(this)) }

    #[inline]
    pub unsafe fn is_pinned_for_testing(this: *const Self) -> bool {
        let is_pinned = <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>((*this).flags);
        rt::dcheck!(!is_pinned || !Self::is_forced_evacuation_candidate_for_testing(this));
        is_pinned
    }

    #[inline]
    pub unsafe fn set_is_pinned_for_testing(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 0, 1>>::update::<{ <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_is_unregistered(this: *mut Self) {
        // Metadata will be re-initialized before being reused.
        // DCHECK(!is_unregistered());
        (*this).flags = <BitField<bool, 1, 1>>::update::<{ <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0>(
            (*this).flags,
            true,
        );
    }

    #[inline]
    pub unsafe fn set_is_pre_freed(this: *mut Self) {
        // Metadata will be re-initialized before being reused.
        // DCHECK(!is_pre_freed());
        (*this).flags = <BitField<bool, 2, 1>>::update::<{ <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0>(
            (*this).flags,
            true,
        );
    }

    #[inline]
    pub unsafe fn is_large(this: *const Self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_is_large(this: *mut Self) {
        // Metadata will be re-initialized before being reused.
        rt::dcheck!(!Self::is_large(this));
        (*this).flags = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
            (*this).flags,
            true,
        );
    }

    #[inline]
    pub unsafe fn is_executable(this: *const Self) -> bool {
        <BitField<bool, 4, 1>>::decode::<{ <BitField<bool, 4, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn will_be_promoted(this: *const Self) -> bool {
        <BitField<bool, 5, 1>>::decode::<{ <BitField<bool, 5, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_will_be_promoted(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !Self::will_be_promoted(this));
        (*this).flags = <BitField<bool, 5, 1>>::update::<{ <BitField<bool, 5, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_5 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn is_quarantined(this: *const Self) -> bool {
        <BitField<bool, 6, 1>>::decode::<{ <BitField<bool, 6, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_is_quarantined(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !Self::is_quarantined(this));
        (*this).flags = <BitField<bool, 6, 1>>::update::<{ <BitField<bool, 6, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_6 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn is_evacuation_candidate(this: *const Self) -> bool {
        <BitField<bool, 7, 1>>::decode::<{ <BitField<bool, 7, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn evacuation_was_aborted(this: *const Self) -> bool {
        let value = <BitField<bool, 8, 1>>::decode::<{ <BitField<bool, 8, 1>>::MASK_BOOL }>((*this).flags);
        // Aborted pages are either evacuation candidates or new space pages.
        rt::dcheck!(
            !value
                || (Self::is_evacuation_candidate(this)
                    || matches!(BaseSpace::identity(Self::owner(this)), AllocationSpace::NEW_SPACE))
        );
        value
    }

    #[inline]
    pub unsafe fn set_evacuation_was_aborted(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !Self::evacuation_was_aborted(this));
        (*this).flags = <BitField<bool, 8, 1>>::update::<{ <BitField<bool, 8, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_8 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn never_evacuate(this: *const Self) -> bool {
        <BitField<bool, 9, 1>>::decode::<{ <BitField<bool, 9, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn never_allocate_on_chunk(this: *const Self) -> bool {
        <BitField<bool, 10, 1>>::decode::<{ <BitField<bool, 10, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_never_allocate_on_chunk(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 10, 1>>::update::<
            { <BitField<bool, 10, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_10 },
            0,
        >((*this).flags, value);
    }

    #[inline]
    pub unsafe fn can_allocate_on_chunk(this: *const Self) -> bool {
        !Self::is_evacuation_candidate(this) && !Self::never_allocate_on_chunk(this)
    }

    #[inline]
    pub unsafe fn is_forced_evacuation_candidate_for_testing(this: *const Self) -> bool {
        <BitField<bool, 11, 1>>::decode::<{ <BitField<bool, 11, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn set_forced_evacuation_candidate_for_testing(this: *mut Self, value: bool) {
        (*this).flags = <BitField<bool, 11, 1>>::update::<
            { <BitField<bool, 11, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_11 },
            0,
        >((*this).flags, value);
    }

    #[inline]
    pub unsafe fn is_trusted(this: *const Self) -> bool {
        <BitField<bool, 12, 1>>::decode::<{ <BitField<bool, 12, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn is_writable_shared(this: *const Self) -> bool {
        <BitField<bool, 13, 1>>::decode::<{ <BitField<bool, 13, 1>>::MASK_BOOL }>((*this).flags)
    }

    #[inline]
    pub unsafe fn is_black_allocated(this: *const Self) -> bool {
        let black_allocated = <BitField<bool, 16, 1>>::decode::<{ <BitField<bool, 16, 1>>::MASK_BOOL }>((*this).flags);
        // DCHECK_IMPLIES(black_allocated, v8_flags.black_allocated_pages);
        black_allocated
    }

    #[inline]
    pub unsafe fn set_is_evacuation_candidate(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !Self::is_evacuation_candidate(this));
        (*this).flags = <BitField<bool, 7, 1>>::update::<{ <BitField<bool, 7, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_7 }, 0>(
            (*this).flags,
            value,
        );
    }

    #[inline]
    pub unsafe fn set_never_evacuate(this: *mut Self) {
        (*this).flags = <BitField<bool, 9, 1>>::update::<{ <BitField<bool, 9, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_9 }, 0>(
            (*this).flags,
            true,
        );
    }

    #[inline]
    pub unsafe fn set_is_sealed_ro_space(this: *mut Self) {
        // DCHECK(!IsSealedReadOnlySpaceField::decode(flags));
        (*this).flags = <BitField<bool, 14, 1>>::update::<
            { <BitField<bool, 14, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_14 },
            0,
        >((*this).flags, true);
    }

    #[inline]
    pub unsafe fn set_is_read_only_page(this: *mut Self) {
        // DCHECK(!IsReadOnlyPageField::decode(flags));
        (*this).flags = <BitField<bool, 15, 1>>::update::<
            { <BitField<bool, 15, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_15 },
            0,
        >((*this).flags, true);
    }

    #[inline]
    pub unsafe fn set_is_black_allocated(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        rt::dcheck!(value == !Self::is_black_allocated(this));
        (*this).flags = <BitField<bool, 16, 1>>::update::<
            { <BitField<bool, 16, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_16 },
            0,
        >((*this).flags, value);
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
    pub unsafe fn call(self, chunk_metadata: *const BasePage) -> usize {
        rt::zeroed!(HashMemoryChunk).call(BasePage::chunk(chunk_metadata))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashBasePage {
    pub _empty: u8,
}

impl HashBasePage {
    #[inline(always)]
    pub unsafe fn call(self, chunk_metadata: *mut BasePage) -> usize {
        rt::zeroed!(HashBasePage_2).call(chunk_metadata)
    }
}

impl BasePage {
    // Include the non-inl header before the rest of the headers.

    /// Only correct if the pointer is in the first kPageSize of the MemoryChunk.
    /// This is not necessarily the case for large objects.
    #[inline(always)]
    pub unsafe fn from_address(a: usize) -> *mut Self { MemoryChunk::metadata(MemoryChunk::from_address(a)) }

    #[inline(always)]
    pub unsafe fn from_address_isolate(i: *const Isolate, a: usize) -> *mut Self {
        MemoryChunk::metadata_with_isolate_mut(MemoryChunk::from_address(a), i)
    }

    /// Objects pointers always point within the first kPageSize, so these calls
    /// are always correct.
    #[inline(always)]
    pub unsafe fn from_heap_object(o: TaggedHeapObject) -> *mut Self { Self::from_address(o.base.ptr()) }

    #[inline(always)]
    pub unsafe fn from_heap_object_isolate(i: *const Isolate, o: TaggedHeapObject) -> *mut Self {
        Self::from_address_isolate(i, o.base.ptr())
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
        let new_mark = mark.wrapping_sub(Self::chunk_address(chunk)) as isize;
        let mut old_mark = __atomic_base::load(&raw const (*chunk).high_water_mark.base.base, MEMORY_ORDER_RELAXED);
        while new_mark > old_mark
            && !__atomic_base::compare_exchange_weak(
                &raw mut (*chunk).high_water_mark.base.base,
                &raw mut old_mark,
                new_mark,
                MEMORY_ORDER_ACQ_REL,
            )
        {}
    }

    #[inline]
    pub unsafe fn is_writable(this: *const Self) -> bool {
        let is_sealed_ro = <BitField<bool, 14, 1>>::decode::<{ <BitField<bool, 14, 1>>::MASK_BOOL }>((*this).flags);
        !is_sealed_ro
    }

    /// Gets the chunk's allocation space, potentially dealing with a null
    /// `owner()` (like read-only chunks have).
    #[inline]
    pub unsafe fn owner_identity(this: *const Self) -> AllocationSpace {
        if Self::owner(this).is_null() {
            return AllocationSpace::RO_SPACE;
        }
        BaseSpace::identity(Self::owner(this))
    }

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
        (*this).high_water_mark = atomic::from_value(
            area_start.wrapping_sub(MemoryChunk::address(MemoryChunk::from_address(area_start))) as isize,
        );
        (*this).size = chunk_size;
        (*this).area_end = area_end;
        (*this).heap = heap;
        (*this).area_start = area_start;
        (*this).owner = AtomicPtr::from_value(space);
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
        rt::dcheck!(!Self::is_trusted(this) || outside_sandbox(Self::chunk_address(this)));
        (*this).flags = <BitField<bool, 13, 1>>::update::<
            { <BitField<bool, 13, 1>>::MASK_BOOL },
            { BIT_FIELD_SHIFT_13 },
            0,
        >((*this).flags, is_any_writable_shared_space(BaseSpace::identity(Self::owner(this))));
    }

    pub unsafe fn destroy(this: *mut Self) {
        MemoryChunk::clear_metadata_pointer(this);
        VirtualMemory::destroy(&raw mut (*this).reservation);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/heap/base_page.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
