// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/cppheap-pointer-table-inl.h, src/sandbox/cppheap-pointer-table.cc, src/sandbox/cppheap-pointer-table.h

use crate::include::v8_internal::{
    CPP_HEAP_POINTER_INDEX_SHIFT, CPP_HEAP_POINTER_MARK_BIT, CPP_HEAP_POINTER_PAYLOAD_SHIFT, CPP_HEAP_POINTER_TAG_MASK,
    CPP_HEAP_POINTER_TAG_SHIFT, CppHeapPointerTagRange, MAX_CPP_HEAP_POINTERS, NULL_ADDRESS,
    NULL_CPP_HEAP_POINTER_HANDLE,
};
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::lib::atomic::{
    AtomicBaseCppHeapPointerTablePayloadTaggingScheme, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, atomic,
};
use crate::lib::iterator::{ne_segmented_table_segment, reverse_iterator};
use crate::lib::optional::optional_2;
use crate::lib::set::SetSegmentedTableSegment;
use crate::lib::tree::TreeConstIteratorSegmentedTableSegment;
use crate::lib::vector::VectorSegmentedTableSegment;
use crate::src::base::iterator::reversed;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::Counters;
use crate::src::sandbox::compactible_external_entity_table::{
    COMPACTION_ABORTED_MARKER, CompactibleExternalEntityTable, CompactibleExternalEntityTableSpace, EvacuateMarkMode,
};
use crate::src::sandbox::external_entity_table::ExternalEntityTable;
use crate::src::sandbox::segmented_table::{FreelistHead, SegmentedTable};
use crate::src::sandbox::tagged_payload::TaggedPayload;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::BITS_PER_SYSTEM_POINTER};

/// The entries of an CppHeapPointerTable.
///
/// Each entry consists of a single pointer-sized word containing the pointer,
/// the marking bit, and a type tag. An entry can either be:
/// - A "regular" entry, containing the pointer together with a type tag and
///   the marking bit, or
/// - A freelist entry, tagged with the FREE_ENTRY_TAG and containing the index
///   of the next free entry, or
/// - An evacuation entry, tagged with the EVACUATION_ENTRY_TAG and containing
///   the address of the CppHeapPointerSlot referencing the entry that will be
///   evacuated into this entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTableEntry {
    /// CppHeapPointerTable entries consist of a single pointer-sized word
    /// containing a tag and marking bit together with the actual content.
    pub payload: atomic<
        TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>,
        AtomicBaseCppHeapPointerTablePayloadTaggingScheme,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTablePayloadTaggingScheme {
    pub _empty: u8,
}

impl CppHeapPointerTablePayloadTaggingScheme {
    pub const MARK_BIT: usize = CPP_HEAP_POINTER_MARK_BIT;

    pub const TAG_SHIFT: usize = CPP_HEAP_POINTER_TAG_SHIFT;

    pub const TAG_MASK: usize = CPP_HEAP_POINTER_TAG_MASK;

    pub const PAYLOAD_SHIFT: usize = CPP_HEAP_POINTER_PAYLOAD_SHIFT;

    pub const PAYLOAD_MASK: usize = !0;

    pub const FREE_ENTRY_TAG: CppHeapPointerTag = cpp_heap_pointer_tag::FREE_ENTRY_TAG;

    pub const EVACUATION_ENTRY_TAG: CppHeapPointerTag = cpp_heap_pointer_tag::EVACUATION_ENTRY_TAG;
}

impl CppHeapPointerTableEntry {
    pub const IS_WRITE_PROTECTED: bool = false;

    pub const TAG_AND_MARK_BIT_MASK: usize =
        TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_AND_MARK_BIT_MASK;

    #[inline]
    pub unsafe fn get_raw_payload(&self) -> TaggedPayload<CppHeapPointerTablePayloadTaggingScheme> {
        self.payload.load(MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_raw_payload(&self, new_payload: TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>) {
        self.payload.store(new_payload, MEMORY_ORDER_RELAXED);
    }
}

//  We expect CppHeapPointerTable entries to consist of a single 64-bit word.
const _: () = assert!(size_of::<CppHeapPointerTableEntry>() == 8);

/// Trait used to implement table compaction for CppHeapPointerTableEntry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry {
    pub _empty: u8,
}

impl ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry {
    pub const NULL_HANDLE: u32 = NULL_CPP_HEAP_POINTER_HANDLE;
}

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTable {
    pub base: CompactibleExternalEntityTable<CppHeapPointerTableEntry>,
}

rt::derives!(CppHeapPointerTable, base: CompactibleExternalEntityTable<CppHeapPointerTableEntry>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTableSpace {
    pub base: CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
}

rt::derives!(CppHeapPointerTableSpace, base: CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>);

impl CppHeapPointerTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: CompactibleExternalEntityTable::new() } }
}

impl CppHeapPointerTableSpace {
    #[inline]
    pub unsafe fn construct(&self) { CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::construct(self); }

    #[inline]
    pub unsafe fn destroy(&self) { CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::destroy(self); }
}

impl CppHeapPointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Make this entry a cpp heap pointer entry containing the given pointer
    /// tagged with the given tag.
    #[inline]
    pub unsafe fn make_pointer_entry(&self, value: usize, tag: CppHeapPointerTag, mark_as_alive: bool) {
        // Top bits must be zero, otherwise we'd loose information when shifting.
        rt::dcheck!(0 == value >> (BITS_PER_SYSTEM_POINTER as usize - CPP_HEAP_POINTER_PAYLOAD_SHIFT));
        rt::dcheck!(tag != cpp_heap_pointer_tag::FREE_ENTRY_TAG);
        rt::dcheck!(tag != cpp_heap_pointer_tag::EVACUATION_ENTRY_TAG);
        let new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(value, tag);
        // DCHECK(!new_payload.has_mark_bit_set());
        if mark_as_alive {
            new_payload.set_mark_bit::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT }>();
        }
        self.payload.store(new_payload, MEMORY_ORDER_RELEASE);
    }

    /// Load and untag the pointer stored in this entry.
    /// This entry must be a pointer entry.
    /// If the tag of the entry is not within the specified tag range, the
    /// resulting pointer will be invalid and cannot be dereferenced.
    #[inline]
    pub unsafe fn get_pointer(&self, tag_range: CppHeapPointerTagRange) -> usize {
        let payload = self.payload.load(MEMORY_ORDER_ACQUIRE);
        // DCHECK(payload.contains_pointer());
        payload.untag(tag_range)
    }

    /// Tag and store the given pointer in this entry.
    /// This entry must be a pointer entry.
    #[inline]
    pub unsafe fn set_pointer(&self, value: usize, tag: CppHeapPointerTag) {
        // Top bits must be zero, otherwise we'd loose information when shifting.
        rt::dcheck!(0 == value >> (BITS_PER_SYSTEM_POINTER as usize - CPP_HEAP_POINTER_PAYLOAD_SHIFT));
        rt::dcheck!(tag != cpp_heap_pointer_tag::FREE_ENTRY_TAG);
        rt::dcheck!(tag != cpp_heap_pointer_tag::EVACUATION_ENTRY_TAG);
        let mut old_payload = self.payload.load(MEMORY_ORDER_RELAXED);
        loop {
            // DCHECK(old_payload.contains_pointer());
            let new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
                { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
                { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
            >(value, tag);
            if old_payload.has_mark_bit_set::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT }>()
            {
                new_payload.set_mark_bit::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT }>();
            }
            if self.payload.compare_exchange_weak_with_memory_order(
                old_payload.p(),
                new_payload,
                MEMORY_ORDER_RELEASE,
                MEMORY_ORDER_RELAXED,
            ) {
                break;
            }
        }
    }

    /// Invalidate the entry. Any access to a zapped entry will result in an
    /// invalid pointer that will crash upon dereference.
    #[inline]
    pub unsafe fn make_zapped_entry(&self) {
        let new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(NULL_ADDRESS, cpp_heap_pointer_tag::ZAPPED_ENTRY_TAG);
        self.payload.store(new_payload, MEMORY_ORDER_RELAXED);
    }

    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn make_freelist_entry(&self, next_entry_index: u32) {
        const { assert!(MAX_CPP_HEAP_POINTERS <= u32::MAX as usize) };
        let new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(next_entry_index as usize, cpp_heap_pointer_tag::FREE_ENTRY_TAG);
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
        payload.extract_freelist_link::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::FREE_ENTRY_TAG }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_MASK }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT }>()
    }

    /// Mark this entry as alive during table garbage collection. Returns true if
    /// the entry transitioned from un-marked to marked, and false otherwise.
    #[inline]
    pub unsafe fn mark(&self) -> bool {
        let mut old_payload = self.payload.load(MEMORY_ORDER_RELAXED);
        loop {
            // DCHECK(old_payload.contains_pointer());
            if old_payload.has_mark_bit_set::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT }>()
            {
                return false;
            }
            let new_payload = old_payload;
            new_payload.set_mark_bit::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT }>();
            if self.payload.compare_exchange_weak(old_payload.p(), new_payload, MEMORY_ORDER_RELAXED) {
                return true;
            }
        }
    }

    /// Make this entry an evacuation entry containing the address of the handle to
    /// the entry being evacuated.
    #[inline]
    pub unsafe fn make_evacuation_entry(&self, handle_location: usize) {
        let new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(handle_location, cpp_heap_pointer_tag::EVACUATION_ENTRY_TAG);
        self.payload.store(new_payload, MEMORY_ORDER_RELAXED);
    }

    /// Copy the content of the provided entry into this entry.
    #[inline]
    pub unsafe fn copy_from(&self, other: Ptr<Self>) {
        let payload = other.payload.load(MEMORY_ORDER_RELAXED);
        self.payload.store(payload, MEMORY_ORDER_RELAXED);
    }

    /// Move the content of this entry into the provided entry, possibly clearing
    /// the marking bit. Used during table compaction and during promotion.
    /// Invalidates the source entry.
    #[inline]
    pub unsafe fn evacuate(&self, dest: Ptr<Self>, mode: EvacuateMarkMode) {
        let payload = self.payload.load(MEMORY_ORDER_RELAXED);
        // We expect to only evacuate entries containing external pointers.
        // DCHECK(payload.contains_pointer());
        rt::dcheck!(matches!(mode, EvacuateMarkMode::LeaveUnmarked));
        // DCHECK(!payload.has_mark_bit_set());
        dest.payload.store(payload, MEMORY_ORDER_RELAXED);
        // The destination entry takes ownership of the pointer.
        self.make_zapped_entry();
    }
}

impl CppHeapPointerTable {
    /// Retrieves the entry referenced by the given handle.
    ///
    /// The tag of the entry must be within the specified range of tags.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn get(&self, handle: u32, tag_range: CppHeapPointerTagRange) -> usize {
        let index = Self::handle_to_index(handle);
        // DCHECK(index == 0 || at(index).has_pointer(tag_range));
        self.at(index).get_pointer(tag_range)
    }

    /// Sets the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn set(&self, handle: u32, value: usize, tag: CppHeapPointerTag) {
        rt::dcheck!(NULL_CPP_HEAP_POINTER_HANDLE != handle);
        let index = Self::handle_to_index(handle);
        self.at_mut(index).set_pointer(value, tag);
    }

    /// Allocates a new entry in the given space. The caller must provide the
    /// initial value and tag for the entry.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn allocate_and_initialize_entry(
        &self,
        space: Ptr<CppHeapPointerTableSpace>,
        initial_value: usize,
        tag: CppHeapPointerTag,
    ) -> u32 {
        // DCHECK(space->BelongsTo(this));
        let index = self.allocate_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::END_OF_READ_ONLY_INDEX }, { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>(space.cast());
        self.at_mut(index).make_pointer_entry(initial_value, tag, space.allocate_black());
        let handle = Self::index_to_handle(index);
        handle
    }

    /// Duplicates an entry, returning a handle to the new entry.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn duplicate_entry(&self, space: Ptr<CppHeapPointerTableSpace>, handle: u32) -> u32 {
        rt::dcheck!(handle != NULL_CPP_HEAP_POINTER_HANDLE);
        let old_index = Self::handle_to_index(handle);
        let new_index = self.allocate_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }, { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::END_OF_READ_ONLY_INDEX }, { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>(space.cast());
        if new_index == 0 {
            return NULL_CPP_HEAP_POINTER_HANDLE;
        }
        self.at_mut(new_index).copy_from(self.at_mut(old_index));
        Self::index_to_handle(new_index)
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
    pub unsafe fn mark(&self, space: Ptr<CppHeapPointerTableSpace>, handle: u32, handle_location: usize) {
        // DCHECK(space->BelongsTo(this));
        // If the handle is null, it doesn't have an EPT entry; no mark is needed.
        if handle == NULL_CPP_HEAP_POINTER_HANDLE {
            return;
        }
        let index = Self::handle_to_index(handle);
        // DCHECK(space->Contains(index));
        // Bail out in case the entry was already marked.
        if !self.at_mut(index).mark() {
            return;
        }
        // If the table is being compacted and the entry is inside the evacuation
        // area, then allocate and set up an evacuation entry for it. Only one such
        // entry must exist for any given `handle_location` which is ensured by
        // properly bailing out on marked entries above.
        self.maybe_create_evacuation_entry(space.cast(), index, handle_location);
    }

    #[inline]
    pub unsafe fn is_valid_handle(handle: u32) -> bool {
        let index = handle >> CPP_HEAP_POINTER_INDEX_SHIFT;
        handle == index << CPP_HEAP_POINTER_INDEX_SHIFT
    }

    #[inline]
    pub unsafe fn handle_to_index(handle: u32) -> u32 {
        rt::dcheck!(Self::is_valid_handle(handle));
        let index = handle >> CPP_HEAP_POINTER_INDEX_SHIFT;
        rt::dcheck!(index as usize <= MAX_CPP_HEAP_POINTERS);
        index
    }

    #[inline]
    pub unsafe fn index_to_handle(index: u32) -> u32 {
        rt::dcheck!(index as usize <= MAX_CPP_HEAP_POINTERS);
        let handle = index << CPP_HEAP_POINTER_INDEX_SHIFT;
        rt::dcheck!(handle != NULL_CPP_HEAP_POINTER_HANDLE);
        handle
    }
}

impl CppHeapPointerTableSpace {
    #[inline]
    pub unsafe fn notify_cpp_heap_pointer_field_invalidated(&self, field_address: usize) {
        self.add_invalidated_field(field_address);
    }
}

impl ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry {
    #[inline]
    pub unsafe fn is_valid_handle(handle: u32) -> bool { CppHeapPointerTable::is_valid_handle(handle) }

    #[inline]
    pub unsafe fn handle_to_index(handle: u32) -> u32 { CppHeapPointerTable::handle_to_index(handle) }

    #[inline]
    pub unsafe fn index_to_handle(index: u32) -> u32 { CppHeapPointerTable::index_to_handle(index) }
}

impl CppHeapPointerTable {
    pub unsafe fn sweep_and_compact(&self, space: Ptr<CppHeapPointerTableSpace>, counters: Ptr<Counters>) -> u32 {
        // DCHECK(space->BelongsTo(this));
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
            ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER,
            MEMORY_ORDER_RELAXED,
        );
        // When compacting, we can compute the number of unused segments at the end of
        // the table and skip those during sweeping.
        let mut start_of_evacuation_area = space.start_of_evacuation_area.load(MEMORY_ORDER_RELAXED);
        let mut evacuation_was_successful = false;
        if space.is_compacting() {
            if space.compacting_was_aborted() {
                // Extract the original start_of_evacuation_area value so that the
                // DCHECKs below and in try_resolve_evacuation_entry_during_sweeping work.
                start_of_evacuation_area &= !COMPACTION_ABORTED_MARKER;
            } else {
                evacuation_was_successful = true;
            }
            // DCHECK(is_aligned(start_of_evacuation_area, ENTRIES_PER_SEGMENT));
            space.stop_compacting();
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
        rt::scoped!(VectorSegmentedTableSegment, segments_to_deallocate = VectorSegmentedTableSegment::new());
        let range = reversed::<_, reverse_iterator<TreeConstIteratorSegmentedTableSegment>, SetSegmentedTableSegment>(
            space.segments.p(),
        );
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_segmented_table_segment(begin, end) {
            let segment = *begin.deref();
            let segment_will_be_evacuated = evacuation_was_successful
                && segment
                    .first_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>()
                    >= start_of_evacuation_area;
            if self.sweep_and_compact_segment(
                space.cast(),
                segment,
                start_of_evacuation_area,
                segment_will_be_evacuated,
                current_freelist_head.p(),
                current_freelist_length.p(),
            ) {
                segments_to_deallocate.push_back_copy(segment);
            }
            begin.inc();
        }
        // We cannot deallocate the segments during the above loop, so do it now.
        for segment in rt::values(segments_to_deallocate.begin_mut().__i, segments_to_deallocate.end_mut().__i) {
            self.free_table_segment(segment.base);
            space.segments.erase_value_segmented_table_segment(segment.p());
        }
        space.clear_invalidated_fields();
        let new_freelist = FreelistHead::<CppHeapPointerTableEntry, 536870912>::with_next(
            current_freelist_head,
            current_freelist_length,
        );
        space.freelist_head.store(new_freelist, MEMORY_ORDER_RELEASE);
        // DCHECK_EQ(space->freelist_length(), current_freelist_length);
        let num_live_entries = space
            .capacity::<{ ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>()
            .wrapping_sub(current_freelist_length);
        counters.cppheap_pointers_count().add_sample(num_live_entries as i32);
        num_live_entries
    }

    /// Verifies that all entries in the given space are valid.
    ///
    /// In practice, this means that every active entry must point to a valid
    /// (e.g. not freed or corrupted) object of the expected type. As a general
    /// rule, the table must be in a consistent state (and so pass verification)
    /// whenever we can execute JS or Wasm code.
    pub unsafe fn verify(&self, isolate: Ptr<Isolate>, space: Ptr<CppHeapPointerTableSpace>) {
        self.iterate_entries_in::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>(space.cast(), move |index: u32| {
            let payload = self.at_mut(index).get_raw_payload();
            let tag = payload.extract_tag::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT }>();
            if tag == cpp_heap_pointer_tag::FREE_ENTRY_TAG || tag == cpp_heap_pointer_tag::EVACUATION_ENTRY_TAG || tag == cpp_heap_pointer_tag::ZAPPED_ENTRY_TAG {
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
