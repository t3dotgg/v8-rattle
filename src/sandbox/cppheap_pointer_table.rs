// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/cppheap-pointer-table-inl.h, src/sandbox/cppheap-pointer-table.cc, src/sandbox/cppheap-pointer-table.h

use crate::include::v8_internal::{
    kCppHeapPointerIndexShift, kCppHeapPointerMarkBit, kCppHeapPointerPayloadShift, kCppHeapPointerTagMask,
    kCppHeapPointerTagShift, kNullAddress, kNullCppHeapPointerHandle,
};
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::lib::__atomic::atomic::__atomic_base_u32_0;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::copies::base::iterator::base_Reversed_set_Segment_set_Segment_ref_104_1c2ba;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::src::copies::lib::__atomic::atomic::{__Cr___atomic_base_FreelistHead_0_a99c2, __atomic_base_e7bb, atomic_e0bc};
use crate::src::copies::lib::__iterator::reverse_iterator::{op_ne_6a13, reverse_iterator_311c};
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::copies::lib::__vector::vector::__Cr_vector_Segment_b0ef8;
use crate::src::copies::lib::set::__Cr_set_Segment_bc791;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::sandbox::compactible_external_entity_table::{
    CompactibleExternalEntityTable_126c, CompactibleExternalEntityTable_126c_Space, EvacuateMarkMode,
};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable_3b21, ExternalEntityTable_3b21_Space};
use crate::src::sandbox::segmented_table::{SegmentedTableBase, SegmentedTable_f810, SegmentedTable_f810_FreelistHead};
use crate::src::sandbox::tagged_payload::TaggedPayload_1ede;

impl CppHeapPointerTableEntry {
    #[inline]
    pub unsafe fn MakePointerEntry(this: *mut Self, value: usize, tag: CppHeapPointerTag, mark_as_alive: bool) {
        let mut new_payload = TaggedPayload_1ede::new(value, tag);
        if mark_as_alive {
            TaggedPayload_1ede::SetMarkBit(&raw mut new_payload);
        }
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_release);
    }

    #[inline]
    pub unsafe fn GetPointer(this: *const Self, tag_range: CppHeapPointerTagRange) -> usize {
        let payload = __atomic_base_e7bb::load(&raw const (*this).payload_.base, memory_order_acquire);
        payload.Untag_CppHeapPointerTagRange(tag_range)
    }

    #[inline]
    pub unsafe fn SetPointer(this: *mut Self, value: usize, tag: CppHeapPointerTag) {
        let mut old_payload = __atomic_base_e7bb::load(&raw const (*this).payload_.base, memory_order_relaxed);
        loop {
            let mut new_payload = TaggedPayload_1ede::new(value, tag);
            if old_payload.HasMarkBitSet() {
                TaggedPayload_1ede::SetMarkBit(&raw mut new_payload);
            }
            if __atomic_base_e7bb::compare_exchange_weak_memory_order(
                &raw mut (*this).payload_.base,
                &raw mut old_payload,
                new_payload,
                memory_order_release,
                memory_order_relaxed,
            ) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn MakeZappedEntry(this: *mut Self) {
        let new_payload = TaggedPayload_1ede::new(kNullAddress, cpp_heap_pointer_tag::kZappedEntryTag);
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        let new_payload = TaggedPayload_1ede::new(next_entry_index as usize, cpp_heap_pointer_tag::kFreeEntryTag);
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> optional_u32 {
        let payload = __atomic_base_e7bb::load(&raw const (*this).payload_.base, memory_order_relaxed);
        payload.ExtractFreelistLink()
    }

    #[inline]
    pub unsafe fn Mark(this: *mut Self) -> bool {
        let mut old_payload = __atomic_base_e7bb::load(&raw const (*this).payload_.base, memory_order_relaxed);
        loop {
            if old_payload.HasMarkBitSet() {
                return false;
            }
            let mut new_payload = old_payload;
            TaggedPayload_1ede::SetMarkBit(&raw mut new_payload);
            if __atomic_base_e7bb::compare_exchange_weak(
                &raw mut (*this).payload_.base,
                &raw mut old_payload,
                new_payload,
                memory_order_relaxed,
            ) {
                return true;
            }
        }
    }

    #[inline]
    pub unsafe fn MakeEvacuationEntry(this: *mut Self, handle_location: usize) {
        let new_payload = TaggedPayload_1ede::new(handle_location, cpp_heap_pointer_tag::kEvacuationEntryTag);
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, other: *const Self) {
        let payload = __atomic_base_e7bb::load(&raw const (*other).payload_.base, memory_order_relaxed);
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn Evacuate(this: *mut Self, dest: *mut Self, mode: EvacuateMarkMode) {
        let payload = __atomic_base_e7bb::load(&raw const (*this).payload_.base, memory_order_relaxed);
        __atomic_base_e7bb::store(&raw mut (*dest).payload_.base, payload, memory_order_relaxed);
        // The destination entry takes ownership of the pointer.
        Self::MakeZappedEntry(this);
    }
}

impl CppHeapPointerTable {
    #[inline]
    pub unsafe fn Get(this: *const Self, handle: u32, tag_range: CppHeapPointerTagRange) -> usize {
        let index = Self::HandleToIndex(handle);
        CppHeapPointerTableEntry::GetPointer(
            SegmentedTable_f810::at_const(&raw const (*this).base.base.base, index),
            tag_range,
        )
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, handle: u32, value: usize, tag: CppHeapPointerTag) {
        let index = Self::HandleToIndex(handle);
        CppHeapPointerTableEntry::SetPointer(
            SegmentedTable_f810::at(&raw mut (*this).base.base.base, index),
            value,
            tag,
        );
    }

    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        space: *mut CppHeapPointerTable_Space,
        initial_value: usize,
        tag: CppHeapPointerTag,
    ) -> u32 {
        let index = CompactibleExternalEntityTable_126c::AllocateEntry(
            this as *mut CompactibleExternalEntityTable_126c,
            space as *mut CompactibleExternalEntityTable_126c_Space,
        );
        CppHeapPointerTableEntry::MakePointerEntry(
            SegmentedTable_f810::at(&raw mut (*this).base.base.base, index),
            initial_value,
            tag,
            ExternalEntityTable_3b21_Space::allocate_black(space as *mut ExternalEntityTable_3b21_Space),
        );
        let handle = Self::IndexToHandle(index);
        handle
    }

    #[inline]
    pub unsafe fn DuplicateEntry(this: *mut Self, space: *mut CppHeapPointerTable_Space, handle: u32) -> u32 {
        let old_index = Self::HandleToIndex(handle);
        let new_index = CompactibleExternalEntityTable_126c::AllocateEntry(
            this as *mut CompactibleExternalEntityTable_126c,
            space as *mut CompactibleExternalEntityTable_126c_Space,
        );
        if new_index == 0 {
            return kNullCppHeapPointerHandle;
        }
        CppHeapPointerTableEntry::CopyFrom(
            SegmentedTable_f810::at(&raw mut (*this).base.base.base, new_index),
            SegmentedTable_f810::at(&raw mut (*this).base.base.base, old_index),
        );
        Self::IndexToHandle(new_index)
    }

    #[inline]
    pub unsafe fn Mark(this: *mut Self, space: *mut CppHeapPointerTable_Space, handle: u32, handle_location: usize) {
        // If the handle is null, it doesn't have an EPT entry; no mark is needed.
        if handle == kNullCppHeapPointerHandle {
            return;
        }
        let index = Self::HandleToIndex(handle);
        // Bail out in case the entry was already marked.
        if !CppHeapPointerTableEntry::Mark(SegmentedTable_f810::at(&raw mut (*this).base.base.base, index)) {
            return;
        }
        // If the table is being compacted and the entry is inside the evacuation
        // area, then allocate and set up an evacuation entry for it. Only one such
        // entry must exist for any given `handle_location` which is ensured by
        // properly bailing out on marked entries above.
        CompactibleExternalEntityTable_126c::MaybeCreateEvacuationEntry(
            this as *mut CompactibleExternalEntityTable_126c,
            space as *mut CompactibleExternalEntityTable_126c_Space,
            index,
            handle_location,
        );
    }

    // static
    #[inline]
    pub unsafe fn IsValidHandle(handle: u32) -> bool {
        let index: u32 = handle.wrapping_shr(kCppHeapPointerIndexShift);
        handle == index.wrapping_shl(kCppHeapPointerIndexShift)
    }

    // static
    #[inline]
    pub unsafe fn HandleToIndex(handle: u32) -> u32 {
        let index: u32 = handle.wrapping_shr(kCppHeapPointerIndexShift);
        index
    }

    // static
    #[inline]
    pub unsafe fn IndexToHandle(index: u32) -> u32 {
        let handle: u32 = index.wrapping_shl(kCppHeapPointerIndexShift);
        handle
    }
}

impl CppHeapPointerTable_Space {
    #[inline]
    pub unsafe fn NotifyCppHeapPointerFieldInvalidated(this: *mut Self, field_address: usize) {
        CompactibleExternalEntityTable_126c_Space::AddInvalidatedField(
            this as *mut CompactibleExternalEntityTable_126c_Space,
            field_address,
        );
    }
}

impl ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry {
    #[inline]
    pub unsafe fn IsValidHandle(handle: u32) -> bool { CppHeapPointerTable::IsValidHandle(handle) }

    #[inline]
    pub unsafe fn HandleToIndex(handle: u32) -> u32 { CppHeapPointerTable::HandleToIndex(handle) }

    #[inline]
    pub unsafe fn IndexToHandle(index: u32) -> u32 { CppHeapPointerTable::IndexToHandle(index) }
}

impl CppHeapPointerTable {
    pub unsafe fn SweepAndCompact(
        this: *mut Self,
        space: *mut CppHeapPointerTable_Space,
        counters: *mut Counters,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(space as *mut ExternalEntityTable_3b21_Space)).mutex_));
        // Same for the invalidated fields mutex.
        let _invalidated_fields_guard = rt::scoped(MutexGuard::new(&raw mut (*space).base.invalidated_fields_mutex_));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        __Cr___atomic_base_FreelistHead_0_a99c2::store(
            &raw mut (*(space as *mut ExternalEntityTable_3b21_Space)).freelist_head_.base,
            ExternalEntityTable_3b21::kEntryAllocationIsForbiddenMarker,
            memory_order_relaxed,
        );
        // When compacting, we can compute the number of unused segments at the end of
        // the table and skip those during sweeping.
        let mut start_of_evacuation_area = __atomic_base_u32_0::load(
            &raw const (*space).base.start_of_evacuation_area_.base.base,
            memory_order_relaxed,
        );
        let mut evacuation_was_successful: bool = false;
        if CompactibleExternalEntityTable_126c_Space::IsCompacting(
            space as *const CompactibleExternalEntityTable_126c_Space,
        ) {
            if CompactibleExternalEntityTable_126c_Space::CompactingWasAborted(
                space as *const CompactibleExternalEntityTable_126c_Space,
            ) {
                // Extract the original start_of_evacuation_area value so that the
                // DCHECKs below and in TryResolveEvacuationEntryDuringSweeping work.
                start_of_evacuation_area &= !CompactibleExternalEntityTable_126c_Space::kCompactionAbortedMarker;
            } else {
                evacuation_was_successful = true;
            }
            CompactibleExternalEntityTable_126c_Space::StopCompacting(
                space as *mut CompactibleExternalEntityTable_126c_Space,
            );
        }
        // Sweep top to bottom and rebuild the freelist from newly dead and
        // previously freed entries while also clearing the marking bit on live
        // entries and resolving evacuation entries table when compacting the table.
        // This way, the freelist ends up sorted by index which already makes the
        // table somewhat self-compacting and is required for the compaction
        // algorithm so that evacuated entries are evacuated to the start of a space.
        // This method must run either on the mutator thread or while the mutator is
        // stopped.
        let mut current_freelist_head: u32 = 0;
        let mut current_freelist_length: u32 = 0;
        let mut segments_to_deallocate = __Cr_vector_Segment_b0ef8::new();
        let _segments_to_deallocate = rt::guard(&raw mut segments_to_deallocate);
        let range_1 = base_Reversed_set_Segment_set_Segment_ref_104_1c2ba(
            &raw mut (*(space as *mut ExternalEntityTable_3b21_Space)).segments_,
        );
        let mut begin_1: reverse_iterator_311c = range_1.begin();
        let end_1: reverse_iterator_311c = range_1.end();
        while op_ne_6a13(begin_1, end_1) {
            let segment = *begin_1.op_deref();
            let segment_will_be_evacuated: bool =
                evacuation_was_successful && segment.first_entry() >= start_of_evacuation_area;
            if CompactibleExternalEntityTable_126c::SweepAndCompactSegment(
                this as *mut CompactibleExternalEntityTable_126c,
                space as *mut CompactibleExternalEntityTable_126c_Space,
                segment,
                start_of_evacuation_area,
                segment_will_be_evacuated,
                &raw mut current_freelist_head,
                &raw mut current_freelist_length,
            ) {
                __Cr_vector_Segment_b0ef8::push_back(&raw mut segments_to_deallocate, &raw const segment);
            }
            reverse_iterator_311c::op_inc(&raw mut begin_1);
        }
        // We cannot deallocate the segments during the above loop, so do it now.
        for segment in rt::values(
            __Cr_vector_Segment_b0ef8::begin(&raw mut segments_to_deallocate).__i_,
            __Cr_vector_Segment_b0ef8::end(&raw mut segments_to_deallocate).__i_,
        ) {
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base.base.base, segment.base);
            __Cr_set_Segment_bc791::erase(
                &raw mut (*(space as *mut ExternalEntityTable_3b21_Space)).segments_,
                &raw const segment,
            );
        }
        CompactibleExternalEntityTable_126c_Space::ClearInvalidatedFields(
            space as *mut CompactibleExternalEntityTable_126c_Space,
        );
        let new_freelist = SegmentedTable_f810_FreelistHead::new_u32(current_freelist_head, current_freelist_length);
        __Cr___atomic_base_FreelistHead_0_a99c2::store(
            &raw mut (*(space as *mut ExternalEntityTable_3b21_Space)).freelist_head_.base,
            new_freelist,
            memory_order_release,
        );
        let num_live_entries: u32 =
            ExternalEntityTable_3b21_Space::capacity(space as *mut ExternalEntityTable_3b21_Space)
                .wrapping_sub(current_freelist_length);
        Histogram::AddSample(Counters::cppheap_pointers_count(counters), num_live_entries as i32);
        num_live_entries
    }

    pub unsafe fn Verify(this: *mut Self, isolate: *mut Isolate, space: *mut CppHeapPointerTable_Space) {
        ExternalEntityTable_3b21::IterateEntriesIn_Lambda(
            &raw mut (*this).base.base,
            space as *mut ExternalEntityTable_3b21_Space,
            CppHeapPointerTable_Verify_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTable_Verify_Lambda {
    pub this_: *mut CppHeapPointerTable,
}

impl CppHeapPointerTable_Verify_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        let payload = CppHeapPointerTableEntry::GetRawPayload(SegmentedTable_f810::at(
            &raw mut (*(*this).this_).base.base.base,
            index,
        ));
        let tag: CppHeapPointerTag = payload.ExtractTag();
        if tag == cpp_heap_pointer_tag::kFreeEntryTag
            || tag == cpp_heap_pointer_tag::kEvacuationEntryTag
            || tag == cpp_heap_pointer_tag::kZappedEntryTag
        {
            return;
        }
        let pointer: usize = payload.Untag(tag);
        if pointer == kNullAddress {}
    }
}

// *
// The entries of an CppHeapPointerTable.
//
// Each entry consists of a single pointer-sized word containing the pointer,
// the marking bit, and a type tag. An entry can either be:
// - A "regular" entry, containing the pointer together with a type tag and
//   the marking bit, or
// - A freelist entry, tagged with the kFreeEntryTag and containing the index
//   of the next free entry, or
// - An evacuation entry, tagged with the kEvacuationEntryTag and containing
//   the address of the CppHeapPointerSlot referencing the entry that will be
//   evacuated into this entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTableEntry {
    // CppHeapPointerTable entries consist of a single pointer-sized word
    // containing a tag and marking bit together with the actual content.
    pub payload_: atomic_e0bc,
}

impl CppHeapPointerTableEntry {
    pub const IsWriteProtected: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme {
    pub _empty: u8,
}

impl CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme {
    pub const kMarkBit: usize = kCppHeapPointerMarkBit;

    pub const kTagShift: usize = kCppHeapPointerTagShift;

    pub const kTagMask: usize = kCppHeapPointerTagMask;

    pub const kPayloadShift: usize = kCppHeapPointerPayloadShift;

    pub const kPayloadMask: usize = !0;

    pub const kFreeEntryTag: CppHeapPointerTag = cpp_heap_pointer_tag::kFreeEntryTag;

    pub const kEvacuationEntryTag: CppHeapPointerTag = cpp_heap_pointer_tag::kEvacuationEntryTag;
}

impl CppHeapPointerTableEntry {
    pub const kTagAndMarkBitMask: usize = TaggedPayload_1ede::kTagAndMarkBitMask;

    #[inline]
    pub unsafe fn GetRawPayload(this: *const Self) -> TaggedPayload_1ede {
        __atomic_base_e7bb::load(&raw const (*this).payload_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn SetRawPayload(this: *mut Self, new_payload: TaggedPayload_1ede) {
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }
}

// *
// Trait used to implement table compaction for CppHeapPointerTableEntry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry {
    pub _empty: u8,
}

impl ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry {
    pub const kNullHandle: u32 = kNullCppHeapPointerHandle;
}

// *
// A table storing pointers to objects in the CppHeap
//
// This table is essentially a specialized version of the ExternalPointerTable
// used for CppHeap objects. It uses a different type tagging scheme which
// supports significantly more types and also supports type hierarchies. See
// the CppHeapPointerTag enum for more details.
//
// Apart from that, this table mostly behaves like the external pointer table
// and so uses a simple garbage collection algorithm to detect and free unused
// entries and also supports table compaction.
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTable {
    pub base: CompactibleExternalEntityTable_126c,
}

impl CppHeapPointerTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: CompactibleExternalEntityTable_126c::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTable_Space {
    pub base: CompactibleExternalEntityTable_126c_Space,
}

impl CppHeapPointerTable_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactibleExternalEntityTable_126c_Space::ctor(this as *mut CompactibleExternalEntityTable_126c_Space);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompactibleExternalEntityTable_126c_Space::dtor(this as *mut CompactibleExternalEntityTable_126c_Space);
    }
}
