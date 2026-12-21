// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-entity-table-inl.h, src/sandbox/external-entity-table.h

use std::marker::PhantomData;
use crate::include::v8_internal::KB;
use crate::lib::atomic::{
    AtomicBaseFalse, CxxAtomicBaseImplFreelistHead, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED,
    MEMORY_ORDER_RELEASE, atomic,
};
use crate::lib::functional::less;
use crate::lib::iterator::{ne_segmented_table_segment, ne_write_iterator, reverse_iterator};
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::set::{SetSegmentedTableSegment_3, SetSegmentedTableSegment_4, set};
use crate::lib::tree::{
    TreeConstIteratorSegmentedTableSegment_3, TreeConstIteratorSegmentedTableSegment_4, __tree, __tree_node_2,
    __tree_node_destructor, ne_tree_const_iterator,
};
use crate::lib::vector::{VectorSegmentedTableSegment_3, VectorSegmentedTableSegment_4};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_implies, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::code_memory_access::{NopRwxMemoryWriteScope, RwxMemoryWriteScope};
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::sandbox::is_tagging_mask_compatible;
use crate::src::sandbox::segmented_table::{
    FreelistHead, SegmentedTable, SegmentedTableBase, SegmentedTableSegment, UnsealReadOnlySegmentScope, WritableRange,
};
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::utils::allocation::on_critical_memory_pressure;
use rt::{Place as _, Ptr, Text as _};

/// A thread-safe table with a fixed maximum size for storing references to
/// objects located outside of the sandbox.
///
/// An external entity table provides the basic mechanisms to ensure
/// safe access to objects located outside the sandbox, but referenced
/// from within it. When an external entity table is used, objects located
/// inside the sandbox reference outside objects through indices into the table.
///
/// The ExternalEntityTable class should be seen an an incomplete class that
/// needs to be extended by a concrete implementation class, such as the
/// ExternalPointerTable class, as it is lacking some functionality. In
/// particular, while the ExternalEntityTable implements basic table memory
/// management as well as entry allocation routines, it does not implement any
/// logic for reclaiming entries such as garbage collection. This must be done
/// by the child classes.
///
/// For the purpose of memory management, the table is partitioned into Segments
/// (for example 64kb memory chunks) that are grouped together in "Spaces". All
/// segments in a space share a freelist, and so entry allocation and garbage
/// collection happen on the level of spaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable<Entry, const SIZE: usize> {
    pub base: SegmentedTable<Entry, SIZE>,
    pub _of: PhantomData<Entry>,
}

rt::derives!([Entry: Copy, const SIZE: usize] ExternalEntityTable<Entry, SIZE>, base: SegmentedTable<Entry, SIZE>);

/// A collection of segments in an external entity table.
///
/// For the purpose of memory management, a table is partitioned into segments
/// of a fixed size (e.g. 64kb). A Space is a collection of segments that all
/// share the same freelist. As such, entry allocation and freeing (e.g.
/// through garbage collection) all happen on the level of spaces.
///
/// Spaces allow implementing features such as:
/// * Young generation GC support (a separate space is used for all entries
///   belonging to the young generation)
/// * Having double-width entries in a table (a dedicated space is used that
///   contains only double-width entries)
/// * Sharing one table between multiple isolates that perform GC independently
///   (each Isolate owns one space)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTableSpace<Entry, const SIZE: usize> {
    /// The freelist used by this space.
    /// This contains both the index of the first entry in the freelist and the
    /// total length of the freelist as both values need to be updated together
    /// in a single atomic operation to stay consistent in the case of concurrent
    /// entry allocations.
    pub freelist_head: atomic<
        FreelistHead<Entry, SIZE>,
        AtomicBaseFalse<FreelistHead<Entry, SIZE>, CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>>,
    >,
    /// The collection of segments belonging to this space.
    pub segments: set<
        SegmentedTableSegment<Entry, SIZE>,
        less<SegmentedTableSegment<Entry, SIZE>>,
        allocator<SegmentedTableSegment<Entry, SIZE>>,
        __tree<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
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
    pub _of: PhantomData<Entry>,
}

impl<Entry: Copy, const SIZE: usize> ExternalEntityTableSpace<Entry, SIZE> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().freelist_head = atomic::<
            FreelistHead<Entry, SIZE>,
            AtomicBaseFalse<FreelistHead<Entry, SIZE>, CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>>,
        >::from_value(FreelistHead::<Entry, SIZE>::new());
        self.segments.construct();
        self.m().is_internal_read_only_space = false;
        self.mutex.construct();
        self.m().allocate_black = false;
    }

    /// Returns the current capacity of this space.
    /// The capacity of a space is the total number of entries it can contain.
    /// The caller must lock the mutex.
    #[inline]
    pub unsafe fn capacity<const N: usize>(&self) -> u32 { self.num_segments().wrapping_mul(N as u32) }

    /// Whether this space is attached to a table's internal read-only segment.
    #[inline]
    pub unsafe fn is_internal_read_only_space(&self) -> bool { self.is_internal_read_only_space }

    #[inline]
    pub unsafe fn allocate_black(&self) -> bool { self.allocate_black }

    #[inline]
    pub unsafe fn set_allocate_black(&self, allocate_black: bool) { self.m().allocate_black = allocate_black; }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn destroy(&self) {
        // The segments belonging to this space must have already been deallocated
        // (through tear_down_space()), otherwise we may leak memory.
        // DCHECK(segments.empty());
        self.mutex.destroy();
        self.segments.destroy_2();
    }

    /// Returns the current number of segments currently associated with this
    /// space.
    /// The caller must lock the mutex.
    pub unsafe fn num_segments(&self) -> u32 { self.segments.size() as u32 }
}

impl<Entry: Copy> ExternalEntityTableSpace<Entry, 536870912> {
    /// Similar to `num_segments()` but also locks the mutex.
    #[inline]
    pub unsafe fn num_segments_for_testing(&self) -> u32 {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        self.num_segments()
    }

    /// Determines the number of entries currently on the freelist.
    /// As entries can be allocated from other threads, the freelist size may
    /// have changed by the time this method returns. As such, the returned
    /// value should only be treated as an approximation.
    pub unsafe fn freelist_length(&self) -> u32 {
        let freelist = self.freelist_head.load(MEMORY_ORDER_RELAXED);
        freelist.length()
    }
}

pub const SEGMENT_SIZE: usize = SegmentedTableBase::SEGMENT_SIZE;

impl ExternalEntityTable<CppHeapPointerTableEntry, 536870912> {
    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT;

    pub const ENTRY_SIZE: usize = SegmentedTable::<CppHeapPointerTableEntry, 536870912>::ENTRY_SIZE as usize;

    pub const NUM_READ_ONLY_SEGMENTS: usize = (64 * KB) as usize / SEGMENT_SIZE;

    /// Marker value for the freelist_head member to indicate that entry
    /// allocation is currently forbidden, for example because the table is being
    /// swept as part of a mark+sweep garbage collection. This value should never
    /// occur as freelist_head value during normal operations and should be easy
    /// to recognize.
    pub const ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER: FreelistHead<CppHeapPointerTableEntry, 536870912> =
        FreelistHead::<CppHeapPointerTableEntry, 536870912> { next: u32::MAX, length: u32::MAX, _of: PhantomData };

    pub const TAG_AND_MARK_BIT_MASK: usize = CppHeapPointerTableEntry::TAG_AND_MARK_BIT_MASK;

    pub const END_OF_READ_ONLY_INDEX: u32 = (Self::ENTRIES_PER_SEGMENT * Self::NUM_READ_ONLY_SEGMENTS) as u32;

    /// Try to allocate the first entry of the freelist.
    ///
    /// This method is mostly a wrapper around an atomic compare-and-swap which
    /// replaces the current freelist head with the next entry in the freelist,
    /// thereby allocating the entry at the start of the freelist.
    pub unsafe fn try_allocate_entry_from_freelist(
        &self,
        space: Ptr<ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>>,
        mut freelist: FreelistHead<CppHeapPointerTableEntry, 536870912>,
    ) -> bool {
        // DCHECK(!freelist.is_empty());
        // DCHECK(space->Contains(freelist.next()));
        // Another thread may currently be trying to allocate this same entry, so we
        // use an atomic compare-exchange to claim the entry. For that, we first need
        // to compute the new freelist head, which means we need to load the next
        // pointer from the topmost freelist entry. This entry may, however, just
        // have been claimed (and overwritten) by another thread and may therefore no
        // longer be a freelist entry. In this case, get_next_freelist_entry_index will
        // return an empty optional. If we see that, the CAS must fail though, and we
        // CHECK for that below. This way, we can detect invalid freelist entries
        // (e.g. if a freelist entry has been overwritten with another type of entry).
        let freelist_entry = self.at_mut(freelist.next());
        let mut maybe_next_freelist_entry = freelist_entry.get_next_freelist_entry_index();
        if !maybe_next_freelist_entry.to_bool() && freelist_entry.is_uninitialized_entry() {
            // See uninitialized_freelist().
            maybe_next_freelist_entry =
                optional_2::<u32>::from_value(if freelist.length() == 1 { 0 } else { freelist.next().wrapping_add(1) });
        }
        let next_freelist_entry = maybe_next_freelist_entry.value_or_u32(Ptr::to(&mut 0));
        let new_freelist = FreelistHead::<CppHeapPointerTableEntry, 536870912>::with_next(
            next_freelist_entry,
            freelist.length().wrapping_sub(1),
        );
        // DCHECK_IMPLIES(new_freelist.is_empty(), new_freelist.next() == 0);
        let success = space.freelist_head.compare_exchange_strong(freelist.p(), new_freelist, MEMORY_ORDER_ACQ_REL);
        // If the CAS succeeded, we must've had a valid freelist entry.
        // Note: the other direction is not implied: we can see a valid freelist
        // entry but still fail the CAS if another thread claimed the entry first but
        // hasn't overwritten it with new content yet.
        check_implies!(
            success,
            maybe_next_freelist_entry.has_value(),
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }

    /// Puts an entry in front of a freelist, for sweeping.
    pub unsafe fn add_to_freelist(&self, index: u32, freelist_head: Ptr<u32>, freelist_length: Ptr<u32>) {
        let entry = self.at_mut(index);
        // An entry that was never used already points to its right neighbor, see
        // uninitialized_freelist(). If that is what comes next, or if nothing does,
        // the page stays as it is.
        if !entry.is_uninitialized_entry() || (*freelist_length != 0 && *freelist_head != index.wrapping_add(1)) {
            entry.make_freelist_entry(*freelist_head);
        }
        *freelist_head.m() = index;
        *freelist_length.m() = (*freelist_length).wrapping_add(1);
    }
}

impl ExternalEntityTable<ExternalPointerTableEntry, 536870912> {
    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT;

    pub const ENTRY_SIZE: usize = SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE as usize;

    pub const NUM_READ_ONLY_SEGMENTS: usize = (64 * KB) as usize / SEGMENT_SIZE;

    pub const ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER: FreelistHead<ExternalPointerTableEntry, 536870912> =
        FreelistHead::<ExternalPointerTableEntry, 536870912> { next: u32::MAX, length: u32::MAX, _of: PhantomData };

    pub const TAG_AND_MARK_BIT_MASK: usize = ExternalPointerTableEntry::TAG_AND_MARK_BIT_MASK;

    pub const END_OF_READ_ONLY_INDEX: u32 = (Self::ENTRIES_PER_SEGMENT * Self::NUM_READ_ONLY_SEGMENTS) as u32;

    pub unsafe fn try_allocate_entry_from_freelist(
        &self,
        space: Ptr<ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>>,
        mut freelist: FreelistHead<ExternalPointerTableEntry, 536870912>,
    ) -> bool {
        // DCHECK(!freelist.is_empty());
        // DCHECK(space->Contains(freelist.next()));
        // Another thread may currently be trying to allocate this same entry, so we
        // use an atomic compare-exchange to claim the entry. For that, we first need
        // to compute the new freelist head, which means we need to load the next
        // pointer from the topmost freelist entry. This entry may, however, just
        // have been claimed (and overwritten) by another thread and may therefore no
        // longer be a freelist entry. In this case, get_next_freelist_entry_index will
        // return an empty optional. If we see that, the CAS must fail though, and we
        // CHECK for that below. This way, we can detect invalid freelist entries
        // (e.g. if a freelist entry has been overwritten with another type of entry).
        let freelist_entry = self.at_mut(freelist.next());
        let mut maybe_next_freelist_entry = freelist_entry.get_next_freelist_entry_index();
        if !maybe_next_freelist_entry.to_bool() && freelist_entry.is_uninitialized_entry() {
            // See uninitialized_freelist().
            maybe_next_freelist_entry =
                optional_2::<u32>::from_value(if freelist.length() == 1 { 0 } else { freelist.next().wrapping_add(1) });
        }
        let next_freelist_entry = maybe_next_freelist_entry.value_or_u32(Ptr::to(&mut 0));
        let new_freelist = FreelistHead::<ExternalPointerTableEntry, 536870912>::with_next(
            next_freelist_entry,
            freelist.length().wrapping_sub(1),
        );
        // DCHECK_IMPLIES(new_freelist.is_empty(), new_freelist.next() == 0);
        let success = space.freelist_head.compare_exchange_strong(freelist.p(), new_freelist, MEMORY_ORDER_ACQ_REL);
        // If the CAS succeeded, we must've had a valid freelist entry.
        // Note: the other direction is not implied: we can see a valid freelist
        // entry but still fail the CAS if another thread claimed the entry first but
        // hasn't overwritten it with new content yet.
        check_implies!(
            success,
            maybe_next_freelist_entry.has_value(),
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }

    pub unsafe fn add_to_freelist(&self, index: u32, freelist_head: Ptr<u32>, freelist_length: Ptr<u32>) {
        let entry = self.at_mut(index);
        // An entry that was never used already points to its right neighbor, see
        // uninitialized_freelist(). If that is what comes next, or if nothing does,
        // the page stays as it is.
        if !entry.is_uninitialized_entry() || (*freelist_length != 0 && *freelist_head != index.wrapping_add(1)) {
            entry.make_freelist_entry(*freelist_head);
        }
        *freelist_head.m() = index;
        *freelist_length.m() = (*freelist_length).wrapping_add(1);
    }
}

impl ExternalEntityTable<JSDispatchEntry, 536870912> {
    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT;

    pub const NUM_READ_ONLY_SEGMENTS: usize = (64 * KB) as usize / SEGMENT_SIZE;

    pub const ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER: FreelistHead<JSDispatchEntry, 536870912> =
        FreelistHead::<JSDispatchEntry, 536870912> { next: u32::MAX, length: u32::MAX, _of: PhantomData };

    pub const TAG_AND_MARK_BIT_MASK: usize = JSDispatchEntry::TAG_AND_MARK_BIT_MASK;

    pub const END_OF_READ_ONLY_INDEX: u32 = (Self::ENTRIES_PER_SEGMENT * Self::NUM_READ_ONLY_SEGMENTS) as u32;

    pub unsafe fn zero_internal_null_entry_js_dispatch_entry(&self) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"ZeroInternalNullEntry".p()));
        rt::memset_inline(
            self.at_mut(INTERNAL_NULL_ENTRY_INDEX).cast::<rt::c_void>(),
            0i32,
            size_of::<JSDispatchEntry>(),
        );
    }

    pub unsafe fn try_allocate_entry_from_freelist(
        &self,
        space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
        mut freelist: FreelistHead<JSDispatchEntry, 536870912>,
    ) -> bool {
        // DCHECK(!freelist.is_empty());
        // DCHECK(space->Contains(freelist.next()));
        // Another thread may currently be trying to allocate this same entry, so we
        // use an atomic compare-exchange to claim the entry. For that, we first need
        // to compute the new freelist head, which means we need to load the next
        // pointer from the topmost freelist entry. This entry may, however, just
        // have been claimed (and overwritten) by another thread and may therefore no
        // longer be a freelist entry. In this case, get_next_freelist_entry_index will
        // return an empty optional. If we see that, the CAS must fail though, and we
        // CHECK for that below. This way, we can detect invalid freelist entries
        // (e.g. if a freelist entry has been overwritten with another type of entry).
        let freelist_entry = self.at_mut(freelist.next());
        let mut maybe_next_freelist_entry = freelist_entry.get_next_freelist_entry_index();
        if !maybe_next_freelist_entry.to_bool() && freelist_entry.is_uninitialized_entry() {
            // See uninitialized_freelist().
            maybe_next_freelist_entry =
                optional_2::<u32>::from_value(if freelist.length() == 1 { 0 } else { freelist.next().wrapping_add(1) });
        }
        let next_freelist_entry = maybe_next_freelist_entry.value_or_u32(Ptr::to(&mut 0));
        let new_freelist = FreelistHead::<JSDispatchEntry, 536870912>::with_next(
            next_freelist_entry,
            freelist.length().wrapping_sub(1),
        );
        // DCHECK_IMPLIES(new_freelist.is_empty(), new_freelist.next() == 0);
        let success = space.freelist_head.compare_exchange_strong(freelist.p(), new_freelist, MEMORY_ORDER_ACQ_REL);
        // If the CAS succeeded, we must've had a valid freelist entry.
        // Note: the other direction is not implied: we can see a valid freelist
        // entry but still fail the CAS if another thread claimed the entry first but
        // hasn't overwritten it with new content yet.
        check_implies!(
            success,
            maybe_next_freelist_entry.has_value(),
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }

    pub unsafe fn add_to_freelist(&self, index: u32, freelist_head: Ptr<u32>, freelist_length: Ptr<u32>) {
        let entry = self.at_mut(index);
        // An entry that was never used already points to its right neighbor, see
        // uninitialized_freelist(). If that is what comes next, or if nothing does,
        // the page stays as it is.
        if !entry.is_uninitialized_entry() || (*freelist_length != 0 && *freelist_head != index.wrapping_add(1)) {
            entry.make_freelist_entry(*freelist_head);
        }
        *freelist_head.m() = index;
        *freelist_length.m() = (*freelist_length).wrapping_add(1);
    }

    /// Variant of the above that invokes a callback for every live entry.
    pub unsafe fn generic_sweep_with_callback(
        &self,
        space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>,
        callback: impl Fn(Ptr<JSDispatchEntry>) + Copy,
    ) -> u32 {
        // DCHECK(space->BelongsTo(this));
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(MutexGuard::new(space.mutex.p()));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        space.freelist_head.store(Self::ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER, MEMORY_ORDER_RELAXED);
        // Here we can iterate over the segments collection without taking a lock
        // because no other thread can currently allocate entries in this space.
        let mut current_freelist_head: u32 = 0;
        let mut current_freelist_length: u32 = 0;
        rt::scoped!(VectorSegmentedTableSegment_3, segments_to_deallocate = VectorSegmentedTableSegment_3::new());
        let range = reversed::<_, reverse_iterator<TreeConstIteratorSegmentedTableSegment_3>, SetSegmentedTableSegment_3>(
            space.segments.p(),
        );
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_segmented_table_segment(begin, end) {
            {
                let segment = *begin.deref();
                // Remember the state of the freelist before this segment in case this
                // segment turns out to be completely empty and we deallocate it.
                let previous_freelist_head = current_freelist_head;
                let previous_freelist_length = current_freelist_length;
                // Process every entry in this segment, again going top to bottom.
                rt::object!(WritableRange<JSDispatchEntry, 536870912, RwxMemoryWriteScope>, mut write_range = self.get_writable_range::<RwxMemoryWriteScope>(segment));
                let it = write_range.rbegin::<{ SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }>();
                while ne_write_iterator(
                    it.base,
                    write_range.rend::<{ SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT }>().base,
                ) {
                    if !it.arrow().is_marked() {
                        self.add_to_freelist(it.index(), current_freelist_head.p(), current_freelist_length.p());
                    } else {
                        callback(it.deref());
                        it.arrow().unmark();
                    }
                    it.inc();
                }
                // If a segment is completely empty, free it.
                let free_entries = current_freelist_length.wrapping_sub(previous_freelist_length);
                let segment_is_empty = free_entries as usize == Self::ENTRIES_PER_SEGMENT;
                if segment_is_empty && segment.number() as usize >= Self::NUM_READ_ONLY_SEGMENTS {
                    segments_to_deallocate.push_back_copy(segment);
                    // Restore the state of the freelist before this segment.
                    current_freelist_head = previous_freelist_head;
                    current_freelist_length = previous_freelist_length;
                }
            }
            begin.inc();
        }
        // We cannot remove the segments while iterating over the segments set, so
        // defer that until now.
        for segment in rt::values(segments_to_deallocate.begin_mut().__i, segments_to_deallocate.end_mut().__i) {
            // Segment zero is reserved.
            // DCHECK_GE(segment.number(), NUM_READ_ONLY_SEGMENTS);
            self.free_table_segment(segment.base);
            space.segments.erase_value_segmented_table_segment(segment.p());
        }
        let new_freelist =
            FreelistHead::<JSDispatchEntry, 536870912>::with_next(current_freelist_head, current_freelist_length);
        space.freelist_head.store(new_freelist, MEMORY_ORDER_RELEASE);
        // DCHECK_EQ(space->freelist_length(), current_freelist_length);
        let num_live_entries = space.capacity::<{ Self::ENTRIES_PER_SEGMENT }>().wrapping_sub(current_freelist_length);
        num_live_entries
    }
}

impl ExternalEntityTable<TrustedPointerTableEntry, 67108864> {
    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT;

    pub const NUM_READ_ONLY_SEGMENTS: usize = (64 * KB) as usize / SEGMENT_SIZE;

    pub const ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER: FreelistHead<TrustedPointerTableEntry, 67108864> =
        FreelistHead::<TrustedPointerTableEntry, 67108864> { next: u32::MAX, length: u32::MAX, _of: PhantomData };

    pub const TAG_AND_MARK_BIT_MASK: usize = TrustedPointerTableEntry::TAG_AND_MARK_BIT_MASK;

    pub const END_OF_READ_ONLY_INDEX: u32 = (Self::ENTRIES_PER_SEGMENT * Self::NUM_READ_ONLY_SEGMENTS) as u32;

    pub unsafe fn try_allocate_entry_from_freelist(
        &self,
        space: Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>,
        mut freelist: FreelistHead<TrustedPointerTableEntry, 67108864>,
    ) -> bool {
        // DCHECK(!freelist.is_empty());
        // DCHECK(space->Contains(freelist.next()));
        // Another thread may currently be trying to allocate this same entry, so we
        // use an atomic compare-exchange to claim the entry. For that, we first need
        // to compute the new freelist head, which means we need to load the next
        // pointer from the topmost freelist entry. This entry may, however, just
        // have been claimed (and overwritten) by another thread and may therefore no
        // longer be a freelist entry. In this case, get_next_freelist_entry_index will
        // return an empty optional. If we see that, the CAS must fail though, and we
        // CHECK for that below. This way, we can detect invalid freelist entries
        // (e.g. if a freelist entry has been overwritten with another type of entry).
        let freelist_entry = self.at_mut(freelist.next());
        let mut maybe_next_freelist_entry = freelist_entry.get_next_freelist_entry_index();
        if !maybe_next_freelist_entry.to_bool() && freelist_entry.is_uninitialized_entry() {
            // See uninitialized_freelist().
            maybe_next_freelist_entry =
                optional_2::<u32>::from_value(if freelist.length() == 1 { 0 } else { freelist.next().wrapping_add(1) });
        }
        let next_freelist_entry = maybe_next_freelist_entry.value_or_u32(Ptr::to(&mut 0));
        let new_freelist = FreelistHead::<TrustedPointerTableEntry, 67108864>::with_next(
            next_freelist_entry,
            freelist.length().wrapping_sub(1),
        );
        // DCHECK_IMPLIES(new_freelist.is_empty(), new_freelist.next() == 0);
        let success = space.freelist_head.compare_exchange_strong(freelist.p(), new_freelist, MEMORY_ORDER_ACQ_REL);
        // If the CAS succeeded, we must've had a valid freelist entry.
        // Note: the other direction is not implied: we can see a valid freelist
        // entry but still fail the CAS if another thread claimed the entry first but
        // hasn't overwritten it with new content yet.
        check_implies!(
            success,
            maybe_next_freelist_entry.has_value(),
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }

    pub unsafe fn add_to_freelist(&self, index: u32, freelist_head: Ptr<u32>, freelist_length: Ptr<u32>) {
        let entry = self.at_mut(index);
        // An entry that was never used already points to its right neighbor, see
        // uninitialized_freelist(). If that is what comes next, or if nothing does,
        // the page stays as it is.
        if !entry.is_uninitialized_entry() || (*freelist_length != 0 && *freelist_head != index.wrapping_add(1)) {
            entry.make_freelist_entry(*freelist_head);
        }
        *freelist_head.m() = index;
        *freelist_length.m() = (*freelist_length).wrapping_add(1);
    }

    /// Sweeps the given space.
    ///
    /// This will free all unmarked entries to the freelist and unmark all live
    /// entries. The table is swept top-to-bottom so that the freelist ends up
    /// sorted. During sweeping, new entries must not be allocated.
    ///
    /// This is a generic implementation of table sweeping and requires that the
    /// Entry type implements the following additional methods:
    /// - bool is_marked()
    /// - void unmark()
    ///
    /// Returns the number of live entries after sweeping.
    pub unsafe fn generic_sweep(
        &self,
        space: Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>,
    ) -> u32 {
        self.generic_sweep_with_callback(space, |_: Ptr<TrustedPointerTableEntry>| {})
    }

    pub unsafe fn generic_sweep_with_callback(
        &self,
        space: Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>,
        callback: impl Fn(Ptr<TrustedPointerTableEntry>) + Copy,
    ) -> u32 {
        // DCHECK(space->BelongsTo(this));
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(MutexGuard::new(space.mutex.p()));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        space.freelist_head.store(Self::ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER, MEMORY_ORDER_RELAXED);
        // Here we can iterate over the segments collection without taking a lock
        // because no other thread can currently allocate entries in this space.
        let mut current_freelist_head: u32 = 0;
        let mut current_freelist_length: u32 = 0;
        rt::scoped!(VectorSegmentedTableSegment_4, segments_to_deallocate = VectorSegmentedTableSegment_4::new());
        let range = reversed::<_, reverse_iterator<TreeConstIteratorSegmentedTableSegment_4>, SetSegmentedTableSegment_4>(
            space.segments.p(),
        );
        let begin = range.begin_2();
        let end = range.end_2();
        while ne_segmented_table_segment(begin, end) {
            {
                let segment = *begin.deref();
                // Remember the state of the freelist before this segment in case this
                // segment turns out to be completely empty and we deallocate it.
                let previous_freelist_head = current_freelist_head;
                let previous_freelist_length = current_freelist_length;
                // Process every entry in this segment, again going top to bottom.
                rt::local!(WritableRange<TrustedPointerTableEntry, 67108864>, mut write_range = self.get_writable_range::<NopRwxMemoryWriteScope>(segment));
                let it = write_range
                    .rbegin::<{ SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT }>();
                while ne_write_iterator(
                    it.base,
                    write_range
                        .rend::<{ SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT }>()
                        .base,
                ) {
                    if !it.arrow().is_marked() {
                        self.add_to_freelist(it.index(), current_freelist_head.p(), current_freelist_length.p());
                    } else {
                        it.arrow().unmark();
                    }
                    it.inc();
                }
                // If a segment is completely empty, free it.
                let free_entries = current_freelist_length.wrapping_sub(previous_freelist_length);
                let segment_is_empty = free_entries as usize == Self::ENTRIES_PER_SEGMENT;
                if segment_is_empty && segment.number() as usize >= Self::NUM_READ_ONLY_SEGMENTS {
                    segments_to_deallocate.push_back_copy(segment);
                    // Restore the state of the freelist before this segment.
                    current_freelist_head = previous_freelist_head;
                    current_freelist_length = previous_freelist_length;
                }
            }
            begin.inc();
        }
        // We cannot remove the segments while iterating over the segments set, so
        // defer that until now.
        for segment in rt::values(segments_to_deallocate.begin_mut().__i, segments_to_deallocate.end_mut().__i) {
            // Segment zero is reserved.
            // DCHECK_GE(segment.number(), NUM_READ_ONLY_SEGMENTS);
            self.free_table_segment(segment.base);
            space.segments.erase_value_segmented_table_segment(segment.p());
        }
        let new_freelist = FreelistHead::<TrustedPointerTableEntry, 67108864>::with_next(
            current_freelist_head,
            current_freelist_length,
        );
        space.freelist_head.store(new_freelist, MEMORY_ORDER_RELEASE);
        // DCHECK_EQ(space->freelist_length(), current_freelist_length);
        let num_live_entries = space.capacity::<{ Self::ENTRIES_PER_SEGMENT }>().wrapping_sub(current_freelist_length);
        num_live_entries
    }
}

impl<Entry: Copy, const SIZE: usize> ExternalEntityTable<Entry, SIZE> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTable::new(), _of: PhantomData } }

    /// Returns the freelist of a segment whose memory is still zero-filled.
    ///
    /// Such a segment is a freelist as it is: an entry that was never used counts
    /// as a freelist entry that points to its right neighbor. So extending a space
    /// doesn't write to the segment, and only those of its pages are ever backed
    /// by memory whose entries are used. The last one has no neighbor in the
    /// segment, which is why the length of a freelist decides where it ends.
    #[inline]
    pub unsafe fn uninitialized_freelist<const N: usize, const M: usize>(
        segment: SegmentedTableSegment<Entry, SIZE>,
    ) -> FreelistHead<Entry, SIZE> {
        FreelistHead::with_next(segment.first_entry::<N>(), M as u32)
    }

    /// Initializes the table by reserving the backing memory, allocating an
    /// initial segment, and populating the freelist.
    pub unsafe fn initialize<const N: usize, const M: usize, const K: bool>(&self) {
        check!(is_tagging_mask_compatible(N), c"IsTaggingMaskCompatible(kTagAndMarkBitMask)");
        SegmentedTableBase::initialize(self, SIZE, SEGMENT_SIZE * M, K);
    }

    /// Deallocates all memory associated with this table.
    pub unsafe fn tear_down(&self) {
        // DCHECK(this->is_initialized());
        SegmentedTableBase::tear_down(self);
    }

    /// Deallocates all segments owned by the given space.
    pub unsafe fn tear_down_space(&self, space: Ptr<ExternalEntityTableSpace<Entry, SIZE>>) {
        // DCHECK(this->is_initialized());
        // DCHECK(space->BelongsTo(this));
        let begin = space.segments.begin_mut_2();
        let end = space.segments.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            let segment = *begin.deref();
            self.free_table_segment(segment.base);
            begin.inc();
        }
        space.segments.clear::<__tree_node_2<SegmentedTableSegment<Entry, SIZE>>>();
    }

    pub unsafe fn zero_internal_null_entry(&self) {
        rt::memset_inline(self.at_mut(INTERNAL_NULL_ENTRY_INDEX).cast::<rt::c_void>(), 0i32, size_of::<Entry>());
    }

    /// Attaches/detaches the given space to the internal read-only segment. Note
    /// the lifetime of the underlying segment itself is managed by the table.
    pub unsafe fn attach_space_to_read_only_segments<const N: usize, const M: u32, const K: usize>(
        &self,
        space: Ptr<ExternalEntityTableSpace<Entry, SIZE>>,
    ) where
        unique_ptr_2<
            __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
            __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<Entry, SIZE>>>>,
        >: rt::Destroy,
        SegmentedTable<Entry, SIZE>: InitializeFreeList<Entry, SIZE>,
        Self: TryAllocateEntryFromFreelist<Entry, SIZE> + ZeroInternalNullEntry,
    {
        rt::check!(SegmentedTableBase::USE_CONTIGUOUS_MEMORY, v8_fatal, c"ExternalEntityTable::kUseContiguousMemory");
        // DCHECK(this->is_initialized());
        // DCHECK(space->BelongsTo(this));
        // DCHECK(!space->is_internal_read_only_space());
        space.m().is_internal_read_only_space = true;
        space.set_allocate_black(true);
        // For the internal read-only segment, index 0 is reserved for the `null`
        // entry. This call also ensures that the first segment is initialized.
        let _writable = rt::scoped(UnsealReadOnlySegmentScope::new(self.base.base.p()));
        let null_entry = self.allocate_entry::<N, M, K>(space);
        let _cmp = null_entry == INTERNAL_NULL_ENTRY_INDEX;
        rt::check!(_cmp, v8_fatal, c"null_entry == kInternalNullEntryIndex");
        <Self as ZeroInternalNullEntry>::zero_internal_null_entry(self);
    }

    pub unsafe fn detach_space_from_read_only_segments(&self, space: Ptr<ExternalEntityTableSpace<Entry, SIZE>>) {
        // DCHECK(this->is_initialized());
        // DCHECK(space->BelongsTo(this));
        // Remove the RO segment from the space's segment list without freeing it.
        // The table itself manages the RO segment's lifecycle.
        let _guard = rt::scoped(MutexGuard::new(space.mutex.p()));
        self.reset_read_only_segments();
        // DCHECK_EQ(space->segments.size(), segments_used);
        space.segments.clear::<__tree_node_2<SegmentedTableSegment<Entry, SIZE>>>();
    }

    /// Allocates a new entry in the given space and return its index.
    ///
    /// If there are no free entries, then this will extend the space by
    /// allocating a new segment.
    /// This method is atomic and can be called from background threads.
    pub unsafe fn allocate_entry<const N: usize, const M: u32, const K: usize>(
        &self,
        space: Ptr<ExternalEntityTableSpace<Entry, SIZE>>,
    ) -> u32
    where
        unique_ptr_2<
            __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
            __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<Entry, SIZE>>>>,
        >: rt::Destroy,
        SegmentedTable<Entry, SIZE>: InitializeFreeList<Entry, SIZE>,
        Self: TryAllocateEntryFromFreelist<Entry, SIZE>,
    {
        for _ in 0..ALLOCATION_TRIES {
            let res = self.try_allocate_entry::<N, M, K>(space);
            if res.to_bool() {
                return *res.deref_mut();
            }
            on_critical_memory_pressure();
        }
        V8::fatal_process_out_of_memory(Ptr::null(), c"ExternalEntityTable::AllocateEntry".p(), NO_OOM_DETAILS.p())
    }

    pub unsafe fn try_allocate_entry<const N: usize, const M: u32, const K: usize>(
        &self,
        space: Ptr<ExternalEntityTableSpace<Entry, SIZE>>,
    ) -> optional_2<u32>
    where
        unique_ptr_2<
            __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
            __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<Entry, SIZE>>>>,
        >: rt::Destroy,
        SegmentedTable<Entry, SIZE>: InitializeFreeList<Entry, SIZE>,
        Self: TryAllocateEntryFromFreelist<Entry, SIZE>,
    {
        // DCHECK(this->is_initialized());
        // DCHECK(space->BelongsTo(this));
        // We currently don't want entry allocation to trigger garbage collection as
        // this may cause seemingly harmless pointer field assignments to trigger
        // garbage collection. This is especially true for lazily-initialized
        // external pointer slots which will typically only allocate the external
        // pointer table entry when the pointer is first set to a non-null value.
        let mut freelist = FreelistHead::<Entry, SIZE>::new();
        loop {
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in Grow() to
            // prevent reordering of memory accesses, which could for example cause one
            // thread to read a freelist entry before it has been properly initialized.
            freelist = space.freelist_head.load(MEMORY_ORDER_ACQUIRE);
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(MutexGuard::new(space.mutex.p()));
                // Reload freelist head in case another thread already grew the table.
                freelist = space.freelist_head.load(MEMORY_ORDER_RELAXED);
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let maybe_freelist = self.try_extend::<N, M, K>(space);
                    if maybe_freelist.to_bool() {
                        freelist = *maybe_freelist.deref_mut_2();
                    } else {
                        return optional_2::new();
                    }
                    // extend() adds one segment to the space and so to its freelist.
                    // DCHECK_EQ(freelist.length(), ENTRIES_PER_SEGMENT);
                }
            }
            if <Self as TryAllocateEntryFromFreelist<Entry, SIZE>>::try_allocate_entry_from_freelist(
                self, space, freelist,
            ) {
                break;
            }
        }
        let allocated_entry = freelist.next();
        // DCHECK(space->Contains(allocated_entry));
        // DCHECK_IMPLIES(!space->is_internal_read_only_space(), allocated_entry != 0);
        optional_2::from_value(allocated_entry)
    }

    /// Trey to allocate a new segment and add it to the given space.
    ///
    /// This should only be called when the freelist of the space is currently
    /// empty. It will then refill the freelist with all entries in the newly
    /// allocated segment. Fails if there is no space left.
    pub unsafe fn try_extend<const N: usize, const M: u32, const K: usize>(
        &self,
        space: Ptr<ExternalEntityTableSpace<Entry, SIZE>>,
    ) -> optional_3<FreelistHead<Entry, SIZE>>
    where
        unique_ptr_2<
            __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
            __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<Entry, SIZE>>>>,
        >: rt::Destroy,
        SegmentedTable<Entry, SIZE>: InitializeFreeList<Entry, SIZE>,
    {
        // Freelist should be empty when calling this method.
        // DCHECK_EQ(space->freelist_length(), 0);
        // The caller must lock the space's mutex before extending it.
        if space.is_internal_read_only_space() {
            // DCHECK_EQ(space->segments.size(), this->read_only_segments_used());
            let next_segment_base = self.allocate_read_only_segment();
            let next_segment = SegmentedTableSegment::<Entry, SIZE>::from(next_segment_base);
            let _cmp = next_segment.last_entry::<N>() < M;
            rt::check!(_cmp, v8_fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist: FreelistHead<Entry, SIZE> = if self.read_only_segments_were_reset() {
                <SegmentedTable<Entry, SIZE> as InitializeFreeList<Entry, SIZE>>::initialize_free_list(
                    self,
                    next_segment,
                )
            } else {
                Self::uninitialized_freelist::<N, K>(next_segment)
            };
            self.extend(space, next_segment, freelist);
            // DCHECK(!freelist.is_empty());
            return optional_3::from_value(freelist);
        }
        // Allocate the new segment.
        let segment_base = self.try_allocate_segment();
        if !segment_base.to_bool_2() {
            return optional_3::new();
        }
        let segment = SegmentedTableSegment::<Entry, SIZE>::from(*segment_base.deref_mut());
        let freelist_head = Self::uninitialized_freelist::<N, K>(segment);
        self.extend(space, segment, freelist_head);
        optional_3::from_value(freelist_head)
    }

    /// Extends the given space with the given segment.
    pub unsafe fn extend(
        &self,
        space: Ptr<ExternalEntityTableSpace<Entry, SIZE>>,
        segment: SegmentedTableSegment<Entry, SIZE>,
        freelist: FreelistHead<Entry, SIZE>,
    ) where
        unique_ptr_2<
            __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
            __tree_node_destructor<allocator<__tree_node_2<SegmentedTableSegment<Entry, SIZE>>>>,
        >: rt::Destroy,
    {
        // Freelist should be empty when calling this method.
        // DCHECK_EQ(space->freelist_length(), 0);
        // The caller must lock the space's mutex before extending it.
        space.segments.insert_copy_4(segment.p());
        check_implies!(
            !SegmentedTableBase::USE_CONTIGUOUS_MEMORY,
            segment.number() != 0,
            c"!ExternalEntityTable::kUseContiguousMemory implies segment.number() != 0"
        );
        // DCHECK_EQ(space->is_internal_read_only_space(), segment.number() < NUM_READ_ONLY_SEGMENTS);
        // This must be a release store to prevent reordering of earlier stores to
        // the freelist (for example during initialization of the segment) from being
        // reordered past this store. See AllocateEntry() for more details.
        space.freelist_head.store(freelist, MEMORY_ORDER_RELEASE);
    }

    /// Iterate over all entries in the given space.
    ///
    /// The callback function will be invoked for every entry and be passed the
    /// index of that entry as argument.
    pub unsafe fn iterate_entries_in<const N: usize>(
        &self,
        space: Ptr<ExternalEntityTableSpace<Entry, SIZE>>,
        callback: impl Fn(u32) + Copy,
    ) {
        // DCHECK(space->BelongsTo(this));
        let _guard = rt::scoped(MutexGuard::new(space.mutex.p()));
        let begin = space.segments.begin_mut_2();
        let end = space.segments.end_mut_2();
        while ne_tree_const_iterator(begin, end) {
            let segment = *begin.deref();
            let mut i = segment.first_entry::<N>();
            while i <= segment.last_entry::<N>() {
                callback(i);
                i = i.wrapping_add(1);
            }
            begin.inc();
        }
    }
}

pub const INTERNAL_NULL_ENTRY_INDEX: u32 = 0;

impl ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912> {
    /// Returns true if this space contains the entry with the given index.
    pub unsafe fn contains(&self, index: u32) -> bool {
        let _guard = rt::scoped(MutexGuard::new(self.mutex.p()));
        let segment = SegmentedTableSegment::<ExternalPointerTableEntry, 536870912>::containing::<
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(index);
        ne_tree_const_iterator(self.segments.find_mut_segmented_table_segment(segment.p()), self.segments.end_mut_2())
    }
}

rt::forward!(ExternalEntityTable<ExternalPointerTableEntry, 536870912> as ZeroInternalNullEntry: zero_internal_null_entry(&self) = Self::zero_internal_null_entry);
rt::forward!(ExternalEntityTable<TrustedPointerTableEntry, 67108864> as ZeroInternalNullEntry: zero_internal_null_entry(&self) = Self::zero_internal_null_entry);
rt::forward!(ExternalEntityTable<JSDispatchEntry, 536870912> as ZeroInternalNullEntry: zero_internal_null_entry(&self) = Self::zero_internal_null_entry_js_dispatch_entry);

pub trait ZeroInternalNullEntry: Sized {
    unsafe fn zero_internal_null_entry(&self);
}

pub const ALLOCATION_TRIES: usize = 2;

pub trait TryAllocateEntryFromFreelist<Entry, const SIZE: usize>: Sized {
    unsafe fn try_allocate_entry_from_freelist(
        &self,
        space: Ptr<ExternalEntityTableSpace<Entry, SIZE>>,
        freelist: FreelistHead<Entry, SIZE>,
    ) -> bool;
}

impl<Entry: Copy> ExternalEntityTable<Entry, 536870912> {
    /// Attempts to allocate an entry in the given space below the specified index.
    ///
    /// If there are no free entries at a lower index, this method will fail and
    /// return zero. This method will therefore never allocate a new segment.
    /// This method is atomic and can be called from background threads.
    pub unsafe fn allocate_entry_below(
        &self,
        space: Ptr<ExternalEntityTableSpace<Entry, 536870912>>,
        threshold_index: u32,
    ) -> u32
    where
        Self: TryAllocateEntryFromFreelist<Entry, 536870912>,
    {
        // DCHECK(this->is_initialized());
        let mut freelist = FreelistHead::<Entry, 536870912>::new();
        let mut success = false;
        while !success {
            freelist = space.freelist_head.load(MEMORY_ORDER_ACQUIRE);
            // Check that the next free entry is below the threshold.
            if freelist.is_empty() || freelist.next() >= threshold_index {
                return 0;
            }
            success = <Self as TryAllocateEntryFromFreelist<Entry, 536870912>>::try_allocate_entry_from_freelist(
                self, space, freelist,
            );
        }
        let allocated_entry = freelist.next();
        // DCHECK(space->Contains(allocated_entry));
        // DCHECK_NE(allocated_entry, 0);
        // DCHECK_LT(allocated_entry, threshold_index);
        allocated_entry
    }
}

rt::forward!(ExternalEntityTable<CppHeapPointerTableEntry, 536870912> as TryAllocateEntryFromFreelist<CppHeapPointerTableEntry, 536870912>: try_allocate_entry_from_freelist(&self, space: Ptr<ExternalEntityTableSpace<CppHeapPointerTableEntry, 536870912>>, freelist: FreelistHead<CppHeapPointerTableEntry, 536870912>) -> bool = Self::try_allocate_entry_from_freelist);
rt::forward!(ExternalEntityTable<ExternalPointerTableEntry, 536870912> as TryAllocateEntryFromFreelist<ExternalPointerTableEntry, 536870912>: try_allocate_entry_from_freelist(&self, space: Ptr<ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912>>, freelist: FreelistHead<ExternalPointerTableEntry, 536870912>) -> bool = Self::try_allocate_entry_from_freelist);
rt::forward!(ExternalEntityTable<JSDispatchEntry, 536870912> as TryAllocateEntryFromFreelist<JSDispatchEntry, 536870912>: try_allocate_entry_from_freelist(&self, space: Ptr<ExternalEntityTableSpace<JSDispatchEntry, 536870912>>, freelist: FreelistHead<JSDispatchEntry, 536870912>) -> bool = Self::try_allocate_entry_from_freelist);
rt::forward!(ExternalEntityTable<TrustedPointerTableEntry, 67108864> as TryAllocateEntryFromFreelist<TrustedPointerTableEntry, 67108864>: try_allocate_entry_from_freelist(&self, space: Ptr<ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>>, freelist: FreelistHead<TrustedPointerTableEntry, 67108864>) -> bool = Self::try_allocate_entry_from_freelist);

pub trait InitializeFreeList<Entry, const SIZE: usize>: Sized {
    unsafe fn initialize_free_list(&self, segment: SegmentedTableSegment<Entry, SIZE>) -> FreelistHead<Entry, SIZE>;
}
