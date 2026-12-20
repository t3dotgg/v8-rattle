// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-table-inl.h, src/sandbox/trusted-pointer-table.cc, src/sandbox/trusted-pointer-table.h

use crate::include::v8_internal::{
    TagRange, kNullAddress, kNullTrustedPointerHandle, kTrustedPointerHandleShift, kTrustedPointerTableEntrySize,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__atomic_base_0b20, atomic_c8a1};
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::vector_TrustedPointerRegistryEntry;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::copies::base::logging::CmpEQImpl_5d94;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::mark_compact::MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlyArtifacts;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, Is_HeapObject_Object};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTable_Space};
use crate::src::sandbox::sandbox::OutsideSandbox;
use crate::src::sandbox::segmented_table::{SegmentedTable, SegmentedTableBase_UnsealReadOnlySegmentScope};
use crate::src::sandbox::tagged_payload::TaggedPayload;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_tag::{
    IsTrustedSpaceMigrationInProgressForObjectsWithTag, TrustedPointerTag, TrustedPointerTagFromInstanceType,
    kAllTrustedPointerTagsIncludingUnpublished, kCodeTrustedPointerTag, kTrustedPointerEvacuationEntryTag,
    kTrustedPointerFreeEntryTag, kTrustedPointerNullTag, kTrustedPointerTableMarkBit, kTrustedPointerTablePayloadMask,
    kTrustedPointerTablePayloadShift, kTrustedPointerTableTagMask, kTrustedPointerTableTagShift,
    kTrustedPointerZappedEntryTag, kUncompiledDataTrustedPointerTag, kUnpublishedTrustedPointerTag,
};

impl TrustedPointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Make this entry a "regular" entry, containing an absolute pointer to a
    /// TrustedObject.
    #[inline]
    pub unsafe fn MakeTrustedPointerEntry(
        this: *mut Self,
        pointer: usize,
        tag: TrustedPointerTag,
        mark_as_alive: bool,
    ) {
        let mut payload = TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::new::<
            { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kPayloadShift_f19e0 },
            { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d },
        >(pointer, tag);
        if mark_as_alive {
            TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::SetMarkBit::<
                { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kMarkBit_9e23b },
            >(&raw mut payload);
        }
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, payload, memory_order_release);
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        let payload = TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::new::<
            { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kPayloadShift_f19e0 },
            { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d },
        >(next_entry_index as usize, kTrustedPointerFreeEntryTag);
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, payload, memory_order_relaxed);
    }

    /// Make this entry a zapped entry. Zapped entries contain invalid pointers.
    #[inline]
    pub unsafe fn MakeZappedEntry(this: *mut Self) {
        let payload = TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::new::<
            { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kPayloadShift_f19e0 },
            { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d },
        >(kNullAddress, kTrustedPointerZappedEntryTag);
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, payload, memory_order_relaxed);
    }

    /// Retrieve the pointer stored in this entry. This entry must be tagged with
    /// the given tag, otherwise an inaccessible pointer will be returned.
    /// This entry must not be a freelist entry.
    #[inline]
    pub unsafe fn GetPointer(this: *const Self, tag_range: TagRange) -> usize {
        __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(&raw const (*this).payload_.base, memory_order_acquire)
            .Untag_TrustedPointerTagRange(tag_range)
    }

    /// Store the given pointer in this entry while preserving the marking state.
    /// This entry must not be a freelist entry.
    #[inline]
    pub unsafe fn SetPointer(this: *mut Self, pointer: usize, tag: TrustedPointerTag) {
        // Currently, this method is only used when the mark bit is unset. If this
        // ever changes, we'd need to check the marking state of the old entry and
        // set the marking state of the new entry accordingly.
        let new_payload = TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::new::<
            { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kPayloadShift_f19e0 },
            { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d },
        >(pointer, tag);
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, new_payload, memory_order_release);
    }

    /// Returns true if this entry contains a pointer with the given tag.
    #[inline]
    pub unsafe fn HasPointer(this: *const Self, tag_range: TagRange) -> bool {
        let payload = __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_acquire,
        );
        if !payload.ContainsPointer() {
            return false;
        }
        payload.IsTaggedWithTagIn::<{ TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagMask_bf561 }, { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d }>(tag_range)
    }

    /// Returns the payload if the tag matches either {tag_range} or
    /// {kUnpublishedTrustedPointerTag}.
    #[inline]
    pub unsafe fn GetMaybeUnpublished(this: *const Self, tag_range: TagRange) -> usize {
        let payload = __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_acquire,
        );
        if payload.IsTaggedWithTagIn::<{ TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagMask_bf561 }, { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d }>(TagRange::new(kUnpublishedTrustedPointerTag)) {
            return payload.Untag_TrustedPointerTag(kUnpublishedTrustedPointerTag);
        }
        payload.Untag_TrustedPointerTagRange(tag_range)
    }

    /// Returns kNullAddress if this entry is unpublished, otherwise checks that
    /// the payload matches {tag_range} and returns it.
    #[inline]
    pub unsafe fn GetIfPublished(this: *const Self, tag_range: TagRange) -> usize {
        let payload = __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_acquire,
        );
        if payload.IsTaggedWithTagIn::<{ TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagMask_bf561 }, { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d }>(TagRange::new(kUnpublishedTrustedPointerTag)) {
            return kNullAddress;
        }
        payload.Untag_TrustedPointerTagRange(tag_range)
    }

    /// Returns the tag of this entry.
    #[inline]
    pub unsafe fn GetTag(this: *const Self) -> TrustedPointerTag {
        __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(&raw const (*this).payload_.base, memory_order_relaxed).ExtractTag::<{ TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagMask_bf561 }, { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d }>()
    }

    /// Unpublish this entry by setting its tag to kUnpublishedTrustedPointerTag.
    /// This way, the entry (and the object referenced by it) will not be
    /// accessible from within the sandbox.
    #[inline]
    pub unsafe fn Unpublish(this: *mut Self) {
        let mut old_payload = __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        let mut new_payload = old_payload;
        loop {
            new_payload = old_payload;
            TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::SetTag(
                &raw mut new_payload,
                kUnpublishedTrustedPointerTag,
            );
            if __atomic_base_0b20::compare_exchange_weak_memory_order(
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

    /// Publish a currently unpublished entry by setting its tag to the given one.
    #[inline]
    pub unsafe fn Publish(this: *mut Self, tag: TrustedPointerTag) {
        let mut old_payload = __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        let mut new_payload = old_payload;
        loop {
            rt::check!(
                old_payload.IsTaggedWith::<{
                    TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagMask_bf561
                }, {
                    TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d
                }>(kUnpublishedTrustedPointerTag),
                V8_Fatal,
                c"old_payload.IsTaggedWith(kUnpublishedTrustedPointerTag)"
            );
            new_payload = old_payload;
            TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::SetTag(&raw mut new_payload, tag);
            if __atomic_base_0b20::compare_exchange_weak_memory_order(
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

    /// Returns true if this entry is a freelist entry.
    #[inline]
    pub unsafe fn IsFreelistEntry(this: *const Self) -> bool {
        let payload = __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        payload.ContainsFreelistLink()
    }

    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see TryAllocateEntryFromFreelist.
    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> __Cr_optional_15d95<u32> {
        __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(&raw const (*this).payload_.base, memory_order_relaxed).ExtractFreelistLink::<{ TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagMask_bf561 }, { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagShift_0bc9d }, { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kFreeEntryTag_fd41d }, { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kPayloadMask_4b716 }, { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kPayloadShift_f19e0 }>()
    }

    /// Mark this entry as alive during garbage collection.
    #[inline]
    pub unsafe fn Mark(this: *mut Self) {
        let mut old_payload = __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        while !old_payload.HasMarkBitSet::<{ TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kMarkBit_9e23b }>() {
            let mut new_payload = old_payload;
            TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::SetMarkBit::<{ TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kMarkBit_9e23b }>(&raw mut new_payload);
            if __atomic_base_0b20::compare_exchange_weak(&raw mut (*this).payload_.base, &raw mut old_payload, new_payload, memory_order_relaxed) {
                break;
            }
        }
    }

    /// Unmark this entry during sweeping.
    #[inline]
    pub unsafe fn Unmark(this: *mut Self) {
        let mut payload = __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).payload_.base,
            memory_order_relaxed,
        );
        TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::ClearMarkBit::<
            { TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kMarkBit_9e23b },
        >(&raw mut payload);
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, payload, memory_order_relaxed);
    }

    /// Test whether this entry is currently marked as alive.
    #[inline]
    pub unsafe fn IsMarked(this: *const Self) -> bool {
        __atomic_base_0b20::__Cr_load_memory_order_const_a0a8f(&raw const (*this).payload_.base, memory_order_relaxed).HasMarkBitSet::<{ TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kMarkBit_9e23b }>()
    }
}

impl TrustedPointerTable {
    /// Retrieves the content of the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn Get(this: *const Self, handle: u32, tag_range: TagRange) -> usize {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::GetPointer(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at_const(&raw const (*this).base.base, index),
            tag_range,
        )
    }

    /// Allows kUnpublishedTrustedPointerTag in addition to the specified {tag}.
    #[inline]
    pub unsafe fn GetMaybeUnpublished(this: *const Self, handle: u32, tag_range: TagRange) -> usize {
        let index = Self::HandleToIndex(this, handle);
        let entry = SegmentedTable::<TrustedPointerTableEntry, 67108864>::at_const(&raw const (*this).base.base, index);
        TrustedPointerTableEntry::GetMaybeUnpublished(entry, tag_range)
    }

    /// Returns kNullAddress if the entry is unpublished.
    #[inline]
    pub unsafe fn GetIfPublished(this: *const Self, handle: u32, tag_range: TagRange) -> usize {
        TrustedPointerTableEntry::GetIfPublished(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at_const(
                &raw const (*this).base.base,
                Self::HandleToIndex(this, handle),
            ),
            tag_range,
        )
    }

    /// Sets the content of the entry referenced by the given handle. Will preserve
    /// the currently set tag.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn Update(this: *mut Self, handle: u32, pointer: usize) {
        let index = Self::HandleToIndex(this, handle);
        let tag = TrustedPointerTableEntry::GetTag(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            &raw mut (*this).base.base,
            index,
        ));
        Self::Validate(this, pointer, tag);
        TrustedPointerTableEntry::SetPointer(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*this).base.base, index),
            pointer,
            tag,
        );
    }

    /// Allocates a new entry in the table and initialize it.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
        pointer: usize,
        tag: TrustedPointerTag,
        scope: *mut TrustedPointerPublishingScope,
    ) -> u32 {
        Self::Validate(this, pointer, tag);
        let index = ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::internal_AllocateEntry_Space_ptr_e6ae3(
            this as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            space,
        );
        TrustedPointerTableEntry::MakeTrustedPointerEntry(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*this).base.base, index),
            pointer,
            tag,
            ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::allocate_black(space),
        );
        if !scope.is_null() {
            TrustedPointerPublishingScope::TrackPointer(
                scope,
                SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*this).base.base, index),
            );
        }
        Self::IndexToHandle(this, index)
    }

    /// Marks the specified entry as alive.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn Mark(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
        handle: u32,
    ) {
        // The null entry is immortal and immutable, so no need to mark it as alive.
        if handle == kNullTrustedPointerHandle {
            return;
        }
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::Mark(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            &raw mut (*this).base.base,
            index,
        ));
    }

    /// Zaps the content of the entry referenced by the given handle.
    ///
    /// Accessing a zapped entry will return an invalid pointer.
    #[inline]
    pub unsafe fn Zap(this: *mut Self, handle: u32) {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::MakeZappedEntry(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            &raw mut (*this).base.base,
            index,
        ));
    }

    /// Publish the entry referenced by the given handle.
    ///
    /// The specified entry must currently be unpublished, and is therefore
    /// inaccessible from within the sandbox. Calling this method will make the
    /// entry accessible.
    #[inline]
    pub unsafe fn Publish(this: *mut Self, handle: u32, tag: TrustedPointerTag) {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::Publish(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*this).base.base, index),
            tag,
        );
    }

    /// Undo earlier publishing, making the entry inaccessible.
    #[inline]
    pub unsafe fn Unpublish(this: *mut Self, handle: u32) {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::Unpublish(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            &raw mut (*this).base.base,
            index,
        ));
    }

    /// Checks whether the given entry currently has the "unpublished" tag.
    #[inline]
    pub unsafe fn IsUnpublished(this: *const Self, handle: u32) -> bool {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::HasPointer(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at_const(&raw const (*this).base.base, index),
            TagRange::new(kUnpublishedTrustedPointerTag),
        )
    }

    /// Iterate over all active entries in the given space.
    ///
    /// The callback function will be invoked once for every entry that is
    /// currently in use, i.e. has been allocated and not yet freed, and will
    /// receive the handle and content of that entry.
    pub unsafe fn IterateActiveEntriesIn_Lambda(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
        mut callback: MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686,
    ) {
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_0d8e8(this as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>, space, TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda { this_: this, callback: &raw mut callback });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda {
    pub this_: *mut TrustedPointerTable,
    pub callback: *mut MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686,
}

impl TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        if !TrustedPointerTableEntry::IsFreelistEntry(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            &raw mut (*(*this).this_).base.base,
            index,
        )) {
            // We might see unpublished entries here and also need to handle them.
            let pointer = TrustedPointerTableEntry::GetPointer(
                SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*(*this).this_).base.base, index),
                kAllTrustedPointerTagsIncludingUnpublished,
            );
            MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686::call(
                (*this).callback,
                TrustedPointerTable::IndexToHandle((*this).this_, index),
                pointer,
            );
        }
    }
}

impl TrustedPointerTable {
    #[inline]
    pub unsafe fn HandleToIndex(this: *const Self, handle: u32) -> u32 {
        let index = handle >> kTrustedPointerHandleShift;
        index
    }

    #[inline]
    pub unsafe fn IndexToHandle(this: *const Self, index: u32) -> u32 {
        let handle = index << kTrustedPointerHandleShift;
        handle
    }

    /// Ensure that the value is valid before storing it into this table.
    #[inline]
    pub unsafe fn Validate(this: *mut Self, pointer: usize, tag: TrustedPointerTag) {
        if IsTrustedSpaceMigrationInProgressForObjectsWithTag(tag) {
            // This CHECK is mostly just here to force tags to be taken out of the
            // IsTrustedSpaceMigrationInProgressForObjectsWithTag function once the
            // objects are fully migrated into trusted space.
            return;
        }
        if ReadOnlyHeap::Contains(pointer) {
            // Only Code and UncompiledData are allowed to reside in the Read-Only Heap
            // and have entries in the Trusted Pointer Table.
            rt::check!(
                tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag,
                V8_Fatal,
                c"tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag"
            );
            return;
        }
        // Entries must never point into the sandbox, as they couldn't be trusted in
        // that case. This CHECK is a defense-in-depth mechanism to guarantee this.
        rt::check!(OutsideSandbox(pointer), V8_Fatal, c"OutsideSandbox(pointer)");
    }

    /// Initializes all slots in the RO space from pre-existing artifacts.
    pub unsafe fn SetUpFromReadOnlyArtifacts(
        this: *mut Self,
        read_only_space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
        artifacts: *const ReadOnlyArtifacts,
    ) {
        let _unseal_scope =
            rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base.base));
        let range_1 = ReadOnlyArtifacts::trusted_pointer_registry(artifacts);
        for registry_entry in rt::each(
            vector_TrustedPointerRegistryEntry::begin_const(range_1).__i_,
            vector_TrustedPointerRegistryEntry::end_const(range_1).__i_,
        ) {
            let handle = Self::AllocateAndInitializeEntry(
                this,
                read_only_space,
                (*registry_entry).value,
                (*registry_entry).tag,
                std::ptr::null_mut::<TrustedPointerPublishingScope>(),
            );
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(handle, (*registry_entry).handle);
            rt::check!(_cmp, V8_Fatal, c"handle == registry_entry.handle");
        }
    }

    /// Frees all unmarked entries in the given space.
    ///
    /// This method must only be called while mutator threads are stopped as it is
    /// not safe to allocate table entries while a space is being swept.
    ///
    /// Returns the number of live entries after sweeping.
    pub unsafe fn Sweep(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
        counters: *mut Counters,
    ) -> u32 {
        let num_live_entries = ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::GenericSweep(
            this as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            space,
        );
        Histogram::AddSample(Counters::trusted_pointers_count(counters), num_live_entries as i32);
        num_live_entries
    }

    /// Verifies that all entries in the given space are valid.
    ///
    /// In practice, this means that every active entry must point to a valid
    /// (e.g. not freed or corrupted) object of the expected type. As a general
    /// rule, the table must be in a consistent state (and so pass verification)
    /// whenever we can execute JS or Wasm code.
    pub unsafe fn Verify(
        this: *mut Self,
        mut isolate: *mut Isolate,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
    ) {
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_1e2cd(this as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>, space, TrustedPointerTable_Verify_Lambda { this_: this, isolate: &raw mut isolate });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTable_Verify_Lambda {
    pub this_: *mut TrustedPointerTable,
    pub isolate: *mut *mut Isolate,
}

impl TrustedPointerTable_Verify_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        let entry =
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*(*this).this_).base.base, index);
        let tag = TrustedPointerTableEntry::GetTag(entry);
        if tag == kTrustedPointerNullTag
            || tag == kTrustedPointerFreeEntryTag
            || tag == kTrustedPointerZappedEntryTag
            || tag == kUnpublishedTrustedPointerTag
        {
            return;
        }
        let pointer = TrustedPointerTableEntry::GetPointer(entry, TagRange::new(tag));
        // 1. The pointer must point outside of the sandbox or be write-protected in
        // Read-Only space.
        if ReadOnlyHeap::Contains(pointer) {
            rt::check!(
                tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag,
                V8_Fatal,
                c"tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag"
            );
        } else {
            rt::check!(
                OutsideSandbox(pointer) || IsTrustedSpaceMigrationInProgressForObjectsWithTag(tag),
                V8_Fatal,
                c"OutsideSandbox(pointer) || IsTrustedSpaceMigrationInProgressForObjectsWithTag(tag)"
            );
        }
        // 2. The object must be a valid HeapObject.
        let obj_ptr = Tagged_Object::new_usize(pointer);
        rt::check!(Is_HeapObject_Object(obj_ptr), V8_Fatal, c"Is<HeapObject>(obj_ptr)");
        let obj = Cast_HeapObject_Object_Tagged(obj_ptr, SourceLocation::CurrentIfDebug());
        // 3. The tag must match the object's instance type.
        let is_shared = StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(
            (*this).this_ == Isolate::shared_trusted_pointer_table(*(*this).isolate),
        );
        let expected_tag = TrustedPointerTagFromInstanceType(
            Map::instance_type(HeapObject::map(obj.op_arrow()).op_arrow()),
            is_shared,
        );
        let _cmp = CmpEQImpl_5d94(tag, expected_tag);
        rt::check!(_cmp, V8_Fatal, c"tag == expected_tag");
    }
}

/// *
/// The entries of a TrustedPointerTable.
///
/// Each entry contains an (absolute) pointer to a TrustedObject.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTableEntry {
    pub payload_: atomic_c8a1,
}

impl TrustedPointerTableEntry {
    pub const IsWriteProtected: bool = false;
}

/// TrustedPointerTable entries consist of a single pointer-sized word
/// containing a tag and marking bit together with the actual pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTableEntry_TrustedPointerTaggingScheme {
    pub _empty: u8,
}

impl TrustedPointerTableEntry_TrustedPointerTaggingScheme {
    pub const kMarkBit: usize = kTrustedPointerTableMarkBit;

    pub const kTagShift: usize = kTrustedPointerTableTagShift;

    pub const kTagMask: usize = kTrustedPointerTableTagMask;

    pub const kPayloadMask: usize = kTrustedPointerTablePayloadMask;

    pub const kPayloadShift: usize = kTrustedPointerTablePayloadShift;

    pub const kFreeEntryTag: TrustedPointerTag = kTrustedPointerFreeEntryTag;

    pub const kEvacuationEntryTag: TrustedPointerTag = kTrustedPointerEvacuationEntryTag;
}

impl TrustedPointerTableEntry {
    pub const kTagAndMarkBitMask: usize =
        TaggedPayload::<TrustedPointerTableEntry_TrustedPointerTaggingScheme>::internal_kTagAndMarkBitMask_733ab;
}

const _: () = assert!(size_of::<TrustedPointerTableEntry>() == kTrustedPointerTableEntrySize as usize);

/// *
/// A table containing (full) pointers to TrustedObjects.
///
/// When the sandbox is enabled, a trusted pointer table (TPT) is used to safely
/// reference trusted heap objects located in one of the trusted spaces outside
/// of the sandbox. The TPT guarantees that every access to an object via a
/// trusted pointer (an index into the table) either results in an invalid
/// pointer or a valid pointer to a valid (live) object of the expected type.
///
/// The TPT is very similar to the external pointer table (EPT), but is used to
/// reference V8 HeapObjects (located inside a V8 heap) rather than C++ objects
/// (typically located on one of the system heaps). As such, the garbage
/// collector needs to be aware of the table indirection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTable {
    pub base: ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
}

impl TrustedPointerTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::new() } }
}
