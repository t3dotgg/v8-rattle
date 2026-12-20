// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-entity-table-inl.h, src/sandbox/external-entity-table.h

use crate::include::v8_internal::KB;
use crate::lib::atomic::{
    AtomicBaseFreelistHead_3, AtomicBaseFreelistHead_4, CxxAtomicBaseImplFreelistHead, CxxAtomicCompareExchangeStrong,
    MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, atomic,
};
use crate::lib::functional::less;
use crate::lib::iterator::{ne_segmented_table_segment, ne_write_iterator, reverse_iterator};
use crate::lib::memory::allocator;
use crate::lib::optional::{OptionalMoveBaseTrue, __optional_copy_base, optional, optional_2};
use crate::lib::set::{SetSegmentedTableSegment_2, SetSegmentedTableSegment_3, SetSegmentedTableSegment_4, set};
use crate::lib::tree::{
    TreeConstIteratorSegmentedTableSegment_3, TreeConstIteratorSegmentedTableSegment_4, __tree, __tree_const_iterator,
    __tree_node_2, ne_tree_const_iterator,
};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorSegmentedTableSegment_3, VectorSegmentedTableSegment_4};
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_implies, cmp_eq_impl_8, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::code_memory_access::{NopRwxMemoryWriteScope, RwxMemoryWriteScope};
use crate::src::copies::base::logging::cmp_lt_impl_lhs_u32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::init::v8::{NO_OOM_DETAILS, V8};
use crate::src::sandbox::cppheap_pointer_table::CppHeapPointerTableEntry;
use crate::src::sandbox::external_pointer_table::ExternalPointerTableEntry;
use crate::src::sandbox::js_dispatch_table::JSDispatchEntry;
use crate::src::sandbox::sandbox::is_tagging_mask_compatible;
use crate::src::sandbox::segmented_table::{
    FreelistHead, SegmentedTable, SegmentedTableBase, SegmentedTableSegment, UnsealReadOnlySegmentScope, WritableRange,
    WriteIterator,
};
use crate::src::sandbox::trusted_pointer_table::TrustedPointerTableEntry;
use crate::src::utils::allocation::on_critical_memory_pressure;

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
    pub _of: std::marker::PhantomData<Entry>,
}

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
        __atomic_base<FreelistHead<Entry, SIZE>, CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>>,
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
    pub _of: std::marker::PhantomData<Entry>,
}

impl<Entry: Copy, const SIZE: usize> ExternalEntityTableSpace<Entry, SIZE> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).freelist_head = atomic::<
            FreelistHead<Entry, SIZE>,
            __atomic_base<FreelistHead<Entry, SIZE>, CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>>,
        >::from_d(FreelistHead::<Entry, SIZE>::new());
        set::<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >::construct(&raw mut (*this).segments);
        (*this).is_internal_read_only_space = false;
        Mutex::construct(&raw mut (*this).mutex);
        (*this).allocate_black = false;
    }

    /// Returns the current capacity of this space.
    /// The capacity of a space is the total number of entries it can contain.
    /// The caller must lock the mutex.
    #[inline]
    pub unsafe fn capacity<const N: usize>(this: *mut Self) -> u32 { Self::num_segments(this).wrapping_mul(N as u32) }

    /// Whether this space is attached to a table's internal read-only segment.
    #[inline]
    pub unsafe fn is_internal_read_only_space(this: *const Self) -> bool { (*this).is_internal_read_only_space }

    #[inline]
    pub unsafe fn allocate_black(this: *mut Self) -> bool { (*this).allocate_black }

    #[inline]
    pub unsafe fn set_allocate_black(this: *mut Self, allocate_black: bool) { (*this).allocate_black = allocate_black; }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn destroy(this: *mut Self) {
        // The segments belonging to this space must have already been deallocated
        // (through tear_down_space()), otherwise we may leak memory.
        Mutex::destroy(&raw mut (*this).mutex);
        set::<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >::destroy_2(&raw mut (*this).segments);
    }

    /// Returns the current number of segments currently associated with this
    /// space.
    /// The caller must lock the mutex.
    pub unsafe fn num_segments(this: *mut Self) -> u32 {
        set::<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >::size(&raw const (*this).segments) as u32
    }
}

impl<Entry: Copy> ExternalEntityTableSpace<Entry, 536870912> {
    /// Similar to `num_segments()` but also locks the mutex.
    #[inline]
    pub unsafe fn num_segments_for_testing(this: *mut Self) -> u32 {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        Self::num_segments(this)
    }

    /// Determines the number of entries currently on the freelist.
    /// As entries can be allocated from other threads, the freelist size may
    /// have changed by the time this method returns. As such, the returned
    /// value should only be treated as an approximation.
    pub unsafe fn freelist_length(this: *const Self) -> u32 {
        let freelist = __atomic_base::<
            FreelistHead<Entry, 536870912>,
            CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, 536870912>>,
        >::load(&raw const (*this).freelist_head.base, MEMORY_ORDER_RELAXED);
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
        FreelistHead::<CppHeapPointerTableEntry, 536870912> {
            next: u32::MAX,
            length: u32::MAX,
            _of: std::marker::PhantomData,
        };

    pub const TAG_AND_MARK_BIT_MASK: usize = CppHeapPointerTableEntry::TAG_AND_MARK_BIT_MASK;

    pub const END_OF_READ_ONLY_INDEX: u32 = (Self::ENTRIES_PER_SEGMENT * Self::NUM_READ_ONLY_SEGMENTS) as u32;
}

impl ExternalEntityTable<ExternalPointerTableEntry, 536870912> {
    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT;

    pub const ENTRY_SIZE: usize = SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRY_SIZE as usize;

    pub const NUM_READ_ONLY_SEGMENTS: usize = (64 * KB) as usize / SEGMENT_SIZE;

    pub const ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER: FreelistHead<ExternalPointerTableEntry, 536870912> =
        FreelistHead::<ExternalPointerTableEntry, 536870912> {
            next: u32::MAX,
            length: u32::MAX,
            _of: std::marker::PhantomData,
        };

    pub const TAG_AND_MARK_BIT_MASK: usize = ExternalPointerTableEntry::TAG_AND_MARK_BIT_MASK;

    pub const END_OF_READ_ONLY_INDEX: u32 = (Self::ENTRIES_PER_SEGMENT * Self::NUM_READ_ONLY_SEGMENTS) as u32;
}

impl ExternalEntityTable<JSDispatchEntry, 536870912> {
    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT;

    pub const NUM_READ_ONLY_SEGMENTS: usize = (64 * KB) as usize / SEGMENT_SIZE;

    pub const ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER: FreelistHead<JSDispatchEntry, 536870912> =
        FreelistHead::<JSDispatchEntry, 536870912> { next: u32::MAX, length: u32::MAX, _of: std::marker::PhantomData };

    pub const TAG_AND_MARK_BIT_MASK: usize = JSDispatchEntry::TAG_AND_MARK_BIT_MASK;

    pub const END_OF_READ_ONLY_INDEX: u32 = (Self::ENTRIES_PER_SEGMENT * Self::NUM_READ_ONLY_SEGMENTS) as u32;

    pub unsafe fn zero_internal_null_entry_js_dispatch_entry(this: *mut Self) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"ZeroInternalNullEntry".as_ptr()));
        rt::memset_inline(
            SegmentedTable::<JSDispatchEntry, 536870912>::at_mut(
                this as *mut SegmentedTable<JSDispatchEntry, 536870912>,
                INTERNAL_NULL_ENTRY_INDEX,
            ) as *mut rt::c_void,
            0i32,
            size_of::<JSDispatchEntry>(),
        );
    }

    /// Variant of the above that invokes a callback for every live entry.
    pub unsafe fn generic_sweep_with_callback(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<JSDispatchEntry, 536870912>,
        callback: impl Fn(*mut JSDispatchEntry) + Copy,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        AtomicBaseFreelistHead_3::store(
            &raw mut (*space).freelist_head.base,
            Self::ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER,
            MEMORY_ORDER_RELAXED,
        );
        // Here we can iterate over the segments collection without taking a lock
        // because no other thread can currently allocate entries in this space.
        let mut current_freelist_head: u32 = 0;
        let mut current_freelist_length: u32 = 0;
        rt::scoped!(VectorSegmentedTableSegment_3, segments_to_deallocate = VectorSegmentedTableSegment_3::new());
        let range = reversed::<
            *mut SetSegmentedTableSegment_3,
            reverse_iterator<TreeConstIteratorSegmentedTableSegment_3>,
            SetSegmentedTableSegment_3,
        >(&raw mut (*space).segments);
        let mut begin = range.begin();
        let end = range.end();
        while ne_segmented_table_segment::<JSDispatchEntry, 536870912>(begin, end) {
            {
                let segment = *begin.deref_2::<*const SegmentedTableSegment<JSDispatchEntry, 536870912>>();
                // Remember the state of the freelist before this segment in case this
                // segment turns out to be completely empty and we deallocate it.
                let previous_freelist_head = current_freelist_head;
                let previous_freelist_length = current_freelist_length;
                // Process every entry in this segment, again going top to bottom.
                let mut write_range = rt::room!(WritableRange<JSDispatchEntry, 536870912, RwxMemoryWriteScope>);
                SegmentedTable::<JSDispatchEntry, 536870912>::get_writable_range::<RwxMemoryWriteScope>(
                    &raw mut write_range,
                    this as *mut SegmentedTable<JSDispatchEntry, 536870912>,
                    segment,
                );
                let _write_range = rt::guard(&raw mut write_range);
                let mut it = WritableRange::<JSDispatchEntry, 536870912, RwxMemoryWriteScope>::rbegin::<
                    { SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT },
                >(&raw const write_range);
                while ne_write_iterator::<JSDispatchEntry, 536870912>(
                    it.base,
                    WritableRange::<JSDispatchEntry, 536870912, RwxMemoryWriteScope>::rend::<
                        { SegmentedTable::<JSDispatchEntry, 536870912>::ENTRIES_PER_SEGMENT },
                    >(&raw const write_range)
                    .base,
                ) {
                    if !JSDispatchEntry::is_marked(it.base.arrow()) {
                        JSDispatchEntry::make_freelist_entry(it.base.arrow(), current_freelist_head);
                        current_freelist_head = it.index();
                        current_freelist_length = current_freelist_length.wrapping_add(1);
                    } else {
                        callback(it.base.deref());
                        JSDispatchEntry::unmark(it.base.arrow());
                    }
                    reverse_iterator::<WriteIterator<JSDispatchEntry, 536870912>>::inc_2(&raw mut it.base);
                }
                // If a segment is completely empty, free it.
                let free_entries = current_freelist_length.wrapping_sub(previous_freelist_length);
                let segment_is_empty = free_entries as usize == Self::ENTRIES_PER_SEGMENT;
                if segment_is_empty && segment.base.number() as usize >= Self::NUM_READ_ONLY_SEGMENTS {
                    VectorSegmentedTableSegment_3::push_back_copy(&raw mut segments_to_deallocate, segment);
                    // Restore the state of the freelist before this segment.
                    current_freelist_head = previous_freelist_head;
                    current_freelist_length = previous_freelist_length;
                }
            }
            reverse_iterator::<TreeConstIteratorSegmentedTableSegment_3>::inc_2(&raw mut begin);
        }
        // We cannot remove the segments while iterating over the segments set, so
        // defer that until now.
        for segment in rt::values(
            VectorSegmentedTableSegment_3::begin_mut(&raw mut segments_to_deallocate).__i,
            VectorSegmentedTableSegment_3::end_mut(&raw mut segments_to_deallocate).__i,
        ) {
            // Segment zero is reserved.
            SegmentedTableBase::free_table_segment(&raw mut (*this).base.base, segment.base);
            SetSegmentedTableSegment_3::erase_k_segmented_table_segment(&raw mut (*space).segments, &raw const segment);
        }
        let new_freelist =
            FreelistHead::<JSDispatchEntry, 536870912>::with_next(current_freelist_head, current_freelist_length);
        AtomicBaseFreelistHead_3::store(&raw mut (*space).freelist_head.base, new_freelist, MEMORY_ORDER_RELEASE);
        let num_live_entries =
            ExternalEntityTableSpace::<JSDispatchEntry, 536870912>::capacity::<{ Self::ENTRIES_PER_SEGMENT }>(space)
                .wrapping_sub(current_freelist_length);
        num_live_entries
    }
}

impl ExternalEntityTable<TrustedPointerTableEntry, 67108864> {
    pub const ENTRIES_PER_SEGMENT: usize = SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT;

    pub const NUM_READ_ONLY_SEGMENTS: usize = (64 * KB) as usize / SEGMENT_SIZE;

    pub const ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER: FreelistHead<TrustedPointerTableEntry, 67108864> =
        FreelistHead::<TrustedPointerTableEntry, 67108864> {
            next: u32::MAX,
            length: u32::MAX,
            _of: std::marker::PhantomData,
        };

    pub const TAG_AND_MARK_BIT_MASK: usize = TrustedPointerTableEntry::TAG_AND_MARK_BIT_MASK;

    pub const END_OF_READ_ONLY_INDEX: u32 = (Self::ENTRIES_PER_SEGMENT * Self::NUM_READ_ONLY_SEGMENTS) as u32;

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
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
    ) -> u32 {
        Self::generic_sweep_with_callback(this, space, |_: *mut TrustedPointerTableEntry| {})
    }

    pub unsafe fn generic_sweep_with_callback(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<TrustedPointerTableEntry, 67108864>,
        callback: impl Fn(*mut TrustedPointerTableEntry) + Copy,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        AtomicBaseFreelistHead_4::store(
            &raw mut (*space).freelist_head.base,
            Self::ENTRY_ALLOCATION_IS_FORBIDDEN_MARKER,
            MEMORY_ORDER_RELAXED,
        );
        // Here we can iterate over the segments collection without taking a lock
        // because no other thread can currently allocate entries in this space.
        let mut current_freelist_head: u32 = 0;
        let mut current_freelist_length: u32 = 0;
        rt::scoped!(VectorSegmentedTableSegment_4, segments_to_deallocate = VectorSegmentedTableSegment_4::new());
        let range = reversed::<
            *mut SetSegmentedTableSegment_4,
            reverse_iterator<TreeConstIteratorSegmentedTableSegment_4>,
            SetSegmentedTableSegment_4,
        >(&raw mut (*space).segments);
        let mut begin = range.begin();
        let end = range.end();
        while ne_segmented_table_segment::<TrustedPointerTableEntry, 67108864>(begin, end) {
            {
                let segment = *begin.deref_2::<*const SegmentedTableSegment<TrustedPointerTableEntry, 67108864>>();
                // Remember the state of the freelist before this segment in case this
                // segment turns out to be completely empty and we deallocate it.
                let previous_freelist_head = current_freelist_head;
                let previous_freelist_length = current_freelist_length;
                // Process every entry in this segment, again going top to bottom.
                let mut write_range = rt::room!(WritableRange<TrustedPointerTableEntry, 67108864>);
                SegmentedTable::<TrustedPointerTableEntry, 67108864>::get_writable_range::<NopRwxMemoryWriteScope>(
                    &raw mut write_range,
                    this as *mut SegmentedTable<TrustedPointerTableEntry, 67108864>,
                    segment,
                );
                let mut it = <WritableRange<TrustedPointerTableEntry, 67108864>>::rbegin::<
                    { SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT },
                >(&raw const write_range);
                while ne_write_iterator::<TrustedPointerTableEntry, 67108864>(
                    it.base,
                    <WritableRange<TrustedPointerTableEntry, 67108864>>::rend::<
                        { SegmentedTable::<TrustedPointerTableEntry, 67108864>::ENTRIES_PER_SEGMENT },
                    >(&raw const write_range)
                    .base,
                ) {
                    if !TrustedPointerTableEntry::is_marked(it.base.arrow()) {
                        TrustedPointerTableEntry::make_freelist_entry(it.base.arrow(), current_freelist_head);
                        current_freelist_head = it.index();
                        current_freelist_length = current_freelist_length.wrapping_add(1);
                    } else {
                        TrustedPointerTableEntry::unmark(it.base.arrow());
                    }
                    reverse_iterator::<WriteIterator<TrustedPointerTableEntry, 67108864>>::inc_2(&raw mut it.base);
                }
                // If a segment is completely empty, free it.
                let free_entries = current_freelist_length.wrapping_sub(previous_freelist_length);
                let segment_is_empty = free_entries as usize == Self::ENTRIES_PER_SEGMENT;
                if segment_is_empty && segment.base.number() as usize >= Self::NUM_READ_ONLY_SEGMENTS {
                    VectorSegmentedTableSegment_4::push_back_copy(&raw mut segments_to_deallocate, segment);
                    // Restore the state of the freelist before this segment.
                    current_freelist_head = previous_freelist_head;
                    current_freelist_length = previous_freelist_length;
                }
            }
            reverse_iterator::<TreeConstIteratorSegmentedTableSegment_4>::inc_2(&raw mut begin);
        }
        // We cannot remove the segments while iterating over the segments set, so
        // defer that until now.
        for segment in rt::values(
            VectorSegmentedTableSegment_4::begin_mut(&raw mut segments_to_deallocate).__i,
            VectorSegmentedTableSegment_4::end_mut(&raw mut segments_to_deallocate).__i,
        ) {
            // Segment zero is reserved.
            SegmentedTableBase::free_table_segment(&raw mut (*this).base.base, segment.base);
            SetSegmentedTableSegment_4::erase_k_segmented_table_segment(&raw mut (*space).segments, &raw const segment);
        }
        let new_freelist = FreelistHead::<TrustedPointerTableEntry, 67108864>::with_next(
            current_freelist_head,
            current_freelist_length,
        );
        AtomicBaseFreelistHead_4::store(&raw mut (*space).freelist_head.base, new_freelist, MEMORY_ORDER_RELEASE);
        let num_live_entries = ExternalEntityTableSpace::<TrustedPointerTableEntry, 67108864>::capacity::<
            { Self::ENTRIES_PER_SEGMENT },
        >(space)
        .wrapping_sub(current_freelist_length);
        num_live_entries
    }
}

impl<Entry: Copy, const SIZE: usize> ExternalEntityTable<Entry, SIZE> {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTable::<Entry, SIZE>::new(), _of: std::marker::PhantomData } }

    /// Initializes the table by reserving the backing memory, allocating an
    /// initial segment, and populating the freelist.
    pub unsafe fn initialize<const N: usize, const M: usize, const K: bool>(this: *mut Self) {
        check!(is_tagging_mask_compatible(N), c"IsTaggingMaskCompatible(kTagAndMarkBitMask)");
        SegmentedTableBase::initialize(this as *mut SegmentedTableBase, SIZE, SEGMENT_SIZE * M, K);
    }

    /// Deallocates all memory associated with this table.
    pub unsafe fn tear_down(this: *mut Self) { SegmentedTableBase::tear_down(this as *mut SegmentedTableBase); }

    /// Deallocates all segments owned by the given space.
    pub unsafe fn tear_down_space(this: *mut Self, space: *mut ExternalEntityTableSpace<Entry, SIZE>) {
        let mut begin = set::<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >::begin_mut_2(&raw mut (*space).segments);
        let end = set::<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >::end_mut_2(&raw mut (*space).segments);
        while ne_tree_const_iterator::<
            SegmentedTableSegment<Entry, SIZE>,
            __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
        >(begin, end)
        {
            let segment = *__tree_const_iterator::<
                SegmentedTableSegment<Entry, SIZE>,
                *mut __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
            >::deref::<SegmentedTableSegment<Entry, SIZE>>(&raw const begin);
            SegmentedTableBase::free_table_segment(&raw mut (*this).base.base, segment.base);
            __tree_const_iterator::<
                SegmentedTableSegment<Entry, SIZE>,
                *mut __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
            >::inc(&raw mut begin);
        }
        set::<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >::clear::<__tree_node_2<SegmentedTableSegment<Entry, SIZE>>>(&raw mut (*space).segments);
    }

    pub unsafe fn zero_internal_null_entry(this: *mut Self) {
        rt::memset_inline(
            SegmentedTable::<Entry, SIZE>::at_mut(this as *mut SegmentedTable<Entry, SIZE>, INTERNAL_NULL_ENTRY_INDEX)
                as *mut rt::c_void,
            0i32,
            size_of::<Entry>(),
        );
    }

    /// Attaches/detaches the given space to the internal read-only segment. Note
    /// the lifetime of the underlying segment itself is managed by the table.
    pub unsafe fn attach_space_to_read_only_segments<const N: usize, const M: u32>(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<Entry, SIZE>,
    ) where
        SegmentedTable<Entry, SIZE>: InitializeFreeList<Entry, SIZE>,
        set<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >: Insert<Entry, SIZE>,
        Entry: GetNextFreelistEntryIndex,
        *mut CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>:
            CxxAtomicCompareExchangeStrong<FreelistHead<Entry, SIZE>>,
        Self: ZeroInternalNullEntry,
    {
        rt::check!(SegmentedTableBase::USE_CONTIGUOUS_MEMORY, v8_fatal, c"ExternalEntityTable::kUseContiguousMemory");
        (*space).is_internal_read_only_space = true;
        ExternalEntityTableSpace::<Entry, SIZE>::set_allocate_black(space, true);
        // For the internal read-only segment, index 0 is reserved for the `null`
        // entry. This call also ensures that the first segment is initialized.
        {
            let _writable = rt::scoped(UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base));
            let null_entry = Self::allocate_entry::<N, M>(this, space);
            let _cmp = cmp_eq_impl_8(null_entry, INTERNAL_NULL_ENTRY_INDEX);
            rt::check!(_cmp, v8_fatal, c"null_entry == kInternalNullEntryIndex");
            <Self as ZeroInternalNullEntry>::zero_internal_null_entry(this);
        }
    }

    pub unsafe fn detach_space_from_read_only_segments(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<Entry, SIZE>,
    ) {
        // Remove the RO segment from the space's segment list without freeing it.
        // The table itself manages the RO segment's lifecycle.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex));
        SegmentedTableBase::reset_read_only_segments(&raw mut (*this).base.base);
        set::<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >::clear::<__tree_node_2<SegmentedTableSegment<Entry, SIZE>>>(&raw mut (*space).segments);
    }

    /// Allocates a new entry in the given space and return its index.
    ///
    /// If there are no free entries, then this will extend the space by
    /// allocating a new segment.
    /// This method is atomic and can be called from background threads.
    pub unsafe fn allocate_entry<const N: usize, const M: u32>(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<Entry, SIZE>,
    ) -> u32
    where
        SegmentedTable<Entry, SIZE>: InitializeFreeList<Entry, SIZE>,
        set<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >: Insert<Entry, SIZE>,
        Entry: GetNextFreelistEntryIndex,
        *mut CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>:
            CxxAtomicCompareExchangeStrong<FreelistHead<Entry, SIZE>>,
    {
        for _ in 0..ALLOCATION_TRIES {
            let mut res = Self::try_allocate_entry::<N, M>(this, space);
            if res.to_bool() {
                return *optional::<u32>::deref_mut(&raw mut res);
            }
            on_critical_memory_pressure();
        }
        V8::fatal_process_out_of_memory(
            std::ptr::null_mut::<Isolate>(),
            c"ExternalEntityTable::AllocateEntry".as_ptr(),
            NO_OOM_DETAILS.p(),
        )
    }

    pub unsafe fn try_allocate_entry<const N: usize, const M: u32>(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<Entry, SIZE>,
    ) -> optional<u32>
    where
        SegmentedTable<Entry, SIZE>: InitializeFreeList<Entry, SIZE>,
        set<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >: Insert<Entry, SIZE>,
        Entry: GetNextFreelistEntryIndex,
        *mut CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>:
            CxxAtomicCompareExchangeStrong<FreelistHead<Entry, SIZE>>,
    {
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
            freelist = __atomic_base::<
                FreelistHead<Entry, SIZE>,
                CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>,
            >::load(&raw const (*space).freelist_head.base, MEMORY_ORDER_ACQUIRE);
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex));
                // Reload freelist head in case another thread already grew the table.
                freelist = __atomic_base::<
                    FreelistHead<Entry, SIZE>,
                    CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>,
                >::load(&raw const (*space).freelist_head.base, MEMORY_ORDER_RELAXED);
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let mut maybe_freelist = Self::try_extend::<N, M>(this, space);
                    if maybe_freelist.to_bool() {
                        freelist = *optional::<FreelistHead<Entry, SIZE>>::deref_mut(&raw mut maybe_freelist);
                    } else {
                        return optional::<u32>::new_2();
                    }
                    // Extend() adds one segment to the space and so to its freelist.
                }
            }
            if Self::try_allocate_entry_from_freelist(this, space, freelist) {
                break;
            }
        }
        let allocated_entry = freelist.next();
        optional::from_v(allocated_entry)
    }

    /// Try to allocate the first entry of the freelist.
    ///
    /// This method is mostly a wrapper around an atomic compare-and-swap which
    /// replaces the current freelist head with the next entry in the freelist,
    /// thereby allocating the entry at the start of the freelist.
    pub unsafe fn try_allocate_entry_from_freelist(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<Entry, SIZE>,
        mut freelist: FreelistHead<Entry, SIZE>,
    ) -> bool
    where
        Entry: GetNextFreelistEntryIndex,
        *mut CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>:
            CxxAtomicCompareExchangeStrong<FreelistHead<Entry, SIZE>>,
    {
        // Another thread may currently be trying to allocate this same entry, so we
        // use an atomic compare-exchange to claim the entry. For that, we first need
        // to compute the new freelist head, which means we need to load the next
        // pointer from the topmost freelist entry. This entry may, however, just
        // have been claimed (and overwritten) by another thread and may therefore no
        // longer be a freelist entry. In this case, GetNextFreelistEntryIndex will
        // return an empty optional. If we see that, the CAS must fail though, and we
        // CHECK for that below. This way, we can detect invalid freelist entries
        // (e.g. if a freelist entry has been overwritten with another type of entry).
        let freelist_entry =
            SegmentedTable::<Entry, SIZE>::at_mut(this as *mut SegmentedTable<Entry, SIZE>, freelist.next());
        let maybe_next_freelist_entry =
            <Entry as GetNextFreelistEntryIndex>::get_next_freelist_entry_index(freelist_entry);
        let next_freelist_entry = optional::<u32>::value_or_u32(&raw const maybe_next_freelist_entry, &mut 0);
        let new_freelist =
            FreelistHead::<Entry, SIZE>::with_next(next_freelist_entry, freelist.length().wrapping_sub(1));
        let success = __atomic_base::<
            FreelistHead<Entry, SIZE>,
            CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>,
        >::compare_exchange_strong(
            &raw mut (*space).freelist_head.base,
            &raw mut freelist,
            new_freelist,
            MEMORY_ORDER_ACQ_REL,
        );
        // If the CAS succeeded, we must've had a valid freelist entry.
        // Note: the other direction is not implied: we can see a valid freelist
        // entry but still fail the CAS if another thread claimed the entry first but
        // hasn't overwritten it with new content yet.
        check_implies!(
            success,
            maybe_next_freelist_entry.base.base.base.base.base.has_value(),
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }

    /// Trey to allocate a new segment and add it to the given space.
    ///
    /// This should only be called when the freelist of the space is currently
    /// empty. It will then refill the freelist with all entries in the newly
    /// allocated segment. Fails if there is no space left.
    pub unsafe fn try_extend<const N: usize, const M: u32>(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<Entry, SIZE>,
    ) -> optional<FreelistHead<Entry, SIZE>>
    where
        SegmentedTable<Entry, SIZE>: InitializeFreeList<Entry, SIZE>,
        set<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >: Insert<Entry, SIZE>,
    {
        // Freelist should be empty when calling this method.
        // The caller must lock the space's mutex before extending it.
        if ExternalEntityTableSpace::<Entry, SIZE>::is_internal_read_only_space(space) {
            let next_segment_base = SegmentedTableBase::allocate_read_only_segment(&raw mut (*this).base.base);
            let next_segment = SegmentedTableSegment::<Entry, SIZE>::from(next_segment_base);
            let _cmp = cmp_lt_impl_lhs_u32_u32(next_segment.last_entry::<N>(), M);
            rt::check!(_cmp, v8_fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist = <SegmentedTable<Entry, SIZE> as InitializeFreeList<Entry, SIZE>>::initialize_free_list(
                this as *mut SegmentedTable<Entry, SIZE>,
                next_segment,
            );
            Self::extend(this, space, next_segment, freelist);
            return optional::from_v(freelist);
        }
        // Allocate the new segment.
        let mut extended = SegmentedTable::<Entry, SIZE>::try_allocate_and_initialize_segment(
            this as *mut SegmentedTable<Entry, SIZE>,
        );
        if !extended.to_bool_2() {
            return optional::new();
        }
        let pair { first: segment, second: freelist_head } = *optional_2::<
            pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>,
            OptionalMoveBaseTrue<
                pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>,
                __optional_copy_base<pair<SegmentedTableSegment<Entry, SIZE>, FreelistHead<Entry, SIZE>>>,
            >,
        >::deref_mut(&raw mut extended);
        Self::extend(this, space, segment, freelist_head);
        optional::from_v_ref(freelist_head)
    }

    /// Extends the given space with the given segment.
    pub unsafe fn extend(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<Entry, SIZE>,
        segment: SegmentedTableSegment<Entry, SIZE>,
        freelist: FreelistHead<Entry, SIZE>,
    ) where
        set<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >: Insert<Entry, SIZE>,
    {
        // Freelist should be empty when calling this method.
        // The caller must lock the space's mutex before extending it.
        <set<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        > as Insert<Entry, SIZE>>::insert(&raw mut (*space).segments, &raw const segment);
        check_implies!(
            !SegmentedTableBase::USE_CONTIGUOUS_MEMORY,
            segment.base.number() != 0,
            c"!ExternalEntityTable::kUseContiguousMemory implies segment.number() != 0"
        );
        // This must be a release store to prevent reordering of earlier stores to
        // the freelist (for example during initialization of the segment) from being
        // reordered past this store. See allocate_entry() for more details.
        __atomic_base::<FreelistHead<Entry, SIZE>, CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, SIZE>>>::store(
            &raw mut (*space).freelist_head.base,
            freelist,
            MEMORY_ORDER_RELEASE,
        );
    }

    /// Iterate over all entries in the given space.
    ///
    /// The callback function will be invoked for every entry and be passed the
    /// index of that entry as argument.
    pub unsafe fn iterate_entries_in<const N: usize>(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<Entry, SIZE>,
        callback: impl Fn(u32) + Copy,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex));
        let mut begin = set::<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >::begin_mut_2(&raw mut (*space).segments);
        let end = set::<
            SegmentedTableSegment<Entry, SIZE>,
            less<SegmentedTableSegment<Entry, SIZE>>,
            allocator<SegmentedTableSegment<Entry, SIZE>>,
            __tree<
                SegmentedTableSegment<Entry, SIZE>,
                less<SegmentedTableSegment<Entry, SIZE>>,
                allocator<SegmentedTableSegment<Entry, SIZE>>,
            >,
        >::end_mut_2(&raw mut (*space).segments);
        while ne_tree_const_iterator::<
            SegmentedTableSegment<Entry, SIZE>,
            __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
        >(begin, end)
        {
            let segment = *__tree_const_iterator::<
                SegmentedTableSegment<Entry, SIZE>,
                *mut __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
            >::deref::<SegmentedTableSegment<Entry, SIZE>>(&raw const begin);
            let mut i = segment.first_entry::<N>();
            while i <= segment.last_entry::<N>() {
                callback(i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator::<
                SegmentedTableSegment<Entry, SIZE>,
                *mut __tree_node_2<SegmentedTableSegment<Entry, SIZE>>,
            >::inc(&raw mut begin);
        }
    }
}

pub const INTERNAL_NULL_ENTRY_INDEX: u32 = 0;

impl ExternalEntityTableSpace<ExternalPointerTableEntry, 536870912> {
    /// Returns true if this space contains the entry with the given index.
    pub unsafe fn contains(this: *mut Self, index: u32) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        let segment = SegmentedTableSegment::<ExternalPointerTableEntry, 536870912>::containing::<
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::ENTRIES_PER_SEGMENT },
        >(index);
        ne_tree_const_iterator::<
            SegmentedTableSegment<ExternalPointerTableEntry, 536870912>,
            __tree_node_2<SegmentedTableSegment<ExternalPointerTableEntry, 536870912>>,
        >(
            SetSegmentedTableSegment_2::find_mut_segmented_table_segment(&raw mut (*this).segments, &raw const segment),
            SetSegmentedTableSegment_2::end_mut_2(&raw mut (*this).segments),
        )
    }
}

rt::forward!(ExternalEntityTable<ExternalPointerTableEntry, 536870912> as ZeroInternalNullEntry: zero_internal_null_entry(this: *mut Self) = Self::zero_internal_null_entry);
rt::forward!(ExternalEntityTable<TrustedPointerTableEntry, 67108864> as ZeroInternalNullEntry: zero_internal_null_entry(this: *mut Self) = Self::zero_internal_null_entry);
rt::forward!(ExternalEntityTable<JSDispatchEntry, 536870912> as ZeroInternalNullEntry: zero_internal_null_entry(this: *mut Self) = ExternalEntityTable::<JSDispatchEntry, 536870912>::zero_internal_null_entry_js_dispatch_entry);

pub trait ZeroInternalNullEntry: Sized {
    unsafe fn zero_internal_null_entry(this: *mut Self);
}

pub const ALLOCATION_TRIES: usize = 2;

impl<Entry: Copy> ExternalEntityTable<Entry, 536870912> {
    /// Attempts to allocate an entry in the given space below the specified index.
    ///
    /// If there are no free entries at a lower index, this method will fail and
    /// return zero. This method will therefore never allocate a new segment.
    /// This method is atomic and can be called from background threads.
    pub unsafe fn allocate_entry_below(
        this: *mut Self,
        space: *mut ExternalEntityTableSpace<Entry, 536870912>,
        threshold_index: u32,
    ) -> u32
    where
        Entry: GetNextFreelistEntryIndex,
        *mut CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, 536870912>>:
            CxxAtomicCompareExchangeStrong<FreelistHead<Entry, 536870912>>,
    {
        let mut freelist = FreelistHead::<Entry, 536870912>::new();
        let mut success = false;
        while !success {
            freelist = __atomic_base::<
                FreelistHead<Entry, 536870912>,
                CxxAtomicBaseImplFreelistHead<FreelistHead<Entry, 536870912>>,
            >::load(&raw const (*space).freelist_head.base, MEMORY_ORDER_ACQUIRE);
            // Check that the next free entry is below the threshold.
            if freelist.is_empty() || freelist.next() >= threshold_index {
                return 0;
            }
            success = Self::try_allocate_entry_from_freelist(this, space, freelist);
        }
        let allocated_entry = freelist.next();
        allocated_entry
    }
}

pub trait GetNextFreelistEntryIndex: Sized {
    unsafe fn get_next_freelist_entry_index(this: *const Self) -> optional<u32>;
}

pub trait InitializeFreeList<Entry, const SIZE: usize>: Sized {
    unsafe fn initialize_free_list(
        this: *mut Self,
        segment: SegmentedTableSegment<Entry, SIZE>,
    ) -> FreelistHead<Entry, SIZE>;
}

pub trait Insert<T, const N: usize>: Sized {
    unsafe fn insert(
        this: *mut Self,
        __v: *const SegmentedTableSegment<T, N>,
    ) -> pair<__tree_const_iterator<SegmentedTableSegment<T, N>, *mut __tree_node_2<SegmentedTableSegment<T, N>>>, bool>;
}
