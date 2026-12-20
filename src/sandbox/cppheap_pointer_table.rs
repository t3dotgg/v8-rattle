// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/cppheap-pointer-table-inl.h, src/sandbox/cppheap-pointer-table.cc, src/sandbox/cppheap-pointer-table.h

use crate::include::v8_internal::{
    TagRange, kCppHeapPointerIndexShift, kCppHeapPointerMarkBit, kCppHeapPointerPayloadShift, kCppHeapPointerTagMask,
    kCppHeapPointerTagShift, kMaxCppHeapPointers, kNullAddress, kNullCppHeapPointerHandle,
};
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_FreelistHead_0_a99c2, __atomic_base_e7bb, atomic_e0bc,
};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_fef81, reverse_iterator};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__tree::__tree_const_iterator_Segment_0c68;
use crate::lib::__vector::vector::__Cr_vector_Segment_b0ef8;
use crate::lib::set::__Cr_set_Segment_bc791;
use crate::src::base::iterator::Reversed_set_Segment_ref;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::sandbox::compactible_external_entity_table::{
    CompactibleExternalEntityTable, CompactibleExternalEntityTable_Space, EvacuateMarkMode, kCompactionAbortedMarker,
};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTable_Space};
use crate::src::sandbox::segmented_table::{SegmentedTable, SegmentedTableBase, SegmentedTable_FreelistHead};
use crate::src::sandbox::tagged_payload::TaggedPayload;

impl CppHeapPointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Make this entry a cpp heap pointer entry containing the given pointer
    /// tagged with the given tag.
    #[inline]
    pub unsafe fn MakePointerEntry(this: *mut Self, value: usize, tag: CppHeapPointerTag, mark_as_alive: bool) {
        // Top bits must be zero, otherwise we'd loose information when shifting.
        let mut new_payload = TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::new::<
            {
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kPayloadShift_764b9
            },
            {
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagShift_a41df
            },
        >(value, tag);
        if mark_as_alive {
            TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::SetMarkBit::<
                {
                    TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kMarkBit_72aad
                },
            >(&raw mut new_payload);
        }
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_release);
    }

    /// Load and untag the pointer stored in this entry.
    /// This entry must be a pointer entry.
    /// If the tag of the entry is not within the specified tag range, the
    /// resulting pointer will be invalid and cannot be dereferenced.
    #[inline]
    pub unsafe fn GetPointer(this: *const Self, tag_range: TagRange) -> usize {
        let payload = __atomic_base_e7bb::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_acquire,
        );
        payload.Untag_CppHeapPointerTagRange(tag_range)
    }

    /// Tag and store the given pointer in this entry.
    /// This entry must be a pointer entry.
    #[inline]
    pub unsafe fn SetPointer(this: *mut Self, value: usize, tag: CppHeapPointerTag) {
        // Top bits must be zero, otherwise we'd loose information when shifting.
        let mut old_payload = __atomic_base_e7bb::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        loop {
            let mut new_payload =
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::new::<
                    {
                        TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kPayloadShift_764b9
                    },
                    {
                        TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagShift_a41df
                    },
                >(value, tag);
            if old_payload.HasMarkBitSet::<{ TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kMarkBit_72aad }>() {
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::SetMarkBit::<{ TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kMarkBit_72aad }>(&raw mut new_payload);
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

    /// Invalidate the entry. Any access to a zapped entry will result in an
    /// invalid pointer that will crash upon dereference.
    #[inline]
    pub unsafe fn MakeZappedEntry(this: *mut Self) {
        let new_payload = TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::new::<
            {
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kPayloadShift_764b9
            },
            {
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagShift_a41df
            },
        >(kNullAddress, cpp_heap_pointer_tag::kZappedEntryTag);
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        const { assert!(kMaxCppHeapPointers <= u32::MAX as usize) };
        let new_payload = TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::new::<
            {
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kPayloadShift_764b9
            },
            {
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagShift_a41df
            },
        >(next_entry_index as usize, cpp_heap_pointer_tag::kFreeEntryTag);
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see TryAllocateEntryFromFreelist.
    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> __Cr_optional_15d95<u32> {
        let payload = __atomic_base_e7bb::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        payload.ExtractFreelistLink::<{ TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagMask_6fb1e }, { TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagShift_a41df }, { TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kFreeEntryTag_4f7b4 }, { TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kPayloadMask_55633 }, { TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kPayloadShift_764b9 }>()
    }

    /// Mark this entry as alive during table garbage collection. Returns true if
    /// the entry transitioned from un-marked to marked, and false otherwise.
    #[inline]
    pub unsafe fn Mark(this: *mut Self) -> bool {
        let mut old_payload = __atomic_base_e7bb::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        loop {
            if old_payload.HasMarkBitSet::<{ TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kMarkBit_72aad }>() {
                return false;
            }
            let mut new_payload = old_payload;
            TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::SetMarkBit::<
                {
                    TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kMarkBit_72aad
                },
            >(&raw mut new_payload);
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

    /// Make this entry an evacuation entry containing the address of the handle to
    /// the entry being evacuated.
    #[inline]
    pub unsafe fn MakeEvacuationEntry(this: *mut Self, handle_location: usize) {
        let new_payload = TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::new::<
            {
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kPayloadShift_764b9
            },
            {
                TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagShift_a41df
            },
        >(handle_location, cpp_heap_pointer_tag::kEvacuationEntryTag);
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    /// Copy the content of the provided entry into this entry.
    #[inline]
    pub unsafe fn CopyFrom(this: *mut Self, other: *const Self) {
        let payload = __atomic_base_e7bb::__Cr_load_memory_order_const_a0a8f(
            &raw const (*other).payload_.base,
            memory_order_relaxed,
        );
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, payload, memory_order_relaxed);
    }

    /// Move the content of this entry into the provided entry, possibly clearing
    /// the marking bit. Used during table compaction and during promotion.
    /// Invalidates the source entry.
    #[inline]
    pub unsafe fn Evacuate(this: *mut Self, dest: *mut Self, mode: EvacuateMarkMode) {
        let payload = __atomic_base_e7bb::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        // We expect to only evacuate entries containing external pointers.
        __atomic_base_e7bb::store(&raw mut (*dest).payload_.base, payload, memory_order_relaxed);
        // The destination entry takes ownership of the pointer.
        Self::MakeZappedEntry(this);
    }
}

impl CppHeapPointerTable {
    /// Retrieves the entry referenced by the given handle.
    ///
    /// The tag of the entry must be within the specified range of tags.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn Get(this: *const Self, handle: u32, tag_range: TagRange) -> usize {
        let index = Self::HandleToIndex(handle);
        CppHeapPointerTableEntry::GetPointer(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at_const(&raw const (*this).base.base.base, index),
            tag_range,
        )
    }

    /// Sets the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn Set(this: *mut Self, handle: u32, value: usize, tag: CppHeapPointerTag) {
        let index = Self::HandleToIndex(handle);
        CppHeapPointerTableEntry::SetPointer(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, index),
            value,
            tag,
        );
    }

    /// Allocates a new entry in the given space. The caller must provide the
    /// initial value and tag for the entry.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        space: *mut CppHeapPointerTable_Space,
        initial_value: usize,
        tag: CppHeapPointerTag,
    ) -> u32 {
        let index = CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::internal_AllocateEntry_Space_ptr_ca0c4(
            this as *mut CompactibleExternalEntityTable<CppHeapPointerTableEntry>,
            space as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
        );
        CppHeapPointerTableEntry::MakePointerEntry(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, index),
            initial_value,
            tag,
            ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::allocate_black(
                space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        let handle = Self::IndexToHandle(index);
        handle
    }

    /// Duplicates an entry, returning a handle to the new entry.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn DuplicateEntry(this: *mut Self, space: *mut CppHeapPointerTable_Space, handle: u32) -> u32 {
        let old_index = Self::HandleToIndex(handle);
        let new_index =
            CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::internal_AllocateEntry_Space_ptr_ca0c4(
                this as *mut CompactibleExternalEntityTable<CppHeapPointerTableEntry>,
                space as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
            );
        if new_index == 0 {
            return kNullCppHeapPointerHandle;
        }
        CppHeapPointerTableEntry::CopyFrom(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, new_index),
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, old_index),
        );
        Self::IndexToHandle(new_index)
    }

    /// Marks the specified entry as alive.
    ///
    /// If the space to which the entry belongs is currently being compacted, this
    /// may also mark the entry for evacuation for which the location of the
    /// handle is required. See the comments about the compaction algorithm for
    /// more details.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn Mark(this: *mut Self, space: *mut CppHeapPointerTable_Space, handle: u32, handle_location: usize) {
        // If the handle is null, it doesn't have an EPT entry; no mark is needed.
        if handle == kNullCppHeapPointerHandle {
            return;
        }
        let index = Self::HandleToIndex(handle);
        // Bail out in case the entry was already marked.
        if !CppHeapPointerTableEntry::Mark(SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(
            &raw mut (*this).base.base.base,
            index,
        )) {
            return;
        }
        // If the table is being compacted and the entry is inside the evacuation
        // area, then allocate and set up an evacuation entry for it. Only one such
        // entry must exist for any given `handle_location` which is ensured by
        // properly bailing out on marked entries above.
        CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::internal_MaybeCreateEvacuationEntry_Space_ptr_u32_usize_6d7ac(this as *mut CompactibleExternalEntityTable<CppHeapPointerTableEntry>, space as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>, index, handle_location);
    }

    #[inline]
    pub unsafe fn IsValidHandle(handle: u32) -> bool {
        let index = handle >> kCppHeapPointerIndexShift;
        handle == index << kCppHeapPointerIndexShift
    }

    #[inline]
    pub unsafe fn HandleToIndex(handle: u32) -> u32 {
        let index = handle >> kCppHeapPointerIndexShift;
        index
    }

    #[inline]
    pub unsafe fn IndexToHandle(index: u32) -> u32 {
        let handle = index << kCppHeapPointerIndexShift;
        handle
    }
}

impl CppHeapPointerTable_Space {
    #[inline]
    pub unsafe fn NotifyCppHeapPointerFieldInvalidated(this: *mut Self, field_address: usize) {
        CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::AddInvalidatedField(
            this as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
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
        let _guard = rt::scoped(LockGuard::<Mutex>::new(
            &raw mut (*(space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>)).mutex_,
        ));
        // Same for the invalidated fields mutex.
        let _invalidated_fields_guard =
            rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).base.invalidated_fields_mutex_));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        __Cr___atomic_base_FreelistHead_0_a99c2::store_FreelistHead(&raw mut (*(space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>)).freelist_head_.base, ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntryAllocationIsForbiddenMarker_56a23, memory_order_relaxed);
        // When compacting, we can compute the number of unused segments at the end of
        // the table and skip those during sweeping.
        let mut start_of_evacuation_area = <__Cr___atomic_base_65f19<u32>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*space).base.start_of_evacuation_area_.base.base,
            memory_order_relaxed,
        );
        let mut evacuation_was_successful = false;
        if CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::IsCompacting(
            space as *const CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
        ) {
            if CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::CompactingWasAborted(
                space as *const CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
            ) {
                // Extract the original start_of_evacuation_area value so that the
                // DCHECKs below and in TryResolveEvacuationEntryDuringSweeping work.
                start_of_evacuation_area &= !kCompactionAbortedMarker;
            } else {
                evacuation_was_successful = true;
            }
            CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::StopCompacting(
                space as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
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
        let range_1 = Reversed_set_Segment_ref::<CppHeapPointerTableEntry, 536870912>(
            &raw mut (*(space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>)).segments_,
        );
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_fef81::<CppHeapPointerTableEntry, 536870912>(begin_1, end_1) {
            let segment = *begin_1.__Cr_op_deref_const_72505();
            let segment_will_be_evacuated = evacuation_was_successful && segment.first_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db }>() >= start_of_evacuation_area;
            if CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::internal_SweepAndCompactSegment_Space_ptr_Segment_u32_bool_u32_ptr_u32_ptr_45bb5(this as *mut CompactibleExternalEntityTable<CppHeapPointerTableEntry>, space as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>, segment, start_of_evacuation_area, segment_will_be_evacuated, &raw mut current_freelist_head, &raw mut current_freelist_length) {
                __Cr_vector_Segment_b0ef8::__Cr_push_back_T_7444b(&raw mut segments_to_deallocate, segment);
            }
            reverse_iterator::<__tree_const_iterator_Segment_0c68>::__Cr_op_inc_1565f(&raw mut begin_1);
        }
        // We cannot deallocate the segments during the above loop, so do it now.
        for segment in rt::values(
            __Cr_vector_Segment_b0ef8::begin(&raw mut segments_to_deallocate).__i_,
            __Cr_vector_Segment_b0ef8::end(&raw mut segments_to_deallocate).__i_,
        ) {
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base.base.base, segment.base);
            __Cr_set_Segment_bc791::erase_Segment_ref(
                &raw mut (*(space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>)).segments_,
                &raw const segment,
            );
        }
        CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::ClearInvalidatedFields(
            space as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
        );
        let new_freelist = SegmentedTable_FreelistHead::<CppHeapPointerTableEntry, 536870912>::new_u32(
            current_freelist_head,
            current_freelist_length,
        );
        __Cr___atomic_base_FreelistHead_0_a99c2::store_FreelistHead(
            &raw mut (*(space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>))
                .freelist_head_
                .base,
            new_freelist,
            memory_order_release,
        );
        let num_live_entries = ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::capacity::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_c40f8 },
        >(space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>)
        .wrapping_sub(current_freelist_length);
        Histogram::AddSample(Counters::cppheap_pointers_count(counters), num_live_entries as i32);
        num_live_entries
    }

    /// Verifies that all entries in the given space are valid.
    ///
    /// In practice, this means that every active entry must point to a valid
    /// (e.g. not freed or corrupted) object of the expected type. As a general
    /// rule, the table must be in a consistent state (and so pass verification)
    /// whenever we can execute JS or Wasm code.
    pub unsafe fn Verify(this: *mut Self, isolate: *mut Isolate, space: *mut CppHeapPointerTable_Space) {
        ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_2ff2a(&raw mut (*this).base.base, space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>, CppHeapPointerTable_Verify_Lambda { this_: this });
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
        let payload = CppHeapPointerTableEntry::GetRawPayload(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*(*this).this_).base.base.base, index),
        );
        let tag = payload.ExtractTag::<{
            TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagMask_6fb1e
        }, {
            TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagShift_a41df
        }>();
        if tag == cpp_heap_pointer_tag::kFreeEntryTag
            || tag == cpp_heap_pointer_tag::kEvacuationEntryTag
            || tag == cpp_heap_pointer_tag::kZappedEntryTag
        {
            return;
        }
        let pointer = payload.Untag(tag);
        if pointer == kNullAddress {
            return;
        }
        // We don't know the C++ type of the referenced object, so we cannot do
        // much verification on it. What we can do is try to load the first byte of
        // the object (we assume we don't have zero-sized objects). This way, we
        // can at least detect issues like use-after-free on ASan builds.
    }
}

/// *
/// The entries of an CppHeapPointerTable.
///
/// Each entry consists of a single pointer-sized word containing the pointer,
/// the marking bit, and a type tag. An entry can either be:
/// - A "regular" entry, containing the pointer together with a type tag and
///   the marking bit, or
/// - A freelist entry, tagged with the kFreeEntryTag and containing the index
///   of the next free entry, or
/// - An evacuation entry, tagged with the kEvacuationEntryTag and containing
///   the address of the CppHeapPointerSlot referencing the entry that will be
///   evacuated into this entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTableEntry {
    /// CppHeapPointerTable entries consist of a single pointer-sized word
    /// containing a tag and marking bit together with the actual content.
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
    pub const kTagAndMarkBitMask: usize = TaggedPayload::<
        CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme,
    >::internal_kTagAndMarkBitMask_b1699;

    #[inline]
    pub unsafe fn GetRawPayload(
        this: *const Self,
    ) -> TaggedPayload<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme> {
        __atomic_base_e7bb::__Cr_load_memory_order_const_a0a8f(&raw const (*this).payload_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn SetRawPayload(
        this: *mut Self,
        new_payload: TaggedPayload<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>,
    ) {
        __atomic_base_e7bb::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }
}

//  We expect CppHeapPointerTable entries to consist of a single 64-bit word.
const _: () = assert!(size_of::<CppHeapPointerTableEntry>() == 8);

/// *
/// Trait used to implement table compaction for CppHeapPointerTableEntry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry {
    pub _empty: u8,
}

impl ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry {
    pub const kNullHandle: u32 = kNullCppHeapPointerHandle;
}

/// *
/// A table storing pointers to objects in the CppHeap
///
/// This table is essentially a specialized version of the ExternalPointerTable
/// used for CppHeap objects. It uses a different type tagging scheme which
/// supports significantly more types and also supports type hierarchies. See
/// the CppHeapPointerTag enum for more details.
///
/// Apart from that, this table mostly behaves like the external pointer table
/// and so uses a simple garbage collection algorithm to detect and free unused
/// entries and also supports table compaction.
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTable {
    pub base: CompactibleExternalEntityTable<CppHeapPointerTableEntry>,
}

impl CppHeapPointerTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTable_Space {
    pub base: CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
}

impl CppHeapPointerTable_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::ctor(
            this as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::dtor(
            this as *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
        );
    }
}
