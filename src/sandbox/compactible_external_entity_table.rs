// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/compactible-external-entity-table-inl.h, src/sandbox/compactible-external-entity-table.h

use crate::include::v8_internal::MB;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_ForceState_0,
};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_a07a1;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::prev::__Cr_prev_T_isize_32_1a3ed;
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_1f82b;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_16ad7, __Cr___tree_node_51565, __tree_const_iterator};
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::set::set;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::copies::lib::__algorithm::find::find_2839;
use crate::src::flags::flags::v8_flags;
use crate::src::logging::counters::Histogram;
use crate::src::sandbox::cppheap_pointer_table::{
    CppHeapPointerTableEntry, CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme,
    ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry,
};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable, ExternalEntityTable_Space};
use crate::src::sandbox::external_pointer_table::{
    ExternalEntityTableCompactionTraits_ExternalPointerTableEntry, ExternalPointerTableEntry,
    ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme,
};
use crate::src::sandbox::segmented_table::{SegmentedTable, SegmentedTable_FreelistHead, SegmentedTable_Segment};
use crate::src::sandbox::tagged_payload::TaggedPayload;

impl CompactibleExternalEntityTable<CppHeapPointerTableEntry> {
    // Include the non-inl header before the rest of the headers.

    /// Allocate an EPT entry from the space's freelist, or add a freshly-allocated
    /// segment to the space and allocate there.  If the space is compacting but
    /// the new index is above the evacuation threshold, abort compaction.
    #[inline]
    pub unsafe fn internal_AllocateEntry_Space_ptr_ca0c4(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
    ) -> u32 {
        let index = ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_AllocateEntry_Space_ptr_17a84(
            this as *mut ExternalEntityTable<CppHeapPointerTableEntry, 536870912>,
            space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"AllocateEntry_Allocated".as_ptr(),
                __size_: 23,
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
        let start_of_evacuation_area = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*space).start_of_evacuation_area_.base.base,
            memory_order_relaxed,
        );
        if index >= start_of_evacuation_area {
            CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::AbortCompacting(
                space,
                start_of_evacuation_area,
            );
        }
        index
    }

    #[inline]
    pub unsafe fn internal_MaybeCreateEvacuationEntry_Space_ptr_u32_usize_6d7ac(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
        index: u32,
        handle_location: usize,
    ) {
        // Check if the entry should be evacuated for table compaction.
        // The current value of the start of the evacuation area is cached in a local
        // variable here as it otherwise may be changed by another marking thread
        // while this method runs, causing non-optimal behaviour (for example, the
        // allocation of an evacuation entry _after_ the entry that is evacuated).
        let start_of_evacuation_area = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*space).start_of_evacuation_area_.base.base,
            memory_order_relaxed,
        );
        if index >= start_of_evacuation_area {
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"MaybeCreateEvacuationEntry_InEvacuationArea".as_ptr(),
                    __size_: 43,
                    _of: std::marker::PhantomData,
                },
            );
            let new_index = ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_AllocateEntryBelow_Space_ptr_u32_a0e42(this as *mut ExternalEntityTable<CppHeapPointerTableEntry, 536870912>, space as *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>, start_of_evacuation_area);
            if new_index != 0 {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"MaybeCreateEvacuationEntry_Allocated".as_ptr(),
                        __size_: 36,
                        _of: std::marker::PhantomData,
                    },
                );
                // Even though the new entry will only be accessed during sweeping, this
                // still needs to be an atomic write as another thread may attempt (and
                // fail) to allocate the same table entry, thereby causing a read from
                // this memory location. Without an atomic store here, TSan would then
                // complain about a data race.
                CppHeapPointerTableEntry::MakeEvacuationEntry(
                    SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(
                        this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
                        new_index,
                    ),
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
                CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::AbortCompacting(
                    space,
                    start_of_evacuation_area,
                );
            }
        }
    }

    pub unsafe fn internal_TryResolveEvacuationEntryDuringSweeping_u32_u32_ptr_u32_51cab(
        this: *mut Self,
        new_index: u32,
        handle_location: *mut u32,
        start_of_evacuation_area: u32,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ResolveEvacuationEntryDuringSweeping".as_ptr(),
                __size_: 36,
                _of: std::marker::PhantomData,
            },
        );
        let old_handle = *handle_location;
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ResolveEvacuationEntryDuringSweeping_HandleRead".as_ptr(),
                __size_: 47,
                _of: std::marker::PhantomData,
            },
        );
        // 1. Bail out if handle was overwritten with null after compaction start.
        // This happens when resetting handles.
        if old_handle == ExternalEntityTableCompactionTraits_CppHeapPointerTableEntry::kNullHandle {
            return false;
        }
        // Every non-null handle must be a valid handle; if not, memory corruption
        // occurred.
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
        let new_entry = SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(
            this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
            new_index,
        );
        CppHeapPointerTableEntry::Evacuate(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(
                this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
                old_index,
            ),
            new_entry,
            evacuate_mark_mode::kLeaveUnmarked,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ResolveEvacuationEntryDuringSweeping_Evacuated".as_ptr(),
                __size_: 46,
                _of: std::marker::PhantomData,
            },
        );
        *handle_location = new_handle;
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ResolveEvacuationEntryDuringSweeping_HandleUpdated".as_ptr(),
                __size_: 50,
                _of: std::marker::PhantomData,
            },
        );
        true
    }

    pub unsafe fn internal_SweepAndCompactSegment_Space_ptr_Segment_u32_bool_u32_ptr_u32_ptr_45bb5(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_Space<CppHeapPointerTableEntry>,
        segment: SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
        start_of_evacuation_area: u32,
        segment_will_be_evacuated: bool,
        mut current_freelist_head: *mut u32,
        mut current_freelist_length: *mut u32,
    ) -> bool {
        let previous_freelist_head = *current_freelist_head;
        let previous_freelist_length = *current_freelist_length;
        let AddToFreelist = CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda::<CppHeapPointerTableEntry> {
            this_: this,
            current_freelist_head: &raw mut current_freelist_head,
            current_freelist_length: &raw mut current_freelist_length,
            _of: std::marker::PhantomData,
        };
        let mut i = segment
            .last_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db }>(
            );
        while i >= segment.first_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db }>() {
            'next: {
                let payload = CppHeapPointerTableEntry::GetRawPayload(SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>, i));
                if payload.ContainsEvacuationEntry::<{ TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagMask_6fb1e }, { TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kTagShift_a41df }, { TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kEvacuationEntryTag_39b0a }>() {
                    SynchronizationPointSupport::BlockIfRequested(SynchronizationPointSupport::Get(), basic_string_view::<i8, char_traits_i8> { __data_: c"SweepAndCompactSegment_EvacuationEntry".as_ptr(), __size_: 38, _of: std::marker::PhantomData });
                    let handle_location = payload.internal_ExtractEvacuationEntryHandleLocation_const_38cdb() as *mut u32;
                    // Bail out if field was invalidated. This can happen when objects change
                    // their underlying layout.
                    if CompactibleExternalEntityTable_Space::<CppHeapPointerTableEntry>::FieldWasInvalidated(space, handle_location as usize) {
                        CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda::<CppHeapPointerTableEntry>::internal_call_u32_const_12b33(&raw const AddToFreelist, i);
                        break 'next;
                    }
                    if !Self::internal_TryResolveEvacuationEntryDuringSweeping_u32_u32_ptr_u32_51cab(this, i, handle_location, start_of_evacuation_area) {
                        CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda::<CppHeapPointerTableEntry>::internal_call_u32_const_12b33(&raw const AddToFreelist, i);
                    }
                } else if !payload.HasMarkBitSet::<{ TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kMarkBit_72aad }>() {
                    SynchronizationPointSupport::BlockIfRequested(SynchronizationPointSupport::Get(), basic_string_view::<i8, char_traits_i8> { __data_: c"SweepAndCompactSegment_FreeEntry".as_ptr(), __size_: 32, _of: std::marker::PhantomData });
                    CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda::<CppHeapPointerTableEntry>::internal_call_u32_const_12b33(&raw const AddToFreelist, i);
                } else {
                    SynchronizationPointSupport::BlockIfRequested(SynchronizationPointSupport::Get(), basic_string_view::<i8, char_traits_i8> { __data_: c"SweepAndCompactSegment_ClearMarkBit".as_ptr(), __size_: 35, _of: std::marker::PhantomData });
                    let mut new_payload = payload;
                    TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::ClearMarkBit::<{ TaggedPayload::<CppHeapPointerTableEntry_CppHeapPointerTablePayloadTaggingScheme>::internal_kMarkBit_72aad }>(&raw mut new_payload);
                    CppHeapPointerTableEntry::SetRawPayload(SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>, i), new_payload);
                }
            }
            i = i.wrapping_sub(1);
        }
        let free_entries = (*current_freelist_length).wrapping_sub(previous_freelist_length);
        let segment_is_empty = free_entries as usize
            == ExternalEntityTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_c40f8;
        if segment_is_empty || segment_will_be_evacuated {
            *current_freelist_head = previous_freelist_head;
            *current_freelist_length = previous_freelist_length;
            return true;
        }
        false
    }
}

impl CompactibleExternalEntityTable<ExternalPointerTableEntry> {
    #[inline]
    pub unsafe fn internal_AllocateEntry_Space_ptr_8e4d5(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
    ) -> u32 {
        let index = ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_AllocateEntry_Space_ptr_634c0(
            this as *mut ExternalEntityTable<ExternalPointerTableEntry, 536870912>,
            space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"AllocateEntry_Allocated".as_ptr(),
                __size_: 23,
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
        let start_of_evacuation_area = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*space).start_of_evacuation_area_.base.base,
            memory_order_relaxed,
        );
        if index >= start_of_evacuation_area {
            CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::AbortCompacting(
                space,
                start_of_evacuation_area,
            );
        }
        index
    }

    pub unsafe fn FinishCompaction(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
        counter: *mut Histogram,
    ) -> CompactibleExternalEntityTable_d881_CompactionResult {
        // When compacting, we can compute the number of unused segments at the end of
        // the table and deallocate those after sweeping.
        let mut start_of_evacuation_area = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*space).start_of_evacuation_area_.base.base,
            memory_order_relaxed,
        );
        let mut evacuation_was_successful = false;
        if CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::IsCompacting(space) {
            let mut outcome = external_entity_table_compaction_outcome::kAborted;
            if CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::CompactingWasAborted(space) {
                // Compaction was aborted during marking because the freelist grew to
                // short. In this case, it is not guaranteed that any segments will now be
                // completely free.  Extract the original start_of_evacuation_area value.
                start_of_evacuation_area &= !kCompactionAbortedMarker;
            } else {
                // Entry evacuation was successful so all segments inside the evacuation
                // area are now guaranteed to be free and so can be deallocated.
                evacuation_was_successful = true;
                outcome = external_entity_table_compaction_outcome::kSuccess;
            }
            CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::StopCompacting(space);
            Histogram::AddSample(counter, outcome);
        }
        CompactibleExternalEntityTable_d881_CompactionResult {
            start_of_evacuation_area,
            success: evacuation_was_successful,
        }
    }

    #[inline]
    pub unsafe fn internal_MaybeCreateEvacuationEntry_Space_ptr_u32_usize_8a64e(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
        index: u32,
        handle_location: usize,
    ) {
        // Check if the entry should be evacuated for table compaction.
        // The current value of the start of the evacuation area is cached in a local
        // variable here as it otherwise may be changed by another marking thread
        // while this method runs, causing non-optimal behaviour (for example, the
        // allocation of an evacuation entry _after_ the entry that is evacuated).
        let start_of_evacuation_area = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*space).start_of_evacuation_area_.base.base,
            memory_order_relaxed,
        );
        if index >= start_of_evacuation_area {
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"MaybeCreateEvacuationEntry_InEvacuationArea".as_ptr(),
                    __size_: 43,
                    _of: std::marker::PhantomData,
                },
            );
            let new_index = ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_AllocateEntryBelow_Space_ptr_u32_b77f4(this as *mut ExternalEntityTable<ExternalPointerTableEntry, 536870912>, space as *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>, start_of_evacuation_area);
            if new_index != 0 {
                SynchronizationPointSupport::BlockIfRequested(
                    SynchronizationPointSupport::Get(),
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"MaybeCreateEvacuationEntry_Allocated".as_ptr(),
                        __size_: 36,
                        _of: std::marker::PhantomData,
                    },
                );
                // Even though the new entry will only be accessed during sweeping, this
                // still needs to be an atomic write as another thread may attempt (and
                // fail) to allocate the same table entry, thereby causing a read from
                // this memory location. Without an atomic store here, TSan would then
                // complain about a data race.
                ExternalPointerTableEntry::MakeEvacuationEntry(
                    SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
                        this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
                        new_index,
                    ),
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
                CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::AbortCompacting(
                    space,
                    start_of_evacuation_area,
                );
            }
        }
    }

    pub unsafe fn internal_TryResolveEvacuationEntryDuringSweeping_u32_u32_ptr_u32_082b4(
        this: *mut Self,
        new_index: u32,
        handle_location: *mut u32,
        start_of_evacuation_area: u32,
    ) -> bool {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ResolveEvacuationEntryDuringSweeping".as_ptr(),
                __size_: 36,
                _of: std::marker::PhantomData,
            },
        );
        let old_handle = *handle_location;
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ResolveEvacuationEntryDuringSweeping_HandleRead".as_ptr(),
                __size_: 47,
                _of: std::marker::PhantomData,
            },
        );
        // 1. Bail out if handle was overwritten with null after compaction start.
        // This happens when resetting handles.
        if old_handle == ExternalEntityTableCompactionTraits_ExternalPointerTableEntry::kNullHandle {
            return false;
        }
        // Every non-null handle must be a valid handle; if not, memory corruption
        // occurred.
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
        let new_entry = SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
            this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
            new_index,
        );
        ExternalPointerTableEntry::Evacuate(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
                this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
                old_index,
            ),
            new_entry,
            evacuate_mark_mode::kLeaveUnmarked,
        );
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ResolveEvacuationEntryDuringSweeping_Evacuated".as_ptr(),
                __size_: 46,
                _of: std::marker::PhantomData,
            },
        );
        *handle_location = new_handle;
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"ResolveEvacuationEntryDuringSweeping_HandleUpdated".as_ptr(),
                __size_: 50,
                _of: std::marker::PhantomData,
            },
        );
        ExternalEntityTableCompactionTraits_ExternalPointerTableEntry::RelocateAuxiliaryEntryData_3c81(
            this, old_index, new_index,
        );
        true
    }

    pub unsafe fn internal_SweepAndCompactSegment_Space_ptr_Segment_u32_bool_u32_ptr_u32_ptr_cbf9a(
        this: *mut Self,
        space: *mut CompactibleExternalEntityTable_Space<ExternalPointerTableEntry>,
        segment: SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
        start_of_evacuation_area: u32,
        segment_will_be_evacuated: bool,
        mut current_freelist_head: *mut u32,
        mut current_freelist_length: *mut u32,
    ) -> bool {
        let previous_freelist_head = *current_freelist_head;
        let previous_freelist_length = *current_freelist_length;
        let AddToFreelist = CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda::<ExternalPointerTableEntry> {
            this_: this,
            current_freelist_head: &raw mut current_freelist_head,
            current_freelist_length: &raw mut current_freelist_length,
            _of: std::marker::PhantomData,
        };
        let mut i = segment.last_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 }>();
        while i >= segment.first_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 }>() {
            'next: {
                let payload = ExternalPointerTableEntry::GetRawPayload(SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>, i));
                if payload.ContainsEvacuationEntry::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagMask_cbbd2 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kTagShift_26930 }, { TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kEvacuationEntryTag_1caf8 }>() {
                    SynchronizationPointSupport::BlockIfRequested(SynchronizationPointSupport::Get(), basic_string_view::<i8, char_traits_i8> { __data_: c"SweepAndCompactSegment_EvacuationEntry".as_ptr(), __size_: 38, _of: std::marker::PhantomData });
                    let handle_location = payload.internal_ExtractEvacuationEntryHandleLocation_const_dd3ea() as *mut u32;
                    // Bail out if field was invalidated. This can happen when objects change
                    // their underlying layout.
                    if CompactibleExternalEntityTable_Space::<ExternalPointerTableEntry>::FieldWasInvalidated(space, handle_location as usize) {
                        CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda::<ExternalPointerTableEntry>::internal_call_u32_const_891c0(&raw const AddToFreelist, i);
                        break 'next;
                    }
                    if !Self::internal_TryResolveEvacuationEntryDuringSweeping_u32_u32_ptr_u32_082b4(this, i, handle_location, start_of_evacuation_area) {
                        CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda::<ExternalPointerTableEntry>::internal_call_u32_const_891c0(&raw const AddToFreelist, i);
                    }
                } else if !payload.HasMarkBitSet::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b }>() {
                    SynchronizationPointSupport::BlockIfRequested(SynchronizationPointSupport::Get(), basic_string_view::<i8, char_traits_i8> { __data_: c"SweepAndCompactSegment_FreeEntry".as_ptr(), __size_: 32, _of: std::marker::PhantomData });
                    ExternalEntityTableCompactionTraits_ExternalPointerTableEntry::FreeEntry_97ee(this, i);
                    CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda::<ExternalPointerTableEntry>::internal_call_u32_const_891c0(&raw const AddToFreelist, i);
                } else {
                    SynchronizationPointSupport::BlockIfRequested(SynchronizationPointSupport::Get(), basic_string_view::<i8, char_traits_i8> { __data_: c"SweepAndCompactSegment_ClearMarkBit".as_ptr(), __size_: 35, _of: std::marker::PhantomData });
                    let mut new_payload = payload;
                    TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::ClearMarkBit::<{ TaggedPayload::<ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme>::internal_kMarkBit_fed9b }>(&raw mut new_payload);
                    ExternalPointerTableEntry::SetRawPayload(SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>, i), new_payload);
                }
            }
            i = i.wrapping_sub(1);
        }
        let free_entries = (*current_freelist_length).wrapping_sub(previous_freelist_length);
        let segment_is_empty = free_entries as usize
            == ExternalEntityTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_3e019;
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
pub struct CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda<Entry> {
    pub this_: *mut CompactibleExternalEntityTable<Entry>,
    pub current_freelist_head: *mut *mut u32,
    pub current_freelist_length: *mut *mut u32,
    pub _of: std::marker::PhantomData<Entry>,
}

impl CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda<CppHeapPointerTableEntry> {
    #[inline]
    pub unsafe fn internal_call_u32_const_12b33(this: *const Self, entry_index: u32) {
        CppHeapPointerTableEntry::MakeFreelistEntry(
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(
                (*this).this_ as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
                entry_index,
            ),
            **(*this).current_freelist_head,
        );
        **(*this).current_freelist_head = entry_index;
        **(*this).current_freelist_length = (**(*this).current_freelist_length).wrapping_add(1);
    }
}

impl CompactibleExternalEntityTable_SweepAndCompactSegment_Lambda<ExternalPointerTableEntry> {
    #[inline]
    pub unsafe fn internal_call_u32_const_891c0(this: *const Self, entry_index: u32) {
        ExternalPointerTableEntry::MakeFreelistEntry(
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
                (*this).this_ as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
                entry_index,
            ),
            **(*this).current_freelist_head,
        );
        **(*this).current_freelist_head = entry_index;
        **(*this).current_freelist_length = (**(*this).current_freelist_length).wrapping_add(1);
    }
}

impl<Entry: Copy> CompactibleExternalEntityTable_Space<Entry> {
    /// Routines for compaction. See the comment about table compaction above.
    #[inline]
    pub unsafe fn StartCompacting(this: *mut Self, start_of_evacuation_area: u32) {
        __atomic_base_ForceState_0::store(
            &raw mut (*this).start_of_evacuation_area_.base.base,
            start_of_evacuation_area,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn StopCompacting(this: *mut Self) {
        __atomic_base_ForceState_0::store(
            &raw mut (*this).start_of_evacuation_area_.base.base,
            kNotCompactingMarker,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn AbortCompacting(this: *mut Self, start_of_evacuation_area: u32) {
        SynchronizationPointSupport::BlockIfRequested(
            SynchronizationPointSupport::Get(),
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"AbortCompacting".as_ptr(),
                __size_: 15,
                _of: std::marker::PhantomData,
            },
        );
        let compaction_aborted_marker = start_of_evacuation_area | kCompactionAbortedMarker;
        __atomic_base_ForceState_0::store(
            &raw mut (*this).start_of_evacuation_area_.base.base,
            compaction_aborted_marker,
            memory_order_relaxed,
        );
    }

    #[inline]
    pub unsafe fn IsCompacting(this: *const Self) -> bool {
        __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).start_of_evacuation_area_.base.base,
            memory_order_relaxed,
        ) != kNotCompactingMarker
    }

    #[inline]
    pub unsafe fn CompactingWasAborted(this: *const Self) -> bool {
        let value = __atomic_base_ForceState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).start_of_evacuation_area_.base.base,
            memory_order_relaxed,
        );
        (value & kCompactionAbortedMarker) == kCompactionAbortedMarker
    }

    #[inline]
    pub unsafe fn FieldWasInvalidated(this: *const Self, field_address: usize) -> bool {
        !__Cr_op_eq_T_T_1f82b::<usize>(
            find_2839(
                vector_ElementOfImplCorpusType::begin_const(&raw const (*this).invalidated_fields_),
                vector_ElementOfImplCorpusType::end_const(&raw const (*this).invalidated_fields_),
                field_address,
            ),
            vector_ElementOfImplCorpusType::end_const(&raw const (*this).invalidated_fields_),
        )
    }

    #[inline]
    pub unsafe fn ClearInvalidatedFields(this: *mut Self) {
        vector_ElementOfImplCorpusType::__Cr_clear_b473f(&raw mut (*this).invalidated_fields_);
    }

    #[inline]
    pub unsafe fn AddInvalidatedField(this: *mut Self, field_address: usize) {
        if Self::IsCompacting(this) {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).invalidated_fields_mutex_));
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(
                &raw mut (*this).invalidated_fields_,
                field_address,
            );
        }
    }

    /// Determine if compaction is needed and if so start the compaction.
    /// This is expected to be called at the start of the GC marking phase.
    pub unsafe fn StartCompactingIfNeeded<const N: usize, const M: usize, const K: usize>(this: *mut Self) {
        // Take the lock so that we can be sure that no other thread modifies the
        // segments set concurrently.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        // This method may be executed while other threads allocate entries from the
        // freelist. In that case, this method may use incorrect data to determine if
        // table compaction is necessary. That's fine however since in the worst
        // case, compaction will simply be aborted right away if the freelist became
        // too small.
        let num_free_entries = ExternalEntityTable_Space::<Entry, 536870912>::freelist_length(
            this as *const ExternalEntityTable_Space<Entry, 536870912>,
        );
        let num_total_entries = ExternalEntityTable_Space::<Entry, 536870912>::capacity::<N>(
            this as *mut ExternalEntityTable_Space<Entry, 536870912>,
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
        if (*v8_flags.p()).stress_compaction.to_bool() {
            should_compact = ExternalEntityTable_Space::<Entry, 536870912>::num_segments(
                this as *mut ExternalEntityTable_Space<Entry, 536870912>,
            ) > 1;
            num_segments_to_evacuate = num_segments_to_evacuate.max(1);
        }
        if should_compact {
            // If we're compacting, attempt to free up the last N segments so that they
            // can be decommitted afterwards.
            let first_segment_to_evacuate = *__tree_const_iterator::<
                SegmentedTable_Segment<Entry, 536870912>,
                *mut __Cr___tree_node_51565<
                    SegmentedTable_Segment<Entry, 536870912>,
                    SegmentedTable_Segment<Entry, 536870912>,
                >,
            >::__Cr_op_deref_const_d92db(&__Cr_prev_T_isize_32_1a3ed::<
                SegmentedTable_Segment<Entry, 536870912>,
                __Cr___tree_node_51565<
                    SegmentedTable_Segment<Entry, 536870912>,
                    SegmentedTable_Segment<Entry, 536870912>,
                >,
            >(
                set::<
                    SegmentedTable_Segment<Entry, 536870912>,
                    __Cr_less_755af<SegmentedTable_Segment<Entry, 536870912>>,
                    allocator<SegmentedTable_Segment<Entry, 536870912>>,
                    __Cr___tree_16ad7<
                        SegmentedTable_Segment<Entry, 536870912>,
                        __Cr_less_755af<SegmentedTable_Segment<Entry, 536870912>>,
                        allocator<SegmentedTable_Segment<Entry, 536870912>>,
                    >,
                >::__Cr_end_f4c17::<
                    __Cr___tree_node_51565<
                        SegmentedTable_Segment<Entry, 536870912>,
                        SegmentedTable_Segment<Entry, 536870912>,
                    >,
                >(&raw mut (*this).segments_),
                num_segments_to_evacuate as isize,
            ));
            let start_of_evacuation_area = first_segment_to_evacuate.first_entry::<K>();
            Self::StartCompacting(this, start_of_evacuation_area);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).invalidated_fields_mutex_);
        vector_ElementOfImplCorpusType::__Cr_dtor_6810b(&raw mut (*this).invalidated_fields_);
        ExternalEntityTable_Space::<Entry, 536870912>::dtor(this as *mut ExternalEntityTable_Space<Entry, 536870912>);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ExternalEntityTable_Space::<Entry, 536870912>::ctor(this as *mut ExternalEntityTable_Space<Entry, 536870912>);
        (*this).start_of_evacuation_area_ =
            __Cr_atomic_d82f7::<u32, __Cr___atomic_base_b8bb1<u32>>::__Cr_new_T_c444d(kNotCompactingMarker);
        (*this).invalidated_fields_ = vector_ElementOfImplCorpusType::new();
        Mutex::ctor(&raw mut (*this).invalidated_fields_mutex_);
    }
}

/// Specifies how the marking bit of an entry should be handled during
/// evacuation.
pub type EvacuateMarkMode = i32;
pub mod evacuate_mark_mode {
    /// Verify the entry is unmarked and leave it unmarked. Used during table
    /// compaction when entries in the evacuation area have already been swept and
    /// unmarked, and during Scavenger promotion when entries in the young space
    /// are unmarked.
    pub const kLeaveUnmarked: i32 = 0;
    /// Explicitly clear the marking bit on the destination entry. Used during GC
    /// promotion when marked young entries are promoted and should start unmarked
    /// in old space.
    pub const kClearMark: i32 = 1;
}

/// Outcome of external pointer table compaction to use for the
/// ExternalPointerTableCompactionOutcome histogram.
pub type ExternalEntityTableCompactionOutcome = i32;
pub mod external_entity_table_compaction_outcome {
    /// Compaction was successful.
    pub const kSuccess: i32 = 0;
    /// Outcome 1, partial success, is no longer supported.
    /// Compaction was aborted because the freelist grew too short.
    pub const kAborted: i32 = 2;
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
pub struct CompactibleExternalEntityTable_d881_CompactionResult {
    pub start_of_evacuation_area: u32,
    pub success: bool,
}

impl<Entry: Copy> CompactibleExternalEntityTable<Entry> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: ExternalEntityTable::<Entry, 536870912>::new(), _of: std::marker::PhantomData }
    }
}

/// The Spaces used by pointer tables also contain the state related
/// to compaction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactibleExternalEntityTable_Space<Entry> {
    /// The freelist used by this space.
    /// This contains both the index of the first entry in the freelist and the
    /// total length of the freelist as both values need to be updated together
    /// in a single atomic operation to stay consistent in the case of concurrent
    /// entry allocations.
    pub freelist_head_: __Cr_atomic_d82f7<
        SegmentedTable_FreelistHead<Entry, 536870912>,
        __Cr___atomic_base_65f19<
            SegmentedTable_FreelistHead<Entry, 536870912>,
            __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<Entry, 536870912>>,
        >,
    >,
    /// The collection of segments belonging to this space.
    pub segments_: set<
        SegmentedTable_Segment<Entry, 536870912>,
        __Cr_less_755af<SegmentedTable_Segment<Entry, 536870912>>,
        allocator<SegmentedTable_Segment<Entry, 536870912>>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<Entry, 536870912>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, 536870912>>,
            allocator<SegmentedTable_Segment<Entry, 536870912>>,
        >,
    >,
    /// Whether this is the internal RO space, which has special semantics:
    /// - read-only page permissions after initialization,
    /// - the space is not swept since slots are live by definition,
    /// - contains exactly one segment, located at offset 0, and
    /// - the segment's lifecycle is managed by `owning_table_`.
    pub is_internal_read_only_space_: bool,
    /// Mutex guarding access to the segments_ set.
    pub mutex_: Mutex,
    pub allocate_black_: bool,
    /// When compacting this space, this field contains the index of the first
    /// entry in the evacuation area. The evacuation area then consists of all
    /// segments above this threshold, and the goal of compaction is to move all
    /// live entries out of these segments so that they can be deallocated after
    /// sweeping. The field can have the following values:
    /// - kNotCompactingMarker: compaction is not currently running.
    /// - A kEntriesPerSegment aligned value within: compaction is running and
    ///   all entries after this value should be evacuated.
    /// - A value that has kCompactionAbortedMarker in its top bits:
    ///   compaction has been aborted during marking. The original start of the
    ///   evacuation area is still contained in the lower bits.
    pub start_of_evacuation_area_: __Cr_atomic_d82f7<u32, __Cr___atomic_base_b8bb1<u32>>,
    /// List of external pointer fields that have been invalidated.
    /// Only used when table compaction is running.
    /// We expect very few (usually none at all) fields to be invalidated during
    /// a GC, so a std::vector is probably better than a std::set or similar.
    pub invalidated_fields_: vector_ElementOfImplCorpusType,
    /// Mutex guarding access to the invalidated_fields_ set.
    pub invalidated_fields_mutex_: Mutex,
    pub _of: std::marker::PhantomData<Entry>,
}

/// This value indicates that this space is not currently being compacted. It
/// is set to uint32_t max so that determining whether an entry should be
/// evacuated becomes a single comparison:
/// `bool should_be_evacuated = index >= start_of_evacuation_area`.
pub const kNotCompactingMarker: u32 = u32::MAX;

/// This value may be ORed into the start of evacuation area threshold
/// during the GC marking phase to indicate that compaction has been
/// aborted because the freelist grew too short and so evacuation entry
/// allocation is no longer possible. This will prevent any further
/// evacuation attempts as entries will be evacuated if their index is at or
/// above the start of the evacuation area, which is now a huge value.
pub const kCompactionAbortedMarker: u32 = 0xf0000000;
