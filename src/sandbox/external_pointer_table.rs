// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-pointer-table-inl.h, src/sandbox/external-pointer-table.cc, src/sandbox/external-pointer-table.h

use crate::include::v8_internal::{
    CppHeapPointerTagRange, EXTERNAL_POINTER_EVACUATION_ENTRY_TAG, EXTERNAL_POINTER_FREE_ENTRY_TAG,
    EXTERNAL_POINTER_INDEX_SHIFT, EXTERNAL_POINTER_MARK_BIT, EXTERNAL_POINTER_PAYLOAD_MASK, EXTERNAL_POINTER_TAG_MASK,
    EXTERNAL_POINTER_TAG_SHIFT, EXTERNAL_POINTER_ZAPPED_ENTRY_TAG, ExternalPointerTag, MAX_EXTERNAL_POINTERS,
    NULL_ADDRESS, NULL_EXTERNAL_POINTER_HANDLE, is_managed_external_pointer_type,
};
use crate::lib::atomic::{
    AtomicBaseExternalPointerTablePayloadTaggingScheme, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL,
    MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, atomic,
};
use crate::lib::iterator::{eq_wrap_iter, ne_segmented_table_segment, reverse_iterator};
use crate::lib::memory::{NewWith3Values, allocator};
use crate::lib::optional::{OptionalSegmentedTableSegmentCompactionResult, optional_2};
use crate::lib::set::SetSegmentedTableSegment_2;
use crate::lib::tree::TreeConstIteratorSegmentedTableSegment_2;
use crate::lib::vector::{VectorSegmentedTableSegment_2, vector};
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::logging::{check, check_eq};
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::copies::lib::set::swap;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::read_only_spaces::ReadOnlyArtifacts;
use crate::src::logging::counters::Counters;
use crate::src::sandbox::check::sbxcheck;
use crate::src::sandbox::compactible_external_entity_table::{
    CompactibleExternalEntityTable, CompactibleExternalEntityTableSpace, CompactionResult, EvacuateMarkMode,
};
use crate::src::sandbox::external_entity_table::ExternalEntityTable;
use crate::src::sandbox::segmented_table::{FreelistHead, SegmentedTable, UnsealReadOnlySegmentScope};
use crate::src::sandbox::tagged_payload::TaggedPayload;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::sandbox::external_entity_table::ExternalEntityTableSpace};

/// The entries of an ExternalPointerTable.
///
/// Each entry consists of a single pointer-sized word containing the external
/// pointer, the marking bit, and a type tag. An entry can either be:
/// - A "regular" entry, containing the external pointer together with a type
///   tag and the marking bit in the unused upper bits, or
/// - A freelist entry, tagged with the EXTERNAL_POINTER_FREE_ENTRY_TAG and
///   containing the index of the next free entry in the lower 32 bits, or
/// - An evacuation entry, tagged with the EXTERNAL_POINTER_EVACUATION_ENTRY_TAG
///   and containing the address of the ExternalPointerSlot referencing the
///   entry that will be evacuated into this entry. See the compaction
///   algorithm overview for more details about these entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTableEntry {
    /// ExternalPointerTable entries consist of a single pointer-sized word
    /// containing a tag and marking bit together with the actual content (e.g. an
    /// external pointer).
    pub payload: atomic<
        TaggedPayload<ExternalPointerTablePayloadTaggingScheme>,
        AtomicBaseExternalPointerTablePayloadTaggingScheme,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTablePayloadTaggingScheme {
    pub _empty: u8,
}

impl ExternalPointerTablePayloadTaggingScheme {
    pub const MARK_BIT: usize = EXTERNAL_POINTER_MARK_BIT;

    pub const TAG_SHIFT: usize = EXTERNAL_POINTER_TAG_SHIFT;

    pub const TAG_MASK: usize = EXTERNAL_POINTER_TAG_MASK;

    pub const PAYLOAD_MASK: usize = EXTERNAL_POINTER_PAYLOAD_MASK;

    pub const PAYLOAD_SHIFT: usize = 0;

    pub const FREE_ENTRY_TAG: ExternalPointerTag = EXTERNAL_POINTER_FREE_ENTRY_TAG;

    pub const EVACUATION_ENTRY_TAG: ExternalPointerTag = EXTERNAL_POINTER_EVACUATION_ENTRY_TAG;
}

impl ExternalPointerTableEntry {
    pub const IS_WRITE_PROTECTED: bool = false;

    pub const TAG_AND_MARK_BIT_MASK: usize =
        TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_AND_MARK_BIT_MASK;

    #[inline]
    pub unsafe fn get_raw_payload(&self) -> TaggedPayload<ExternalPointerTablePayloadTaggingScheme> {
        self.payload.load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_raw_payload(&self, new_payload: TaggedPayload<ExternalPointerTablePayloadTaggingScheme>) {
        self.payload.store(new_payload, MEMORY_ORDER_RELAXED);
    }
}

//  We expect ExternalPointerTable entries to consist of a single 64-bit word.
const _: () = assert!(size_of::<ExternalPointerTableEntry>() == 8);

/// Trait used to implement table compaction for ExternalPointerTableEntry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTableCompactionTraitsExternalPointerTableEntry {
    pub _empty: u8,
}

impl ExternalEntityTableCompactionTraitsExternalPointerTableEntry {
    pub const NULL_HANDLE: u32 = NULL_EXTERNAL_POINTER_HANDLE;
}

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
///   it marks the corresponding entry as alive through mark(), which sets the
///   marking bit using an atomic CAS operation.
/// - When marking is finished, sweep_and_compact() iterates over a Space once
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

rt::derives!(ExternalPointerTable, base: CompactibleExternalEntityTable<ExternalPointerTableEntry>);

/// The Spaces used by an ExternalPointerTable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTableSpace {
    pub base: CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>,
}

rt::derives!(ExternalPointerTableSpace, base: CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>);

impl ExternalPointerTableSpace {
    /// Not atomic.  Mutators and concurrent marking must be paused.
    #[inline]
    pub unsafe fn assert_empty(&self) {
        check!(self.segments.empty(), c"segments_.empty()");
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
pub struct ManagedResource {
    pub owning_table: Ptr<ExternalPointerTable>,
    pub ept_entry: u32,
}

impl ExternalPointerTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: CompactibleExternalEntityTable::new() } }
}

impl ExternalPointerTableSpace {
    #[inline]
    pub unsafe fn construct(&self) {
        CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::construct(self);
    }

    #[inline]
    pub unsafe fn destroy(&self) { CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::destroy(self); }
}

impl ManagedResource {
    #[inline]
    pub unsafe fn new() -> Self { Self { owning_table: Ptr::null(), ept_entry: NULL_EXTERNAL_POINTER_HANDLE } }
}

impl ExternalPointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Make this entry an external pointer entry containing the given pointer
    /// tagged with the given tag.
    #[inline]
    pub unsafe fn make_external_pointer_entry(&self, value: usize, tag: ExternalPointerTag, mark_as_alive: bool) {
        // The 2nd most significant byte must be empty as we store the tag in int.
        // DCHECK_EQ(0, value & kExternalPointerTagAndMarkbitMask);
        rt::dcheck!(tag != EXTERNAL_POINTER_FREE_ENTRY_TAG);
        rt::dcheck!(tag != EXTERNAL_POINTER_EVACUATION_ENTRY_TAG);
        let new_payload = TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(value, tag);
        if mark_as_alive {
            new_payload.set_mark_bit::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>();
        }
        self.payload.store(new_payload, MEMORY_ORDER_RELEASE);
    }

    /// Load and untag the external pointer stored in this entry.
    /// This entry must be an external pointer entry.
    /// If the specified tag doesn't match the actual tag of this entry, the
    /// resulting pointer will be invalid and cannot be dereferenced.
    #[inline]
    pub unsafe fn get_external_pointer(&self, tag_range: CppHeapPointerTagRange) -> usize {
        let payload = self.payload.load(MEMORY_ORDER_ACQUIRE);
        // DCHECK(payload.contains_pointer());
        payload.untag(tag_range)
    }

    /// Returns true if this entry contains an external pointer with the given tag.
    #[inline]
    pub unsafe fn has_external_pointer(&self, tag_range: CppHeapPointerTagRange) -> bool {
        let payload = self.payload.load(MEMORY_ORDER_RELAXED);
        // DCHECK(!tag_range.Contains(EXTERNAL_POINTER_FREE_ENTRY_TAG));
        // DCHECK(!tag_range.Contains(EXTERNAL_POINTER_EVACUATION_ENTRY_TAG));
        payload.is_tagged_with_tag_in::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT }>(tag_range)
    }

    /// Exchanges the external pointer stored in this entry with the provided one.
    /// Returns the old external pointer. This entry must be an external pointer
    /// entry. If the provided tag doesn't match the tag of the old entry, the
    /// returned pointer will be invalid.
    #[inline]
    pub unsafe fn exchange_external_pointer(&self, value: usize, tag: ExternalPointerTag) -> usize {
        // The 2nd most significant byte must be empty as we store the tag in int.
        // DCHECK_EQ(0, value & kExternalPointerTagAndMarkbitMask);
        // DCHECK(payload.load(std::memory_order_relaxed).contains_pointer());
        let mut old_payload = self.payload.load(MEMORY_ORDER_RELAXED);
        loop {
            // DCHECK(old_payload.contains_pointer());
            let new_payload = TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::new::<
                { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
                { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT },
            >(value, tag);
            if old_payload.has_mark_bit_set::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>()
            {
                new_payload.set_mark_bit::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>();
            }
            if self.payload.compare_exchange_weak_with_memory_order(
                old_payload.p(),
                new_payload,
                MEMORY_ORDER_RELEASE,
                MEMORY_ORDER_RELAXED,
            ) {
                return old_payload.untag_2(tag);
            }
        }
    }

    /// Tag and store the given external pointer in this entry.
    /// This entry must be an external pointer entry.
    #[inline]
    pub unsafe fn set_external_pointer(&self, value: usize, tag: ExternalPointerTag) {
        self.exchange_external_pointer(value, tag);
    }

    /// Load the tag of the external pointer stored in this entry.
    /// This entry must be an external pointer entry.
    #[inline]
    pub unsafe fn get_external_pointer_tag(&self) -> ExternalPointerTag {
        let payload = self.payload.load(MEMORY_ORDER_RELAXED);
        // DCHECK(payload.contains_pointer());
        payload.extract_tag::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT }>()
    }

    /// Returns the address of the managed resource contained in this entry or
    /// nullptr if this entry does not reference a managed resource.
    #[inline]
    pub unsafe fn extract_managed_resource_or_null(&self) -> usize {
        let payload = self.payload.load(MEMORY_ORDER_RELAXED);
        let tag = payload.extract_tag::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT }>();
        if is_managed_external_pointer_type(CppHeapPointerTagRange::new(tag)) {
            return payload.untag_2(tag);
        }
        NULL_ADDRESS
    }

    /// Invalidate the entry. Any access to a zapped entry will result in an
    /// invalid pointer that will crash upon dereference.
    #[inline]
    pub unsafe fn make_zapped_entry(&self) {
        let new_payload = TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(NULL_ADDRESS, EXTERNAL_POINTER_ZAPPED_ENTRY_TAG);
        self.payload.store(new_payload, MEMORY_ORDER_RELAXED);
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn make_freelist_entry(&self, next_entry_index: u32) {
        // The next freelist entry is stored in the lower bits of the entry.
        const { assert!(MAX_EXTERNAL_POINTERS <= u32::MAX as usize) };
        let new_payload = TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(next_entry_index as usize, EXTERNAL_POINTER_FREE_ENTRY_TAG);
        self.payload.store(new_payload, MEMORY_ORDER_RELAXED);
    }

    /// Whether this entry was never used since its segment was allocated.
    #[inline]
    pub unsafe fn is_uninitialized_entry(&self) -> bool { self.payload.load(MEMORY_ORDER_RELAXED).is_zero() }

    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see TryAllocateEntryFromFreelist.
    #[inline]
    pub unsafe fn get_next_freelist_entry_index(&self) -> optional_2<u32> {
        let payload = self.payload.load(MEMORY_ORDER_RELAXED);
        payload.extract_freelist_link::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::FREE_ENTRY_TAG }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::PAYLOAD_MASK }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT }>()
    }

    /// Mark this entry as alive during table garbage collection. Returns true if
    /// the entry transitioned from un-marked to marked, and false otherwise.
    #[inline]
    pub unsafe fn mark(&self, tag_range: CppHeapPointerTagRange) -> bool {
        let mut old_payload = self.payload.load(MEMORY_ORDER_RELAXED);
        loop {
            // Some entry types (e.g. ArrayBufferExtension) are managed and require that
            // the EPT mark bit and the speicifc type handling (e.g. marking an
            // ArrayBufferExtension) stay in sync.
            sbxcheck!(old_payload.is_tagged_with_tag_in::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT }>(tag_range), c"old_payload.IsTaggedWithTagIn(tag_range)");
            if old_payload.has_mark_bit_set::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>()
            {
                return false;
            }
            let new_payload = old_payload;
            new_payload.set_mark_bit::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>();
            if self.payload.compare_exchange_weak(old_payload.p(), new_payload, MEMORY_ORDER_RELAXED) {
                return true;
            }
        }
    }

    /// Make this entry an evacuation entry containing the address of the handle to
    /// the entry being evacuated.
    #[inline]
    pub unsafe fn make_evacuation_entry(&self, handle_location: usize) {
        let new_payload = TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(handle_location, EXTERNAL_POINTER_EVACUATION_ENTRY_TAG);
        self.payload.store(new_payload, MEMORY_ORDER_RELAXED);
    }

    /// Move the content of this entry into the provided entry, possibly clearing
    /// the marking bit. Used during table compaction and during promotion.
    /// Invalidates the source entry.
    #[inline]
    pub unsafe fn evacuate(&self, dest: Ptr<Self>, mode: EvacuateMarkMode) {
        let payload = self.payload.load(MEMORY_ORDER_RELAXED);
        // We expect to only evacuate entries containing external pointers.
        // DCHECK(payload.contains_pointer());
        match mode {
            EvacuateMarkMode::LeaveUnmarked => {
                sbxcheck!(
                    !payload
                        .has_mark_bit_set::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>(),
                    c"!payload.HasMarkBitSet()"
                );
            }
            EvacuateMarkMode::ClearMark => {
                // DCHECK(payload.has_mark_bit_set());
                payload.clear_mark_bit::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>();
            }
        }
        dest.payload.store(payload, MEMORY_ORDER_RELAXED);
        // The destination entry takes ownership of the pointer.
        self.make_zapped_entry();
    }
}

impl ExternalPointerTable {
    /// Retrieves the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn get(&self, handle: u32, tag_range: CppHeapPointerTagRange) -> usize {
        let index = Self::handle_to_index(handle);
        // DCHECK(index == 0 || at(index).has_external_pointer(tag_range));
        self.at(index).get_external_pointer(tag_range)
    }

    /// Sets the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn set(&self, handle: u32, value: usize, tag: ExternalPointerTag) {
        rt::dcheck!(NULL_EXTERNAL_POINTER_HANDLE != handle);
        // DCHECK(!is_managed_external_pointer_type(tag));
        let index = Self::handle_to_index(handle);
        self.free_managed_resource_if_present(index);
        self.at_mut(index).set_external_pointer(value, tag);
    }

    /// Exchanges the entry referenced by the given handle with the given value,
    /// returning the previous value. The same tag is applied both to decode the
    /// previous value and encode the given value.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn exchange(&self, handle: u32, value: usize, tag: ExternalPointerTag) -> usize {
        rt::dcheck!(NULL_EXTERNAL_POINTER_HANDLE != handle);
        // DCHECK_IMPLIES(is_managed_external_pointer_type(tag), value == NULL_ADDRESS);
        let index = Self::handle_to_index(handle);
        self.free_managed_resource_if_present(index);
        self.at_mut(index).exchange_external_pointer(value, tag)
    }

    /// Retrieves the tag used for the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn get_tag(&self, handle: u32) -> ExternalPointerTag {
        let index = Self::handle_to_index(handle);
        self.at(index).get_external_pointer_tag()
    }

    /// Invalidates the entry referenced by the given handle.
    #[inline]
    pub unsafe fn zap(&self, handle: u32) {
        // Zapping the null entry is a nop. This is useful as we reset the handle of
        // managed resources to the NULL_EXTERNAL_POINTER_HANDLE when the entry is
        // deleted. See sweep_and_compact.
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            return;
        }
        let index = Self::handle_to_index(handle);
        self.at_mut(index).make_zapped_entry();
    }

    /// Allocates a new entry in the given space. The caller must provide the
    /// initial value and tag for the entry.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn allocate_and_initialize_entry(
        &self,
        space: Ptr<ExternalPointerTableSpace>,
        initial_value: usize,
        tag: ExternalPointerTag,
    ) -> u32 {
        // DCHECK(space->BelongsTo(this));
        let index = self.allocate_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::END_OF_READ_ONLY_INDEX }, { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>(space.cast());
        self.at_mut(index).make_external_pointer_entry(initial_value, tag, space.allocate_black());
        let handle = Self::index_to_handle(index);
        self.take_ownership_of_managed_resource_if_necessary(initial_value, handle, tag);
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
    pub unsafe fn mark(
        &self,
        space: Ptr<ExternalPointerTableSpace>,
        handle: u32,
        handle_location: usize,
        tag_range: CppHeapPointerTagRange,
    ) {
        // DCHECK(space->BelongsTo(this));
        // If the handle is null, it doesn't have an EPT entry; no mark is needed.
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            return;
        }
        let index = Self::handle_to_index(handle);
        // In legitimate execution, host objects only reference handles allocated in
        // their own EPT space (e.g. young host -> young space, old host -> old
        // space).
        //
        // Space membership is not security-critical for the sandbox as it merely
        // creates corruptions that can already appear by swapping around untrusted
        // handles.
        rt::dcheck!(ExternalEntityTableSpace::<ExternalPointerTableEntry, 536870912>::contains(&*space, index));
        // Bail out in case the entry was already marked.
        if !self.at_mut(index).mark(tag_range) {
            return;
        }
        // If the table is being compacted and the entry is inside the evacuation
        // area, then allocate and set up an evacuation entry for it. Only one such
        // entry must exist for any given `handle_location` which is ensured by
        // properly bailing out on marked entries above.
        self.maybe_create_evacuation_entry(space.cast(), index, handle_location);
    }

    /// Evacuate the specified entry from one space to another, updating the handle
    /// location in place and returning the valid evacuated handle.
    #[inline]
    pub unsafe fn evacuate(
        &self,
        from_space: Ptr<ExternalPointerTableSpace>,
        to_space: Ptr<ExternalPointerTableSpace>,
        handle: u32,
        handle_location: usize,
        mode: EvacuateMarkMode,
        tag_range: CppHeapPointerTagRange,
    ) -> u32 {
        // DCHECK(from_space->BelongsTo(this));
        // DCHECK(to_space->BelongsTo(this));
        check!(Self::is_valid_handle(handle), c"IsValidHandle(handle)");
        // If the handle is null, it doesn't have an EPT entry; no evacuation is
        // needed.
        if handle == NULL_EXTERNAL_POINTER_HANDLE {
            return NULL_EXTERNAL_POINTER_HANDLE;
        }
        let from_index = Self::handle_to_index(handle);
        // The handle may legitimately already point into old space.
        if !from_space.contains(from_index) {
            sbxcheck!(
                self.at_mut(from_index).has_external_pointer(tag_range),
                c"at(from_index).HasExternalPointer(tag_range)"
            );
            return handle;
        }
        let mut old_payload = self.at_mut(from_index).get_raw_payload();
        sbxcheck!(old_payload.is_tagged_with_tag_in::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT }>(tag_range), c"old_payload.IsTaggedWithTagIn(tag_range)");
        let to_index = self.allocate_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::END_OF_READ_ONLY_INDEX }, { ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>(to_space.cast());
        let new_handle = Self::index_to_handle(to_index);
        let zapped_payload = TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(NULL_ADDRESS, EXTERNAL_POINTER_ZAPPED_ENTRY_TAG);
        // In legitimate execution, handles and slots are 1:1, so exactly one thread
        // evacuates this entry. Atomically claim and zap the young entry. If multiple
        // handles point to the same entry (due to sandbox heap corruption), the CAS
        // fails and safely traps via SBXCHECK.
        sbxcheck!(
            self.at_mut(from_index).payload.compare_exchange_strong(
                old_payload.p(),
                zapped_payload,
                MEMORY_ORDER_ACQ_REL
            ),
            c"at(from_index) .payload_.compare_exchange_strong(old_payload, zapped_payload, std::memory_order_acq_rel)"
        );
        match mode {
            EvacuateMarkMode::LeaveUnmarked => {
                sbxcheck!(
                    !old_payload
                        .has_mark_bit_set::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>(),
                    c"!old_payload.HasMarkBitSet()"
                );
            }
            EvacuateMarkMode::ClearMark => {
                // DCHECK(old_payload.has_mark_bit_set());
                old_payload.clear_mark_bit::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>();
            }
        }
        self.at_mut(to_index).set_raw_payload(old_payload);
        let addr = self.at_mut(to_index).extract_managed_resource_or_null();
        if addr != 0 {
            let resource = Ptr::new(addr as *mut ManagedResource);
            resource.m().ept_entry = new_handle;
        }
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            Ptr::new(handle_location as *mut u32),
            new_handle,
        );
        new_handle
    }

    #[inline]
    pub unsafe fn is_valid_handle(handle: u32) -> bool {
        let index = handle >> EXTERNAL_POINTER_INDEX_SHIFT;
        handle == index << EXTERNAL_POINTER_INDEX_SHIFT
    }

    #[inline]
    pub unsafe fn handle_to_index(handle: u32) -> u32 {
        rt::dcheck!(Self::is_valid_handle(handle));
        let index = handle >> EXTERNAL_POINTER_INDEX_SHIFT;
        rt::dcheck!(index as usize <= MAX_EXTERNAL_POINTERS);
        index
    }

    #[inline]
    pub unsafe fn index_to_handle(index: u32) -> u32 {
        rt::dcheck!(index as usize <= MAX_EXTERNAL_POINTERS);
        let handle = index << EXTERNAL_POINTER_INDEX_SHIFT;
        rt::dcheck!(handle != NULL_EXTERNAL_POINTER_HANDLE);
        handle
    }
}

impl ExternalPointerTableSpace {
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
    pub unsafe fn notify_external_pointer_field_invalidated(
        &self,
        field_address: usize,
        tag_range: CppHeapPointerTagRange,
    ) {
        // We do not currently support invalidating fields containing managed
        // external pointers. If this is ever needed, we would probably need to free
        // the managed object here as we may otherwise fail to do so during sweeping.
        rt::dcheck!(!is_managed_external_pointer_type(tag_range));
        self.add_invalidated_field(field_address);
    }
}

impl ManagedResource {
    /// This method must be called before destroying the external resource.
    /// When the sandbox is enabled, it will take care of zapping its EPT entry.
    #[inline]
    pub unsafe fn zap_external_pointer_table_entry(&self) {
        if !self.owning_table.is_null() {
            self.owning_table.zap(self.ept_entry);
        }
        self.m().ept_entry = NULL_EXTERNAL_POINTER_HANDLE;
    }

    /// Clears the EPT entry's pointer to NULL_ADDRESS while preserving its tag
    /// and mark bit, and unlinks this resource from the entry. Used when a
    /// resource is retired while its owning heap object may remain reachable.
    #[inline]
    pub unsafe fn clear_external_pointer_table_entry(&self) {
        if !self.owning_table.is_null() && self.ept_entry != NULL_EXTERNAL_POINTER_HANDLE {
            let index = ExternalPointerTable::handle_to_index(self.ept_entry);
            self.owning_table
                .at_mut(index)
                .set_external_pointer(NULL_ADDRESS, self.owning_table.get_tag(self.ept_entry));
        }
        self.m().ept_entry = NULL_EXTERNAL_POINTER_HANDLE;
    }
}

impl ExternalPointerTable {
    #[inline]
    pub unsafe fn take_ownership_of_managed_resource_if_necessary(
        &self,
        value: usize,
        handle: u32,
        tag: ExternalPointerTag,
    ) {
        if is_managed_external_pointer_type(CppHeapPointerTagRange::new(tag)) && value != NULL_ADDRESS {
            let resource = Ptr::new(value as *mut ManagedResource);
            rt::dcheck!(resource.ept_entry == NULL_EXTERNAL_POINTER_HANDLE);
            resource.m().owning_table = self.p();
            resource.m().ept_entry = handle;
        }
    }

    #[inline]
    pub unsafe fn free_managed_resource_if_present(&self, entry_index: u32) {
        // In the future, this would be where we actually delete the external
        // resource. Currently, the deletion still happens elsewhere, and so here we
        // instead set the resource's handle to the null handle so that the resource
        // does not attempt to zap its entry when it is eventually destroyed.
        let addr = self.at_mut(entry_index).extract_managed_resource_or_null();
        if addr != 0 {
            let resource = Ptr::new(addr as *mut ManagedResource);
            // This can currently only happen during snapshot stress mode as we cannot
            // normally serialized managed resources. In snapshot stress mode, the new
            // isolate will be destroyed and the old isolate (really, the old isolate's
            // external pointer table) therefore effectively retains ownership of the
            // resource. As such, we need to save and restore the relevant fields of
            // the external resource. Once the external pointer table itself destroys
            // the managed resource when freeing the corresponding table entry, this
            // workaround can be removed again.
            // DCHECK_IMPLIES(!v8_flags.stress_snapshot, resource->ept_entry == index_to_handle(entry_index));
            resource.m().ept_entry = NULL_EXTERNAL_POINTER_HANDLE;
        }
    }

    #[inline]
    pub unsafe fn relocate_managed_resource_if_present(&self, old_index: u32, new_index: u32) {
        let addr = self.at_mut(new_index).extract_managed_resource_or_null();
        if addr != 0 {
            let resource = Ptr::new(addr as *mut ManagedResource);
            rt::dcheck!(resource.ept_entry == Self::index_to_handle(old_index));
            resource.m().ept_entry = Self::index_to_handle(new_index);
        }
    }
}

impl ExternalEntityTableCompactionTraitsExternalPointerTableEntry {
    #[inline]
    pub unsafe fn is_valid_handle(handle: u32) -> bool { ExternalPointerTable::is_valid_handle(handle) }

    #[inline]
    pub unsafe fn handle_to_index(handle: u32) -> u32 { ExternalPointerTable::handle_to_index(handle) }

    #[inline]
    pub unsafe fn index_to_handle(index: u32) -> u32 { ExternalPointerTable::index_to_handle(index) }

    pub unsafe fn free_entry(base_table: Ptr<CompactibleExternalEntityTable<ExternalPointerTableEntry>>, index: u32) {
        let table = base_table.cast::<ExternalPointerTable>();
        table.free_managed_resource_if_present(index);
    }

    pub unsafe fn relocate_auxiliary_entry_data(
        base_table: Ptr<CompactibleExternalEntityTable<ExternalPointerTableEntry>>,
        old_index: u32,
        new_index: u32,
    ) {
        let table = base_table.cast::<ExternalPointerTable>();
        table.relocate_managed_resource_if_present(old_index, new_index);
    }
}

impl ExternalPointerTable {
    /// Initializes all slots in the RO space from pre-existing artifacts.
    pub unsafe fn set_up_from_read_only_artifacts(
        &self,
        read_only_space: Ptr<ExternalPointerTableSpace>,
        artifacts: Ptr<ReadOnlyArtifacts>,
    ) {
        let _unseal_scope = rt::scoped(UnsealReadOnlySegmentScope::new(self.base.base.base.base.p()));
        let range = artifacts.external_pointer_registry();
        for registry_entry in rt::each(range.begin().__i, range.end().__i) {
            let handle = self.allocate_and_initialize_entry(read_only_space, registry_entry.value, registry_entry.tag);
            check_eq!(handle, registry_entry.handle, c"handle == registry_entry.handle");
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
pub struct SegmentsIterator {
    pub streams: vector<SegmentsIteratorStream, allocator<SegmentsIteratorStream>>,
}

impl SegmentsIterator {
    #[inline]
    pub unsafe fn destroy(&self) { self.streams.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { streams: vector::new() } }

    #[inline]
    pub unsafe fn add_segments(&self, segments: Ptr<SetSegmentedTableSegment_2>, data: CompactionResult) {
        self.streams.emplace_back_with_3_args(segments.rbegin(), segments.rend(), data);
    }

    #[inline]
    pub unsafe fn next(&self) -> OptionalSegmentedTableSegmentCompactionResult {
        let mut stream: i32 = -1;
        let mut min_stream: i32 = -1;
        let result = OptionalSegmentedTableSegmentCompactionResult::new();
        let begin = self.streams.begin_mut();
        let end_2 = self.streams.end_mut();
        while !eq_wrap_iter(begin, end_2) {
            let SegmentsIteratorStream { iter, end, mut data } = *begin.deref();
            stream = stream.wrapping_add(1);
            if ne_segmented_table_segment(iter, end) {
                let mut segment = *iter.deref();
                if !result.to_bool_2() || result.value_mut_2().first.lt(segment.base) {
                    min_stream = stream;
                    result.emplace_segmented_table_segment(segment.p(), data.p());
                }
            }
            begin.inc();
        }
        if result.to_bool_2() {
            self.streams.index_mut(min_stream as usize).iter.post_inc(0);
            return result;
        }
        OptionalSegmentedTableSegmentCompactionResult::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentsIteratorStream {
    pub iter: reverse_iterator<TreeConstIteratorSegmentedTableSegment_2>,
    pub end: reverse_iterator<TreeConstIteratorSegmentedTableSegment_2>,
    pub data: CompactionResult,
}

impl SegmentsIteratorStream {
    #[inline]
    pub unsafe fn new(
        iter: reverse_iterator<TreeConstIteratorSegmentedTableSegment_2>,
        end: reverse_iterator<TreeConstIteratorSegmentedTableSegment_2>,
        data: CompactionResult,
    ) -> Self {
        Self { iter, end, data }
    }
}

impl rt::Destroy for SegmentsIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SegmentsIterator) { SegmentsIterator::destroy(&*this) }
}

rt::forward!(SegmentsIteratorStream as NewWith3Values<reverse_iterator<TreeConstIteratorSegmentedTableSegment_2>, reverse_iterator<TreeConstIteratorSegmentedTableSegment_2>, CompactionResult>: new(iter: reverse_iterator<TreeConstIteratorSegmentedTableSegment_2>, end: reverse_iterator<TreeConstIteratorSegmentedTableSegment_2>, data: CompactionResult) -> Self = Self::new);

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
    /// sweep_and_compact is the same as evacuate_and_sweep_and_compact, except without
    /// the evacuation phase.
    ///
    /// Sweep is the same as sweep_and_compact, but assumes that compaction was not
    /// running.
    ///
    /// Returns the number of live entries after sweeping.
    pub unsafe fn evacuate_and_sweep_and_compact(
        &self,
        space: Ptr<ExternalPointerTableSpace>,
        from_space: Ptr<ExternalPointerTableSpace>,
        counters: Ptr<Counters>,
    ) -> u32 {
        // DCHECK(space->BelongsTo(this));
        // DCHECK(!space->is_internal_read_only_space());
        // DCHECK_IMPLIES(from_space, from_space->BelongsTo(this));
        // DCHECK_IMPLIES(from_space, !from_space->is_internal_read_only_space());
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(MutexGuard::new(space.mutex.p()));
        // Same for the invalidated fields mutex.
        let _invalidated_fields_guard = rt::scoped(MutexGuard::new(space.invalidated_fields_mutex.p()));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        space.freelist_head.store(
            ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER,
            MEMORY_ORDER_RELAXED,
        );
        rt::scoped!(SegmentsIterator, segments_iter = SegmentsIterator::new());
        let counter = counters.external_pointer_table_compaction_outcome();
        let space_compaction = self.finish_compaction(space.cast(), counter);
        segments_iter.add_segments(space.segments.p(), space_compaction);
        // If from_space is present, take its segments and add them to the sweep
        // iterator.  Wait until after the sweep to actually give from_space's
        // segments to the other space, to avoid invalidating the iterator.
        rt::object!(from_space_segments = SetSegmentedTableSegment_2::construct());
        if !from_space.is_null() {
            let _from_space_guard = rt::scoped(MutexGuard::new(from_space.mutex.p()));
            let _from_space_invalidated_fields_guard =
                rt::scoped(MutexGuard::new(from_space.invalidated_fields_mutex.p()));
            swap(from_space.segments.p(), from_space_segments);
            // DCHECK(from_space->segments.empty());
            let from_space_compaction = self.finish_compaction(from_space.cast(), counter);
            segments_iter.add_segments(from_space_segments, from_space_compaction);
            let empty_freelist = FreelistHead::<ExternalPointerTableEntry, 536870912>::new();
            from_space.freelist_head.store(empty_freelist, MEMORY_ORDER_RELAXED);
            for field in
                rt::values(from_space.invalidated_fields.begin_mut().__i, from_space.invalidated_fields.end_mut().__i)
            {
                space.invalidated_fields.push_back_copy_usize_2(field);
            }
            from_space.clear_invalidated_fields();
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
        rt::scoped!(VectorSegmentedTableSegment_2, segments_to_deallocate = VectorSegmentedTableSegment_2::new());
        loop {
            let current = segments_iter.next();
            if !current.to_bool_2() {
                break;
            }
            let segment = current.arrow_mut_2().first;
            let compaction = current.arrow_mut_2().second;
            let segment_will_be_evacuated = compaction.success
                && segment
                    .first_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>()
                    >= compaction.start_of_evacuation_area;
            if self.sweep_and_compact_segment(
                space.cast(),
                segment,
                compaction.start_of_evacuation_area,
                segment_will_be_evacuated,
                current_freelist_head.p(),
                current_freelist_length.p(),
            ) {
                segments_to_deallocate.push_back_copy(segment);
            }
        }
        space.segments.merge(from_space_segments);
        // We cannot deallocate the segments during the above loop, so do it now.
        for segment in rt::values(segments_to_deallocate.begin_mut().__i, segments_to_deallocate.end_mut().__i) {
            // Ensure any managed resources in deallocated segments are freed even if
            // their evacuation bailed out.
            let mut i =
                segment.last_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
            while i
                >= segment
                    .first_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>()
            {
                self.free_managed_resource_if_present(i);
                i = i.wrapping_sub(1);
            }
            self.free_table_segment(segment.base);
            space.segments.erase_value_segmented_table_segment(segment.p());
        }
        space.clear_invalidated_fields();
        let new_freelist = FreelistHead::<ExternalPointerTableEntry, 536870912>::with_next(
            current_freelist_head,
            current_freelist_length,
        );
        space.freelist_head.store(new_freelist, MEMORY_ORDER_RELEASE);
        // DCHECK_EQ(space->freelist_length(), current_freelist_length);
        let num_live_entries = space
            .capacity::<{ ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>()
            .wrapping_sub(current_freelist_length);
        counters.external_pointers_count().add_sample(num_live_entries as i32);
        num_live_entries
    }

    pub unsafe fn sweep_and_compact(&self, space: Ptr<ExternalPointerTableSpace>, counters: Ptr<Counters>) -> u32 {
        self.evacuate_and_sweep_and_compact(space, Ptr::null(), counters)
    }

    // DCHECK(!space->is_compacting());
    pub unsafe fn sweep(&self, space: Ptr<ExternalPointerTableSpace>, counters: Ptr<Counters>) -> u32 {
        self.sweep_and_compact(space, counters)
    }

    /// Verifies that all entries in the given space are valid.
    ///
    /// In practice, this means that every active entry must point to a valid
    /// (e.g. not freed or corrupted) object of the expected type. As a general
    /// rule, the table must be in a consistent state (and so pass verification)
    /// whenever we can execute JS or Wasm code.
    pub unsafe fn verify(&self, isolate: Ptr<Isolate>, space: Ptr<ExternalPointerTableSpace>) {
        self.iterate_entries_in::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>(space.cast(), move |index: u32| {
            let payload = self.at_mut(index).get_raw_payload();
            let tag = payload.extract_tag::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT }>();
            if tag == EXTERNAL_POINTER_FREE_ENTRY_TAG || tag == EXTERNAL_POINTER_EVACUATION_ENTRY_TAG || tag == EXTERNAL_POINTER_ZAPPED_ENTRY_TAG {
                return;
            }
            let pointer = payload.untag_2(tag);
            if pointer == NULL_ADDRESS {
                return;
            }
            // We don't know the C++ type of the referenced object, so we cannot do
            // much verification on it. What we can do is try to load the first byte of
            // the object (we assume we don't have zero-sized objects). This way, we
            // can at least detect issues like use-after-free on ASan builds.
        });
    }
}
