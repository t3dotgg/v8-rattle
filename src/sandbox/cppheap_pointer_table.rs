// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/cppheap-pointer-table-inl.h, src/sandbox/cppheap-pointer-table.cc, src/sandbox/cppheap-pointer-table.h

use crate::include::v8_internal::{
    CPP_HEAP_POINTER_INDEX_SHIFT, CPP_HEAP_POINTER_MARK_BIT, CPP_HEAP_POINTER_PAYLOAD_SHIFT, CPP_HEAP_POINTER_TAG_MASK,
    CPP_HEAP_POINTER_TAG_SHIFT, MAX_CPP_HEAP_POINTERS, NULL_ADDRESS, NULL_CPP_HEAP_POINTER_HANDLE, TagRange,
};
use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use crate::lib::atomic::{
    AtomicBaseCppHeapPointerTablePayloadTaggingScheme, AtomicBaseFreelistHead, AtomicBasePerThreadSynchState,
    AtomicCppHeapPointerTablePayloadTaggingScheme, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE,
};
use crate::lib::iterator::{ne_segmented_table_segment, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::optional;
use crate::lib::set::SetSegmentedTableSegment;
use crate::lib::tree::{TreeConstIteratorSegmentedTableSegment, TreeNodeSegmentedTableSegment};
use crate::lib::vector::VectorSegmentedTableSegment;
use crate::src::base::iterator::reversed;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::sandbox::compactible_external_entity_table::{
    COMPACTION_ABORTED_MARKER, CompactibleExternalEntityTable, CompactibleExternalEntityTableSpace, EvacuateMarkMode,
};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace};
use crate::src::sandbox::segmented_table::{FreelistHead, SegmentedTable, SegmentedTableBase, SegmentedTableSegment};
use crate::src::sandbox::tagged_payload::TaggedPayload;

/// *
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
    pub payload: AtomicCppHeapPointerTablePayloadTaggingScheme,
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
    pub unsafe fn get_raw_payload(this: *const Self) -> TaggedPayload<CppHeapPointerTablePayloadTaggingScheme> {
        AtomicBaseCppHeapPointerTablePayloadTaggingScheme::load(&raw const (*this).payload.base, MEMORY_ORDER_RELAXED)
    }

    #[inline]
    pub unsafe fn set_raw_payload(
        this: *mut Self,
        new_payload: TaggedPayload<CppHeapPointerTablePayloadTaggingScheme>,
    ) {
        AtomicBaseCppHeapPointerTablePayloadTaggingScheme::store(
            &raw mut (*this).payload.base,
            new_payload,
            MEMORY_ORDER_RELAXED,
        );
    }
}

//  We expect CppHeapPointerTable entries to consist of a single 64-bit word.
const _: () = assert!(size_of::<CppHeapPointerTableEntry>() == 8);

/// *
/// Trait used to implement table compaction for CppHeapPointerTableEntry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry {
    pub _empty: u8,
}

impl ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry {
    pub const NULL_HANDLE: u32 = NULL_CPP_HEAP_POINTER_HANDLE;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTableSpace {
    pub base: CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
}

impl CppHeapPointerTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::new() } }
}

impl CppHeapPointerTableSpace {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::construct(
            this as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::destroy(
            this as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
        );
    }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl Construct for CppHeapPointerTableSpace {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CppHeapPointerTableSpace::construct(this) }
}

impl Destroy for CppHeapPointerTableSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CppHeapPointerTableSpace::destroy(this) }
}

impl CppHeapPointerTableEntry {
    // Include the non-inl header before the rest of the headers.

    /// Make this entry a cpp heap pointer entry containing the given pointer
    /// tagged with the given tag.
    #[inline]
    pub unsafe fn make_pointer_entry(this: *mut Self, value: usize, tag: CppHeapPointerTag, mark_as_alive: bool) {
        // Top bits must be zero, otherwise we'd loose information when shifting.
        let mut new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(value, tag);
        if mark_as_alive {
            TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::set_mark_bit::<
                { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT },
            >(&raw mut new_payload);
        }
        AtomicBaseCppHeapPointerTablePayloadTaggingScheme::store(
            &raw mut (*this).payload.base,
            new_payload,
            MEMORY_ORDER_RELEASE,
        );
    }

    /// Load and untag the pointer stored in this entry.
    /// This entry must be a pointer entry.
    /// If the tag of the entry is not within the specified tag range, the
    /// resulting pointer will be invalid and cannot be dereferenced.
    #[inline]
    pub unsafe fn get_pointer(this: *const Self, tag_range: TagRange) -> usize {
        let payload = AtomicBaseCppHeapPointerTablePayloadTaggingScheme::load(
            &raw const (*this).payload.base,
            MEMORY_ORDER_ACQUIRE,
        );
        payload.untag(tag_range)
    }

    /// Tag and store the given pointer in this entry.
    /// This entry must be a pointer entry.
    #[inline]
    pub unsafe fn set_pointer(this: *mut Self, value: usize, tag: CppHeapPointerTag) {
        // Top bits must be zero, otherwise we'd loose information when shifting.
        let mut old_payload = AtomicBaseCppHeapPointerTablePayloadTaggingScheme::load(
            &raw const (*this).payload.base,
            MEMORY_ORDER_RELAXED,
        );
        loop {
            let mut new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
                { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
                { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
            >(value, tag);
            if old_payload.has_mark_bit_set::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT }>()
            {
                TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::set_mark_bit::<
                    { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT },
                >(&raw mut new_payload);
            }
            if AtomicBaseCppHeapPointerTablePayloadTaggingScheme::compare_exchange_weak_with_f(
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

    /// Invalidate the entry. Any access to a zapped entry will result in an
    /// invalid pointer that will crash upon dereference.
    #[inline]
    pub unsafe fn make_zapped_entry(this: *mut Self) {
        let new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(NULL_ADDRESS, cpp_heap_pointer_tag::ZAPPED_ENTRY_TAG);
        AtomicBaseCppHeapPointerTablePayloadTaggingScheme::store(
            &raw mut (*this).payload.base,
            new_payload,
            MEMORY_ORDER_RELAXED,
        );
    }
}

pub trait MakeFreelistEntry: Sized {
    unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32);
}

impl CppHeapPointerTableEntry {
    /// Make this entry a freelist entry, containing the index of the next entry
    /// on the freelist.
    #[inline]
    pub unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32) {
        const { assert!(MAX_CPP_HEAP_POINTERS <= u32::MAX as usize) };
        let new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(next_entry_index as usize, cpp_heap_pointer_tag::FREE_ENTRY_TAG);
        AtomicBaseCppHeapPointerTablePayloadTaggingScheme::store(
            &raw mut (*this).payload.base,
            new_payload,
            MEMORY_ORDER_RELAXED,
        );
    }
}

impl MakeFreelistEntry for CppHeapPointerTableEntry {
    #[inline(always)]
    unsafe fn make_freelist_entry(this: *mut Self, next_entry_index: u32) {
        CppHeapPointerTableEntry::make_freelist_entry(this, next_entry_index)
    }
}

pub trait GetNextFreelistEntryIndex: Sized {
    unsafe fn get_next_freelist_entry_index(this: *const Self) -> optional<u32>;
}

impl CppHeapPointerTableEntry {
    /// Get the index of the next entry on the freelist. This method may be
    /// called even when the entry is not a freelist entry. However, the result
    /// is only valid if this is a freelist entry. This behaviour is required
    /// for efficient entry allocation, see try_allocate_entry_from_freelist.
    #[inline]
    pub unsafe fn get_next_freelist_entry_index(this: *const Self) -> optional<u32> {
        let payload = AtomicBaseCppHeapPointerTablePayloadTaggingScheme::load(
            &raw const (*this).payload.base,
            MEMORY_ORDER_RELAXED,
        );
        payload.extract_freelist_link::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::FREE_ENTRY_TAG }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_MASK }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT }>()
    }
}

impl GetNextFreelistEntryIndex for CppHeapPointerTableEntry {
    #[inline(always)]
    unsafe fn get_next_freelist_entry_index(this: *const Self) -> optional<u32> {
        CppHeapPointerTableEntry::get_next_freelist_entry_index(this)
    }
}

impl CppHeapPointerTableEntry {
    /// Mark this entry as alive during table garbage collection. Returns true if
    /// the entry transitioned from un-marked to marked, and false otherwise.
    #[inline]
    pub unsafe fn mark(this: *mut Self) -> bool {
        let mut old_payload = AtomicBaseCppHeapPointerTablePayloadTaggingScheme::load(
            &raw const (*this).payload.base,
            MEMORY_ORDER_RELAXED,
        );
        loop {
            if old_payload.has_mark_bit_set::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT }>()
            {
                return false;
            }
            let mut new_payload = old_payload;
            TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::set_mark_bit::<
                { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT },
            >(&raw mut new_payload);
            if AtomicBaseCppHeapPointerTablePayloadTaggingScheme::compare_exchange_weak(
                &raw mut (*this).payload.base,
                &raw mut old_payload,
                new_payload,
                MEMORY_ORDER_RELAXED,
            ) {
                return true;
            }
        }
    }
}

pub trait MakeEvacuationEntry: Sized {
    unsafe fn make_evacuation_entry(this: *mut Self, handle_location: usize);
}

impl CppHeapPointerTableEntry {
    /// Make this entry an evacuation entry containing the address of the handle to
    /// the entry being evacuated.
    #[inline]
    pub unsafe fn make_evacuation_entry(this: *mut Self, handle_location: usize) {
        let new_payload = TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::new::<
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::PAYLOAD_SHIFT },
            { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT },
        >(handle_location, cpp_heap_pointer_tag::EVACUATION_ENTRY_TAG);
        AtomicBaseCppHeapPointerTablePayloadTaggingScheme::store(
            &raw mut (*this).payload.base,
            new_payload,
            MEMORY_ORDER_RELAXED,
        );
    }
}

impl MakeEvacuationEntry for CppHeapPointerTableEntry {
    #[inline(always)]
    unsafe fn make_evacuation_entry(this: *mut Self, handle_location: usize) {
        CppHeapPointerTableEntry::make_evacuation_entry(this, handle_location)
    }
}

impl CppHeapPointerTableEntry {
    /// Copy the content of the provided entry into this entry.
    #[inline]
    pub unsafe fn copy_from(this: *mut Self, other: *const Self) {
        let payload = AtomicBaseCppHeapPointerTablePayloadTaggingScheme::load(
            &raw const (*other).payload.base,
            MEMORY_ORDER_RELAXED,
        );
        AtomicBaseCppHeapPointerTablePayloadTaggingScheme::store(
            &raw mut (*this).payload.base,
            payload,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Move the content of this entry into the provided entry, possibly clearing
    /// the marking bit. Used during table compaction and during promotion.
    /// Invalidates the source entry.
    #[inline]
    pub unsafe fn evacuate(this: *mut Self, dest: *mut Self, mode: EvacuateMarkMode) {
        let payload = AtomicBaseCppHeapPointerTablePayloadTaggingScheme::load(
            &raw const (*this).payload.base,
            MEMORY_ORDER_RELAXED,
        );
        // We expect to only evacuate entries containing external pointers.
        AtomicBaseCppHeapPointerTablePayloadTaggingScheme::store(
            &raw mut (*dest).payload.base,
            payload,
            MEMORY_ORDER_RELAXED,
        );
        // The destination entry takes ownership of the pointer.
        Self::make_zapped_entry(this);
    }
}

impl CppHeapPointerTable {
    /// Retrieves the entry referenced by the given handle.
    ///
    /// The tag of the entry must be within the specified range of tags.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn get(this: *const Self, handle: u32, tag_range: TagRange) -> usize {
        let index = Self::handle_to_index(handle);
        CppHeapPointerTableEntry::get_pointer(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at_const(&raw const (*this).base.base.base, index),
            tag_range,
        )
    }

    /// Sets the entry referenced by the given handle.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn set(this: *mut Self, handle: u32, value: usize, tag: CppHeapPointerTag) {
        let index = Self::handle_to_index(handle);
        CppHeapPointerTableEntry::set_pointer(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, index),
            value,
            tag,
        );
    }
}

pub trait AllocateAndInitializeEntry<T>: Sized {
    unsafe fn allocate_and_initialize_entry(this: *mut Self, space: *mut T, initial_value: usize, tag: u16) -> u32;
}

impl CppHeapPointerTable {
    /// Allocates a new entry in the given space. The caller must provide the
    /// initial value and tag for the entry.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn allocate_and_initialize_entry(
        this: *mut Self,
        space: *mut CppHeapPointerTableSpace,
        initial_value: usize,
        tag: CppHeapPointerTag,
    ) -> u32 {
        let index = CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::allocate_entry::<
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::END_OF_READ_ONLY_INDEX },
        >(
            this as *mut CompactibleExternalEntityTable<CppHeapPointerTableEntry>,
            space as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
        );
        CppHeapPointerTableEntry::make_pointer_entry(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, index),
            initial_value,
            tag,
            ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::allocate_black(
                space as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
            ),
        );
        let handle = Self::index_to_handle(index);
        handle
    }
}

impl AllocateAndInitializeEntry<CppHeapPointerTableSpace> for CppHeapPointerTable {
    #[inline(always)]
    unsafe fn allocate_and_initialize_entry(
        this: *mut Self,
        space: *mut CppHeapPointerTableSpace,
        initial_value: usize,
        tag: CppHeapPointerTag,
    ) -> u32 {
        CppHeapPointerTable::allocate_and_initialize_entry(this, space, initial_value, tag)
    }
}

impl CppHeapPointerTable {
    /// Duplicates an entry, returning a handle to the new entry.
    ///
    /// This method is atomic and can be called from background threads.
    #[inline]
    pub unsafe fn duplicate_entry(this: *mut Self, space: *mut CppHeapPointerTableSpace, handle: u32) -> u32 {
        let old_index = Self::handle_to_index(handle);
        let new_index = CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::allocate_entry::<
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::END_OF_READ_ONLY_INDEX },
        >(
            this as *mut CompactibleExternalEntityTable<CppHeapPointerTableEntry>,
            space as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
        );
        if new_index == 0 {
            return NULL_CPP_HEAP_POINTER_HANDLE;
        }
        CppHeapPointerTableEntry::copy_from(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, new_index),
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*this).base.base.base, old_index),
        );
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
    pub unsafe fn mark(this: *mut Self, space: *mut CppHeapPointerTableSpace, handle: u32, handle_location: usize) {
        // If the handle is null, it doesn't have an EPT entry; no mark is needed.
        if handle == NULL_CPP_HEAP_POINTER_HANDLE {
            return;
        }
        let index = Self::handle_to_index(handle);
        // Bail out in case the entry was already marked.
        if !CppHeapPointerTableEntry::mark(SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(
            &raw mut (*this).base.base.base,
            index,
        )) {
            return;
        }
        // If the table is being compacted and the entry is inside the evacuation
        // area, then allocate and set up an evacuation entry for it. Only one such
        // entry must exist for any given `handle_location` which is ensured by
        // properly bailing out on marked entries above.
        CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::maybe_create_evacuation_entry(
            this as *mut CompactibleExternalEntityTable<CppHeapPointerTableEntry>,
            space as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
            index,
            handle_location,
        );
    }

    #[inline]
    pub unsafe fn is_valid_handle(handle: u32) -> bool {
        let index = handle >> CPP_HEAP_POINTER_INDEX_SHIFT;
        handle == index << CPP_HEAP_POINTER_INDEX_SHIFT
    }

    #[inline]
    pub unsafe fn handle_to_index(handle: u32) -> u32 {
        let index = handle >> CPP_HEAP_POINTER_INDEX_SHIFT;
        index
    }

    #[inline]
    pub unsafe fn index_to_handle(index: u32) -> u32 {
        let handle = index << CPP_HEAP_POINTER_INDEX_SHIFT;
        handle
    }
}

impl CppHeapPointerTableSpace {
    #[inline]
    pub unsafe fn notify_cpp_heap_pointer_field_invalidated(this: *mut Self, field_address: usize) {
        CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::add_invalidated_field(
            this as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
            field_address,
        );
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
    pub unsafe fn sweep_and_compact(
        this: *mut Self,
        space: *mut CppHeapPointerTableSpace,
        counters: *mut Counters,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(
            &raw mut (*(space as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>)).mutex,
        ));
        // Same for the invalidated fields mutex.
        let _invalidated_fields_guard =
            rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).base.invalidated_fields_mutex));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        AtomicBaseFreelistHead::store(
            &raw mut (*(space as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>))
                .freelist_head
                .base,
            ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER,
            MEMORY_ORDER_RELAXED,
        );
        // When compacting, we can compute the number of unused segments at the end of
        // the table and skip those during sweeping.
        let mut start_of_evacuation_area = AtomicBasePerThreadSynchState::load(
            &raw const (*space).base.start_of_evacuation_area.base.base,
            MEMORY_ORDER_RELAXED,
        );
        let mut evacuation_was_successful = false;
        if CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::is_compacting(
            space as *const CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
        ) {
            if CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::compacting_was_aborted(
                space as *const CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
            ) {
                // Extract the original start_of_evacuation_area value so that the
                // DCHECKs below and in try_resolve_evacuation_entry_during_sweeping work.
                start_of_evacuation_area &= !COMPACTION_ABORTED_MARKER;
            } else {
                evacuation_was_successful = true;
            }
            CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::stop_compacting(
                space as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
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
        rt::scoped!(VectorSegmentedTableSegment, segments_to_deallocate = VectorSegmentedTableSegment::new());
        let range = reversed::<
            *mut SetSegmentedTableSegment,
            reverse_iterator<TreeConstIteratorSegmentedTableSegment>,
            SetSegmentedTableSegment,
        >(
            &raw mut (*(space as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>)).segments,
        );
        let mut begin = range.begin();
        let end = range.end();
        while ne_segmented_table_segment::<CppHeapPointerTableEntry, 536870912>(begin, end) {
            let segment = *begin.deref_3::<*const SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>>();
            let segment_will_be_evacuated = evacuation_was_successful
                && segment
                    .first_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>()
                    >= start_of_evacuation_area;
            if CompactibleExternalEntityTable::<CppHeapPointerTableEntry>::sweep_and_compact_segment(
                this as *mut CompactibleExternalEntityTable<CppHeapPointerTableEntry>,
                space as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
                segment,
                start_of_evacuation_area,
                segment_will_be_evacuated,
                &raw mut current_freelist_head,
                &raw mut current_freelist_length,
            ) {
                VectorSegmentedTableSegment::push_back(&raw mut segments_to_deallocate, segment);
            }
            reverse_iterator::<TreeConstIteratorSegmentedTableSegment>::inc(&raw mut begin);
        }
        // We cannot deallocate the segments during the above loop, so do it now.
        for segment in rt::values(
            VectorSegmentedTableSegment::begin(&raw mut segments_to_deallocate).__i,
            VectorSegmentedTableSegment::end(&raw mut segments_to_deallocate).__i,
        ) {
            SegmentedTableBase::free_table_segment(&raw mut (*this).base.base.base.base, segment.base);
            SetSegmentedTableSegment::erase_k::<TreeNodeSegmentedTableSegment, allocator<TreeNodeSegmentedTableSegment>>(
                &raw mut (*(space as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>)).segments,
                &raw const segment,
            );
        }
        CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::clear_invalidated_fields(
            space as *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
        );
        let new_freelist = FreelistHead::<CppHeapPointerTableEntry, 536870912>::with_next(
            current_freelist_head,
            current_freelist_length,
        );
        AtomicBaseFreelistHead::store(
            &raw mut (*(space as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>))
                .freelist_head
                .base,
            new_freelist,
            MEMORY_ORDER_RELEASE,
        );
        let num_live_entries = ExternalEntityTableSpace::<CppHeapPointerTableEntry, 536870912>::capacity::<
            { ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(space as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>)
        .wrapping_sub(current_freelist_length);
        Histogram::add_sample(Counters::cppheap_pointers_count(counters), num_live_entries as i32);
        num_live_entries
    }

    /// Verifies that all entries in the given space are valid.
    ///
    /// In practice, this means that every active entry must point to a valid
    /// (e.g. not freed or corrupted) object of the expected type. As a general
    /// rule, the table must be in a consistent state (and so pass verification)
    /// whenever we can execute JS or Wasm code.
    pub unsafe fn verify(this: *mut Self, isolate: *mut Isolate, space: *mut CppHeapPointerTableSpace) {
        ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::iterate_entries_in::<
            CppHeapPointerTableVerifyClosure,
            { SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(
            &raw mut (*this).base.base,
            space as *mut ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>,
            CppHeapPointerTableVerifyClosure { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTableVerifyClosure {
    pub this_: *mut CppHeapPointerTable,
}

impl CppHeapPointerTableVerifyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        let payload = CppHeapPointerTableEntry::get_raw_payload(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(&raw mut (*(*this).this_).base.base.base, index),
        );
        let tag = payload.extract_tag::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT }>();
        if tag == cpp_heap_pointer_tag::FREE_ENTRY_TAG
            || tag == cpp_heap_pointer_tag::EVACUATION_ENTRY_TAG
            || tag == cpp_heap_pointer_tag::ZAPPED_ENTRY_TAG
        {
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
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, index: u32);
}

impl Call for CppHeapPointerTableVerifyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, index: u32) { CppHeapPointerTableVerifyClosure::call(this, index) }
}
