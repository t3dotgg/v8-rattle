// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/compactible-external-entity-table-inl.h, src/sandbox/compactible-external-entity-table.h

use crate::include::v8_internal::MB;
use crate::lib::algorithm::find_usize;
use crate::lib::atomic::{
    AtomicBasePerThreadSynchState, AtomicU32, CxxAtomicBaseImplFreelistHead, MEMORY_ORDER_RELAXED, __atomic_base,
    atomic,
};
use crate::lib::functional::less;
use crate::lib::iterator::{eq_wrap_iter_wrap_iter, prev_with_n};
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::set::set;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::{__tree, __tree_const_iterator, __tree_node_2, __tree_node_destructor};
use crate::lib::vector::VectorElementOfImplCorpusTypeAllocator;
use crate::src::base::logging::check;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::synchronization_point_support::{SynchronizationPointSupport, synchronization_point};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::logging::counters::Histogram;
use crate::src::sandbox::cppheap_pointer_table::{
    CppHeapPointerTableEntry, CppHeapPointerTablePayloadTaggingScheme,
    ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry, GetNextFreelistEntryIndex, MakeEvacuationEntry,
    MakeFreelistEntry,
};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTableSpace};
use crate::src::sandbox::external_pointer_table::{
    ExternalEntityTableCompactionTraitsExternalPointerTableEntry, ExternalPointerTableEntry,
    ExternalPointerTablePayloadTaggingScheme,
};
use crate::src::sandbox::segmented_table::{FreelistHead, InitializeFreeList, SegmentedTable, SegmentedTableSegment};
use crate::src::sandbox::tagged_payload::TaggedPayload;

/// Specifies how the marking bit of an entry should be handled during
/// evacuation.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EvacuateMarkMode {
    /// Verify the entry is unmarked and leave it unmarked. Used during table
    /// compaction when entries in the evacuation area have already been swept and
    /// unmarked, and during Scavenger promotion when entries in the young space
    /// are unmarked.
    LeaveUnmarked,
    /// Explicitly clear the marking bit on the destination entry. Used during GC
    /// promotion when marked young entries are promoted and should start unmarked
    /// in old space.
    ClearMark,
}

/// Outcome of external pointer table compaction to use for the
/// ExternalPointerTableCompactionOutcome histogram.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExternalEntityTableCompactionOutcome {
    /// Compaction was successful.
    Success = 0,
    /// Outcome 1, partial success, is no longer supported.
    /// Compaction was aborted because the freelist grew too short.
    Aborted = 2,
}

/// *
/// An intermediate table class that abstracts garbage collection mechanism
/// for pointer tables that support compaction.
///
/// Table compaction:
/// -----------------
/// The table's spaces are to some degree self-compacting: since the freelists
/// are sorted in ascending order, segments at the start of the table will
/// usually be fairly well utilized, while later segments might become
/// completely free, in which case they will be deallocated.
/// However, as a single live entry may keep an entire segment alive, the
/// following simple algorithm is used to compact a space if that is deemed
/// necessary:
/// - At the start of the GC marking phase, determine if a space needs to be
///   compacted. This decision is mostly based on the absolute and relative
///   size of the freelist.
/// - If compaction is needed, this algorithm determines by how many segments
///   it would like to shrink the space (N). It will then attempt to move all
///   live entries out of these segments so that they can be deallocated
///   afterwards during sweeping.
/// - The algorithm then simply selects the last N segments for evacuation, and
///   it "marks" them for evacuation simply by remembering the start of the
///   first selected segment. Everything after this threshold value then
///   becomes the evacuation area. In this way, it becomes very cheap to test
///   if an entry or segment should be evacuated: only a single integer
///   comparison against the threshold is required. It also establishes a
///   simple compaction invariant: compaction always moves an entry at or above
///   the threshold to a new position before the threshold.
/// - During marking, whenever a live entry inside the evacuation area is
///   found, a new "evacuation entry" is allocated from the freelist (which is
///   assumed to have enough free slots) and the address of the handle in the
///   object owning the table entry is written into it.
/// - During sweeping, these evacuation entries are resolved: the content of
///   the old entry is copied into the new entry and the handle in the object
///   is updated to point to the new entry.
///
/// When compacting, it is expected that the evacuation area contains few live
/// entries and that the freelist will be able to serve all evacuation entry
/// allocations. In that case, compaction is essentially free (very little
/// marking overhead, no memory overhead). However, it can happen that the
/// application allocates a large number of table entries during marking, in
/// which case we might end up allocating new entries inside the evacuation area
/// or even allocate entire new segments for the space that's being compacted.
/// If that situation is detected, compaction is aborted during marking.
///
/// This algorithm assumes that table entries (except for the null entry) are
/// never shared between multiple objects. Otherwise, the following could
/// happen: object A initially has handle H1 and is scanned during incremental
/// marking. Next, object B with handle H2 is scanned and marked for
/// evacuation. Afterwards, object A copies the handle H2 from object B.
/// During sweeping, only object B's handle will be updated to point to the
/// new entry while object A's handle is now dangling. If shared entries ever
/// become necessary, setting pointer handles would have to be guarded by
/// write barriers to avoid this scenario.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactibleExternalEntityTable<Entry> {
    pub base: ExternalEntityTable<Entry, 536870912>,
    pub _of: std::marker::PhantomData<Entry>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionResult {
    pub start_of_evacuation_area: u32,
    pub success: bool,
}

/// The Spaces used by pointer tables also contain the state related
/// to compaction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactibleExternalEntityTableSpace<Entry> {
    /// The freelist used by this space.
    /// This contains both the index of the first entry in the freelist and the
    /// total length of the freelist as both values need to be updated together
    /// in a single atomic operation to stay consistent in the case of concurrent
    /// entry allocations.
    pub freelist_head: atomic<
        FreelistHead<Entry, 536870912>,
        __atomic_base<FreelistHead<Entry, 536870912>, CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, 536870912>>>,
    >,
    /// The collection of segments belonging to this space.
    pub segments: set<
        SegmentedTableSegment<Entry, 536870912>,
        less<SegmentedTableSegment<Entry, 536870912>>,
        allocator<SegmentedTableSegment<Entry, 536870912>>,
        __tree<
            SegmentedTableSegment<Entry, 536870912>,
            less<SegmentedTableSegment<Entry, 536870912>>,
            allocator<SegmentedTableSegment<Entry, 536870912>>,
        >,
    >,
    /// Whether this is the internal RO space, which has special semantics:
    /// - read-only page permissions after initialization,
    /// - the space is not swept since slots are live by definition,
    /// - contains exactly one segment, located at offset 0, and
    /// - the segment's lifecycle is managed by `owning_table`.
    pub is_internal_read_only_space: bool,
    /// Mutex guarding access to the segments set.
    pub mutex: Mutex,
    pub allocate_black: bool,
    /// When compacting this space, this field contains the index of the first
    /// entry in the evacuation area. The evacuation area then consists of all
    /// segments above this threshold, and the goal of compaction is to move all
    /// live entries out of these segments so that they can be deallocated after
    /// sweeping. The field can have the following values:
    /// - NOT_COMPACTING_MARKER: compaction is not currently running.
    /// - A ENTRIES_PER_SEGMENT aligned value within: compaction is running and
    ///   all entries after this value should be evacuated.
    /// - A value that has COMPACTION_ABORTED_MARKER in its top bits:
    ///   compaction has been aborted during marking. The original start of the
    ///   evacuation area is still contained in the lower bits.
    pub start_of_evacuation_area: AtomicU32,
    /// List of external pointer fields that have been invalidated.
    /// Only used when table compaction is running.
    /// We expect very few (usually none at all) fields to be invalidated during
    /// a GC, so a std::vector is probably better than a std::set or similar.
    pub invalidated_fields: VectorElementOfImplCorpusTypeAllocator,
    /// Mutex guarding access to the invalidated_fields set.
    pub invalidated_fields_mutex: Mutex,
    pub _of: std::marker::PhantomData<Entry>,
}

impl<Entry: Copy> CompactibleExternalEntityTableSpace<Entry> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ExternalEntityTableSpace::<Entry, 536870912>::construct(
            this as *mut ExternalEntityTableSpace<Entry, 536870912>,
        );
        (*this).start_of_evacuation_area = AtomicU32::from_d(NOT_COMPACTING_MARKER);
        (*this).invalidated_fields = VectorElementOfImplCorpusTypeAllocator::new();
        Mutex::construct(&raw mut (*this).invalidated_fields_mutex);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Mutex::destroy(&raw mut (*this).invalidated_fields_mutex);
        VectorElementOfImplCorpusTypeAllocator::destroy(&raw mut (*this).invalidated_fields);
        ExternalEntityTableSpace::<Entry, 536870912>::destroy(this as *mut ExternalEntityTableSpace<Entry, 536870912>);
    }

    /// Routines for compaction. See the comment about table compaction above.
    #[inline]
    pub unsafe fn start_compacting(this: *mut Self, start_of_evacuation_area: u32) {
        AtomicBasePerThreadSynchState::store(
            &raw mut (*this).start_of_evacuation_area.base.base,
            start_of_evacuation_area,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn stop_compacting(this: *mut Self) {
        AtomicBasePerThreadSynchState::store(
            &raw mut (*this).start_of_evacuation_area.base.base,
            NOT_COMPACTING_MARKER,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn abort_compacting(this: *mut Self, start_of_evacuation_area: u32) {
        synchronization_point!(basic_string_view::<i8, CharTraitsI8> {
            __data: c"AbortCompacting".as_ptr(),
            __size: 15,
            _of: std::marker::PhantomData
        });
        let compaction_aborted_marker = start_of_evacuation_area | COMPACTION_ABORTED_MARKER;
        AtomicBasePerThreadSynchState::store(
            &raw mut (*this).start_of_evacuation_area.base.base,
            compaction_aborted_marker,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn is_compacting(this: *const Self) -> bool {
        AtomicBasePerThreadSynchState::load(&raw const (*this).start_of_evacuation_area.base.base, MEMORY_ORDER_RELAXED)
            != NOT_COMPACTING_MARKER
    }

    #[inline]
    pub unsafe fn compacting_was_aborted(this: *const Self) -> bool {
        let value = AtomicBasePerThreadSynchState::load(
            &raw const (*this).start_of_evacuation_area.base.base,
            MEMORY_ORDER_RELAXED,
        );
        (value & COMPACTION_ABORTED_MARKER) == COMPACTION_ABORTED_MARKER
    }

    #[inline]
    pub unsafe fn field_was_invalidated(this: *const Self, field_address: usize) -> bool {
        !eq_wrap_iter_wrap_iter::<usize>(
            find_usize::<*const usize>(
                VectorElementOfImplCorpusTypeAllocator::begin_const(&raw const (*this).invalidated_fields),
                VectorElementOfImplCorpusTypeAllocator::end_const(&raw const (*this).invalidated_fields),
                field_address,
            ),
            VectorElementOfImplCorpusTypeAllocator::end_const(&raw const (*this).invalidated_fields),
        )
    }

    #[inline]
    pub unsafe fn clear_invalidated_fields(this: *mut Self) {
        VectorElementOfImplCorpusTypeAllocator::clear(&raw mut (*this).invalidated_fields);
    }

    #[inline]
    pub unsafe fn add_invalidated_field(this: *mut Self, field_address: usize) {
        if Self::is_compacting(this) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).invalidated_fields_mutex));
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(
                &raw mut (*this).invalidated_fields,
                field_address,
            );
        }
    }

    /// Determine if compaction is needed and if so start the compaction.
    /// This is expected to be called at the start of the GC marking phase.
    pub unsafe fn start_compacting_if_needed<const N: usize, const M: usize, const K: usize>(this: *mut Self) {
        // Take the lock so that we can be sure that no other thread modifies the
        // segments set concurrently.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        // This method may be executed while other threads allocate entries from the
        // freelist. In that case, this method may use incorrect data to determine if
        // table compaction is necessary. That's fine however since in the worst
        // case, compaction will simply be aborted right away if the freelist became
        // too small.
        let num_free_entries = ExternalEntityTableSpace::<Entry, 536870912>::freelist_length(
            this as *const ExternalEntityTableSpace<Entry, 536870912>,
        );
        let num_total_entries = ExternalEntityTableSpace::<Entry, 536870912>::capacity::<N>(
            this as *mut ExternalEntityTableSpace<Entry, 536870912>,
        );
        // Current (somewhat arbitrary) heuristic: need compacting if the space is
        // more than 1MB in size, is at least 10% empty, and if at least one segment
        // can be freed after successful compaction.
        let free_ratio = num_free_entries as f64 / num_total_entries as f64;
        let mut num_segments_to_evacuate = ((num_free_entries / 2) as usize / N) as u32;
        let space_size = num_total_entries.wrapping_mul(M as u32);
        let mut should_compact = space_size >= (1 * MB) as u32 && free_ratio >= 0.10 && num_segments_to_evacuate >= 1;
        // However, if --stress-compaction is enabled, we compact whenever possible:
        // whenever we have at least two segments, one to evacuate entries into and
        // the other to evacuate entries from.
        if (*V8_FLAGS.p()).stress_compaction.to_bool() {
            should_compact = ExternalEntityTableSpace::<Entry, 536870912>::num_segments(
                this as *mut ExternalEntityTableSpace<Entry, 536870912>,
            ) > 1;
            num_segments_to_evacuate = num_segments_to_evacuate.max(1);
        }
        if should_compact {
            // If we're compacting, attempt to free up the last N segments so that they
            // can be decommitted afterwards.
            let first_segment_to_evacuate =
                *__tree_const_iterator::<
                    SegmentedTableSegment<Entry, 536870912>,
                    *mut __tree_node_2<SegmentedTableSegment<Entry, 536870912>>,
                >::deref::<SegmentedTableSegment<Entry, 536870912>>(&prev_with_n::<
                    __tree_const_iterator<
                        SegmentedTableSegment<Entry, 536870912>,
                        *mut __tree_node_2<SegmentedTableSegment<Entry, 536870912>>,
                    >,
                >(
                    set::<
                        SegmentedTableSegment<Entry, 536870912>,
                        less<SegmentedTableSegment<Entry, 536870912>>,
                        allocator<SegmentedTableSegment<Entry, 536870912>>,
                        __tree<
                            SegmentedTableSegment<Entry, 536870912>,
                            less<SegmentedTableSegment<Entry, 536870912>>,
                            allocator<SegmentedTableSegment<Entry, 536870912>>,
                        >,
                    >::end_2(&raw mut (*this).segments),
                    num_segments_to_evacuate as isize,
                ));
            let start_of_evacuation_area = first_segment_to_evacuate.first_entry::<K>();
            Self::start_compacting(this, start_of_evacuation_area);
        }
    }
}

/// This value indicates that this space is not currently being compacted. It
/// is set to uint32_t max so that determining whether an entry should be
/// evacuated becomes a single comparison:
/// `bool should_be_evacuated = index >= start_of_evacuation_area`.
pub const NOT_COMPACTING_MARKER: u32 = u32::MAX;

/// This value may be ORed into the start of evacuation area threshold
/// during the GC marking phase to indicate that compaction has been
/// aborted because the freelist grew too short and so evacuation entry
/// allocation is no longer possible. This will prevent any further
/// evacuation attempts as entries will be evacuated if their index is at or
/// above the start of the evacuation area, which is now a huge value.
pub const COMPACTION_ABORTED_MARKER: u32 = 0xf0000000;

impl<Entry: Copy> CompactibleExternalEntityTable<Entry> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: ExternalEntityTable::<Entry, 536870912>::new(), _of: std::marker::PhantomData }
    }

    // Include the non-inl header before the rest of the headers.

    /// Allocate an EPT entry from the space's freelist, or add a freshly-allocated
    /// segment to the space and allocate there.  If the space is compacting but
    /// the new index is above the evacuation threshold, abort compaction.
    #[inline]
    pub unsafe fn allocate_entry<const N: usize, const M: u32>(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTableSpace<Entry>,
    ) -> u32
    where
        unique_ptr_2<
            __tree_node_2<SegmentedTableSegment<Entry, 536870912>>,
            __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<Entry, 536870912>>>>,
        >: rt::Destroy,
        SegmentedTable<Entry, 536870912>: InitializeFreeList<Entry, 536870912>,
        Entry: GetNextFreelistEntryIndex,
    {
        let index = ExternalEntityTable::<Entry, 536870912>::allocate_entry::<N, M>(
            this as *mut ExternalEntityTable<Entry, 536870912>,
            space as *mut ExternalEntityTableSpace<Entry, 536870912>,
        );
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"AllocateEntry_Allocated".as_ptr(),
                __size: 23,
                _of: std::marker::PhantomData,
            },
        );
        // When we're compacting a space, we're trying to move all entries above a
        // threshold index (the start of the evacuation area) into segments below
        // that threshold. However, if the freelist becomes too short and we start
        // allocating entries inside the area that is supposed to be evacuated, we
        // need to abort compaction. This is not just an optimization but is also
        // required for correctness: during sweeping we might otherwise assume that
        // all entries inside the evacuation area have been moved and that these
        // segments can therefore be deallocated. In particular, this check will also
        // make sure that we abort compaction if we extend the space with a new
        // segment and allocate at least one entry in it (if that segment is located
        // after the threshold, otherwise it is unproblematic).
        let start_of_evacuation_area = AtomicBasePerThreadSynchState::load(
            &raw const (*space).start_of_evacuation_area.base.base,
            MEMORY_ORDER_RELAXED,
        );
        if index >= start_of_evacuation_area {
            CompactibleExternalEntityTableSpace::<Entry>::abort_compacting(space, start_of_evacuation_area);
        }
        index
    }

    #[inline]
    pub unsafe fn maybe_create_evacuation_entry(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTableSpace<Entry>,
        index: u32,
        handle_location: usize,
    ) where
        Entry: GetNextFreelistEntryIndex + MakeEvacuationEntry,
    {
        // Check if the entry should be evacuated for table compaction.
        // The current value of the start of the evacuation area is cached in a local
        // variable here as it otherwise may be changed by another marking thread
        // while this method runs, causing non-optimal behaviour (for example, the
        // allocation of an evacuation entry _after_ the entry that is evacuated).
        let start_of_evacuation_area = AtomicBasePerThreadSynchState::load(
            &raw const (*space).start_of_evacuation_area.base.base,
            MEMORY_ORDER_RELAXED,
        );
        if index >= start_of_evacuation_area {
            SynchronizationPointSupport::block_if_requested(
                SynchronizationPointSupport::get(),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MaybeCreateEvacuationEntry_InEvacuationArea".as_ptr(),
                    __size: 43,
                    _of: std::marker::PhantomData,
                },
            );
            let new_index = ExternalEntityTable::<Entry, 536870912>::allocate_entry_below(
                this as *mut ExternalEntityTable<Entry, 536870912>,
                space as *mut ExternalEntityTableSpace<Entry, 536870912>,
                start_of_evacuation_area,
            );
            if new_index != 0 {
                SynchronizationPointSupport::block_if_requested(
                    SynchronizationPointSupport::get(),
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"MaybeCreateEvacuationEntry_Allocated".as_ptr(),
                        __size: 36,
                        _of: std::marker::PhantomData,
                    },
                );
                // Even though the new entry will only be accessed during sweeping, this
                // still needs to be an atomic write as another thread may attempt (and
                // fail) to allocate the same table entry, thereby causing a read from
                // this memory location. Without an atomic store here, TSan would then
                // complain about a data race.
                <Entry as MakeEvacuationEntry>::make_evacuation_entry(
                    SegmentedTable::<Entry, 536870912>::at(this as *mut SegmentedTable<Entry, 536870912>, new_index),
                    handle_location,
                );
            } else {
                // In this case, the application has allocated a sufficiently large
                // number of entries from the freelist so that new entries would now be
                // allocated inside the area that is being compacted. While it would be
                // possible to shrink that area and continue compacting, we probably do
                // not want to put more pressure on the freelist and so instead simply
                // abort compaction here. Entries that have already been visited will
                // still be compacted during Sweep, but there is no guarantee that any
                // blocks at the end of the table will now be completely free.
                CompactibleExternalEntityTableSpace::<Entry>::abort_compacting(space, start_of_evacuation_area);
            }
        }
    }
}

impl CompactibleExternalEntityTable<ExternalPointerTableEntry> {
    pub unsafe fn finish_compaction(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>,
        counter: *mut Histogram,
    ) -> CompactionResult {
        // When compacting, we can compute the number of unused segments at the end of
        // the table and deallocate those after sweeping.
        let mut start_of_evacuation_area = AtomicBasePerThreadSynchState::load(
            &raw const (*space).start_of_evacuation_area.base.base,
            MEMORY_ORDER_RELAXED,
        );
        let mut evacuation_was_successful = false;
        if CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::is_compacting(space) {
            let mut outcome = ExternalEntityTableCompactionOutcome::Aborted;
            if CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::compacting_was_aborted(space) {
                // Compaction was aborted during marking because the freelist grew to
                // short. In this case, it is not guaranteed that any segments will now be
                // completely free.  Extract the original start_of_evacuation_area value.
                start_of_evacuation_area &= !COMPACTION_ABORTED_MARKER;
            } else {
                // Entry evacuation was successful so all segments inside the evacuation
                // area are now guaranteed to be free and so can be deallocated.
                evacuation_was_successful = true;
                outcome = ExternalEntityTableCompactionOutcome::Success;
            }
            CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::stop_compacting(space);
            Histogram::add_sample(counter, outcome as i32);
        }
        CompactionResult { start_of_evacuation_area, success: evacuation_was_successful }
    }

    pub unsafe fn try_resolve_evacuation_entry_during_sweeping(
        this: *mut Self,
        new_index: u32,
        handle_location: *mut u32,
        start_of_evacuation_area: u32,
    ) -> bool {
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ResolveEvacuationEntryDuringSweeping".as_ptr(),
                __size: 36,
                _of: std::marker::PhantomData,
            },
        );
        let old_handle = *handle_location;
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ResolveEvacuationEntryDuringSweeping_HandleRead".as_ptr(),
                __size: 47,
                _of: std::marker::PhantomData,
            },
        );
        // 1. Bail out if handle was overwritten with null after compaction start.
        // This happens when resetting handles.
        if old_handle == ExternalEntityTableCompactionTraitsExternalPointerTableEntry::NULL_HANDLE {
            return false;
        }
        // Every non-null handle must be a valid handle; if not, memory corruption
        // occurred.
        check!(
            ExternalEntityTableCompactionTraitsExternalPointerTableEntry::is_valid_handle(old_handle),
            c"Traits::IsValidHandle(old_handle)"
        );
        // 2. Bail out if handle was overwritten with a valid handle below compaction
        // frontier. This can happen when setting a new handle after compaction has
        // started.
        let old_index = ExternalEntityTableCompactionTraitsExternalPointerTableEntry::handle_to_index(old_handle);
        if old_index < start_of_evacuation_area {
            return false;
        }
        let new_handle = ExternalEntityTableCompactionTraitsExternalPointerTableEntry::index_to_handle(new_index);
        let new_entry = SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
            this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
            new_index,
        );
        ExternalPointerTableEntry::evacuate(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
                this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
                old_index,
            ),
            new_entry,
            EvacuateMarkMode::LeaveUnmarked,
        );
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ResolveEvacuationEntryDuringSweeping_Evacuated".as_ptr(),
                __size: 46,
                _of: std::marker::PhantomData,
            },
        );
        *handle_location = new_handle;
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ResolveEvacuationEntryDuringSweeping_HandleUpdated".as_ptr(),
                __size: 50,
                _of: std::marker::PhantomData,
            },
        );
        ExternalEntityTableCompactionTraitsExternalPointerTableEntry::relocate_auxiliary_entry_data(
            this, old_index, new_index,
        );
        true
    }

    pub unsafe fn sweep_and_compact_segment(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTableSpace<ExternalPointerTableEntry>,
        segment: SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
        start_of_evacuation_area: u32,
        segment_will_be_evacuated: bool,
        mut current_freelist_head: *mut u32,
        mut current_freelist_length: *mut u32,
    ) -> bool {
        let previous_freelist_head = *current_freelist_head;
        let previous_freelist_length = *current_freelist_length;
        let add_to_freelist = SweepAndCompactSegmentClosure::<ExternalPointerTableEntry> {
            this_: this,
            current_freelist_head: &raw mut current_freelist_head,
            current_freelist_length: &raw mut current_freelist_length,
            _of: std::marker::PhantomData,
        };
        let mut i =
            segment.last_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
        while i
            >= segment.first_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>()
        {
            'next: {
                let payload = ExternalPointerTableEntry::get_raw_payload(SegmentedTable::<
                    ExternalPointerTableEntry,
                    536870912,
                >::at(
                    this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
                    i,
                ));
                if payload.contains_evacuation_entry::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::TAG_SHIFT }, { TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::EVACUATION_ENTRY_TAG }>() {
                    SynchronizationPointSupport::block_if_requested(SynchronizationPointSupport::get(), basic_string_view::<i8, CharTraitsI8> { __data: c"SweepAndCompactSegment_EvacuationEntry".as_ptr(), __size: 38, _of: std::marker::PhantomData });
                    let handle_location = payload.extract_evacuation_entry_handle_location() as *mut u32;
                    // Bail out if field was invalidated. This can happen when objects change
                    // their underlying layout.
                    if CompactibleExternalEntityTableSpace::<ExternalPointerTableEntry>::field_was_invalidated(space, handle_location as usize) {
                        SweepAndCompactSegmentClosure::<ExternalPointerTableEntry>::call(&raw const add_to_freelist, i);
                        break 'next;
                    }
                    if !Self::try_resolve_evacuation_entry_during_sweeping(this, i, handle_location, start_of_evacuation_area) {
                        SweepAndCompactSegmentClosure::<ExternalPointerTableEntry>::call(&raw const add_to_freelist, i);
                    }
                } else if !payload.has_mark_bit_set::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>() {
                    SynchronizationPointSupport::block_if_requested(SynchronizationPointSupport::get(), basic_string_view::<i8, CharTraitsI8> { __data: c"SweepAndCompactSegment_FreeEntry".as_ptr(), __size: 32, _of: std::marker::PhantomData });
                    ExternalEntityTableCompactionTraitsExternalPointerTableEntry::free_entry(this, i);
                    SweepAndCompactSegmentClosure::<ExternalPointerTableEntry>::call(&raw const add_to_freelist, i);
                } else {
                    SynchronizationPointSupport::block_if_requested(SynchronizationPointSupport::get(), basic_string_view::<i8, CharTraitsI8> { __data: c"SweepAndCompactSegment_ClearMarkBit".as_ptr(), __size: 35, _of: std::marker::PhantomData });
                    let mut new_payload = payload;
                    TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::clear_mark_bit::<{ TaggedPayload::<ExternalPointerTablePayloadTaggingScheme>::MARK_BIT }>(&raw mut new_payload);
                    ExternalPointerTableEntry::set_raw_payload(SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>, i), new_payload);
                }
            }
            i = i.wrapping_sub(1);
        }
        let free_entries = (*current_freelist_length).wrapping_sub(previous_freelist_length);
        let segment_is_empty =
            free_entries as usize == ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT;
        if segment_is_empty || segment_will_be_evacuated {
            *current_freelist_head = previous_freelist_head;
            *current_freelist_length = previous_freelist_length;
            return true;
        }
        false
    }
}

impl CompactibleExternalEntityTable<CppHeapPointerTableEntry> {
    pub unsafe fn try_resolve_evacuation_entry_during_sweeping(
        this: *mut Self,
        new_index: u32,
        handle_location: *mut u32,
        start_of_evacuation_area: u32,
    ) -> bool {
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ResolveEvacuationEntryDuringSweeping".as_ptr(),
                __size: 36,
                _of: std::marker::PhantomData,
            },
        );
        let old_handle = *handle_location;
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ResolveEvacuationEntryDuringSweeping_HandleRead".as_ptr(),
                __size: 47,
                _of: std::marker::PhantomData,
            },
        );
        // 1. Bail out if handle was overwritten with null after compaction start.
        // This happens when resetting handles.
        if old_handle == ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry::NULL_HANDLE {
            return false;
        }
        // Every non-null handle must be a valid handle; if not, memory corruption
        // occurred.
        check!(
            ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry::is_valid_handle(old_handle),
            c"Traits::IsValidHandle(old_handle)"
        );
        // 2. Bail out if handle was overwritten with a valid handle below compaction
        // frontier. This can happen when setting a new handle after compaction has
        // started.
        let old_index = ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry::handle_to_index(old_handle);
        if old_index < start_of_evacuation_area {
            return false;
        }
        let new_handle = ExternalEntityTableCompactionTraitsCppHeapPointerTableEntry::index_to_handle(new_index);
        let new_entry = SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(
            this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
            new_index,
        );
        CppHeapPointerTableEntry::evacuate(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(
                this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
                old_index,
            ),
            new_entry,
            EvacuateMarkMode::LeaveUnmarked,
        );
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ResolveEvacuationEntryDuringSweeping_Evacuated".as_ptr(),
                __size: 46,
                _of: std::marker::PhantomData,
            },
        );
        *handle_location = new_handle;
        SynchronizationPointSupport::block_if_requested(
            SynchronizationPointSupport::get(),
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ResolveEvacuationEntryDuringSweeping_HandleUpdated".as_ptr(),
                __size: 50,
                _of: std::marker::PhantomData,
            },
        );
        true
    }

    pub unsafe fn sweep_and_compact_segment(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTableSpace<CppHeapPointerTableEntry>,
        segment: SegmentedTableSegment<CppHeapPointerTableEntry, 536870912>,
        start_of_evacuation_area: u32,
        segment_will_be_evacuated: bool,
        mut current_freelist_head: *mut u32,
        mut current_freelist_length: *mut u32,
    ) -> bool {
        let previous_freelist_head = *current_freelist_head;
        let previous_freelist_length = *current_freelist_length;
        let add_to_freelist = SweepAndCompactSegmentClosure::<CppHeapPointerTableEntry> {
            this_: this,
            current_freelist_head: &raw mut current_freelist_head,
            current_freelist_length: &raw mut current_freelist_length,
            _of: std::marker::PhantomData,
        };
        let mut i =
            segment.last_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
        while i
            >= segment.first_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT }>()
        {
            'next: {
                let payload = CppHeapPointerTableEntry::get_raw_payload(SegmentedTable::<
                    CppHeapPointerTableEntry,
                    536870912,
                >::at(
                    this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
                    i,
                ));
                if payload.contains_evacuation_entry::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_MASK }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::TAG_SHIFT }, { TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::EVACUATION_ENTRY_TAG }>() {
                    SynchronizationPointSupport::block_if_requested(SynchronizationPointSupport::get(), basic_string_view::<i8, CharTraitsI8> { __data: c"SweepAndCompactSegment_EvacuationEntry".as_ptr(), __size: 38, _of: std::marker::PhantomData });
                    let handle_location = payload.extract_evacuation_entry_handle_location() as *mut u32;
                    // Bail out if field was invalidated. This can happen when objects change
                    // their underlying layout.
                    if CompactibleExternalEntityTableSpace::<CppHeapPointerTableEntry>::field_was_invalidated(space, handle_location as usize) {
                        SweepAndCompactSegmentClosure::<CppHeapPointerTableEntry>::call(&raw const add_to_freelist, i);
                        break 'next;
                    }
                    if !Self::try_resolve_evacuation_entry_during_sweeping(this, i, handle_location, start_of_evacuation_area) {
                        SweepAndCompactSegmentClosure::<CppHeapPointerTableEntry>::call(&raw const add_to_freelist, i);
                    }
                } else if !payload.has_mark_bit_set::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT }>() {
                    SynchronizationPointSupport::block_if_requested(SynchronizationPointSupport::get(), basic_string_view::<i8, CharTraitsI8> { __data: c"SweepAndCompactSegment_FreeEntry".as_ptr(), __size: 32, _of: std::marker::PhantomData });
                    SweepAndCompactSegmentClosure::<CppHeapPointerTableEntry>::call(&raw const add_to_freelist, i);
                } else {
                    SynchronizationPointSupport::block_if_requested(SynchronizationPointSupport::get(), basic_string_view::<i8, CharTraitsI8> { __data: c"SweepAndCompactSegment_ClearMarkBit".as_ptr(), __size: 35, _of: std::marker::PhantomData });
                    let mut new_payload = payload;
                    TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::clear_mark_bit::<{ TaggedPayload::<CppHeapPointerTablePayloadTaggingScheme>::MARK_BIT }>(&raw mut new_payload);
                    CppHeapPointerTableEntry::set_raw_payload(SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>, i), new_payload);
                }
            }
            i = i.wrapping_sub(1);
        }
        let free_entries = (*current_freelist_length).wrapping_sub(previous_freelist_length);
        let segment_is_empty =
            free_entries as usize == ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT;
        if segment_is_empty || segment_will_be_evacuated {
            *current_freelist_head = previous_freelist_head;
            *current_freelist_length = previous_freelist_length;
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SweepAndCompactSegmentClosure<Entry> {
    pub this_: *mut CompactibleExternalEntityTable<Entry>,
    pub current_freelist_head: *mut *mut u32,
    pub current_freelist_length: *mut *mut u32,
    pub _of: std::marker::PhantomData<Entry>,
}

impl<Entry: Copy> SweepAndCompactSegmentClosure<Entry> {
    #[inline]
    pub unsafe fn call(this: *const Self, entry_index: u32)
    where
        Entry: MakeFreelistEntry,
    {
        <Entry as MakeFreelistEntry>::make_freelist_entry(
            SegmentedTable::<Entry, 536870912>::at((*this).this_ as *mut SegmentedTable<Entry, 536870912>, entry_index),
            **(*this).current_freelist_head,
        );
        **(*this).current_freelist_head = entry_index;
        **(*this).current_freelist_length = (**(*this).current_freelist_length).wrapping_add(1);
    }
}
