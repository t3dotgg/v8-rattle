// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-pointer-table-inl.h, src/sandbox/external-pointer-table.cc, src/sandbox/external-pointer-table.h

use crate::include::v8_internal::{
    ExternalPointerTag, IsManagedExternalPointerType, TagRange, kExternalPointerEvacuationEntryTag,
    kExternalPointerFreeEntryTag, kExternalPointerIndexShift, kExternalPointerMarkBit, kExternalPointerPayloadMask,
    kExternalPointerTagMask, kExternalPointerTagShift, kExternalPointerZappedEntryTag, kMaxExternalPointers,
    kNullAddress, kNullExternalPointerHandle,
};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_FreelistHead_0_a5c3a, __atomic_base_42d4, atomic_26d2};
use crate::lib::__atomic::memory_order::{
    memory_order_acq_rel, memory_order_acquire, memory_order_relaxed, memory_order_release,
};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_fef81, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_pair_Segment_CompactionResult_1,
};
use crate::lib::__tree::__tree_const_iterator_Segment_007c;
use crate::lib::__utility::pair::pair_Segment_CompactionResult;
use crate::lib::__vector::vector::{
    __Cr_vector_Segment_1f246, vector_ElementOfImplCorpusType, vector_ExternalPointerRegistryEntry, vector_Stream,
};
use crate::lib::set::__Cr_set_Segment_6c00f;
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::copies::lib::set::swap_Segment_92de;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::read_only_spaces::ReadOnlyArtifacts;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::sandbox::compactible_external_entity_table::{
    CompactibleExternalEntityTable, CompactibleExternalEntityTable_Space,
    CompactibleExternalEntityTable_d881_CompactionResult, EvacuateMarkMode, evacuate_mark_mode,
};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTable_Space};
use crate::src::sandbox::segmented_table::{
    SegmentedTable, SegmentedTableBase, SegmentedTableBase_UnsealReadOnlySegmentScope, SegmentedTable_FreelistHead,
};
use crate::src::sandbox::tagged_payload::TaggedPayload;

impl ExternalPointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Make this entry an external pointer entry containing the given pointer
    /// tagged with the given tag.
    #[inline]
    pub unsafe fn MakeExternalPointerEntry(
        this: *mut Self,
        value: usize,
        tag: ExternalPointerTag,
        mark_as_alive: bool,
    ) {
        // The 2nd most significant byte must be empty as we store the tag in int.
        let mut new_payload = TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::new::<
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kPayloadShift_13cbe
            },
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930
            },
        >(value, tag);
        if mark_as_alive {
            TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::SetMarkBit::<
                {
                    TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b
                },
            >(&raw mut new_payload);
        }
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_release);
    }

    /// Load and untag the external pointer stored in this entry.
    /// This entry must be an external pointer entry.
    /// If the specified tag doesn't match the actual tag of this entry, the
    /// resulting pointer will be invalid and cannot be dereferenced.
    #[inline]
    pub unsafe fn GetExternalPointer(this: *const Self, tag_range: TagRange) -> usize {
        let payload = __atomic_base_42d4::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_acquire,
        );
        payload.Untag_ExternalPointerTagRange(tag_range)
    }

    /// Returns true if this entry contains an external pointer with the given tag.
    #[inline]
    pub unsafe fn HasExternalPointer(this: *const Self, tag_range: TagRange) -> bool {
        let payload = __atomic_base_42d4::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        payload.IsTaggedWithTagIn::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagMask_cbbd2 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930 }>(tag_range)
    }

    /// Exchanges the external pointer stored in this entry with the provided one.
    /// Returns the old external pointer. This entry must be an external pointer
    /// entry. If the provided tag doesn't match the tag of the old entry, the
    /// returned pointer will be invalid.
    #[inline]
    pub unsafe fn ExchangeExternalPointer(this: *mut Self, value: usize, tag: ExternalPointerTag) -> usize {
        // The 2nd most significant byte must be empty as we store the tag in int.
        let mut old_payload = __atomic_base_42d4::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        loop {
            let mut new_payload =
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::new::<
                    {
                        TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kPayloadShift_13cbe
                    },
                    {
                        TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930
                    },
                >(value, tag);
            if old_payload.HasMarkBitSet::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b }>() {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::SetMarkBit::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b }>(&raw mut new_payload);
            }
            if __atomic_base_42d4::compare_exchange_weak_memory_order(
                &raw mut (*this).payload_.base,
                &raw mut old_payload,
                new_payload,
                memory_order_release,
                memory_order_relaxed,
            ) {
                return old_payload.Untag_ExternalPointerTag(tag);
            }
        }
    }

    /// Tag and store the given external pointer in this entry.
    /// This entry must be an external pointer entry.
    #[inline]
    pub unsafe fn SetExternalPointer(this: *mut Self, value: usize, tag: ExternalPointerTag) {
        Self::ExchangeExternalPointer(this, value, tag);
    }

    /// Load the tag of the external pointer stored in this entry.
    /// This entry must be an external pointer entry.
    #[inline]
    pub unsafe fn GetExternalPointerTag(this: *const Self) -> ExternalPointerTag {
        let payload = __atomic_base_42d4::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        payload.ExtractTag::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagMask_cbbd2 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930 }>()
    }

    /// Returns the address of the managed resource contained in this entry or
    /// nullptr if this entry does not reference a managed resource.
    #[inline]
    pub unsafe fn ExtractManagedResourceOrNull(this: *const Self) -> usize {
        let payload = __atomic_base_42d4::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        let tag = payload.ExtractTag::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagMask_cbbd2 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930 }>();
        if IsManagedExternalPointerType(TagRange::new(tag)) {
            return payload.Untag_ExternalPointerTag(tag);
        }
        kNullAddress
    }

    /// Invalidate the entry. Any access to a zapped entry will result in an
    /// invalid pointer that will crash upon dereference.
    #[inline]
    pub unsafe fn MakeZappedEntry(this: *mut Self) {
        let new_payload = TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::new::<
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kPayloadShift_13cbe
            },
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930
            },
        >(kNullAddress, kExternalPointerZappedEntryTag);
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        // The next freelist entry is stored in the lower bits of the entry.
        const { assert!(kMaxExternalPointers <= u32::MAX as usize) };
        let new_payload = TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::new::<
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kPayloadShift_13cbe
            },
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930
            },
        >(next_entry_index as usize, kExternalPointerFreeEntryTag);
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see TryAllocateEntryFromFreelist.
    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> __Cr_optional_15d95<u32> {
        let payload = __atomic_base_42d4::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        payload.ExtractFreelistLink::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagMask_cbbd2 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kFreeEntryTag_f5229 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kPayloadMask_3c905 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kPayloadShift_13cbe }>()
    }

    /// Mark this entry as alive during table garbage collection. Returns true if
    /// the entry transitioned from un-marked to marked, and false otherwise.
    #[inline]
    pub unsafe fn Mark(this: *mut Self, tag_range: TagRange) -> bool {
        let mut old_payload = __atomic_base_42d4::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        loop {
            // Some entry types (e.g. ArrayBufferExtension) are managed and require that
            // the EPT mark bit and the speicifc type handling (e.g. marking an
            // ArrayBufferExtension) stay in sync.
            rt::check!(old_payload.IsTaggedWithTagIn::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagMask_cbbd2 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930 }>(tag_range), V8_Fatal, c"old_payload.IsTaggedWithTagIn(tag_range)");
            if old_payload.HasMarkBitSet::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b }>() {
                return false;
            }
            let mut new_payload = old_payload;
            TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::SetMarkBit::<
                {
                    TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b
                },
            >(&raw mut new_payload);
            if __atomic_base_42d4::compare_exchange_weak(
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
        let new_payload = TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::new::<
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kPayloadShift_13cbe
            },
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930
            },
        >(handle_location, kExternalPointerEvacuationEntryTag);
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    /// Move the content of this entry into the provided entry, possibly clearing
    /// the marking bit. Used during table compaction and during promotion.
    /// Invalidates the source entry.
    #[inline]
    pub unsafe fn Evacuate(this: *mut Self, dest: *mut Self, mode: EvacuateMarkMode) {
        let mut payload = __atomic_base_42d4::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        // We expect to only evacuate entries containing external pointers.
        match mode {
            evacuate_mark_mode::kLeaveUnmarked => {
                rt::check!(!payload.HasMarkBitSet::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b }>(), V8_Fatal, c"!payload.HasMarkBitSet()");
            }
            evacuate_mark_mode::kClearMark => {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::ClearMarkBit::<
                    {
                        TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b
                    },
                >(&raw mut payload);
            }
            _ => {}
        }
        __atomic_base_42d4::store(&raw mut (*dest).payload_.base, payload, memory_order_relaxed);
        // The destination entry takes ownership of the pointer.
        Self::MakeZappedEntry(this);
    }
}

impl ExternalPointerTable {
    /// Retrieves the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn Get(this: *const Self, handle: u32, tag_range: TagRange) -> usize {
        let index = Self::HandleToIndex(handle);
        ExternalPointerTableEntry::GetExternalPointer(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at_const(&raw const (*this).base.base.base, index),
            tag_range,
        )
    }

    /// Sets the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn Set(this: *mut Self, handle: u32, value: usize, tag: ExternalPointerTag) {
        let index = Self::HandleToIndex(handle);
        Self::FreeManagedResourceIfPresent(this, index);
        ExternalPointerTableEntry::SetExternalPointer(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, index),
            value,
            tag,
        );
    }

    /// Exchanges the entry referenced by the given handle with the given value,
    /// returning the previous value. The same tag is applied both to decode the
    /// previous value and encode the given value.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn Exchange(this: *mut Self, handle: u32, value: usize, tag: ExternalPointerTag) -> usize {
        let index = Self::HandleToIndex(handle);
        Self::FreeManagedResourceIfPresent(this, index);
        ExternalPointerTableEntry::ExchangeExternalPointer(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, index),
            value,
            tag,
        )
    }

    /// Retrieves the tag used for the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn GetTag(this: *const Self, handle: u32) -> ExternalPointerTag {
        let index = Self::HandleToIndex(handle);
        ExternalPointerTableEntry::GetExternalPointerTag(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at_const(&raw const (*this).base.base.base, index),
        )
    }

    /// Invalidates the entry referenced by the given handle.
    #[inline]
    pub unsafe fn Zap(this: *mut Self, handle: u32) {
        // Zapping the null entry is a nop. This is useful as we reset the handle of
        // managed resources to the kNullExternalPointerHandle when the entry is
        // deleted. See SweepAndCompact.
        if handle == kNullExternalPointerHandle {
            return;
        }
        let index = Self::HandleToIndex(handle);
        ExternalPointerTableEntry::MakeZappedEntry(SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
            &raw mut (*this).base.base.base,
            index,
        ));
    }

    /// Allocates a new entry in the given space. The caller must provide the
    /// initial value and tag for the entry.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        space: *mut ExternalPointerTable_Space,
        initial_value: usize,
        tag: ExternalPointerTag,
    ) -> u32 {
        let index = CompactibleExternalEntityTable::<ExternalPointerTableEntry>::internal_AllocateEntry_Space_ptr_8e4d5(
            this as *mut CompactibleExternalEntityTable<ExternalPointerTableEntry>,
            space as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
        );
        ExternalPointerTableEntry::MakeExternalPointerEntry(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, index),
            initial_value,
            tag,
            ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::allocate_black(
                space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            ),
        );
        let handle = Self::IndexToHandle(index);
        Self::TakeOwnershipOfManagedResourceIfNecessary(this, initial_value, handle, tag);
        handle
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
    pub unsafe fn Mark(
        this: *mut Self,
        space: *mut ExternalPointerTable_Space,
        handle: u32,
        handle_location: usize,
        tag_range: TagRange,
    ) {
        // If the handle is null, it doesn't have an EPT entry; no mark is needed.
        if handle == kNullExternalPointerHandle {
            return;
        }
        let index = Self::HandleToIndex(handle);
        // In legitimate execution, host objects only reference handles allocated in
        // their own EPT space (e.g. young host -> young space, old host -> old
        // space).
        //
        // Space membership is not security-critical for the sandbox as it merely
        // creates corruptions that can already appear by swapping around untrusted
        // handles.
        // Bail out in case the entry was already marked.
        if !ExternalPointerTableEntry::Mark(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, index),
            tag_range,
        ) {
            return;
        }
        // If the table is being compacted and the entry is inside the evacuation
        // area, then allocate and set up an evacuation entry for it. Only one such
        // entry must exist for any given `handle_location` which is ensured by
        // properly bailing out on marked entries above.
        CompactibleExternalEntityTable::<ExternalPointerTableEntry>::internal_MaybeCreateEvacuationEntry_Space_ptr_u32_usize_8a64e(this as *mut CompactibleExternalEntityTable<ExternalPointerTableEntry>, space as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>, index, handle_location);
    }

    /// Evacuate the specified entry from one space to another, updating the handle
    /// location in place and returning the valid evacuated handle.
    #[inline]
    pub unsafe fn Evacuate(
        this: *mut Self,
        from_space: *mut ExternalPointerTable_Space,
        to_space: *mut ExternalPointerTable_Space,
        handle: u32,
        handle_location: usize,
        mode: EvacuateMarkMode,
        tag_range: TagRange,
    ) -> u32 {
        rt::check!(Self::IsValidHandle(handle), V8_Fatal, c"IsValidHandle(handle)");
        // If the handle is null, it doesn't have an EPT entry; no evacuation is
        // needed.
        if handle == kNullExternalPointerHandle {
            return kNullExternalPointerHandle;
        }
        let from_index = Self::HandleToIndex(handle);
        // The handle may legitimately already point into old space.
        if !ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::Contains(
            from_space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
            from_index,
        ) {
            rt::check!(
                ExternalPointerTableEntry::HasExternalPointer(
                    SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
                        &raw mut (*this).base.base.base,
                        from_index
                    ),
                    tag_range
                ),
                V8_Fatal,
                c"at(from_index).HasExternalPointer(tag_range)"
            );
            return handle;
        }
        let mut old_payload =
            ExternalPointerTableEntry::GetRawPayload(SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
                &raw mut (*this).base.base.base,
                from_index,
            ));
        rt::check!(old_payload.IsTaggedWithTagIn::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagMask_cbbd2 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930 }>(tag_range), V8_Fatal, c"old_payload.IsTaggedWithTagIn(tag_range)");
        let to_index =
            CompactibleExternalEntityTable::<ExternalPointerTableEntry>::internal_AllocateEntry_Space_ptr_8e4d5(
                this as *mut CompactibleExternalEntityTable<ExternalPointerTableEntry>,
                to_space as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
            );
        let new_handle = Self::IndexToHandle(to_index);
        let zapped_payload = TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::new::<
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kPayloadShift_13cbe
            },
            {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930
            },
        >(kNullAddress, kExternalPointerZappedEntryTag);
        // In legitimate execution, handles and slots are 1:1, so exactly one thread
        // evacuates this entry. Atomically claim and zap the young entry. If multiple
        // handles point to the same entry (due to sandbox heap corruption), the CAS
        // fails and safely traps via SBXCHECK.
        rt::check!(
            __atomic_base_42d4::compare_exchange_strong(
                &raw mut (*SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
                    &raw mut (*this).base.base.base,
                    from_index
                ))
                .payload_
                .base,
                &raw mut old_payload,
                zapped_payload,
                memory_order_acq_rel
            ),
            V8_Fatal,
            c"at(from_index) .payload_.compare_exchange_strong(old_payload, zapped_payload, std::memory_order_acq_rel)"
        );
        match mode {
            evacuate_mark_mode::kLeaveUnmarked => {
                rt::check!(!old_payload.HasMarkBitSet::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b }>(), V8_Fatal, c"!old_payload.HasMarkBitSet()");
            }
            evacuate_mark_mode::kClearMark => {
                TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::ClearMarkBit::<
                    {
                        TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b
                    },
                >(&raw mut old_payload);
            }
            _ => {}
        }
        ExternalPointerTableEntry::SetRawPayload(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, to_index),
            old_payload,
        );
        let addr = ExternalPointerTableEntry::ExtractManagedResourceOrNull(SegmentedTable::<
            ExternalPointerTableEntry,
            536870912,
        >::at(
            &raw mut (*this).base.base.base, to_index
        ));
        if addr != 0 {
            let resource = addr as *mut ExternalPointerTable_ManagedResource;
            (*resource).ept_entry_ = new_handle;
        }
        AsAtomicImpl::<i32>::Relaxed_Store_u32(handle_location as *mut u32, new_handle);
        new_handle
    }

    #[inline]
    pub unsafe fn IsValidHandle(handle: u32) -> bool {
        let index = handle >> kExternalPointerIndexShift;
        handle == index << kExternalPointerIndexShift
    }

    #[inline]
    pub unsafe fn HandleToIndex(handle: u32) -> u32 {
        let index = handle >> kExternalPointerIndexShift;
        index
    }

    #[inline]
    pub unsafe fn IndexToHandle(index: u32) -> u32 {
        let handle = index << kExternalPointerIndexShift;
        handle
    }
}

impl ExternalPointerTable_Space {
    /// During table compaction, we may record the addresses of fields
    /// containing external pointer handles (if they are evacuation candidates).
    /// As such, if such a field is invalidated (for example because the host
    /// object is converted to another object type), we need to be notified of
    /// that. Note that we do not need to care about "re-validated" fields here:
    /// if an external pointer field is first converted to different kind of
    /// field, then again converted to a external pointer field, then it will be
    /// re-initialized, at which point it will obtain a new entry in the
    /// external pointer table which cannot be a candidate for evacuation.
    #[inline]
    pub unsafe fn NotifyExternalPointerFieldInvalidated(this: *mut Self, field_address: usize, tag_range: TagRange) {
        // We do not currently support invalidating fields containing managed
        // external pointers. If this is ever needed, we would probably need to free
        // the managed object here as we may otherwise fail to do so during sweeping.
        CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::AddInvalidatedField(
            this as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
            field_address,
        );
    }
}

impl ExternalPointerTable_ManagedResource {
    /// This method must be called before destroying the external resource.
    /// When the sandbox is enabled, it will take care of zapping its EPT entry.
    #[inline]
    pub unsafe fn ZapExternalPointerTableEntry(this: *mut Self) {
        if !(*this).owning_table_.is_null() {
            ExternalPointerTable::Zap((*this).owning_table_, (*this).ept_entry_);
        }
        (*this).ept_entry_ = kNullExternalPointerHandle;
    }

    /// Clears the EPT entry's pointer to kNullAddress while preserving its tag
    /// and mark bit, and unlinks this resource from the entry. Used when a
    /// resource is retired while its owning heap object may remain reachable.
    #[inline]
    pub unsafe fn ClearExternalPointerTableEntry(this: *mut Self) {
        if !(*this).owning_table_.is_null() && (*this).ept_entry_ != kNullExternalPointerHandle {
            let index = ExternalPointerTable::HandleToIndex((*this).ept_entry_);
            ExternalPointerTableEntry::SetExternalPointer(
                SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
                    &raw mut (*(*this).owning_table_).base.base.base,
                    index,
                ),
                kNullAddress,
                ExternalPointerTable::GetTag((*this).owning_table_, (*this).ept_entry_),
            );
        }
        (*this).ept_entry_ = kNullExternalPointerHandle;
    }
}

impl ExternalPointerTable {
    #[inline]
    pub unsafe fn TakeOwnershipOfManagedResourceIfNecessary(
        this: *mut Self,
        value: usize,
        handle: u32,
        tag: ExternalPointerTag,
    ) {
        if IsManagedExternalPointerType(TagRange::new(tag)) && value != kNullAddress {
            let resource = value as *mut ExternalPointerTable_ManagedResource;
            (*resource).owning_table_ = this;
            (*resource).ept_entry_ = handle;
        }
    }

    #[inline]
    pub unsafe fn FreeManagedResourceIfPresent(this: *mut Self, entry_index: u32) {
        // In the future, this would be where we actually delete the external
        // resource. Currently, the deletion still happens elsewhere, and so here we
        // instead set the resource's handle to the null handle so that the resource
        // does not attempt to zap its entry when it is eventually destroyed.
        let addr = ExternalPointerTableEntry::ExtractManagedResourceOrNull(SegmentedTable::<
            ExternalPointerTableEntry,
            536870912,
        >::at(
            &raw mut (*this).base.base.base,
            entry_index,
        ));
        if addr != 0 {
            let resource = addr as *mut ExternalPointerTable_ManagedResource;
            // This can currently only happen during snapshot stress mode as we cannot
            // normally serialized managed resources. In snapshot stress mode, the new
            // isolate will be destroyed and the old isolate (really, the old isolate's
            // external pointer table) therefore effectively retains ownership of the
            // resource. As such, we need to save and restore the relevant fields of
            // the external resource. Once the external pointer table itself destroys
            // the managed resource when freeing the corresponding table entry, this
            // workaround can be removed again.
            (*resource).ept_entry_ = kNullExternalPointerHandle;
        }
    }

    #[inline]
    pub unsafe fn RelocateManagedResourceIfPresent(this: *mut Self, old_index: u32, new_index: u32) {
        let addr = ExternalPointerTableEntry::ExtractManagedResourceOrNull(SegmentedTable::<
            ExternalPointerTableEntry,
            536870912,
        >::at(
            &raw mut (*this).base.base.base,
            new_index,
        ));
        if addr != 0 {
            let resource = addr as *mut ExternalPointerTable_ManagedResource;
            (*resource).ept_entry_ = Self::IndexToHandle(new_index);
        }
    }
}

impl ExternalEntityTableCompactionTraits_ExternalPointerTableEntry {
    #[inline]
    pub unsafe fn IsValidHandle(handle: u32) -> bool { ExternalPointerTable::IsValidHandle(handle) }

    #[inline]
    pub unsafe fn HandleToIndex(handle: u32) -> u32 { ExternalPointerTable::HandleToIndex(handle) }

    #[inline]
    pub unsafe fn IndexToHandle(index: u32) -> u32 { ExternalPointerTable::IndexToHandle(index) }

    pub unsafe fn FreeEntry_97ee(
        base_table: *mut CompactibleExternalEntityTable<ExternalPointerTableEntry>,
        index: u32,
    ) {
        let table = base_table as *mut ExternalPointerTable;
        ExternalPointerTable::FreeManagedResourceIfPresent(table, index);
    }

    pub unsafe fn RelocateAuxiliaryEntryData_3c81(
        base_table: *mut CompactibleExternalEntityTable<ExternalPointerTableEntry>,
        old_index: u32,
        new_index: u32,
    ) {
        let table = base_table as *mut ExternalPointerTable;
        ExternalPointerTable::RelocateManagedResourceIfPresent(table, old_index, new_index);
    }
}

impl ExternalPointerTable {
    /// Initializes all slots in the RO space from pre-existing artifacts.
    pub unsafe fn SetUpFromReadOnlyArtifacts(
        this: *mut Self,
        read_only_space: *mut ExternalPointerTable_Space,
        artifacts: *const ReadOnlyArtifacts,
    ) {
        let _unseal_scope =
            rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base.base.base));
        let range_1 = ReadOnlyArtifacts::external_pointer_registry(artifacts);
        for registry_entry in rt::each(
            vector_ExternalPointerRegistryEntry::begin_const(range_1).__i_,
            vector_ExternalPointerRegistryEntry::end_const(range_1).__i_,
        ) {
            let handle =
                Self::AllocateAndInitializeEntry(this, read_only_space, (*registry_entry).value, (*registry_entry).tag);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(handle, (*registry_entry).handle);
            rt::check!(_cmp, V8_Fatal, c"handle == registry_entry.handle");
        }
    }
}

/// An iterator over a set of sets of segments that returns a total ordering of
/// segments in highest to lowest address order.  This lets us easily build a
/// sorted singly-linked freelist.
///
/// When given a single set of segments, it's the same as iterating over
/// std::set<Segment> in reverse order.
///
/// With multiple segment sets, we still produce a total order.  Sets are
/// annotated so that we can associate some data with their segments.  This is
/// useful when evacuating the young ExternalPointerTable::Space into the old
/// generation in a major collection, as both spaces could have been compacting,
/// with different starts to the evacuation area.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentsIterator_Segment_CompactionResult {
    pub streams_: vector_Stream,
}

impl rt::Destroy for SegmentsIterator_Segment_CompactionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut SegmentsIterator_Segment_CompactionResult) {
        SegmentsIterator_Segment_CompactionResult::dtor(this)
    }
}

impl SegmentsIterator_Segment_CompactionResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Stream::__Cr_dtor_6810b(&raw mut (*this).streams_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { streams_: vector_Stream::new() } }

    #[inline]
    pub unsafe fn AddSegments(
        this: *mut Self,
        segments: *const __Cr_set_Segment_6c00f,
        data: CompactibleExternalEntityTable_d881_CompactionResult,
    ) {
        vector_Stream::emplace_back_4414(
            &raw mut (*this).streams_,
            __Cr_set_Segment_6c00f::rbegin_const(segments),
            __Cr_set_Segment_6c00f::rend_const(segments),
            data,
        );
    }

    #[inline]
    pub unsafe fn Next(
        this: *mut Self,
    ) -> __Cr_optional_695cf<pair_Segment_CompactionResult, __optional_move_base_pair_Segment_CompactionResult_1> {
        let mut stream: i32 = -1;
        let mut min_stream: i32 = -1;
        let mut result = __Cr_optional_695cf::<
            pair_Segment_CompactionResult,
            __optional_move_base_pair_Segment_CompactionResult_1,
        >::__Cr_new_9b70d();
        let mut begin_1 = vector_Stream::begin(&raw mut (*this).streams_);
        let end_1 = vector_Stream::end(&raw mut (*this).streams_);
        while !__Cr_op_eq_T_T_bc68b::<SegmentsIterator_Segment_CompactionResult_Stream>(begin_1, end_1) {
            let SegmentsIterator_Segment_CompactionResult_Stream { iter, end, mut data } = *begin_1.op_deref();
            stream = stream.wrapping_add(1);
            if __Cr_op_ne_T_T_222_fef81::<ExternalPointerTableEntry, 536870912>(iter, end) {
                let mut segment = *iter.__Cr_op_deref_const_72505();
                if !result.__Cr_to_bool_const_d0cc5()
                    || (*__Cr_optional_695cf::<
                        pair_Segment_CompactionResult,
                        __optional_move_base_pair_Segment_CompactionResult_1,
                    >::__Cr_value_06611(&raw mut result))
                    .first
                    .base
                    .op_lt(segment.base)
                {
                    min_stream = stream;
                    __Cr_optional_695cf::<
                        pair_Segment_CompactionResult,
                        __optional_move_base_pair_Segment_CompactionResult_1,
                    >::emplace_Segment_ref_813f(&raw mut result, &raw mut segment, &raw mut data);
                }
            }
            __wrap_iter::<*mut SegmentsIterator_Segment_CompactionResult_Stream>::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        if result.__Cr_to_bool_const_d0cc5() {
            reverse_iterator::<__tree_const_iterator_Segment_007c>::__Cr_op_post_inc_i32_a9c24(
                &raw mut (*vector_Stream::op_index(&raw mut (*this).streams_, min_stream as usize)).iter,
                0,
            );
            return result;
        }
        __Cr_optional_695cf::<pair_Segment_CompactionResult, __optional_move_base_pair_Segment_CompactionResult_1>::__Cr_new_9b70d()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentsIterator_Segment_CompactionResult_Stream {
    pub iter: reverse_iterator<__tree_const_iterator_Segment_007c>,
    pub end: reverse_iterator<__tree_const_iterator_Segment_007c>,
    pub data: CompactibleExternalEntityTable_d881_CompactionResult,
}

impl SegmentsIterator_Segment_CompactionResult_Stream {
    #[inline]
    pub unsafe fn new(
        iter: reverse_iterator<__tree_const_iterator_Segment_007c>,
        end: reverse_iterator<__tree_const_iterator_Segment_007c>,
        data: CompactibleExternalEntityTable_d881_CompactionResult,
    ) -> Self {
        Self { iter, end, data }
    }
}

impl ExternalPointerTable {
    /// Evacuate all segments from from_space to to_space, leaving from_space empty
    /// with an empty free list.  Then free unmarked entries, finishing compaction
    /// if it was running, and collecting freed entries onto to_space's free list.
    ///
    /// The from_space will be left empty with an empty free list.
    ///
    /// This method must only be called while mutator threads are stopped as it is
    /// not safe to allocate table entries while the table is being swept.
    ///
    /// SweepAndCompact is the same as EvacuateAndSweepAndCompact, except without
    /// the evacuation phase.
    ///
    /// Sweep is the same as SweepAndCompact, but assumes that compaction was not
    /// running.
    ///
    /// Returns the number of live entries after sweeping.
    pub unsafe fn EvacuateAndSweepAndCompact(
        this: *mut Self,
        space: *mut ExternalPointerTable_Space,
        from_space: *mut ExternalPointerTable_Space,
        counters: *mut Counters,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(
            &raw mut (*(space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>)).mutex_,
        ));
        // Same for the invalidated fields mutex.
        let _invalidated_fields_guard =
            rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).base.invalidated_fields_mutex_));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        __Cr___atomic_base_FreelistHead_0_a5c3a::store_FreelistHead(&raw mut (*(space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>)).freelist_head_.base, ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntryAllocationIsForbiddenMarker_b3aba, memory_order_relaxed);
        let mut segments_iter = SegmentsIterator_Segment_CompactionResult::new();
        let _segments_iter = rt::guard(&raw mut segments_iter);
        let counter = Counters::external_pointer_table_compaction_outcome(counters);
        let space_compaction = CompactibleExternalEntityTable::<ExternalPointerTableEntry>::FinishCompaction(
            this as *mut CompactibleExternalEntityTable<ExternalPointerTableEntry>,
            space as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
            counter,
        );
        SegmentsIterator_Segment_CompactionResult::AddSegments(
            &raw mut segments_iter,
            &raw const (*(space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>)).segments_,
            space_compaction,
        );
        // If from_space is present, take its segments and add them to the sweep
        // iterator.  Wait until after the sweep to actually give from_space's
        // segments to the other space, to avoid invalidating the iterator.
        rt::local!(from_space_segments, __Cr_set_Segment_6c00f);
        __Cr_set_Segment_6c00f::ctor(from_space_segments);
        let _from_space_segments = rt::guard(from_space_segments);
        if !from_space.is_null() {
            let _from_space_guard = rt::scoped(LockGuard::<Mutex>::new(
                &raw mut (*(from_space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>)).mutex_,
            ));
            let _from_space_invalidated_fields_guard =
                rt::scoped(LockGuard::<Mutex>::new(&raw mut (*from_space).base.invalidated_fields_mutex_));
            swap_Segment_92de(
                &raw mut (*(from_space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>))
                    .segments_,
                from_space_segments,
            );
            let from_space_compaction = CompactibleExternalEntityTable::<ExternalPointerTableEntry>::FinishCompaction(
                this as *mut CompactibleExternalEntityTable<ExternalPointerTableEntry>,
                from_space as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
                counter,
            );
            SegmentsIterator_Segment_CompactionResult::AddSegments(
                &raw mut segments_iter,
                from_space_segments,
                from_space_compaction,
            );
            let empty_freelist = SegmentedTable_FreelistHead::<ExternalPointerTableEntry, 536870912>::new();
            __Cr___atomic_base_FreelistHead_0_a5c3a::store_FreelistHead(
                &raw mut (*(from_space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>))
                    .freelist_head_
                    .base,
                empty_freelist,
                memory_order_relaxed,
            );
            for field in rt::values(
                vector_ElementOfImplCorpusType::begin(&raw mut (*from_space).base.invalidated_fields_).__i_,
                vector_ElementOfImplCorpusType::end(&raw mut (*from_space).base.invalidated_fields_).__i_,
            ) {
                vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(
                    &raw mut (*space).base.invalidated_fields_,
                    field,
                );
            }
            CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::ClearInvalidatedFields(
                from_space as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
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
        let mut segments_to_deallocate = __Cr_vector_Segment_1f246::new();
        let _segments_to_deallocate = rt::guard(&raw mut segments_to_deallocate);
        loop {
            let mut current = SegmentsIterator_Segment_CompactionResult::Next(&raw mut segments_iter);
            if !current.__Cr_to_bool_const_d0cc5() {
                break;
            }
            let segment = (*__Cr_optional_695cf::<
                pair_Segment_CompactionResult,
                __optional_move_base_pair_Segment_CompactionResult_1,
            >::__Cr_op_arrow_ac7cb(&raw mut current))
            .first;
            let compaction = (*__Cr_optional_695cf::<
                pair_Segment_CompactionResult,
                __optional_move_base_pair_Segment_CompactionResult_1,
            >::__Cr_op_arrow_ac7cb(&raw mut current))
            .second;
            let segment_will_be_evacuated = compaction.success && segment.first_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 }>() >= compaction.start_of_evacuation_area;
            if CompactibleExternalEntityTable::<ExternalPointerTableEntry>::internal_SweepAndCompactSegment_Space_ptr_Segment_u32_bool_u32_ptr_u32_ptr_cbf9a(this as *mut CompactibleExternalEntityTable<ExternalPointerTableEntry>, space as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>, segment, compaction.start_of_evacuation_area, segment_will_be_evacuated, &raw mut current_freelist_head, &raw mut current_freelist_length) {
                __Cr_vector_Segment_1f246::__Cr_push_back_T_7444b(&raw mut segments_to_deallocate, segment);
            }
        }
        __Cr_set_Segment_6c00f::merge_less_Segment(
            &raw mut (*(space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>)).segments_,
            from_space_segments,
        );
        // We cannot deallocate the segments during the above loop, so do it now.
        for segment in rt::values(
            __Cr_vector_Segment_1f246::begin(&raw mut segments_to_deallocate).__i_,
            __Cr_vector_Segment_1f246::end(&raw mut segments_to_deallocate).__i_,
        ) {
            // Ensure any managed resources in deallocated segments are freed even if
            // their evacuation bailed out.
            let mut i = segment.last_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 }>();
            while i >= segment.first_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 }>() {
                Self::FreeManagedResourceIfPresent(this, i);
                i = i.wrapping_sub(1);
            }
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base.base.base, segment.base);
            __Cr_set_Segment_6c00f::erase_Segment_ref(
                &raw mut (*(space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>)).segments_,
                &raw const segment,
            );
        }
        CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::ClearInvalidatedFields(
            space as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
        );
        let new_freelist = SegmentedTable_FreelistHead::<ExternalPointerTableEntry, 536870912>::new_u32(
            current_freelist_head,
            current_freelist_length,
        );
        __Cr___atomic_base_FreelistHead_0_a5c3a::store_FreelistHead(
            &raw mut (*(space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>))
                .freelist_head_
                .base,
            new_freelist,
            memory_order_release,
        );
        let num_live_entries = ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::capacity::<
            { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_3e019 },
        >(space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>)
        .wrapping_sub(current_freelist_length);
        Histogram::AddSample(Counters::external_pointers_count(counters), num_live_entries as i32);
        num_live_entries
    }

    pub unsafe fn SweepAndCompact(
        this: *mut Self,
        space: *mut ExternalPointerTable_Space,
        counters: *mut Counters,
    ) -> u32 {
        Self::EvacuateAndSweepAndCompact(this, space, std::ptr::null_mut::<ExternalPointerTable_Space>(), counters)
    }

    pub unsafe fn Sweep(this: *mut Self, space: *mut ExternalPointerTable_Space, counters: *mut Counters) -> u32 {
        Self::SweepAndCompact(this, space, counters)
    }

    /// Verifies that all entries in the given space are valid.
    ///
    /// In practice, this means that every active entry must point to a valid
    /// (e.g. not freed or corrupted) object of the expected type. As a general
    /// rule, the table must be in a consistent state (and so pass verification)
    /// whenever we can execute JS or Wasm code.
    pub unsafe fn Verify(this: *mut Self, isolate: *mut Isolate, space: *mut ExternalPointerTable_Space) {
        ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_3ff99(&raw mut (*this).base.base, space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>, ExternalPointerTable_Verify_Lambda { this_: this });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTable_Verify_Lambda {
    pub this_: *mut ExternalPointerTable,
}

impl ExternalPointerTable_Verify_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        let payload = ExternalPointerTableEntry::GetRawPayload(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(&raw mut (*(*this).this_).base.base.base, index),
        );
        let tag = payload.ExtractTag::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagMask_cbbd2 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930 }>();
        if tag == kExternalPointerFreeEntryTag
            || tag == kExternalPointerEvacuationEntryTag
            || tag == kExternalPointerZappedEntryTag
        {
            return;
        }
        let pointer = payload.Untag_ExternalPointerTag(tag);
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
/// The entries of an ExternalPointerTable.
///
/// Each entry consists of a single pointer-sized word containing the external
/// pointer, the marking bit, and a type tag. An entry can either be:
/// - A "regular" entry, containing the external pointer together with a type
///   tag and the marking bit in the unused upper bits, or
/// - A freelist entry, tagged with the kExternalPointerFreeEntryTag and
///   containing the index of the next free entry in the lower 32 bits, or
/// - An evacuation entry, tagged with the kExternalPointerEvacuationEntryTag
///   and containing the address of the ExternalPointerSlot referencing the
///   entry that will be evacuated into this entry. See the compaction
///   algorithm overview for more details about these entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTableEntry {
    /// ExternalPointerTable entries consist of a single pointer-sized word
    /// containing a tag and marking bit together with the actual content (e.g. an
    /// external pointer).
    pub payload_: atomic_26d2,
}

impl ExternalPointerTableEntry {
    pub const IsWriteProtected: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme {
    pub _empty: u8,
}

impl ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme {
    pub const kMarkBit: usize = kExternalPointerMarkBit;

    pub const kTagShift: usize = kExternalPointerTagShift;

    pub const kTagMask: usize = kExternalPointerTagMask;

    pub const kPayloadMask: usize = kExternalPointerPayloadMask;

    pub const kPayloadShift: usize = 0;

    pub const kFreeEntryTag: ExternalPointerTag = kExternalPointerFreeEntryTag;

    pub const kEvacuationEntryTag: ExternalPointerTag = kExternalPointerEvacuationEntryTag;
}

impl ExternalPointerTableEntry {
    pub const kTagAndMarkBitMask: usize = TaggedPayload::<
        ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme,
    >::internal_kTagAndMarkBitMask_819d8;

    #[inline]
    pub unsafe fn GetRawPayload(
        this: *const Self,
    ) -> TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme> {
        __atomic_base_42d4::__Cr_load_memory_order_const_a0a8f(&raw const (*this).payload_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn SetRawPayload(
        this: *mut Self,
        new_payload: TaggedPayload<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>,
    ) {
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }
}

//  We expect ExternalPointerTable entries to consist of a single 64-bit word.
const _: () = assert!(size_of::<ExternalPointerTableEntry>() == 8);

/// *
/// Trait used to implement table compaction for ExternalPointerTableEntry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTableCompactionTraits_ExternalPointerTableEntry {
    pub _empty: u8,
}

impl ExternalEntityTableCompactionTraits_ExternalPointerTableEntry {
    pub const kNullHandle: u32 = kNullExternalPointerHandle;
}

/// *
/// A table storing pointers to objects outside the V8 heap.
///
/// When V8_ENABLE_SANDBOX, its primary use is for pointing to objects outside
/// the sandbox, as described below.
/// When V8_COMPRESS_POINTERS, external pointer tables are used to store all
/// tagged external pointer fields as 32-bit handles, reducing object size and
/// easing alignment requirements in heap object fields via indirection.
///
/// A table's role for the V8 Sandbox:
/// --------------------------------
/// An external pointer table provides the basic mechanisms to ensure
/// memory-safe access to objects located outside the sandbox, but referenced
/// from within it. When an external pointer table is used, objects located
/// inside the sandbox reference outside objects through indices into the table.
///
/// Type safety can be ensured by using type-specific tags for the external
/// pointers. These tags will be ORed into the unused top bits of the pointer
/// when storing them and will be ANDed away when loading the pointer later
/// again. If a pointer of the wrong type is accessed, some of the top bits will
/// remain in place, rendering the pointer inaccessible.
///
/// Temporal memory safety is achieved through garbage collection of the table,
/// which ensures that every entry is either an invalid pointer or a valid
/// pointer pointing to a live object.
///
/// Spatial memory safety can, if necessary, be ensured either by storing the
/// size of the referenced object together with the object itself outside the
/// sandbox, or by storing both the pointer and the size in one (double-width)
/// table entry.
///
/// Table memory management:
/// ------------------------
/// The garbage collection algorithm works as follows:
/// - One bit of every entry is reserved for the marking bit.
/// - Every store to an entry automatically sets the marking bit when ORing
///   with the tag. This avoids the need for write barriers.
/// - Every load of an entry automatically removes the marking bit when ANDing
///   with the inverted tag.
/// - When the GC marking visitor finds a live object with an external pointer,
///   it marks the corresponding entry as alive through Mark(), which sets the
///   marking bit using an atomic CAS operation.
/// - When marking is finished, SweepAndCompact() iterates over a Space once
///   while the mutator is stopped and builds a freelist from all dead entries
///   while also possibly clearing the marking bit from any live entry.
///
/// Generational collection for tables:
/// -----------------------------------
/// Young-generation objects with external pointer slots allocate their
/// ExternalPointerTable entries in a spatially partitioned young external
/// pointer space.  There are two different mechanisms:
/// - When using the semi-space nursery, promoting an object evacuates its EPT
///   entries to the old external pointer space.
/// - For the in-place MinorMS nursery, possibly-concurrent marking populates
///   the SURVIVOR_TO_EXTERNAL_POINTER remembered sets.  In the pause, promoted
///   objects use this remembered set to evacuate their EPT entries to the old
///   external pointer space.  Survivors have their EPT entries are left in
///   place.
/// In a full collection, segments from the young EPT space are eagerly promoted
/// during the pause, leaving the young generation empty.
///
/// Table compaction:
/// -----------------
/// Additionally, the external pointer table supports compaction.
/// For details about the compaction algorithm see the
/// CompactibleExternalEntityTable class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTable {
    pub base: CompactibleExternalEntityTable<ExternalPointerTableEntry>,
}

impl ExternalPointerTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: CompactibleExternalEntityTable::<ExternalPointerTableEntry>::new() } }
}

/// The Spaces used by an ExternalPointerTable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTable_Space {
    pub base: CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
}

impl ExternalPointerTable_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::ctor(
            this as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::dtor(
            this as *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
        );
    }

    /// Not atomic.  Mutators and concurrent marking must be paused.
    #[inline]
    pub unsafe fn AssertEmpty(this: *mut Self) {
        rt::check!(
            __Cr_set_Segment_6c00f::__Cr_empty_const_bcfa1(
                &raw const (*(this as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>)).segments_
            ),
            V8_Fatal,
            c"segments_.empty()"
        );
    }
}

/// A resource outside of the V8 heap whose lifetime is tied to something
/// inside the V8 heap. This class makes that relationship explicit.
///
/// Knowing about such objects is important for the sandbox to guarantee
/// memory safety. In particular, it is necessary to prevent issues where the
/// external resource is destroyed before the entry in the
/// ExternalPointerTable (EPT) that references it is freed. In that case, the
/// EPT entry would then contain a dangling pointer which could be abused by
/// an attacker to cause a use-after-free outside of the sandbox.
///
/// Currently, this is solved by remembering the EPT entry in the external
/// object and zapping/invalidating it when the resource is destroyed. An
/// alternative approach that might be preferable in the future would be to
/// destroy the external resource only when the EPT entry is freed. This would
/// avoid the need to manually keep track of the entry, for example.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTable_ManagedResource {
    pub owning_table_: *mut ExternalPointerTable,
    pub ept_entry_: u32,
}

impl ExternalPointerTable_ManagedResource {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { owning_table_: std::ptr::null_mut::<ExternalPointerTable>(), ept_entry_: kNullExternalPointerHandle }
    }
}
