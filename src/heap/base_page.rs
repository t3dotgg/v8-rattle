// Copyright 2019 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base-page-inl.h, src/heap/base-page.cc, src/heap/base-page.h

use crate::include::v8_internal::kNullAddress;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr_atomic_d8969, __atomic_base_BaseSpace_ptr_0, atomic_isize,
};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_relaxed};
use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_bool_10_1, BitField_bool_11_1, BitField_bool_12_1, BitField_bool_13_1,
    BitField_bool_14_1, BitField_bool_15_1, BitField_bool_16_1, BitField_bool_1_1, BitField_bool_2_1,
    BitField_bool_3_1, BitField_bool_4_1, BitField_bool_5_1, BitField_bool_6_1, BitField_bool_7_1, BitField_bool_8_1,
    BitField_bool_9_1, base_kShift_0b8df, base_kShift_148a0, base_kShift_185f4, base_kShift_1b599, base_kShift_20d63,
    base_kShift_21828, base_kShift_26d4c, base_kShift_2d3a5, base_kShift_41d33, base_kShift_46c08, base_kShift_59609,
    base_kShift_6949d, base_kShift_aba77, base_kShift_af837, base_kShift_c9e3a, base_kShift_e82a8, base_kShift_f0bc7,
};
use crate::src::common::globals::{
    AllocationSpace, EXECUTABLE, Executability, IsAnyTrustedSpace, IsAnyWritableSharedSpace, RO_SPACE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap;
use crate::src::heap::memory_chunk::{MemoryChunk, hash_const_MemoryChunk_ptr};
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::utils::allocation::VirtualMemory;
use rt::offset_of;

impl BasePage {
    // Include the non-inl header before the rest of the headers.

    /// Only correct if the pointer is in the first kPageSize of the MemoryChunk.
    /// This is not necessarily the case for large objects.
    #[inline(always)]
    pub unsafe fn FromAddress(a: usize) -> *mut Self { MemoryChunk::Metadata(MemoryChunk::FromAddress(a)) }

    #[inline(always)]
    pub unsafe fn FromAddress_Isolate_ptr(i: *const Isolate, a: usize) -> *mut Self {
        MemoryChunk::Metadata_Isolate_ptr(MemoryChunk::FromAddress(a), i)
    }

    /// Objects pointers always point within the first kPageSize, so these calls
    /// are always correct.
    #[inline(always)]
    pub unsafe fn FromHeapObject(o: Tagged_HeapObject) -> *mut Self { Self::FromAddress(o.base.ptr()) }

    #[inline(always)]
    pub unsafe fn FromHeapObject_Isolate_ptr(i: *const Isolate, o: Tagged_HeapObject) -> *mut Self {
        Self::FromAddress_Isolate_ptr(i, o.base.ptr())
    }

    /// Updates the high-water mark of the page that corresponds to `mark`. Can be
    /// passed a limit which points one byte past the current page.
    #[inline(always)]
    pub unsafe fn UpdateHighWaterMark(mark: usize) {
        if mark == kNullAddress {
            return;
        }
        // Need to subtract one from the mark because when a chunk is full the
        // top points to the next address after the chunk, which effectively belongs
        // to another chunk. See the comment to
        // NormalPage::FromAllocationAreaAddress.
        let chunk = Self::FromAddress_Isolate_ptr(Isolate::Current(), mark.wrapping_sub(1));
        let new_mark = mark.wrapping_sub(Self::ChunkAddress(chunk)) as isize;
        let mut old_mark = <__Cr___atomic_base_65f19<isize>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*chunk).high_water_mark_.base.base,
            memory_order_relaxed,
        );
        while new_mark > old_mark
            && !<__Cr___atomic_base_65f19<isize>>::compare_exchange_weak(
                &raw mut (*chunk).high_water_mark_.base.base,
                &raw mut old_mark,
                new_mark,
                memory_order_acq_rel,
            )
        {}
    }

    #[inline]
    pub unsafe fn IsWritable(this: *const Self) -> bool {
        let is_sealed_ro =
            BitField_bool_14_1::base_decode_u32_37bc9::<{ BitField_bool_14_1::base_kMask_c30cd }>((*this).flags_);
        !is_sealed_ro
    }

    /// Gets the chunk's allocation space, potentially dealing with a null
    /// `owner()` (like read-only chunks have).
    #[inline]
    pub unsafe fn owner_identity(this: *const Self) -> AllocationSpace {
        if Self::owner(this).is_null() {
            return RO_SPACE;
        }
        BaseSpace::identity(Self::owner(this))
    }

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        space: *mut BaseSpace,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: *mut VirtualMemory,
        executability: Executability,
    ) {
        VirtualMemory::ctor_VirtualMemory_ref(&raw mut (*this).reservation_, reservation);
        (*this).allocated_bytes_ = area_end.wrapping_sub(area_start);
        (*this).wasted_memory_ = 0;
        (*this).high_water_mark_ = atomic_isize::__Cr_new_T_c444d(
            area_start.wrapping_sub(MemoryChunk::address(MemoryChunk::FromAddress(area_start))) as isize,
        );
        (*this).size_ = chunk_size;
        (*this).area_end_ = area_end;
        (*this).heap_ = heap;
        (*this).area_start_ = area_start;
        (*this).owner_ = __Cr_atomic_d8969::<*mut BaseSpace>::new_T(space);
        (*this).flags_ = 0;
        (*this).flags_ = BitField_bool_4_1::update_u32_bool::<
            { BitField_bool_4_1::base_kMask_3af7d },
            { base_kShift_148a0 },
        >((*this).flags_, executability == EXECUTABLE);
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
        (*this).flags_ =
            BitField_bool_12_1::update_u32_bool::<{ BitField_bool_12_1::base_kMask_30aef }, { base_kShift_46c08 }>(
                (*this).flags_,
                IsAnyTrustedSpace(BaseSpace::identity(Self::owner(this))) || executability == EXECUTABLE,
            );
        // "Trusted" chunks should never be located inside the sandbox as they
        // couldn't be trusted in that case.
        (*this).flags_ = BitField_bool_13_1::update_u32_bool::<
            { BitField_bool_13_1::base_kMask_b12a8 },
            { base_kShift_6949d },
        >((*this).flags_, IsAnyWritableSharedSpace(BaseSpace::identity(Self::owner(this))));
    }

    pub unsafe fn dtor(this: *mut Self) {
        MemoryChunk::ClearMetadataPointer(this);
        VirtualMemory::dtor(&raw mut (*this).reservation_);
    }
}

/// Base class for all pages of any size or type on the heap.
///
/// For the purpose of the V8 sandbox the a page always resides in trusted
/// memory.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasePage {
    /// If the chunk needs to remember its memory reservation, it is stored here.
    pub reservation_: VirtualMemory,
    /// Byte allocated on the page, which includes all objects on the page and the
    /// linear allocation area.
    pub allocated_bytes_: usize,
    /// Freed memory that was not added to the free list.
    pub wasted_memory_: usize,
    /// Assuming the initial allocation on a page is sequential, count highest
    /// number of bytes ever allocated on the page.
    pub high_water_mark_: atomic_isize,
    /// Overall size of the chunk, including the header and guards.
    pub size_: usize,
    pub area_end_: usize,
    // The most accessed fields start at heap_ and end at
    // MutablePage::slot_set_. See MutablePage::MutablePage() for details.
    /// The heap this chunk belongs to. May be null for read-only chunks.
    pub heap_: *mut Heap,
    /// Start and end of allocatable memory on this chunk.
    pub area_start_: usize,
    /// The space owning this memory chunk.
    pub owner_: __Cr_atomic_d8969<*mut BaseSpace>,
    pub flags_: u32,
}

impl BasePage {
    #[inline]
    pub unsafe fn IsReadOnlyPage(this: *const Self) -> bool {
        BitField_bool_15_1::base_decode_u32_37bc9::<{ BitField_bool_15_1::base_kMask_bceab }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn IsMutablePage(this: *const Self) -> bool { !Self::IsReadOnlyPage(this) }

    #[inline]
    pub unsafe fn IsLargePage(this: *const Self) -> bool {
        let large = Self::is_large(this);
        large
    }

    #[inline]
    pub unsafe fn IsNormalPage(this: *const Self) -> bool { Self::IsMutablePage(this) && !Self::IsLargePage(this) }

    #[inline]
    pub unsafe fn ChunkAddress(this: *const Self) -> usize { MemoryChunk::address(Self::Chunk_const(this)) }

    #[inline]
    pub unsafe fn MetadataAddress(this: *const Self) -> usize { this as usize }

    /// Returns the offset of a given address to this page.
    #[inline]
    pub unsafe fn Offset(this: *const Self, a: usize) -> usize { MemoryChunk::Offset(Self::Chunk_const(this), a) }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: usize) { (*this).size_ = size; }

    #[inline]
    pub unsafe fn area_start(this: *const Self) -> usize { (*this).area_start_ }

    #[inline]
    pub unsafe fn area_end(this: *const Self) -> usize { (*this).area_end_ }

    #[inline]
    pub unsafe fn set_area_end(this: *mut Self, area_end: usize) { (*this).area_end_ = area_end; }

    #[inline]
    pub unsafe fn area_size(this: *const Self) -> usize { Self::area_end(this).wrapping_sub(Self::area_start(this)) }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_ }

    /// Gets the page's owner or null if the page has been detached from relevant
    /// spaces.
    #[inline]
    pub unsafe fn owner(this: *const Self) -> *mut BaseSpace {
        __atomic_base_BaseSpace_ptr_0::to_BaseSpace_ptr(&raw const (*this).owner_.base)
    }

    #[inline]
    pub unsafe fn set_owner(this: *mut Self, space: *mut BaseSpace) {
        __Cr_atomic_d8969::<*mut BaseSpace>::op_assign(&raw mut (*this).owner_, space);
    }

    #[inline]
    pub unsafe fn Contains(this: *const Self, addr: usize) -> bool {
        addr >= Self::area_start(this) && addr < Self::area_end(this)
    }

    /// Checks whether |addr| can be a limit of addresses in this page. It's a
    /// limit if it's in the page, or if it's just after the last byte of the page.
    #[inline]
    pub unsafe fn ContainsLimit(this: *const Self, addr: usize) -> bool {
        addr >= Self::area_start(this) && addr <= Self::area_end(this)
    }

    #[inline]
    pub unsafe fn wasted_memory(this: *const Self) -> usize { (*this).wasted_memory_ }

    #[inline]
    pub unsafe fn add_wasted_memory(this: *mut Self, waste: usize) {
        (*this).wasted_memory_ = (*this).wasted_memory_.wrapping_add(waste);
    }

    #[inline]
    pub unsafe fn allocated_bytes(this: *const Self) -> usize { (*this).allocated_bytes_ }

    #[inline]
    pub unsafe fn HighWaterMark(this: *const Self) -> usize {
        Self::ChunkAddress(this).wrapping_add(<__Cr___atomic_base_65f19<isize>>::to_isize(
            &raw const (*this).high_water_mark_.base.base,
        ) as usize)
    }

    #[inline]
    pub unsafe fn reserved_memory(this: *mut Self) -> *mut VirtualMemory { &raw mut (*this).reservation_ }

    #[inline]
    pub unsafe fn ResetAllocationStatistics(this: *mut Self) {
        (*this).allocated_bytes_ = Self::area_size(this);
        (*this).wasted_memory_ = 0;
    }

    #[inline]
    pub unsafe fn IncreaseAllocatedBytes(this: *mut Self, bytes: usize) {
        (*this).allocated_bytes_ = (*this).allocated_bytes_.wrapping_add(bytes);
    }

    #[inline]
    pub unsafe fn DecreaseAllocatedBytes(this: *mut Self, bytes: usize) {
        (*this).allocated_bytes_ = (*this).allocated_bytes_.wrapping_sub(bytes);
    }

    #[inline]
    pub unsafe fn Chunk(this: *mut Self) -> *mut MemoryChunk { MemoryChunk::FromAddress(Self::area_start(this)) }

    #[inline]
    pub unsafe fn Chunk_const(this: *const Self) -> *const MemoryChunk {
        MemoryChunk::FromAddress(Self::area_start(this))
    }

    #[inline]
    pub unsafe fn is_pinned_for_testing(this: *const Self) -> bool {
        let is_pinned =
            BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>((*this).flags_);
        is_pinned
    }

    #[inline]
    pub unsafe fn set_is_pinned_for_testing(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_0_1::update_u32_bool::<
            { BitField_bool_0_1::base_kMask_7f9bd },
            { base_kShift_185f4 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_is_unregistered(this: *mut Self) {
        // Metadata will be re-initialized before being reused.
        (*this).flags_ = BitField_bool_1_1::update_u32_bool::<
            { BitField_bool_1_1::base_kMask_abb4b },
            { base_kShift_41d33 },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn set_is_pre_freed(this: *mut Self) {
        // Metadata will be re-initialized before being reused.
        (*this).flags_ = BitField_bool_2_1::update_u32_bool::<
            { BitField_bool_2_1::base_kMask_79836 },
            { base_kShift_e82a8 },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn is_large(this: *const Self) -> bool {
        BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_is_large(this: *mut Self) {
        // Metadata will be re-initialized before being reused.
        (*this).flags_ = BitField_bool_3_1::update_u32_bool::<
            { BitField_bool_3_1::base_kMask_5ca20 },
            { base_kShift_26d4c },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn is_executable(this: *const Self) -> bool {
        BitField_bool_4_1::base_decode_u32_37bc9::<{ BitField_bool_4_1::base_kMask_3af7d }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn will_be_promoted(this: *const Self) -> bool {
        BitField_bool_5_1::base_decode_u32_37bc9::<{ BitField_bool_5_1::base_kMask_1b288 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_will_be_promoted(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        (*this).flags_ = BitField_bool_5_1::update_u32_bool::<
            { BitField_bool_5_1::base_kMask_1b288 },
            { base_kShift_aba77 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn is_quarantined(this: *const Self) -> bool {
        BitField_bool_6_1::base_decode_u32_37bc9::<{ BitField_bool_6_1::base_kMask_f0941 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_is_quarantined(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        (*this).flags_ = BitField_bool_6_1::update_u32_bool::<
            { BitField_bool_6_1::base_kMask_f0941 },
            { base_kShift_1b599 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn is_evacuation_candidate(this: *const Self) -> bool {
        BitField_bool_7_1::base_decode_u32_37bc9::<{ BitField_bool_7_1::base_kMask_b92b5 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn evacuation_was_aborted(this: *const Self) -> bool {
        let value = BitField_bool_8_1::base_decode_u32_37bc9::<{ BitField_bool_8_1::base_kMask_60a10 }>((*this).flags_);
        // Aborted pages are either evacuation candidates or new space pages.
        value
    }

    #[inline]
    pub unsafe fn set_evacuation_was_aborted(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        (*this).flags_ = BitField_bool_8_1::update_u32_bool::<
            { BitField_bool_8_1::base_kMask_60a10 },
            { base_kShift_20d63 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn never_evacuate(this: *const Self) -> bool {
        BitField_bool_9_1::base_decode_u32_37bc9::<{ BitField_bool_9_1::base_kMask_fa0a0 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn never_allocate_on_chunk(this: *const Self) -> bool {
        BitField_bool_10_1::base_decode_u32_37bc9::<{ BitField_bool_10_1::base_kMask_687a2 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_never_allocate_on_chunk(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_10_1::update_u32_bool::<
            { BitField_bool_10_1::base_kMask_687a2 },
            { base_kShift_f0bc7 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn CanAllocateOnChunk(this: *const Self) -> bool {
        !Self::is_evacuation_candidate(this) && !Self::never_allocate_on_chunk(this)
    }

    #[inline]
    pub unsafe fn is_forced_evacuation_candidate_for_testing(this: *const Self) -> bool {
        BitField_bool_11_1::base_decode_u32_37bc9::<{ BitField_bool_11_1::base_kMask_6d536 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn set_forced_evacuation_candidate_for_testing(this: *mut Self, value: bool) {
        (*this).flags_ = BitField_bool_11_1::update_u32_bool::<
            { BitField_bool_11_1::base_kMask_6d536 },
            { base_kShift_59609 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn is_trusted(this: *const Self) -> bool {
        BitField_bool_12_1::base_decode_u32_37bc9::<{ BitField_bool_12_1::base_kMask_30aef }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn is_writable_shared(this: *const Self) -> bool {
        BitField_bool_13_1::base_decode_u32_37bc9::<{ BitField_bool_13_1::base_kMask_b12a8 }>((*this).flags_)
    }

    #[inline]
    pub unsafe fn is_black_allocated(this: *const Self) -> bool {
        let black_allocated =
            BitField_bool_16_1::base_decode_u32_37bc9::<{ BitField_bool_16_1::base_kMask_9e95b }>((*this).flags_);
        black_allocated
    }

    #[inline]
    pub unsafe fn set_is_evacuation_candidate(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        (*this).flags_ = BitField_bool_7_1::update_u32_bool::<
            { BitField_bool_7_1::base_kMask_b92b5 },
            { base_kShift_0b8df },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn set_never_evacuate(this: *mut Self) {
        (*this).flags_ = BitField_bool_9_1::update_u32_bool::<
            { BitField_bool_9_1::base_kMask_fa0a0 },
            { base_kShift_2d3a5 },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn set_is_sealed_ro_space(this: *mut Self) {
        (*this).flags_ = BitField_bool_14_1::update_u32_bool::<
            { BitField_bool_14_1::base_kMask_c30cd },
            { base_kShift_af837 },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn set_is_read_only_page(this: *mut Self) {
        (*this).flags_ = BitField_bool_15_1::update_u32_bool::<
            { BitField_bool_15_1::base_kMask_bceab },
            { base_kShift_c9e3a },
        >((*this).flags_, true);
    }

    #[inline]
    pub unsafe fn set_is_black_allocated(this: *mut Self, value: bool) {
        // Only support toggling the value as we should always know which state we
        // are in.
        (*this).flags_ = BitField_bool_16_1::update_u32_bool::<
            { BitField_bool_16_1::base_kMask_9e95b },
            { base_kShift_21828 },
        >((*this).flags_, value);
    }

    #[inline]
    pub unsafe fn HeapOffset() -> isize { offset_of!(Self, heap_) as isize }

    #[inline]
    pub unsafe fn AreaStartOffset() -> isize { offset_of!(Self, area_start_) as isize }

    #[inline]
    pub unsafe fn FlagsOffset() -> isize { offset_of!(Self, flags_) as isize }
}

/// Define special hash function for chunk pointers, to be used with std data
/// structures, e.g.
/// std::unordered_set<BasePage*, base::hash<BasePage*>
/// This hash function discards the trailing zero bits (chunk alignment).
/// Notice that, when pointer compression is enabled, it also discards the
/// cage base.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_const_BasePage_ptr {
    pub _empty: u8,
}

impl hash_const_BasePage_ptr {
    #[inline(always)]
    pub unsafe fn call(self, chunk_metadata: *const BasePage) -> usize {
        rt::zeroed!(hash_const_MemoryChunk_ptr).call(BasePage::Chunk_const(chunk_metadata))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_BasePage_ptr {
    pub _empty: u8,
}

impl hash_BasePage_ptr {
    #[inline(always)]
    pub unsafe fn call(self, chunk_metadata: *mut BasePage) -> usize {
        rt::zeroed!(hash_const_BasePage_ptr).call(chunk_metadata)
    }
}
