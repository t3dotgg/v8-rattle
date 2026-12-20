// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/compactible-external-entity-table-inl.h, src/sandbox/compactible-external-entity-table.h

use crate::include::v8_internal::MB;
use crate::lib::__atomic::atomic::{__atomic_base_u32_0, atomic_u32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string_view::string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::copies::lib::__algorithm::find::find_2839;
use crate::src::copies::lib::__atomic::atomic::{__Cr_atomic_FreelistHead_0e9c1, __Cr_atomic_FreelistHead_6f2f9};
use crate::src::copies::lib::__iterator::prev::{prev_98b1, prev_f987};
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_const_usize_ptr_ref;
use crate::src::copies::lib::__tree::{__tree_const_iterator_Segment_007c, __tree_const_iterator_Segment_0c68};
use crate::src::copies::lib::set::{__Cr_set_Segment_6c00f, __Cr_set_Segment_bc791};
use crate::src::flags::flags::v8_flags;
use crate::src::logging::counters::Histogram;
use crate::src::sandbox::cppheap_pointer_table::{
    CppHeapPointerTableEntry, ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry,
};
use crate::src::sandbox::external_entity_table::{
    ExternalEntityTable_3b21, ExternalEntityTable_3b21_Space, ExternalEntityTable_787a, ExternalEntityTable_787a_Space,
};
use crate::src::sandbox::external_pointer_table::{
    ExternalEntityTableCompactionTraits_ExternalPointerTableEntry, ExternalPointerTableEntry,
};
use crate::src::sandbox::segmented_table::{
    SegmentedTable_63dc, SegmentedTable_63dc_Segment, SegmentedTable_f810, SegmentedTable_f810_Segment,
};
use crate::src::sandbox::tagged_payload::{TaggedPayload_1ede, TaggedPayload_c6e9};

impl CompactibleExternalEntityTable_126c {
    #[inline]
    pub unsafe fn AllocateEntry(this: *mut Self, space: *mut CompactibleExternalEntityTable_126c_Space) -> u32 {
        let index = ExternalEntityTable_3b21::AllocateEntry(
            this as *mut ExternalEntityTable_3b21,
            space as *mut ExternalEntityTable_3b21_Space,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"AllocateEntry_Allocated".as_ptr(), __size_: 23 },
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
        let start_of_evacuation_area =
            __atomic_base_u32_0::load(&raw const (*space).start_of_evacuation_area_.base.base, memory_order_relaxed);
        if index >= start_of_evacuation_area {
            CompactibleExternalEntityTable_126c_Space::AbortCompacting(space, start_of_evacuation_area);
        }
        index
    }
}

impl CompactibleExternalEntityTable_d881 {
    #[inline]
    pub unsafe fn AllocateEntry(this: *mut Self, space: *mut CompactibleExternalEntityTable_d881_Space) -> u32 {
        let index = ExternalEntityTable_787a::AllocateEntry(
            this as *mut ExternalEntityTable_787a,
            space as *mut ExternalEntityTable_787a_Space,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"AllocateEntry_Allocated".as_ptr(), __size_: 23 },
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
        let start_of_evacuation_area =
            __atomic_base_u32_0::load(&raw const (*space).start_of_evacuation_area_.base.base, memory_order_relaxed);
        if index >= start_of_evacuation_area {
            CompactibleExternalEntityTable_d881_Space::AbortCompacting(space, start_of_evacuation_area);
        }
        index
    }

    pub unsafe fn FinishCompaction(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_d881_Space,
        counter: *mut Histogram,
    ) -> CompactibleExternalEntityTable_d881_CompactionResult {
        // When compacting, we can compute the number of unused segments at the end of
        // the table and deallocate those after sweeping.
        let mut start_of_evacuation_area =
            __atomic_base_u32_0::load(&raw const (*space).start_of_evacuation_area_.base.base, memory_order_relaxed);
        let mut evacuation_was_successful: bool = false;
        if CompactibleExternalEntityTable_d881_Space::IsCompacting(space) {
            let mut outcome: ExternalEntityTableCompactionOutcome = external_entity_table_compaction_outcome::kAborted;
            if CompactibleExternalEntityTable_d881_Space::CompactingWasAborted(space) {
                // Compaction was aborted during marking because the freelist grew to
                // short. In this case, it is not guaranteed that any segments will now be
                // completely free.  Extract the original start_of_evacuation_area value.
                start_of_evacuation_area &= !CompactibleExternalEntityTable_d881_Space::kCompactionAbortedMarker;
            } else {
                // Entry evacuation was successful so all segments inside the evacuation
                // area are now guaranteed to be free and so can be deallocated.
                evacuation_was_successful = true;
                outcome = external_entity_table_compaction_outcome::kSuccess;
            }
            CompactibleExternalEntityTable_d881_Space::StopCompacting(space);
            Histogram::AddSample(counter, outcome);
        }
        CompactibleExternalEntityTable_d881_CompactionResult {
            start_of_evacuation_area,
            success: evacuation_was_successful,
        }
    }
}

impl CompactibleExternalEntityTable_126c {
    #[inline]
    pub unsafe fn MaybeCreateEvacuationEntry(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_126c_Space,
        index: u32,
        handle_location: usize,
    ) {
        // Check if the entry should be evacuated for table compaction.
        // The current value of the start of the evacuation area is cached in a local
        // variable here as it otherwise may be changed by another marking thread
        // while this method runs, causing non-optimal behaviour (for example, the
        // allocation of an evacuation entry _after_ the entry that is evacuated).
        let start_of_evacuation_area =
            __atomic_base_u32_0::load(&raw const (*space).start_of_evacuation_area_.base.base, memory_order_relaxed);
        if index >= start_of_evacuation_area {
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                string_view { __data_: c"MaybeCreateEvacuationEntry_InEvacuationArea".as_ptr(), __size_: 43 },
            );
            let new_index = ExternalEntityTable_3b21::AllocateEntryBelow(
                this as *mut ExternalEntityTable_3b21,
                space as *mut ExternalEntityTable_3b21_Space,
                start_of_evacuation_area,
            );
            if new_index != 0 {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    string_view { __data_: c"MaybeCreateEvacuationEntry_Allocated".as_ptr(), __size_: 36 },
                );
                // Even though the new entry will only be accessed during sweeping, this
                // still needs to be an atomic write as another thread may attempt (and
                // fail) to allocate the same table entry, thereby causing a read from
                // this memory location. Without an atomic store here, TSan would then
                // complain about a data race.
                CppHeapPointerTableEntry::MakeEvacuationEntry(
                    SegmentedTable_f810::at(this as *mut SegmentedTable_f810, new_index),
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
                CompactibleExternalEntityTable_126c_Space::AbortCompacting(space, start_of_evacuation_area);
            }
        }
    }
}

impl CompactibleExternalEntityTable_d881 {
    #[inline]
    pub unsafe fn MaybeCreateEvacuationEntry(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_d881_Space,
        index: u32,
        handle_location: usize,
    ) {
        // Check if the entry should be evacuated for table compaction.
        // The current value of the start of the evacuation area is cached in a local
        // variable here as it otherwise may be changed by another marking thread
        // while this method runs, causing non-optimal behaviour (for example, the
        // allocation of an evacuation entry _after_ the entry that is evacuated).
        let start_of_evacuation_area =
            __atomic_base_u32_0::load(&raw const (*space).start_of_evacuation_area_.base.base, memory_order_relaxed);
        if index >= start_of_evacuation_area {
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                string_view { __data_: c"MaybeCreateEvacuationEntry_InEvacuationArea".as_ptr(), __size_: 43 },
            );
            let new_index = ExternalEntityTable_787a::AllocateEntryBelow(
                this as *mut ExternalEntityTable_787a,
                space as *mut ExternalEntityTable_787a_Space,
                start_of_evacuation_area,
            );
            if new_index != 0 {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    string_view { __data_: c"MaybeCreateEvacuationEntry_Allocated".as_ptr(), __size_: 36 },
                );
                // Even though the new entry will only be accessed during sweeping, this
                // still needs to be an atomic write as another thread may attempt (and
                // fail) to allocate the same table entry, thereby causing a read from
                // this memory location. Without an atomic store here, TSan would then
                // complain about a data race.
                ExternalPointerTableEntry::MakeEvacuationEntry(
                    SegmentedTable_63dc::at(this as *mut SegmentedTable_63dc, new_index),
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
                CompactibleExternalEntityTable_d881_Space::AbortCompacting(space, start_of_evacuation_area);
            }
        }
    }
}

impl CompactibleExternalEntityTable_126c {
    pub unsafe fn TryResolveEvacuationEntryDuringSweeping(
        this: *mut Self,
        new_index: u32,
        handle_location: *mut u32,
        start_of_evacuation_area: u32,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"ResolveEvacuationEntryDuringSweeping".as_ptr(), __size_: 36 },
        );
        let old_handle = *handle_location;
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"ResolveEvacuationEntryDuringSweeping_HandleRead".as_ptr(), __size_: 47 },
        );
        // 1. Bail out if handle was overwritten with null after compaction start.
        // This happens when resetting handles.
        if old_handle == ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry::kNullHandle {
            return false;
        }
        rt::check!(
            ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry::IsValidHandle(old_handle),
            V8_Fatal,
            c"Traits::IsValidHandle(old_handle)"
        );
        // 2. Bail out if handle was overwritten with a valid handle below compaction
        // frontier. This can happen when setting a new handle after compaction has
        // started.
        let old_index = ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry::HandleToIndex(old_handle);
        if old_index < start_of_evacuation_area {
            return false;
        }
        let new_handle = ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry::IndexToHandle(new_index);
        let new_entry: *mut CppHeapPointerTableEntry =
            SegmentedTable_f810::at(this as *mut SegmentedTable_f810, new_index);
        CppHeapPointerTableEntry::Evacuate(
            SegmentedTable_f810::at(this as *mut SegmentedTable_f810, old_index),
            new_entry,
            evacuate_mark_mode::kLeaveUnmarked,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"ResolveEvacuationEntryDuringSweeping_Evacuated".as_ptr(), __size_: 46 },
        );
        *handle_location = new_handle;
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"ResolveEvacuationEntryDuringSweeping_HandleUpdated".as_ptr(), __size_: 50 },
        );
        true
    }
}

impl CompactibleExternalEntityTable_d881 {
    pub unsafe fn TryResolveEvacuationEntryDuringSweeping(
        this: *mut Self,
        new_index: u32,
        handle_location: *mut u32,
        start_of_evacuation_area: u32,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"ResolveEvacuationEntryDuringSweeping".as_ptr(), __size_: 36 },
        );
        let old_handle = *handle_location;
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"ResolveEvacuationEntryDuringSweeping_HandleRead".as_ptr(), __size_: 47 },
        );
        // 1. Bail out if handle was overwritten with null after compaction start.
        // This happens when resetting handles.
        if old_handle == ExternalEntityTableCompactionTraits_ExternalPointerTableEntry::kNullHandle {
            return false;
        }
        rt::check!(
            ExternalEntityTableCompactionTraits_ExternalPointerTableEntry::IsValidHandle(old_handle),
            V8_Fatal,
            c"Traits::IsValidHandle(old_handle)"
        );
        // 2. Bail out if handle was overwritten with a valid handle below compaction
        // frontier. This can happen when setting a new handle after compaction has
        // started.
        let old_index = ExternalEntityTableCompactionTraits_ExternalPointerTableEntry::HandleToIndex(old_handle);
        if old_index < start_of_evacuation_area {
            return false;
        }
        let new_handle = ExternalEntityTableCompactionTraits_ExternalPointerTableEntry::IndexToHandle(new_index);
        let new_entry: *mut ExternalPointerTableEntry =
            SegmentedTable_63dc::at(this as *mut SegmentedTable_63dc, new_index);
        ExternalPointerTableEntry::Evacuate(
            SegmentedTable_63dc::at(this as *mut SegmentedTable_63dc, old_index),
            new_entry,
            evacuate_mark_mode::kLeaveUnmarked,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"ResolveEvacuationEntryDuringSweeping_Evacuated".as_ptr(), __size_: 46 },
        );
        *handle_location = new_handle;
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"ResolveEvacuationEntryDuringSweeping_HandleUpdated".as_ptr(), __size_: 50 },
        );
        ExternalEntityTableCompactionTraits_ExternalPointerTableEntry::RelocateAuxiliaryEntryData_3c81(
            this, old_index, new_index,
        );
        true
    }
}

impl CompactibleExternalEntityTable_126c {
    pub unsafe fn SweepAndCompactSegment(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_126c_Space,
        segment: SegmentedTable_f810_Segment,
        start_of_evacuation_area: u32,
        segment_will_be_evacuated: bool,
        mut current_freelist_head: *mut u32,
        mut current_freelist_length: *mut u32,
    ) -> bool {
        let previous_freelist_head = *current_freelist_head;
        let previous_freelist_length = *current_freelist_length;
        let AddToFreelist = CompactibleExternalEntityTable_126c_SweepAndCompactSegment_Lambda {
            this_: this,
            current_freelist_head: &raw mut current_freelist_head,
            current_freelist_length: &raw mut current_freelist_length,
        };
        let mut i: u32 = segment.last_entry();
        while i >= segment.first_entry() {
            'next: {
                let payload = CppHeapPointerTableEntry::GetRawPayload(SegmentedTable_f810::at(
                    this as *mut SegmentedTable_f810,
                    i,
                ));
                if payload.ContainsEvacuationEntry() {
                    SynchronizationPointSupport::BlockIfRequested(
                        SynchronizationPointSupport::Get(),
                        string_view { __data_: c"SweepAndCompactSegment_EvacuationEntry".as_ptr(), __size_: 38 },
                    );
                    let handle_location = payload.ExtractEvacuationEntryHandleLocation() as *mut u32;
                    // Bail out if field was invalidated. This can happen when objects change
                    // their underlying layout.
                    if CompactibleExternalEntityTable_126c_Space::FieldWasInvalidated(space, handle_location as usize) {
                        CompactibleExternalEntityTable_126c_SweepAndCompactSegment_Lambda::call(
                            &raw const AddToFreelist,
                            i,
                        );
                        break 'next;
                    }
                    if !Self::TryResolveEvacuationEntryDuringSweeping(
                        this,
                        i,
                        handle_location,
                        start_of_evacuation_area,
                    ) {
                        CompactibleExternalEntityTable_126c_SweepAndCompactSegment_Lambda::call(
                            &raw const AddToFreelist,
                            i,
                        );
                    }
                } else if !payload.HasMarkBitSet() {
                    SynchronizationPointSupport::BlockIfRequested(
                        SynchronizationPointSupport::Get(),
                        string_view { __data_: c"SweepAndCompactSegment_FreeEntry".as_ptr(), __size_: 32 },
                    );
                    CompactibleExternalEntityTable_126c_SweepAndCompactSegment_Lambda::call(
                        &raw const AddToFreelist,
                        i,
                    );
                } else {
                    SynchronizationPointSupport::BlockIfRequested(
                        SynchronizationPointSupport::Get(),
                        string_view { __data_: c"SweepAndCompactSegment_ClearMarkBit".as_ptr(), __size_: 35 },
                    );
                    let mut new_payload = payload;
                    TaggedPayload_1ede::ClearMarkBit(&raw mut new_payload);
                    CppHeapPointerTableEntry::SetRawPayload(
                        SegmentedTable_f810::at(this as *mut SegmentedTable_f810, i),
                        new_payload,
                    );
                }
            }
            i = i.wrapping_sub(1);
        }
        let free_entries: u32 = (*current_freelist_length).wrapping_sub(previous_freelist_length);
        let segment_is_empty: bool = free_entries as usize == ExternalEntityTable_3b21::kEntriesPerSegment;
        if segment_is_empty || segment_will_be_evacuated {
            *current_freelist_head = previous_freelist_head;
            *current_freelist_length = previous_freelist_length;
            return true;
        }
        false
    }
}

impl CompactibleExternalEntityTable_d881 {
    pub unsafe fn SweepAndCompactSegment(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_d881_Space,
        segment: SegmentedTable_63dc_Segment,
        start_of_evacuation_area: u32,
        segment_will_be_evacuated: bool,
        mut current_freelist_head: *mut u32,
        mut current_freelist_length: *mut u32,
    ) -> bool {
        let previous_freelist_head = *current_freelist_head;
        let previous_freelist_length = *current_freelist_length;
        let AddToFreelist = CompactibleExternalEntityTable_d881_SweepAndCompactSegment_Lambda {
            this_: this,
            current_freelist_head: &raw mut current_freelist_head,
            current_freelist_length: &raw mut current_freelist_length,
        };
        let mut i: u32 = segment.last_entry();
        while i >= segment.first_entry() {
            'next: {
                let payload = ExternalPointerTableEntry::GetRawPayload(SegmentedTable_63dc::at(
                    this as *mut SegmentedTable_63dc,
                    i,
                ));
                if payload.ContainsEvacuationEntry() {
                    SynchronizationPointSupport::BlockIfRequested(
                        SynchronizationPointSupport::Get(),
                        string_view { __data_: c"SweepAndCompactSegment_EvacuationEntry".as_ptr(), __size_: 38 },
                    );
                    let handle_location = payload.ExtractEvacuationEntryHandleLocation() as *mut u32;
                    // Bail out if field was invalidated. This can happen when objects change
                    // their underlying layout.
                    if CompactibleExternalEntityTable_d881_Space::FieldWasInvalidated(space, handle_location as usize) {
                        CompactibleExternalEntityTable_d881_SweepAndCompactSegment_Lambda::call(
                            &raw const AddToFreelist,
                            i,
                        );
                        break 'next;
                    }
                    if !Self::TryResolveEvacuationEntryDuringSweeping(
                        this,
                        i,
                        handle_location,
                        start_of_evacuation_area,
                    ) {
                        CompactibleExternalEntityTable_d881_SweepAndCompactSegment_Lambda::call(
                            &raw const AddToFreelist,
                            i,
                        );
                    }
                } else if !payload.HasMarkBitSet() {
                    SynchronizationPointSupport::BlockIfRequested(
                        SynchronizationPointSupport::Get(),
                        string_view { __data_: c"SweepAndCompactSegment_FreeEntry".as_ptr(), __size_: 32 },
                    );
                    ExternalEntityTableCompactionTraits_ExternalPointerTableEntry::FreeEntry_97ee(this, i);
                    CompactibleExternalEntityTable_d881_SweepAndCompactSegment_Lambda::call(
                        &raw const AddToFreelist,
                        i,
                    );
                } else {
                    SynchronizationPointSupport::BlockIfRequested(
                        SynchronizationPointSupport::Get(),
                        string_view { __data_: c"SweepAndCompactSegment_ClearMarkBit".as_ptr(), __size_: 35 },
                    );
                    let mut new_payload = payload;
                    TaggedPayload_c6e9::ClearMarkBit(&raw mut new_payload);
                    ExternalPointerTableEntry::SetRawPayload(
                        SegmentedTable_63dc::at(this as *mut SegmentedTable_63dc, i),
                        new_payload,
                    );
                }
            }
            i = i.wrapping_sub(1);
        }
        let free_entries: u32 = (*current_freelist_length).wrapping_sub(previous_freelist_length);
        let segment_is_empty: bool = free_entries as usize == ExternalEntityTable_787a::kEntriesPerSegment;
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
pub struct CompactibleExternalEntityTable_126c_SweepAndCompactSegment_Lambda {
    pub this_: *mut CompactibleExternalEntityTable_126c,
    pub current_freelist_head: *mut *mut u32,
    pub current_freelist_length: *mut *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactibleExternalEntityTable_d881_SweepAndCompactSegment_Lambda {
    pub this_: *mut CompactibleExternalEntityTable_d881,
    pub current_freelist_head: *mut *mut u32,
    pub current_freelist_length: *mut *mut u32,
}

impl CompactibleExternalEntityTable_126c_SweepAndCompactSegment_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry_index: u32) {
        CppHeapPointerTableEntry::MakeFreelistEntry(
            SegmentedTable_f810::at((*this).this_ as *mut SegmentedTable_f810, entry_index),
            **(*this).current_freelist_head,
        );
        **(*this).current_freelist_head = entry_index;
        **(*this).current_freelist_length = (**(*this).current_freelist_length).wrapping_add(1);
    }
}

impl CompactibleExternalEntityTable_d881_SweepAndCompactSegment_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, entry_index: u32) {
        ExternalPointerTableEntry::MakeFreelistEntry(
            SegmentedTable_63dc::at((*this).this_ as *mut SegmentedTable_63dc, entry_index),
            **(*this).current_freelist_head,
        );
        **(*this).current_freelist_head = entry_index;
        **(*this).current_freelist_length = (**(*this).current_freelist_length).wrapping_add(1);
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn StartCompacting(this: *mut Self, start_of_evacuation_area: u32) {
        __atomic_base_u32_0::store(
            &raw mut (*this).start_of_evacuation_area_.base.base,
            start_of_evacuation_area,
            memory_order_relaxed,
        );
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn StartCompacting(this: *mut Self, start_of_evacuation_area: u32) {
        __atomic_base_u32_0::store(
            &raw mut (*this).start_of_evacuation_area_.base.base,
            start_of_evacuation_area,
            memory_order_relaxed,
        );
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn StopCompacting(this: *mut Self) {
        __atomic_base_u32_0::store(
            &raw mut (*this).start_of_evacuation_area_.base.base,
            Self::kNotCompactingMarker,
            memory_order_relaxed,
        );
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn StopCompacting(this: *mut Self) {
        __atomic_base_u32_0::store(
            &raw mut (*this).start_of_evacuation_area_.base.base,
            Self::kNotCompactingMarker,
            memory_order_relaxed,
        );
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn AbortCompacting(this: *mut Self, start_of_evacuation_area: u32) {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"AbortCompacting".as_ptr(), __size_: 15 },
        );
        let compaction_aborted_marker: u32 = start_of_evacuation_area | Self::kCompactionAbortedMarker;
        __atomic_base_u32_0::store(
            &raw mut (*this).start_of_evacuation_area_.base.base,
            compaction_aborted_marker,
            memory_order_relaxed,
        );
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn AbortCompacting(this: *mut Self, start_of_evacuation_area: u32) {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            string_view { __data_: c"AbortCompacting".as_ptr(), __size_: 15 },
        );
        let compaction_aborted_marker: u32 = start_of_evacuation_area | Self::kCompactionAbortedMarker;
        __atomic_base_u32_0::store(
            &raw mut (*this).start_of_evacuation_area_.base.base,
            compaction_aborted_marker,
            memory_order_relaxed,
        );
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn IsCompacting(this: *const Self) -> bool {
        __atomic_base_u32_0::load(&raw const (*this).start_of_evacuation_area_.base.base, memory_order_relaxed)
            != Self::kNotCompactingMarker
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn IsCompacting(this: *const Self) -> bool {
        __atomic_base_u32_0::load(&raw const (*this).start_of_evacuation_area_.base.base, memory_order_relaxed)
            != Self::kNotCompactingMarker
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn CompactingWasAborted(this: *const Self) -> bool {
        let value =
            __atomic_base_u32_0::load(&raw const (*this).start_of_evacuation_area_.base.base, memory_order_relaxed);
        (value & Self::kCompactionAbortedMarker) == Self::kCompactionAbortedMarker
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn CompactingWasAborted(this: *const Self) -> bool {
        let value =
            __atomic_base_u32_0::load(&raw const (*this).start_of_evacuation_area_.base.base, memory_order_relaxed);
        (value & Self::kCompactionAbortedMarker) == Self::kCompactionAbortedMarker
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn FieldWasInvalidated(this: *const Self, field_address: usize) -> bool {
        !op_eq___wrap_iter_const_usize_ptr_ref(
            find_2839(
                vector_usize::begin_const(&raw const (*this).invalidated_fields_),
                vector_usize::end_const(&raw const (*this).invalidated_fields_),
                field_address,
            ),
            vector_usize::end_const(&raw const (*this).invalidated_fields_),
        )
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn FieldWasInvalidated(this: *const Self, field_address: usize) -> bool {
        !op_eq___wrap_iter_const_usize_ptr_ref(
            find_2839(
                vector_usize::begin_const(&raw const (*this).invalidated_fields_),
                vector_usize::end_const(&raw const (*this).invalidated_fields_),
                field_address,
            ),
            vector_usize::end_const(&raw const (*this).invalidated_fields_),
        )
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn ClearInvalidatedFields(this: *mut Self) {
        vector_usize::__Cr_clear_4188d(&raw mut (*this).invalidated_fields_);
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn ClearInvalidatedFields(this: *mut Self) {
        vector_usize::__Cr_clear_4188d(&raw mut (*this).invalidated_fields_);
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn AddInvalidatedField(this: *mut Self, field_address: usize) {
        if Self::IsCompacting(this) {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).invalidated_fields_mutex_));
            vector_usize::__Cr_push_back_usize_ref_dd770(
                &raw mut (*this).invalidated_fields_,
                &raw const field_address,
            );
        }
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn AddInvalidatedField(this: *mut Self, field_address: usize) {
        if Self::IsCompacting(this) {
            let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).invalidated_fields_mutex_));
            vector_usize::__Cr_push_back_usize_ref_dd770(
                &raw mut (*this).invalidated_fields_,
                &raw const field_address,
            );
        }
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    pub unsafe fn StartCompactingIfNeeded(this: *mut Self) {
        // Take the lock so that we can be sure that no other thread modifies the
        // segments set concurrently.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        // This method may be executed while other threads allocate entries from the
        // freelist. In that case, this method may use incorrect data to determine if
        // table compaction is necessary. That's fine however since in the worst
        // case, compaction will simply be aborted right away if the freelist became
        // too small.
        let num_free_entries =
            ExternalEntityTable_3b21_Space::freelist_length(this as *const ExternalEntityTable_3b21_Space);
        let num_total_entries = ExternalEntityTable_3b21_Space::capacity(this as *mut ExternalEntityTable_3b21_Space);
        // Current (somewhat arbitrary) heuristic: need compacting if the space is
        // more than 1MB in size, is at least 10% empty, and if at least one segment
        // can be freed after successful compaction.
        let free_ratio: f64 = num_free_entries as f64 / num_total_entries as f64;
        let mut num_segments_to_evacuate =
            ((num_free_entries / 2) as usize / ExternalEntityTable_3b21::kEntriesPerSegment) as u32;
        let space_size: u32 = num_total_entries.wrapping_mul(ExternalEntityTable_3b21::kEntrySize as u32);
        let mut should_compact: bool =
            space_size >= (1 * MB) as u32 && free_ratio >= 0.10 && num_segments_to_evacuate >= 1;
        // However, if --stress-compaction is enabled, we compact whenever possible:
        // whenever we have at least two segments, one to evacuate entries into and
        // the other to evacuate entries from.
        if (*v8_flags.p()).stress_compaction.to_bool() {
            should_compact =
                ExternalEntityTable_3b21_Space::num_segments(this as *mut ExternalEntityTable_3b21_Space) > 1;
            num_segments_to_evacuate = num_segments_to_evacuate.max(1);
        }
        if should_compact {
            // If we're compacting, attempt to free up the last N segments so that they
            // can be decommitted afterwards.
            let first_segment_to_evacuate = *__tree_const_iterator_Segment_0c68::op_deref(&prev_f987(
                __Cr_set_Segment_bc791::end(&raw mut (*this).segments_),
                num_segments_to_evacuate as isize,
            ));
            let start_of_evacuation_area: u32 = first_segment_to_evacuate.first_entry();
            Self::StartCompacting(this, start_of_evacuation_area);
        }
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    pub unsafe fn StartCompactingIfNeeded(this: *mut Self) {
        // Take the lock so that we can be sure that no other thread modifies the
        // segments set concurrently.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        // This method may be executed while other threads allocate entries from the
        // freelist. In that case, this method may use incorrect data to determine if
        // table compaction is necessary. That's fine however since in the worst
        // case, compaction will simply be aborted right away if the freelist became
        // too small.
        let num_free_entries =
            ExternalEntityTable_787a_Space::freelist_length(this as *const ExternalEntityTable_787a_Space);
        let num_total_entries = ExternalEntityTable_787a_Space::capacity(this as *mut ExternalEntityTable_787a_Space);
        // Current (somewhat arbitrary) heuristic: need compacting if the space is
        // more than 1MB in size, is at least 10% empty, and if at least one segment
        // can be freed after successful compaction.
        let free_ratio: f64 = num_free_entries as f64 / num_total_entries as f64;
        let mut num_segments_to_evacuate =
            ((num_free_entries / 2) as usize / ExternalEntityTable_787a::kEntriesPerSegment) as u32;
        let space_size: u32 = num_total_entries.wrapping_mul(ExternalEntityTable_787a::kEntrySize as u32);
        let mut should_compact: bool =
            space_size >= (1 * MB) as u32 && free_ratio >= 0.10 && num_segments_to_evacuate >= 1;
        // However, if --stress-compaction is enabled, we compact whenever possible:
        // whenever we have at least two segments, one to evacuate entries into and
        // the other to evacuate entries from.
        if (*v8_flags.p()).stress_compaction.to_bool() {
            should_compact =
                ExternalEntityTable_787a_Space::num_segments(this as *mut ExternalEntityTable_787a_Space) > 1;
            num_segments_to_evacuate = num_segments_to_evacuate.max(1);
        }
        if should_compact {
            // If we're compacting, attempt to free up the last N segments so that they
            // can be decommitted afterwards.
            let first_segment_to_evacuate = *__tree_const_iterator_Segment_007c::op_deref(&prev_98b1(
                __Cr_set_Segment_6c00f::end(&raw mut (*this).segments_),
                num_segments_to_evacuate as isize,
            ));
            let start_of_evacuation_area: u32 = first_segment_to_evacuate.first_entry();
            Self::StartCompacting(this, start_of_evacuation_area);
        }
    }
}

// Specifies how the marking bit of an entry should be handled during
// evacuation.
pub type EvacuateMarkMode = i32;
pub mod evacuate_mark_mode {
    pub const kLeaveUnmarked: i32 = 0;
    pub const kClearMark: i32 = 1;
}

// Outcome of external pointer table compaction to use for the
// ExternalPointerTableCompactionOutcome histogram.
pub type ExternalEntityTableCompactionOutcome = i32;
pub mod external_entity_table_compaction_outcome {
    pub const kSuccess: i32 = 0;
    pub const kAborted: i32 = 2;
}

// *
// An intermediate table class that abstracts garbage collection mechanism
// for pointer tables that support compaction.
//
// Table compaction:
// -----------------
// The table's spaces are to some degree self-compacting: since the freelists
// are sorted in ascending order, segments at the start of the table will
// usually be fairly well utilized, while later segments might become
// completely free, in which case they will be deallocated.
// However, as a single live entry may keep an entire segment alive, the
// following simple algorithm is used to compact a space if that is deemed
// necessary:
// - At the start of the GC marking phase, determine if a space needs to be
//   compacted. This decision is mostly based on the absolute and relative
//   size of the freelist.
// - If compaction is needed, this algorithm determines by how many segments
//   it would like to shrink the space (N). It will then attempt to move all
//   live entries out of these segments so that they can be deallocated
//   afterwards during sweeping.
// - The algorithm then simply selects the last N segments for evacuation, and
//   it "marks" them for evacuation simply by remembering the start of the
//   first selected segment. Everything after this threshold value then
//   becomes the evacuation area. In this way, it becomes very cheap to test
//   if an entry or segment should be evacuated: only a single integer
//   comparison against the threshold is required. It also establishes a
//   simple compaction invariant: compaction always moves an entry at or above
//   the threshold to a new position before the threshold.
// - During marking, whenever a live entry inside the evacuation area is
//   found, a new "evacuation entry" is allocated from the freelist (which is
//   assumed to have enough free slots) and the address of the handle in the
//   object owning the table entry is written into it.
// - During sweeping, these evacuation entries are resolved: the content of
//   the old entry is copied into the new entry and the handle in the object
//   is updated to point to the new entry.
//
// When compacting, it is expected that the evacuation area contains few live
// entries and that the freelist will be able to serve all evacuation entry
// allocations. In that case, compaction is essentially free (very little
// marking overhead, no memory overhead). However, it can happen that the
// application allocates a large number of table entries during marking, in
// which case we might end up allocating new entries inside the evacuation area
// or even allocate entire new segments for the space that's being compacted.
// If that situation is detected, compaction is aborted during marking.
//
// This algorithm assumes that table entries (except for the null entry) are
// never shared between multiple objects. Otherwise, the following could
// happen: object A initially has handle H1 and is scanned during incremental
// marking. Next, object B with handle H2 is scanned and marked for
// evacuation. Afterwards, object A copies the handle H2 from object B.
// During sweeping, only object B's handle will be updated to point to the
// new entry while object A's handle is now dangling. If shared entries ever
// become necessary, setting pointer handles would have to be guarded by
// write barriers to avoid this scenario.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactibleExternalEntityTable_126c {
    pub base: ExternalEntityTable_3b21,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactibleExternalEntityTable_d881 {
    pub base: ExternalEntityTable_787a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactibleExternalEntityTable_d881_CompactionResult {
    pub start_of_evacuation_area: u32,
    pub success: bool,
}

impl CompactibleExternalEntityTable_126c {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ExternalEntityTable_3b21::new() } }
}

impl CompactibleExternalEntityTable_d881 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ExternalEntityTable_787a::new() } }
}

// The Spaces used by pointer tables also contain the state related
// to compaction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactibleExternalEntityTable_126c_Space {
    // The freelist used by this space.
    // This contains both the index of the first entry in the freelist and the
    // total length of the freelist as both values need to be updated together
    // in a single atomic operation to stay consistent in the case of concurrent
    // entry allocations.
    pub freelist_head_: __Cr_atomic_FreelistHead_6f2f9,
    // The collection of segments belonging to this space.
    pub segments_: __Cr_set_Segment_bc791,
    // Whether this is the internal RO space, which has special semantics:
    // - read-only page permissions after initialization,
    // - the space is not swept since slots are live by definition,
    // - contains exactly one segment, located at offset 0, and
    // - the segment's lifecycle is managed by `owning_table_`.
    pub is_internal_read_only_space_: bool,
    // Mutex guarding access to the segments_ set.
    pub mutex_: Mutex,
    pub allocate_black_: bool,
    // When compacting this space, this field contains the index of the first
    // entry in the evacuation area. The evacuation area then consists of all
    // segments above this threshold, and the goal of compaction is to move all
    // live entries out of these segments so that they can be deallocated after
    // sweeping. The field can have the following values:
    // - kNotCompactingMarker: compaction is not currently running.
    // - A kEntriesPerSegment aligned value within: compaction is running and
    //   all entries after this value should be evacuated.
    // - A value that has kCompactionAbortedMarker in its top bits:
    //   compaction has been aborted during marking. The original start of the
    //   evacuation area is still contained in the lower bits.
    pub start_of_evacuation_area_: atomic_u32,
    // List of external pointer fields that have been invalidated.
    // Only used when table compaction is running.
    // We expect very few (usually none at all) fields to be invalidated during
    // a GC, so a std::vector is probably better than a std::set or similar.
    pub invalidated_fields_: vector_usize,
    // Mutex guarding access to the invalidated_fields_ set.
    pub invalidated_fields_mutex_: Mutex,
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).invalidated_fields_mutex_);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).invalidated_fields_);
        ExternalEntityTable_3b21_Space::dtor(this as *mut ExternalEntityTable_3b21_Space);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactibleExternalEntityTable_d881_Space {
    // The freelist used by this space.
    // This contains both the index of the first entry in the freelist and the
    // total length of the freelist as both values need to be updated together
    // in a single atomic operation to stay consistent in the case of concurrent
    // entry allocations.
    pub freelist_head_: __Cr_atomic_FreelistHead_0e9c1,
    // The collection of segments belonging to this space.
    pub segments_: __Cr_set_Segment_6c00f,
    // Whether this is the internal RO space, which has special semantics:
    // - read-only page permissions after initialization,
    // - the space is not swept since slots are live by definition,
    // - contains exactly one segment, located at offset 0, and
    // - the segment's lifecycle is managed by `owning_table_`.
    pub is_internal_read_only_space_: bool,
    // Mutex guarding access to the segments_ set.
    pub mutex_: Mutex,
    pub allocate_black_: bool,
    // When compacting this space, this field contains the index of the first
    // entry in the evacuation area. The evacuation area then consists of all
    // segments above this threshold, and the goal of compaction is to move all
    // live entries out of these segments so that they can be deallocated after
    // sweeping. The field can have the following values:
    // - kNotCompactingMarker: compaction is not currently running.
    // - A kEntriesPerSegment aligned value within: compaction is running and
    //   all entries after this value should be evacuated.
    // - A value that has kCompactionAbortedMarker in its top bits:
    //   compaction has been aborted during marking. The original start of the
    //   evacuation area is still contained in the lower bits.
    pub start_of_evacuation_area_: atomic_u32,
    // List of external pointer fields that have been invalidated.
    // Only used when table compaction is running.
    // We expect very few (usually none at all) fields to be invalidated during
    // a GC, so a std::vector is probably better than a std::set or similar.
    pub invalidated_fields_: vector_usize,
    // Mutex guarding access to the invalidated_fields_ set.
    pub invalidated_fields_mutex_: Mutex,
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).invalidated_fields_mutex_);
        vector_usize::__Cr_dtor_37e37(&raw mut (*this).invalidated_fields_);
        ExternalEntityTable_787a_Space::dtor(this as *mut ExternalEntityTable_787a_Space);
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExternalEntityTable_3b21_Space::ctor(this as *mut ExternalEntityTable_3b21_Space);
        (*this).start_of_evacuation_area_ = atomic_u32::new_u32(Self::kNotCompactingMarker);
        (*this).invalidated_fields_ = vector_usize::__Cr_new_ed013();
        Mutex::ctor(&raw mut (*this).invalidated_fields_mutex_);
    }
}

impl CompactibleExternalEntityTable_d881_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExternalEntityTable_787a_Space::ctor(this as *mut ExternalEntityTable_787a_Space);
        (*this).start_of_evacuation_area_ = atomic_u32::new_u32(Self::kNotCompactingMarker);
        (*this).invalidated_fields_ = vector_usize::__Cr_new_ed013();
        Mutex::ctor(&raw mut (*this).invalidated_fields_mutex_);
    }
}

impl CompactibleExternalEntityTable_126c_Space {
    // This value indicates that this space is not currently being compacted. It
    // is set to uint32_t max so that determining whether an entry should be
    // evacuated becomes a single comparison:
    // `bool should_be_evacuated = index >= start_of_evacuation_area`.
    pub const kNotCompactingMarker: u32 = u32::MAX;
}

impl CompactibleExternalEntityTable_d881_Space {
    pub const kNotCompactingMarker: u32 = u32::MAX;
}

impl CompactibleExternalEntityTable_126c_Space {
    // This value may be ORed into the start of evacuation area threshold
    // during the GC marking phase to indicate that compaction has been
    // aborted because the freelist grew too short and so evacuation entry
    // allocation is no longer possible. This will prevent any further
    // evacuation attempts as entries will be evacuated if their index is at or
    // above the start of the evacuation area, which is now a huge value.
    pub const kCompactionAbortedMarker: u32 = 0xf0000000;
}

impl CompactibleExternalEntityTable_d881_Space {
    pub const kCompactionAbortedMarker: u32 = 0xf0000000;
}
