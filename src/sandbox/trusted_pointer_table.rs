// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-table-inl.h, src/sandbox/trusted-pointer-table.cc, src/sandbox/trusted-pointer-table.h

use crate::include::v8_internal::{
    NULL_ADDRESS, NULL_TRUSTED_POINTER_HANDLE, TRUSTED_POINTER_HANDLE_SHIFT, TRUSTED_POINTER_TABLE_ENTRY_SIZE, TagRange,
};
use crate::lib::atomic::{
    AtomicBaseTrustedPointerTaggingScheme, AtomicTrustedPointerTaggingScheme, MEMORY_ORDER_ACQUIRE,
    MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
};
use crate::lib::optional::optional;
use crate::lib::vector::VectorTrustedPointerRegistryEntry;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::{check, check_eq_2, v8_fatal};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::copies::base::logging::cmp_eq_impl_trusted_pointer_tag;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::mark_compact::MarkCompactCollectorUpdatePointersInPointerTablesClosure_2;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlyArtifacts;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{CastTraitsHeapObject, CastTraitsImpl, cast, is};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{TaggedHeapObject, TaggedObject};
use crate::src::sandbox::cppheap_pointer_table::{Call, GetNextFreelistEntryIndex, MakeFreelistEntry};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace};
use crate::src::sandbox::sandbox::outside_sandbox;
use crate::src::sandbox::segmented_table::{SegmentedTable, UnsealReadOnlySegmentScope};
use crate::src::sandbox::tagged_payload::TaggedPayload;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_tag::{
    ALL_TRUSTED_POINTER_TAGS_INCLUDING_UNPUBLISHED, CODE_TRUSTED_POINTER_TAG, TRUSTED_POINTER_EVACUATION_ENTRY_TAG,
    TRUSTED_POINTER_FREE_ENTRY_TAG, TRUSTED_POINTER_NULL_TAG, TRUSTED_POINTER_TABLE_MARK_BIT,
    TRUSTED_POINTER_TABLE_PAYLOAD_MASK, TRUSTED_POINTER_TABLE_PAYLOAD_SHIFT, TRUSTED_POINTER_TABLE_TAG_MASK,
    TRUSTED_POINTER_TABLE_TAG_SHIFT, TRUSTED_POINTER_ZAPPED_ENTRY_TAG, TrustedPointerTag,
    UNCOMPILED_DATA_TRUSTED_POINTER_TAG, UNPUBLISHED_TRUSTED_POINTER_TAG,
    is_trusted_space_migration_in_progress_for_objects_with_tag, trusted_pointer_tag_from_instance_type,
};

/// *
/// The entries of a TrustedPointerTable.
///
/// Each entry contains an (absolute) pointer to a TrustedObject.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTableEntry {
    pub payload: AtomicTrustedPointerTaggingScheme,
}

/// TrustedPointerTable entries consist of a single pointer-sized word
/// containing a tag and marking bit together with the actual pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTaggingScheme {
    pub _empty: u8,
}

impl TrustedPointerTaggingScheme {
    pub const MARK_BIT: usize = TRUSTED_POINTER_TABLE_MARK_BIT;

    pub const TAG_SHIFT: usize = TRUSTED_POINTER_TABLE_TAG_SHIFT;

    pub const TAG_MASK: usize = TRUSTED_POINTER_TABLE_TAG_MASK;

    pub const PAYLOAD_MASK: usize = TRUSTED_POINTER_TABLE_PAYLOAD_MASK;

    pub const PAYLOAD_SHIFT: usize = TRUSTED_POINTER_TABLE_PAYLOAD_SHIFT;

    pub const FREE_ENTRY_TAG: TrustedPointerTag = TRUSTED_POINTER_FREE_ENTRY_TAG;

    pub const EVACUATION_ENTRY_TAG: TrustedPointerTag = TRUSTED_POINTER_EVACUATION_ENTRY_TAG;
}

impl TrustedPointerTableEntry {
    pub const IS_WRITE_PROTECTED: bool = false;

    pub const TAG_AND_MARK_BIT_MASK: usize = TaggedPayload::<TrustedPointerTaggingScheme>::TAG_AND_MARK_BIT_MASK;
}

const _: () = assert!(size_of::<TrustedPointerTableEntry>() == TRUSTED_POINTER_TABLE_ENTRY_SIZE as usize);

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

impl TrustedPointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Make this entry a "regular" entry, containing an absolute pointer to a
    /// TrustedObject.
    #[inline]
    pub unsafe fn make_trusted_pointer_entry(
        this: *mut Self,
        pointer: usize,
        tag: TrustedPointerTag,
        mark_as_alive: bool,
    ) {
        let mut payload = TaggedPayload::<TrustedPointerTaggingScheme>::new::<
            { TaggedPayload::<TrustedPointerTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT },
        >(pointer, tag);
        if mark_as_alive {
            TaggedPayload::<TrustedPointerTaggingScheme>::set_mark_bit::<
                { TaggedPayload::<TrustedPointerTaggingScheme>::MARK_BIT },
            >(&raw mut payload);
        }
        AtomicBaseTrustedPointerTaggingScheme::store(&raw mut (*this).payload.base, payload, MEMORY_ORDER_RELEASE);
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32) {
        let payload = TaggedPayload::<TrustedPointerTaggingScheme>::new::<
            { TaggedPayload::<TrustedPointerTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT },
        >(next_entry_index as usize, TRUSTED_POINTER_FREE_ENTRY_TAG);
        AtomicBaseTrustedPointerTaggingScheme::store(&raw mut (*this).payload.base, payload, MEMORY_ORDER_RELAXED);
    }
}

impl MakeFreelistEntry for TrustedPointerTableEntry {
    #[inline(always)]
    unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32) {
        TrustedPointerTableEntry::make_freelist_entry(this, next_entry_index)
    }
}

impl TrustedPointerTableEntry {
    /// Make this entry a zapped entry. Zapped entries contain invalid pointers.
    #[inline]
    pub unsafe fn make_zapped_entry(this: *mut Self) {
        let payload = TaggedPayload::<TrustedPointerTaggingScheme>::new::<
            { TaggedPayload::<TrustedPointerTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT },
        >(NULL_ADDRESS, TRUSTED_POINTER_ZAPPED_ENTRY_TAG);
        AtomicBaseTrustedPointerTaggingScheme::store(&raw mut (*this).payload.base, payload, MEMORY_ORDER_RELAXED);
    }

    /// Retrieve the pointer stored in this entry. This entry must be tagged with
    /// the given tag, otherwise an inaccessible pointer will be returned.
    /// This entry must not be a freelist entry.
    #[inline]
    pub unsafe fn get_pointer(this: *const Self, tag_range: TagRange) -> usize {
        AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_ACQUIRE)
            .untag(tag_range)
    }

    /// Store the given pointer in this entry while preserving the marking state.
    /// This entry must not be a freelist entry.
    #[inline]
    pub unsafe fn set_pointer(this: *mut Self, pointer: usize, tag: TrustedPointerTag) {
        // Currently, this method is only used when the mark bit is unset. If this
        // ever changes, we'd need to check the marking state of the old entry and
        // set the marking state of the new entry accordingly.
        let new_payload = TaggedPayload::<TrustedPointerTaggingScheme>::new::<
            { TaggedPayload::<TrustedPointerTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT },
        >(pointer, tag);
        AtomicBaseTrustedPointerTaggingScheme::store(&raw mut (*this).payload.base, new_payload, MEMORY_ORDER_RELEASE);
    }

    /// Returns true if this entry contains a pointer with the given tag.
    #[inline]
    pub unsafe fn has_pointer(this: *const Self, tag_range: TagRange) -> bool {
        let payload =
            AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_ACQUIRE);
        if !payload.contains_pointer() {
            return false;
        }
        payload.is_tagged_with_tag_in::<{ TaggedPayload::<TrustedPointerTaggingScheme>::TAG_MASK }, { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT }>(tag_range)
    }

    /// Returns the payload if the tag matches either {tag_range} or
    /// {UNPUBLISHED_TRUSTED_POINTER_TAG}.
    #[inline]
    pub unsafe fn get_maybe_unpublished(this: *const Self, tag_range: TagRange) -> usize {
        let payload =
            AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_ACQUIRE);
        if payload.is_tagged_with_tag_in::<{ TaggedPayload::<TrustedPointerTaggingScheme>::TAG_MASK }, { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT }>(TagRange::new(UNPUBLISHED_TRUSTED_POINTER_TAG)) {
            return payload.untag_2(UNPUBLISHED_TRUSTED_POINTER_TAG);
        }
        payload.untag(tag_range)
    }

    /// Returns NULL_ADDRESS if this entry is unpublished, otherwise checks that
    /// the payload matches {tag_range} and returns it.
    #[inline]
    pub unsafe fn get_if_published(this: *const Self, tag_range: TagRange) -> usize {
        let payload =
            AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_ACQUIRE);
        if payload.is_tagged_with_tag_in::<{ TaggedPayload::<TrustedPointerTaggingScheme>::TAG_MASK }, { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT }>(TagRange::new(UNPUBLISHED_TRUSTED_POINTER_TAG)) {
            return NULL_ADDRESS;
        }
        payload.untag(tag_range)
    }

    /// Returns the tag of this entry.
    #[inline]
    pub unsafe fn get_tag(this: *const Self) -> TrustedPointerTag {
        AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_RELAXED).extract_tag::<{ TaggedPayload::<TrustedPointerTaggingScheme>::TAG_MASK }, { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT }>()
    }

    /// Unpublish this entry by setting its tag to UNPUBLISHED_TRUSTED_POINTER_TAG.
    /// This way, the entry (and the object referenced by it) will not be
    /// accessible from within the sandbox.
    #[inline]
    pub unsafe fn unpublish(this: *mut Self) {
        let mut old_payload =
            AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_RELAXED);
        let mut new_payload = old_payload;
        loop {
            new_payload = old_payload;
            TaggedPayload::<TrustedPointerTaggingScheme>::set_tag(
                &raw mut new_payload,
                UNPUBLISHED_TRUSTED_POINTER_TAG,
            );
            if AtomicBaseTrustedPointerTaggingScheme::compare_exchange_weak_with_f(
                &raw mut (*this).payload.base,
                &raw mut old_payload,
                new_payload,
                MEMORY_ORDER_RELEASE,
                MEMORY_ORDER_RELAXED,
            ) {
                break;
            }
        }
    }

    /// Publish a currently unpublished entry by setting its tag to the given one.
    #[inline]
    pub unsafe fn publish(this: *mut Self, tag: TrustedPointerTag) {
        let mut old_payload =
            AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_RELAXED);
        let mut new_payload = old_payload;
        loop {
            check!(old_payload.is_tagged_with::<{ TaggedPayload::<TrustedPointerTaggingScheme>::TAG_MASK }, { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT }>(UNPUBLISHED_TRUSTED_POINTER_TAG), c"old_payload.IsTaggedWith(kUnpublishedTrustedPointerTag)");
            new_payload = old_payload;
            TaggedPayload::<TrustedPointerTaggingScheme>::set_tag(&raw mut new_payload, tag);
            if AtomicBaseTrustedPointerTaggingScheme::compare_exchange_weak_with_f(
                &raw mut (*this).payload.base,
                &raw mut old_payload,
                new_payload,
                MEMORY_ORDER_RELEASE,
                MEMORY_ORDER_RELAXED,
            ) {
                break;
            }
        }
    }

    /// Returns true if this entry is a freelist entry.
    #[inline]
    pub unsafe fn is_freelist_entry(this: *const Self) -> bool {
        let payload =
            AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_RELAXED);
        payload.contains_freelist_link()
    }

    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see try_allocate_entry_from_freelist.
    #[inline]
    pub unsafe fn get_next_freelist_entry_index(this: *const Self) -> optional<u32> {
        AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_RELAXED).extract_freelist_link::<{ TaggedPayload::<TrustedPointerTaggingScheme>::TAG_MASK }, { TaggedPayload::<TrustedPointerTaggingScheme>::TAG_SHIFT }, { TaggedPayload::<TrustedPointerTaggingScheme>::FREE_ENTRY_TAG }, { TaggedPayload::<TrustedPointerTaggingScheme>::PAYLOAD_MASK }, { TaggedPayload::<TrustedPointerTaggingScheme>::PAYLOAD_SHIFT }>()
    }
}

impl GetNextFreelistEntryIndex for TrustedPointerTableEntry {
    #[inline(always)]
    unsafe fn get_next_freelist_entry_index(this: *const Self) -> optional<u32> {
        TrustedPointerTableEntry::get_next_freelist_entry_index(this)
    }
}

impl TrustedPointerTableEntry {
    /// Mark this entry as alive during garbage collection.
    #[inline]
    pub unsafe fn mark(this: *mut Self) {
        let mut old_payload =
            AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_RELAXED);
        while !old_payload.has_mark_bit_set::<{ TaggedPayload::<TrustedPointerTaggingScheme>::MARK_BIT }>() {
            let mut new_payload = old_payload;
            TaggedPayload::<TrustedPointerTaggingScheme>::set_mark_bit::<
                { TaggedPayload::<TrustedPointerTaggingScheme>::MARK_BIT },
            >(&raw mut new_payload);
            if AtomicBaseTrustedPointerTaggingScheme::compare_exchange_weak(
                &raw mut (*this).payload.base,
                &raw mut old_payload,
                new_payload,
                MEMORY_ORDER_RELAXED,
            ) {
                break;
            }
        }
    }

    /// Unmark this entry during sweeping.
    #[inline]
    pub unsafe fn unmark(this: *mut Self) {
        let mut payload =
            AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_RELAXED);
        TaggedPayload::<TrustedPointerTaggingScheme>::clear_mark_bit::<
            { TaggedPayload::<TrustedPointerTaggingScheme>::MARK_BIT },
        >(&raw mut payload);
        AtomicBaseTrustedPointerTaggingScheme::store(&raw mut (*this).payload.base, payload, MEMORY_ORDER_RELAXED);
    }

    /// Test whether this entry is currently marked as alive.
    #[inline]
    pub unsafe fn is_marked(this: *const Self) -> bool {
        AtomicBaseTrustedPointerTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_RELAXED)
            .has_mark_bit_set::<{ TaggedPayload::<TrustedPointerTaggingScheme>::MARK_BIT }>()
    }
}

impl TrustedPointerTable {
    /// Retrieves the content of the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn get(this: *const Self, handle: u32, tag_range: TagRange) -> usize {
        let index = Self::handle_to_index(this, handle);
        TrustedPointerTableEntry::get_pointer(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at_const(&raw const (*this).base.base, index),
            tag_range,
        )
    }

    /// Allows UNPUBLISHED_TRUSTED_POINTER_TAG in addition to the specified {tag}.
    #[inline]
    pub unsafe fn get_maybe_unpublished(this: *const Self, handle: u32, tag_range: TagRange) -> usize {
        let index = Self::handle_to_index(this, handle);
        let entry = SegmentedTable::<TrustedPointerTableEntry, 67108864>::at_const(&raw const (*this).base.base, index);
        TrustedPointerTableEntry::get_maybe_unpublished(entry, tag_range)
    }

    /// Returns NULL_ADDRESS if the entry is unpublished.
    #[inline]
    pub unsafe fn get_if_published(this: *const Self, handle: u32, tag_range: TagRange) -> usize {
        TrustedPointerTableEntry::get_if_published(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at_const(
                &raw const (*this).base.base,
                Self::handle_to_index(this, handle),
            ),
            tag_range,
        )
    }

    /// Sets the content of the entry referenced by the given handle. Will preserve
    /// the currently set tag.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn update(this: *mut Self, handle: u32, pointer: usize) {
        let index = Self::handle_to_index(this, handle);
        let tag = TrustedPointerTableEntry::get_tag(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            &raw mut (*this).base.base,
            index,
        ));
        Self::validate(this, pointer, tag);
        TrustedPointerTableEntry::set_pointer(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*this).base.base, index),
            pointer,
            tag,
        );
    }

    /// Allocates a new entry in the table and initialize it.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn allocate_and_initialize_entry(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
        pointer: usize,
        tag: TrustedPointerTag,
        scope: *mut TrustedPointerPublishingScope,
    ) -> u32 {
        Self::validate(this, pointer, tag);
        let index = ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::allocate_entry::<
            { SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::END_OF_READ_ONLY_INDEX },
        >(this as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>, space);
        TrustedPointerTableEntry::make_trusted_pointer_entry(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*this).base.base, index),
            pointer,
            tag,
            ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::allocate_black(space),
        );
        if !scope.is_null() {
            TrustedPointerPublishingScope::track_pointer(
                scope,
                SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*this).base.base, index),
            );
        }
        Self::index_to_handle(this, index)
    }

    /// Marks the specified entry as alive.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn mark(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
        handle: u32,
    ) {
        // The null entry is immortal and immutable, so no need to mark it as alive.
        if handle == NULL_TRUSTED_POINTER_HANDLE {
            return;
        }
        let index = Self::handle_to_index(this, handle);
        TrustedPointerTableEntry::mark(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            &raw mut (*this).base.base,
            index,
        ));
    }

    /// Zaps the content of the entry referenced by the given handle.
    ///
    /// Accessing a zapped entry will return an invalid pointer.
    #[inline]
    pub unsafe fn zap(this: *mut Self, handle: u32) {
        let index = Self::handle_to_index(this, handle);
        TrustedPointerTableEntry::make_zapped_entry(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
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
    pub unsafe fn publish(this: *mut Self, handle: u32, tag: TrustedPointerTag) {
        let index = Self::handle_to_index(this, handle);
        TrustedPointerTableEntry::publish(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*this).base.base, index),
            tag,
        );
    }

    /// Undo earlier publishing, making the entry inaccessible.
    #[inline]
    pub unsafe fn unpublish(this: *mut Self, handle: u32) {
        let index = Self::handle_to_index(this, handle);
        TrustedPointerTableEntry::unpublish(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            &raw mut (*this).base.base,
            index,
        ));
    }

    /// Checks whether the given entry currently has the "unpublished" tag.
    #[inline]
    pub unsafe fn is_unpublished(this: *const Self, handle: u32) -> bool {
        let index = Self::handle_to_index(this, handle);
        TrustedPointerTableEntry::has_pointer(
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at_const(&raw const (*this).base.base, index),
            TagRange::new(UNPUBLISHED_TRUSTED_POINTER_TAG),
        )
    }

    /// Iterate over all active entries in the given space.
    ///
    /// The callback function will be invoked once for every entry that is
    /// currently in use, i.e. has been allocated and not yet freed, and will
    /// receive the handle and content of that entry.
    pub unsafe fn iterate_active_entries_in(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
        mut callback: MarkCompactCollectorUpdatePointersInPointerTablesClosure_2,
    ) {
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::iterate_entries_in::<
            TrustedPointerTableIterateActiveEntriesInClosure,
            { SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT },
        >(
            this as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            space,
            TrustedPointerTableIterateActiveEntriesInClosure { this_: this, callback: &raw mut callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTableIterateActiveEntriesInClosure {
    pub this_: *mut TrustedPointerTable,
    pub callback: *mut MarkCompactCollectorUpdatePointersInPointerTablesClosure_2,
}

impl TrustedPointerTableIterateActiveEntriesInClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        if !TrustedPointerTableEntry::is_freelist_entry(SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            &raw mut (*(*this).this_).base.base,
            index,
        )) {
            // We might see unpublished entries here and also need to handle them.
            let pointer = TrustedPointerTableEntry::get_pointer(
                SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*(*this).this_).base.base, index),
                ALL_TRUSTED_POINTER_TAGS_INCLUDING_UNPUBLISHED,
            );
            MarkCompactCollectorUpdatePointersInPointerTablesClosure_2::call(
                (*this).callback,
                TrustedPointerTable::index_to_handle((*this).this_, index),
                pointer,
            );
        }
    }
}

impl Call for TrustedPointerTableIterateActiveEntriesInClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: u32) {
        TrustedPointerTableIterateActiveEntriesInClosure::call(this, index)
    }
}

impl TrustedPointerTable {
    #[inline]
    pub unsafe fn handle_to_index(this: *const Self, handle: u32) -> u32 {
        let index = handle >> TRUSTED_POINTER_HANDLE_SHIFT;
        index
    }

    #[inline]
    pub unsafe fn index_to_handle(this: *const Self, index: u32) -> u32 {
        let handle = index << TRUSTED_POINTER_HANDLE_SHIFT;
        handle
    }

    /// Ensure that the value is valid before storing it into this table.
    #[inline]
    pub unsafe fn validate(this: *mut Self, pointer: usize, tag: TrustedPointerTag) {
        if is_trusted_space_migration_in_progress_for_objects_with_tag(tag) {
            // This CHECK is mostly just here to force tags to be taken out of the
            // is_trusted_space_migration_in_progress_for_objects_with_tag function once the
            // objects are fully migrated into trusted space.
            return;
        }
        if ReadOnlyHeap::contains(pointer) {
            // Only Code and UncompiledData are allowed to reside in the Read-Only Heap
            // and have entries in the Trusted Pointer Table.
            check!(
                tag == CODE_TRUSTED_POINTER_TAG || tag == UNCOMPILED_DATA_TRUSTED_POINTER_TAG,
                c"tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag"
            );
            return;
        }
        // Entries must never point into the sandbox, as they couldn't be trusted in
        // that case. This CHECK is a defense-in-depth mechanism to guarantee this.
        check!(outside_sandbox(pointer), c"OutsideSandbox(pointer)");
    }

    /// Initializes all slots in the RO space from pre-existing artifacts.
    pub unsafe fn set_up_from_read_only_artifacts(
        this: *mut Self,
        read_only_space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
        artifacts: *const ReadOnlyArtifacts,
    ) {
        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base.base));
        let range = ReadOnlyArtifacts::trusted_pointer_registry(artifacts);
        for registry_entry in rt::each(
            VectorTrustedPointerRegistryEntry::begin_const(range).__i,
            VectorTrustedPointerRegistryEntry::end_const(range).__i,
        ) {
            let handle = Self::allocate_and_initialize_entry(
                this,
                read_only_space,
                (*registry_entry).value,
                (*registry_entry).tag,
                std::ptr::null_mut::<TrustedPointerPublishingScope>(),
            );
            check_eq_2!(handle, (*registry_entry).handle, c"handle == registry_entry.handle");
        }
    }

    /// Frees all unmarked entries in the given space.
    ///
    /// This method must only be called while mutator threads are stopped as it is
    /// not safe to allocate table entries while a space is being swept.
    ///
    /// Returns the number of live entries after sweeping.
    pub unsafe fn sweep(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
        counters: *mut Counters,
    ) -> u32 {
        let num_live_entries = ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::generic_sweep(
            this as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            space,
        );
        Histogram::add_sample(Counters::trusted_pointers_count(counters), num_live_entries as i32);
        num_live_entries
    }

    /// Verifies that all entries in the given space are valid.
    ///
    /// In practice, this means that every active entry must point to a valid
    /// (e.g. not freed or corrupted) object of the expected type. As a general
    /// rule, the table must be in a consistent state (and so pass verification)
    /// whenever we can execute JS or Wasm code.
    pub unsafe fn verify(
        this: *mut Self,
        mut isolate: *mut Isolate,
        space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
    ) {
        ExternalEntityTable::<TrustedPointerTableEntry, 67108864>::iterate_entries_in::<
            TrustedPointerTableVerifyClosure,
            { SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT },
        >(
            this as *mut ExternalEntityTable<TrustedPointerTableEntry, 67108864>,
            space,
            TrustedPointerTableVerifyClosure { this_: this, isolate: &raw mut isolate },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTableVerifyClosure {
    pub this_: *mut TrustedPointerTable,
    pub isolate: *mut *mut Isolate,
}

impl TrustedPointerTableVerifyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        let entry =
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(&raw mut (*(*this).this_).base.base, index);
        let tag = TrustedPointerTableEntry::get_tag(entry);
        if tag == TRUSTED_POINTER_NULL_TAG
            || tag == TRUSTED_POINTER_FREE_ENTRY_TAG
            || tag == TRUSTED_POINTER_ZAPPED_ENTRY_TAG
            || tag == UNPUBLISHED_TRUSTED_POINTER_TAG
        {
            return;
        }
        let pointer = TrustedPointerTableEntry::get_pointer(entry, TagRange::new(tag));
        // 1. The pointer must point outside of the sandbox or be write-protected in
        // Read-Only space.
        if ReadOnlyHeap::contains(pointer) {
            check!(
                tag == CODE_TRUSTED_POINTER_TAG || tag == UNCOMPILED_DATA_TRUSTED_POINTER_TAG,
                c"tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag"
            );
        } else {
            check!(
                outside_sandbox(pointer) || is_trusted_space_migration_in_progress_for_objects_with_tag(tag),
                c"OutsideSandbox(pointer) || IsTrustedSpaceMigrationInProgressForObjectsWithTag(tag)"
            );
        }
        // 2. The object must be a valid HeapObject.
        let obj_ptr = TaggedObject::with_o(pointer);
        check!(
            is::<
                TaggedObject,
                CastTraitsImpl<HeapObject>,
                Object,
                CastTraitsHeapObject,
                (),
                false,
                (),
                CastTraitsHeapObject,
                (),
                false,
                (),
                (),
                (),
                (),
            >(obj_ptr),
            c"Is<HeapObject>(obj_ptr)"
        );
        let obj = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(obj_ptr);
        // 3. The tag must match the object's instance type.
        let is_shared = StrongAlias::<SharedFlagTag, bool>::from_move(
            (*this).this_ == Isolate::shared_trusted_pointer_table(*(*this).isolate),
        );
        let expected_tag =
            trusted_pointer_tag_from_instance_type(Map::instance_type(HeapObject::map(obj.arrow()).arrow()), is_shared);
        let _cmp = cmp_eq_impl_trusted_pointer_tag(tag, expected_tag);
        rt::check!(_cmp, v8_fatal, c"tag == expected_tag");
    }
}

impl Call for TrustedPointerTableVerifyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: u32) { TrustedPointerTableVerifyClosure::call(this, index) }
}
