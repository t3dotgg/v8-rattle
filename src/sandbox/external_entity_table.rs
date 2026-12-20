// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-entity-table-inl.h, src/sandbox/external-entity-table.h

use crate::include::v8_internal::KB;
use crate::lib::__atomic::atomic::{
    __Cr___atomic_base_65f19, __Cr___atomic_base_FreelistHead_0_a5c3a, __Cr___atomic_base_FreelistHead_0_a99c2,
    __Cr___atomic_base_FreelistHead_0_e805e, __Cr___atomic_base_FreelistHead_0_f9213, __Cr_atomic_d82f7,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acq_rel, memory_order_acquire, memory_order_relaxed, memory_order_release,
};
use crate::lib::__atomic::support::c11::__Cr___cxx_atomic_base_impl_a07a1;
use crate::lib::__functional::operations::__Cr_less_755af;
use crate::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_T_T_222_fef81, __Cr_reverse_iterator_WriteIterator_0a7da, __Cr_reverse_iterator_WriteIterator_1bd15,
    op_ne_reverse_iterator_WriteIterator_ref, reverse_iterator,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_b539b;
use crate::lib::__optional::optional::{
    __Cr___optional_move_base_pair_Segment_FreelistHead_1_45310,
    __Cr___optional_move_base_pair_Segment_FreelistHead_1_724e3,
    __Cr___optional_move_base_pair_Segment_FreelistHead_1_c011c,
    __Cr___optional_move_base_pair_Segment_FreelistHead_1_c5ff6, __Cr_optional_15d95, __Cr_optional_695cf,
    __Cr_optional_FreelistHead_13bc8, __Cr_optional_FreelistHead_47de7, __Cr_optional_FreelistHead_7a438,
    __Cr_optional_FreelistHead_95c3c,
};
use crate::lib::__tree::{
    __Cr___tree_16ad7, __Cr___tree_node_51565, __Cr___tree_node_Segment_void_ptr_06d8a,
    __Cr___tree_node_Segment_void_ptr_0e26b, __Cr___tree_node_Segment_void_ptr_9b7e3,
    __Cr___tree_node_Segment_void_ptr_b157e, __Cr_op_ne_T_T_76893, __tree_const_iterator,
    __tree_const_iterator_Segment_007c, __tree_const_iterator_Segment_0c68, __tree_const_iterator_Segment_0f25,
    __tree_const_iterator_Segment_12e2, __tree_node_destructor,
};
use crate::lib::__utility::pair::{
    __Cr_get_T_610_04e97, __Cr_get_T_610_8d36b, __Cr_pair_Segment_FreelistHead_6d28f,
    __Cr_pair_Segment_FreelistHead_82fbf, __Cr_pair_Segment_FreelistHead_a23c3, __Cr_pair_Segment_FreelistHead_c558a,
};
use crate::lib::__vector::vector::{__Cr_vector_Segment_33801, __Cr_vector_Segment_ad8aa};
use crate::lib::set::{__Cr_set_Segment_6c00f, __Cr_set_Segment_8024b, __Cr_set_Segment_918ac, __Cr_set_Segment_bc791, set};
use crate::src::base::iterator::Reversed_set_Segment_ref;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::copies::base::logging::CmpLTImpl_u32_u32;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::mark_compact::{
    MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934,
    MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703,
};
use crate::src::heap::read_only_promotion::ReadOnlyPromotionImpl_UpdatePointers_Lambda;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTableEntry, CppHeapPointerTable_Verify_Lambda};
use crate::src::sandbox::external_pointer_table::{ExternalPointerTableEntry, ExternalPointerTable_Verify_Lambda};
use crate::src::sandbox::js_dispatch_table::{
    JSDispatchEntry, JSDispatchTable_IterateActiveEntriesIn_Lambda, JSDispatchTable_Verify_Lambda,
};
use crate::src::sandbox::sandbox::IsTaggingMaskCompatible;
use crate::src::sandbox::segmented_table::{
    SegmentedTable, SegmentedTableBase, SegmentedTableBase_UnsealReadOnlySegmentScope,
    SegmentedTable_6649_WritableRange, SegmentedTable_FreelistHead,
    SegmentedTable_JSDispatchEntry_536870912_WritableRange, SegmentedTable_Segment,
};
use crate::src::sandbox::trusted_pointer_table::{
    TrustedPointerTableEntry, TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda,
    TrustedPointerTable_Verify_Lambda,
};
use crate::src::utils::allocation::OnCriticalMemoryPressure;

impl<Entry: Copy, const SIZE: usize> ExternalEntityTable_Space<Entry, SIZE> {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn dtor(this: *mut Self) {
        // The segments belonging to this space must have already been deallocated
        // (through TearDownSpace()), otherwise we may leak memory.
        Mutex::dtor(&raw mut (*this).mutex_);
        set::<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
            allocator<SegmentedTable_Segment<Entry, SIZE>>,
            __Cr___tree_16ad7<
                SegmentedTable_Segment<Entry, SIZE>,
                __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
                allocator<SegmentedTable_Segment<Entry, SIZE>>,
            >,
        >::__Cr_dtor_92975(&raw mut (*this).segments_);
    }

    /// Returns the current number of segments currently associated with this
    /// space.
    /// The caller must lock the mutex.
    pub unsafe fn num_segments(this: *mut Self) -> u32 {
        set::<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
            allocator<SegmentedTable_Segment<Entry, SIZE>>,
            __Cr___tree_16ad7<
                SegmentedTable_Segment<Entry, SIZE>,
                __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
                allocator<SegmentedTable_Segment<Entry, SIZE>>,
            >,
        >::__Cr_size_const_35003(&raw const (*this).segments_) as u32
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).freelist_head_ = __Cr_atomic_d82f7::<
            SegmentedTable_FreelistHead<Entry, SIZE>,
            __Cr___atomic_base_65f19<
                SegmentedTable_FreelistHead<Entry, SIZE>,
                __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<Entry, SIZE>>,
            >,
        >::new_FreelistHead(SegmentedTable_FreelistHead::<Entry, SIZE>::new());
        set::<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
            allocator<SegmentedTable_Segment<Entry, SIZE>>,
            __Cr___tree_16ad7<
                SegmentedTable_Segment<Entry, SIZE>,
                __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
                allocator<SegmentedTable_Segment<Entry, SIZE>>,
            >,
        >::ctor(&raw mut (*this).segments_);
        (*this).is_internal_read_only_space_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).allocate_black_ = false;
    }

    /// Returns the current capacity of this space.
    /// The capacity of a space is the total number of entries it can contain.
    /// The caller must lock the mutex.
    #[inline]
    pub unsafe fn capacity<const N: usize>(this: *mut Self) -> u32 { Self::num_segments(this).wrapping_mul(N as u32) }

    /// Whether this space is attached to a table's internal read-only segment.
    #[inline]
    pub unsafe fn is_internal_read_only_space(this: *const Self) -> bool { (*this).is_internal_read_only_space_ }

    #[inline]
    pub unsafe fn allocate_black(this: *mut Self) -> bool { (*this).allocate_black_ }

    #[inline]
    pub unsafe fn set_allocate_black(this: *mut Self, allocate_black: bool) {
        (*this).allocate_black_ = allocate_black;
    }
}

impl<Entry: Copy> ExternalEntityTable_Space<Entry, 536870912> {
    /// Determines the number of entries currently on the freelist.
    /// As entries can be allocated from other threads, the freelist size may
    /// have changed by the time this method returns. As such, the returned
    /// value should only be treated as an approximation.
    pub unsafe fn freelist_length(this: *const Self) -> u32 {
        let freelist = __Cr___atomic_base_65f19::<
            SegmentedTable_FreelistHead<Entry, 536870912>,
            __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<Entry, 536870912>>,
        >::__Cr_load_memory_order_const_e55e1(
            &raw const (*this).freelist_head_.base, memory_order_relaxed
        );
        freelist.length()
    }

    /// Similar to `num_segments()` but also locks the mutex.
    #[inline]
    pub unsafe fn NumSegmentsForTesting(this: *mut Self) -> u32 {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        Self::num_segments(this)
    }
}

impl ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912> {
    /// Returns true if this space contains the entry with the given index.
    pub unsafe fn Contains(this: *mut Self, index: u32) -> bool {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let segment = SegmentedTable_Segment::<ExternalPointerTableEntry, 536870912>::Containing::<
            { SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 },
        >(index);
        __Cr_op_ne_T_T_76893::<
            SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
            __Cr___tree_node_Segment_void_ptr_b157e,
        >(
            __Cr_set_Segment_6c00f::find_Segment_ref(&raw mut (*this).segments_, &raw const segment),
            __Cr_set_Segment_6c00f::__Cr_end_f4c17::<__Cr___tree_node_Segment_void_ptr_b157e>(
                &raw mut (*this).segments_,
            ),
        )
    }
}

impl<Entry: Copy, const SIZE: usize> ExternalEntityTable<Entry, SIZE> {
    /// Initializes the table by reserving the backing memory, allocating an
    /// initial segment, and populating the freelist.
    pub unsafe fn Initialize<const N: usize, const M: usize, const K: bool>(this: *mut Self) {
        rt::check!(IsTaggingMaskCompatible(N), V8_Fatal, c"IsTaggingMaskCompatible(kTagAndMarkBitMask)");
        SegmentedTableBase::Initialize(this as *mut SegmentedTableBase, SIZE, kSegmentSize * M, K);
    }

    /// Deallocates all memory associated with this table.
    pub unsafe fn TearDown(this: *mut Self) { SegmentedTableBase::TearDown(this as *mut SegmentedTableBase); }

    /// Deallocates all segments owned by the given space.
    pub unsafe fn TearDownSpace(this: *mut Self, space: *mut ExternalEntityTable_Space<Entry, SIZE>) {
        let mut begin_1 = set::<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
            allocator<SegmentedTable_Segment<Entry, SIZE>>,
            __Cr___tree_16ad7<
                SegmentedTable_Segment<Entry, SIZE>,
                __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
                allocator<SegmentedTable_Segment<Entry, SIZE>>,
            >,
        >::__Cr_begin_23251::<
            __Cr___tree_node_51565<SegmentedTable_Segment<Entry, SIZE>, SegmentedTable_Segment<Entry, SIZE>>,
        >(&raw mut (*space).segments_);
        let end_1 = set::<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
            allocator<SegmentedTable_Segment<Entry, SIZE>>,
            __Cr___tree_16ad7<
                SegmentedTable_Segment<Entry, SIZE>,
                __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
                allocator<SegmentedTable_Segment<Entry, SIZE>>,
            >,
        >::__Cr_end_f4c17::<
            __Cr___tree_node_51565<SegmentedTable_Segment<Entry, SIZE>, SegmentedTable_Segment<Entry, SIZE>>,
        >(&raw mut (*space).segments_);
        while __Cr_op_ne_T_T_76893::<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr___tree_node_51565<SegmentedTable_Segment<Entry, SIZE>, SegmentedTable_Segment<Entry, SIZE>>,
        >(begin_1, end_1)
        {
            let segment = *__tree_const_iterator::<
                SegmentedTable_Segment<Entry, SIZE>,
                *mut __Cr___tree_node_51565<SegmentedTable_Segment<Entry, SIZE>, SegmentedTable_Segment<Entry, SIZE>>,
            >::__Cr_op_deref_const_d92db(&raw const begin_1);
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base, segment.base);
            __tree_const_iterator::<
                SegmentedTable_Segment<Entry, SIZE>,
                *mut __Cr___tree_node_51565<SegmentedTable_Segment<Entry, SIZE>, SegmentedTable_Segment<Entry, SIZE>>,
            >::op_inc(&raw mut begin_1);
        }
        set::<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
            allocator<SegmentedTable_Segment<Entry, SIZE>>,
            __Cr___tree_16ad7<
                SegmentedTable_Segment<Entry, SIZE>,
                __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
                allocator<SegmentedTable_Segment<Entry, SIZE>>,
            >,
        >::__Cr_clear_28c37(&raw mut (*space).segments_);
    }

    pub unsafe fn internal_ZeroInternalNullEntry_c2ebf(this: *mut Self) {
        rt::memset_inline(
            SegmentedTable::<Entry, SIZE>::at(this as *mut SegmentedTable<Entry, SIZE>, kInternalNullEntryIndex)
                as *mut rt::c_void,
            0i32,
            size_of::<Entry>(),
        );
    }

    pub unsafe fn DetachSpaceFromReadOnlySegments(this: *mut Self, space: *mut ExternalEntityTable_Space<Entry, SIZE>) {
        // Remove the RO segment from the space's segment list without freeing it.
        // The table itself manages the RO segment's lifecycle.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        SegmentedTableBase::ResetReadOnlySegments(&raw mut (*this).base.base);
        set::<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
            allocator<SegmentedTable_Segment<Entry, SIZE>>,
            __Cr___tree_16ad7<
                SegmentedTable_Segment<Entry, SIZE>,
                __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
                allocator<SegmentedTable_Segment<Entry, SIZE>>,
            >,
        >::__Cr_clear_28c37(&raw mut (*space).segments_);
    }

    /// Extends the given space with the given segment.
    pub unsafe fn Extend(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<Entry, SIZE>,
        segment: SegmentedTable_Segment<Entry, SIZE>,
        freelist: SegmentedTable_FreelistHead<Entry, SIZE>,
    ) where
        __Cr_unique_ptr_b539b<
            __Cr___tree_node_51565<SegmentedTable_Segment<Entry, SIZE>, SegmentedTable_Segment<Entry, SIZE>>,
            __tree_node_destructor<
                allocator<
                    __Cr___tree_node_51565<SegmentedTable_Segment<Entry, SIZE>, SegmentedTable_Segment<Entry, SIZE>>,
                >,
            >,
            __Cr___tree_node_51565<SegmentedTable_Segment<Entry, SIZE>, SegmentedTable_Segment<Entry, SIZE>>,
        >: rt::Destroy,
    {
        // Freelist should be empty when calling this method.
        // The caller must lock the space's mutex before extending it.
        set::<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
            allocator<SegmentedTable_Segment<Entry, SIZE>>,
            __Cr___tree_16ad7<
                SegmentedTable_Segment<Entry, SIZE>,
                __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
                allocator<SegmentedTable_Segment<Entry, SIZE>>,
            >,
        >::insert_Segment_ref(&raw mut (*space).segments_, &raw const segment);
        rt::check!(
            SegmentedTableBase::kUseContiguousMemory || segment.base.number() != 0,
            V8_Fatal,
            c"!ExternalEntityTable::kUseContiguousMemory implies segment.number() != 0"
        );
        // This must be a release store to prevent reordering of earlier stores to
        // the freelist (for example during initialization of the segment) from being
        // reordered past this store. See AllocateEntry() for more details.
        __Cr___atomic_base_65f19::<
            SegmentedTable_FreelistHead<Entry, SIZE>,
            __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<Entry, SIZE>>,
        >::store_FreelistHead(&raw mut (*space).freelist_head_.base, freelist, memory_order_release);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTable::<Entry, SIZE>::new(), _of: std::marker::PhantomData } }
}

impl ExternalEntityTable<JSDispatchEntry, 536870912> {
    pub unsafe fn internal_ZeroInternalNullEntry_94170(this: *mut Self) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"ZeroInternalNullEntry".as_ptr()));
        rt::memset_inline(
            SegmentedTable::<JSDispatchEntry, 536870912>::at(
                this as *mut SegmentedTable<JSDispatchEntry, 536870912>,
                kInternalNullEntryIndex,
            ) as *mut rt::c_void,
            0i32,
            size_of::<JSDispatchEntry>(),
        );
    }

    /// Attaches/detaches the given space to the internal read-only segment. Note
    /// the lifetime of the underlying segment itself is managed by the table.
    pub unsafe fn internal_AttachSpaceToReadOnlySegments_Space_ptr_69aa6(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
    ) {
        rt::check!(SegmentedTableBase::kUseContiguousMemory, V8_Fatal, c"ExternalEntityTable::kUseContiguousMemory");
        (*space).is_internal_read_only_space_ = true;
        ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::set_allocate_black(space, true);
        // For the internal read-only segment, index 0 is reserved for the `null`
        // entry. This call also ensures that the first segment is initialized.
        {
            let _writable = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base));
            let null_entry = Self::internal_AllocateEntry_Space_ptr_ae5b2(this, space);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(null_entry, kInternalNullEntryIndex);
            rt::check!(_cmp, V8_Fatal, c"null_entry == kInternalNullEntryIndex");
            Self::internal_ZeroInternalNullEntry_94170(this);
        }
    }

    /// Allocates a new entry in the given space and return its index.
    ///
    /// If there are no free entries, then this will extend the space by
    /// allocating a new segment.
    /// This method is atomic and can be called from background threads.
    pub unsafe fn internal_AllocateEntry_Space_ptr_ae5b2(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
    ) -> u32 {
        for _ in 0..ExternalEntityTable_AllocateEntry_kAllocationTries {
            let mut res = Self::internal_TryAllocateEntry_Space_ptr_89db2(this, space);
            if res.__Cr_to_bool_const_b2e93() {
                return *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut res);
            }
            OnCriticalMemoryPressure();
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"ExternalEntityTable::AllocateEntry".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }

    pub unsafe fn internal_TryAllocateEntry_Space_ptr_89db2(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
    ) -> __Cr_optional_15d95<u32> {
        // We currently don't want entry allocation to trigger garbage collection as
        // this may cause seemingly harmless pointer field assignments to trigger
        // garbage collection. This is especially true for lazily-initialized
        // external pointer slots which will typically only allocate the external
        // pointer table entry when the pointer is first set to a non-null value.
        let mut freelist = SegmentedTable_FreelistHead::<JSDispatchEntry, 536870912>::new();
        loop {
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in Grow() to
            // prevent reordering of memory accesses, which could for example cause one
            // thread to read a freelist entry before it has been properly initialized.
            freelist = __Cr___atomic_base_FreelistHead_0_f9213::__Cr_load_memory_order_const_e55e1(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
                // Reload freelist head in case another thread already grew the table.
                freelist = __Cr___atomic_base_FreelistHead_0_f9213::__Cr_load_memory_order_const_e55e1(
                    &raw const (*space).freelist_head_.base,
                    memory_order_relaxed,
                );
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let mut maybe_freelist = Self::internal_TryExtend_Space_ptr_f5682(this, space);
                    if maybe_freelist.__Cr_to_bool_const_b2e93() {
                        freelist = *__Cr_optional_FreelistHead_7a438::__Cr_op_deref_67575(&raw mut maybe_freelist);
                    } else {
                        return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
                    }
                    // Extend() adds one segment to the space and so to its freelist.
                }
            }
            if Self::internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_c4b81(this, space, freelist) {
                break;
            }
        }
        let allocated_entry = freelist.next();
        __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(allocated_entry)
    }

    /// Try to allocate the first entry of the freelist.
    ///
    /// This method is mostly a wrapper around an atomic compare-and-swap which
    /// replaces the current freelist head with the next entry in the freelist,
    /// thereby allocating the entry at the start of the freelist.
    pub unsafe fn internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_c4b81(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        mut freelist: SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>,
    ) -> bool {
        // Another thread may currently be trying to allocate this same entry, so we
        // use an atomic compare-exchange to claim the entry. For that, we first need
        // to compute the new freelist head, which means we need to load the next
        // pointer from the topmost freelist entry. This entry may, however, just
        // have been claimed (and overwritten) by another thread and may therefore no
        // longer be a freelist entry. In this case, GetNextFreelistEntryIndex will
        // return an empty optional. If we see that, the CAS must fail though, and we
        // CHECK for that below. This way, we can detect invalid freelist entries
        // (e.g. if a freelist entry has been overwritten with another type of entry).
        let freelist_entry = SegmentedTable::<JSDispatchEntry, 536870912>::at(
            this as *mut SegmentedTable<JSDispatchEntry, 536870912>,
            freelist.next(),
        );
        let maybe_next_freelist_entry = JSDispatchEntry::GetNextFreelistEntryIndex(freelist_entry);
        let next_freelist_entry = __Cr_optional_15d95::<u32>::__Cr_value_or_i32_i32_ref_const_557_e55d9(
            &raw const maybe_next_freelist_entry,
            &mut 0,
        );
        let new_freelist = SegmentedTable_FreelistHead::<JSDispatchEntry, 536870912>::new_u32(
            next_freelist_entry,
            freelist.length().wrapping_sub(1),
        );
        let success = __Cr___atomic_base_FreelistHead_0_f9213::compare_exchange_strong_FreelistHead_ref(
            &raw mut (*space).freelist_head_.base,
            &raw mut freelist,
            new_freelist,
            memory_order_acq_rel,
        );
        // If the CAS succeeded, we must've had a valid freelist entry.
        // Note: the other direction is not implied: we can see a valid freelist
        // entry but still fail the CAS if another thread claimed the entry first but
        // hasn't overwritten it with new content yet.
        rt::check!(
            !success || maybe_next_freelist_entry.base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }

    /// Trey to allocate a new segment and add it to the given space.
    ///
    /// This should only be called when the freelist of the space is currently
    /// empty. It will then refill the freelist with all entries in the newly
    /// allocated segment. Fails if there is no space left.
    pub unsafe fn internal_TryExtend_Space_ptr_f5682(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
    ) -> __Cr_optional_FreelistHead_7a438 {
        // Freelist should be empty when calling this method.
        // The caller must lock the space's mutex before extending it.
        if ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::is_internal_read_only_space(space) {
            let next_segment_base = SegmentedTableBase::AllocateReadOnlySegment(&raw mut (*this).base.base);
            let next_segment = SegmentedTable_Segment::<JSDispatchEntry, 536870912>::From(next_segment_base);
            let _cmp = CmpLTImpl_u32_u32(
                next_segment
                    .last_entry::<{ SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b }>(
                    ),
                Self::internal_kEndOfReadOnlyIndex_cf505,
            );
            rt::check!(_cmp, V8_Fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist = SegmentedTable::<JSDispatchEntry, 536870912>::internal_InitializeFreeList_Segment_e8038(
                this as *mut SegmentedTable<JSDispatchEntry, 536870912>,
                next_segment,
            );
            Self::Extend(this, space, next_segment, freelist);
            return __Cr_optional_FreelistHead_7a438::__Cr_new_T_389_124fd(freelist);
        }
        // Allocate the new segment.
        let mut extended = SegmentedTable::<JSDispatchEntry, 536870912>::internal_TryAllocateAndInitializeSegment_371e3(
            this as *mut SegmentedTable<JSDispatchEntry, 536870912>,
        );
        if !extended.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_FreelistHead_7a438::__Cr_new_0c043();
        }
        let mut parts = *__Cr_optional_695cf::<
            __Cr_pair_Segment_FreelistHead_82fbf,
            __Cr___optional_move_base_pair_Segment_FreelistHead_1_45310,
        >::__Cr_op_deref_6bdcb(&raw mut extended);
        let segment = __Cr_get_T_610_8d36b::<
            SegmentedTable_Segment<JSDispatchEntry, 536870912>,
            SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>,
        >(&raw mut parts);
        let freelist_head = __Cr_get_T_610_04e97::<
            SegmentedTable_Segment<JSDispatchEntry, 536870912>,
            SegmentedTable_FreelistHead<JSDispatchEntry, 536870912>,
        >(&raw mut parts);
        Self::Extend(this, space, *segment, *freelist_head);
        __Cr_optional_FreelistHead_7a438::__Cr_new_T_389_124fd(*freelist_head)
    }

    /// Variant of the above that invokes a callback for every live entry.
    pub unsafe fn internal_GenericSweep_Lambda_Space_ptr_Lambda_297_1f8ab(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        callback: MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        __Cr___atomic_base_FreelistHead_0_f9213::store_FreelistHead(
            &raw mut (*space).freelist_head_.base,
            Self::internal_kEntryAllocationIsForbiddenMarker_8de5c,
            memory_order_relaxed,
        );
        // Here we can iterate over the segments collection without taking a lock
        // because no other thread can currently allocate entries in this space.
        let mut current_freelist_head: u32 = 0;
        let mut current_freelist_length: u32 = 0;
        let mut segments_to_deallocate = __Cr_vector_Segment_ad8aa::new();
        let _segments_to_deallocate = rt::guard(&raw mut segments_to_deallocate);
        let range_1 = Reversed_set_Segment_ref::<JSDispatchEntry, 536870912>(&raw mut (*space).segments_);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_fef81::<JSDispatchEntry, 536870912>(begin_1, end_1) {
            {
                let segment = *begin_1.__Cr_op_deref_const_72505();
                // Remember the state of the freelist before this segment in case this
                // segment turns out to be completely empty and we deallocate it.
                let previous_freelist_head = current_freelist_head;
                let previous_freelist_length = current_freelist_length;
                // Process every entry in this segment, again going top to bottom.
                let mut write_range = rt::room!(SegmentedTable_JSDispatchEntry_536870912_WritableRange);
                SegmentedTable::<JSDispatchEntry, 536870912>::internal_GetWritableRange_Segment_0ac6b(
                    &raw mut write_range,
                    this as *mut SegmentedTable<JSDispatchEntry, 536870912>,
                    segment,
                );
                let _write_range = rt::guard(&raw mut write_range);
                let mut it = SegmentedTable_JSDispatchEntry_536870912_WritableRange::rbegin::<
                    { SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b },
                >(&raw const write_range);
                while op_ne_reverse_iterator_WriteIterator_ref::<JSDispatchEntry, 536870912>(
                    it.base,
                    SegmentedTable_JSDispatchEntry_536870912_WritableRange::rend::<
                        { SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b },
                    >(&raw const write_range)
                    .base,
                ) {
                    if !JSDispatchEntry::IsMarked(it.base.__Cr_op_arrow_const_a55fd()) {
                        JSDispatchEntry::MakeFreelistEntry(it.base.__Cr_op_arrow_const_a55fd(), current_freelist_head);
                        current_freelist_head = it.index();
                        current_freelist_length = current_freelist_length.wrapping_add(1);
                    } else {
                        MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934::call(
                            &raw const callback,
                            it.base.__Cr_op_deref_const_e2245(),
                        );
                        JSDispatchEntry::Unmark(it.base.__Cr_op_arrow_const_a55fd());
                    }
                    __Cr_reverse_iterator_WriteIterator_0a7da::__Cr_op_inc_17453(&raw mut it.base);
                }
                // If a segment is completely empty, free it.
                let free_entries = current_freelist_length.wrapping_sub(previous_freelist_length);
                let segment_is_empty = free_entries as usize == Self::internal_kEntriesPerSegment_e7b05;
                if segment_is_empty && segment.base.number() as usize >= Self::internal_kNumReadOnlySegments_31d83 {
                    __Cr_vector_Segment_ad8aa::__Cr_push_back_T_7444b(&raw mut segments_to_deallocate, segment);
                    // Restore the state of the freelist before this segment.
                    current_freelist_head = previous_freelist_head;
                    current_freelist_length = previous_freelist_length;
                }
            }
            reverse_iterator::<__tree_const_iterator_Segment_0f25>::__Cr_op_inc_1565f(&raw mut begin_1);
        }
        // We cannot remove the segments while iterating over the segments set, so
        // defer that until now.
        for segment in rt::values(
            __Cr_vector_Segment_ad8aa::begin(&raw mut segments_to_deallocate).__i_,
            __Cr_vector_Segment_ad8aa::end(&raw mut segments_to_deallocate).__i_,
        ) {
            // Segment zero is reserved.
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base, segment.base);
            __Cr_set_Segment_8024b::erase_Segment_ref(&raw mut (*space).segments_, &raw const segment);
        }
        let new_freelist = SegmentedTable_FreelistHead::<JSDispatchEntry, 536870912>::new_u32(
            current_freelist_head,
            current_freelist_length,
        );
        __Cr___atomic_base_FreelistHead_0_f9213::store_FreelistHead(
            &raw mut (*space).freelist_head_.base,
            new_freelist,
            memory_order_release,
        );
        let num_live_entries = ExternalEntityTable_Space::<JSDispatchEntry, 536870912>::capacity::<
            { Self::internal_kEntriesPerSegment_e7b05 },
        >(space)
        .wrapping_sub(current_freelist_length);
        num_live_entries
    }

    /// Iterate over all entries in the given space.
    ///
    /// The callback function will be invoked for every entry and be passed the
    /// index of that entry as argument.
    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_dd64b(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        callback: JSDispatchTable_IterateActiveEntriesIn_Lambda<
            MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703,
        >,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        let mut begin_1 = __Cr_set_Segment_8024b::__Cr_begin_23251::<__Cr___tree_node_Segment_void_ptr_9b7e3>(
            &raw mut (*space).segments_,
        );
        let end_1 = __Cr_set_Segment_8024b::__Cr_end_f4c17::<__Cr___tree_node_Segment_void_ptr_9b7e3>(
            &raw mut (*space).segments_,
        );
        while __Cr_op_ne_T_T_76893::<
            SegmentedTable_Segment<JSDispatchEntry, 536870912>,
            __Cr___tree_node_Segment_void_ptr_9b7e3,
        >(begin_1, end_1)
        {
            let segment = *__tree_const_iterator_Segment_0f25::__Cr_op_deref_const_d92db(&raw const begin_1);
            let mut i = segment
                .first_entry::<{ SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b }>();
            while i
                <= segment
                    .last_entry::<{ SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b }>()
            {
                JSDispatchTable_IterateActiveEntriesIn_Lambda::<
                    MarkCompactCollector_UpdatePointersInPointerTables_Lambda_5703,
                >::internal_call_u32_const_ebdce(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_0f25::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_eed16(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        callback: JSDispatchTable_IterateActiveEntriesIn_Lambda<ReadOnlyPromotionImpl_UpdatePointers_Lambda>,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        let mut begin_1 = __Cr_set_Segment_8024b::__Cr_begin_23251::<__Cr___tree_node_Segment_void_ptr_9b7e3>(
            &raw mut (*space).segments_,
        );
        let end_1 = __Cr_set_Segment_8024b::__Cr_end_f4c17::<__Cr___tree_node_Segment_void_ptr_9b7e3>(
            &raw mut (*space).segments_,
        );
        while __Cr_op_ne_T_T_76893::<
            SegmentedTable_Segment<JSDispatchEntry, 536870912>,
            __Cr___tree_node_Segment_void_ptr_9b7e3,
        >(begin_1, end_1)
        {
            let segment = *__tree_const_iterator_Segment_0f25::__Cr_op_deref_const_d92db(&raw const begin_1);
            let mut i = segment
                .first_entry::<{ SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b }>();
            while i
                <= segment
                    .last_entry::<{ SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b }>()
            {
                JSDispatchTable_IterateActiveEntriesIn_Lambda::<ReadOnlyPromotionImpl_UpdatePointers_Lambda>::internal_call_u32_const_16c61(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_0f25::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_d6375(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<JSDispatchEntry, 536870912>,
        callback: JSDispatchTable_Verify_Lambda,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        let mut begin_1 = __Cr_set_Segment_8024b::__Cr_begin_23251::<__Cr___tree_node_Segment_void_ptr_9b7e3>(
            &raw mut (*space).segments_,
        );
        let end_1 = __Cr_set_Segment_8024b::__Cr_end_f4c17::<__Cr___tree_node_Segment_void_ptr_9b7e3>(
            &raw mut (*space).segments_,
        );
        while __Cr_op_ne_T_T_76893::<
            SegmentedTable_Segment<JSDispatchEntry, 536870912>,
            __Cr___tree_node_Segment_void_ptr_9b7e3,
        >(begin_1, end_1)
        {
            let segment = *__tree_const_iterator_Segment_0f25::__Cr_op_deref_const_d92db(&raw const begin_1);
            let mut i = segment
                .first_entry::<{ SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b }>();
            while i
                <= segment
                    .last_entry::<{ SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b }>()
            {
                JSDispatchTable_Verify_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_0f25::op_inc(&raw mut begin_1);
        }
    }

    pub const internal_kEntriesPerSegment_e7b05: usize =
        SegmentedTable::<JSDispatchEntry, 536870912>::internal_kEntriesPerSegment_beb3b;

    pub const internal_kNumReadOnlySegments_31d83: usize = (64 * KB) as usize / kSegmentSize;

    /// Marker value for the freelist_head_ member to indicate that entry
    /// allocation is currently forbidden, for example because the table is being
    /// swept as part of a mark+sweep garbage collection. This value should never
    /// occur as freelist_head_ value during normal operations and should be easy
    /// to recognize.
    pub const internal_kEntryAllocationIsForbiddenMarker_8de5c: SegmentedTable_FreelistHead<
        JSDispatchEntry,
        536870912,
    > = SegmentedTable_FreelistHead::<JSDispatchEntry, 536870912> {
        next_: u32::MAX,
        length_: u32::MAX,
        _of: std::marker::PhantomData,
    };

    pub const internal_kTagAndMarkBitMask_a3f3e: usize = JSDispatchEntry::kTagAndMarkBitMask;

    pub const internal_kEndOfReadOnlyIndex_cf505: u32 =
        (Self::internal_kEntriesPerSegment_e7b05 * Self::internal_kNumReadOnlySegments_31d83) as u32;
}

impl ExternalEntityTable<ExternalPointerTableEntry, 536870912> {
    pub unsafe fn internal_AttachSpaceToReadOnlySegments_Space_ptr_2038f(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
    ) {
        rt::check!(SegmentedTableBase::kUseContiguousMemory, V8_Fatal, c"ExternalEntityTable::kUseContiguousMemory");
        (*space).is_internal_read_only_space_ = true;
        ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::set_allocate_black(space, true);
        // For the internal read-only segment, index 0 is reserved for the `null`
        // entry. This call also ensures that the first segment is initialized.
        {
            let _writable = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base));
            let null_entry = Self::internal_AllocateEntry_Space_ptr_634c0(this, space);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(null_entry, kInternalNullEntryIndex);
            rt::check!(_cmp, V8_Fatal, c"null_entry == kInternalNullEntryIndex");
            Self::internal_ZeroInternalNullEntry_c2ebf(this);
        }
    }

    pub unsafe fn internal_AllocateEntry_Space_ptr_634c0(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
    ) -> u32 {
        for _ in 0..ExternalEntityTable_AllocateEntry_kAllocationTries {
            let mut res = Self::internal_TryAllocateEntry_Space_ptr_b1b9d(this, space);
            if res.__Cr_to_bool_const_b2e93() {
                return *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut res);
            }
            OnCriticalMemoryPressure();
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"ExternalEntityTable::AllocateEntry".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }

    pub unsafe fn internal_TryAllocateEntry_Space_ptr_b1b9d(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
    ) -> __Cr_optional_15d95<u32> {
        // We currently don't want entry allocation to trigger garbage collection as
        // this may cause seemingly harmless pointer field assignments to trigger
        // garbage collection. This is especially true for lazily-initialized
        // external pointer slots which will typically only allocate the external
        // pointer table entry when the pointer is first set to a non-null value.
        let mut freelist = SegmentedTable_FreelistHead::<ExternalPointerTableEntry, 536870912>::new();
        loop {
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in Grow() to
            // prevent reordering of memory accesses, which could for example cause one
            // thread to read a freelist entry before it has been properly initialized.
            freelist = __Cr___atomic_base_FreelistHead_0_a5c3a::__Cr_load_memory_order_const_e55e1(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
                // Reload freelist head in case another thread already grew the table.
                freelist = __Cr___atomic_base_FreelistHead_0_a5c3a::__Cr_load_memory_order_const_e55e1(
                    &raw const (*space).freelist_head_.base,
                    memory_order_relaxed,
                );
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let mut maybe_freelist = Self::internal_TryExtend_Space_ptr_92263(this, space);
                    if maybe_freelist.__Cr_to_bool_const_b2e93() {
                        freelist = *__Cr_optional_FreelistHead_47de7::__Cr_op_deref_67575(&raw mut maybe_freelist);
                    } else {
                        return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
                    }
                    // Extend() adds one segment to the space and so to its freelist.
                }
            }
            if Self::internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_c6059(this, space, freelist) {
                break;
            }
        }
        let allocated_entry = freelist.next();
        __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(allocated_entry)
    }

    /// Attempts to allocate an entry in the given space below the specified index.
    ///
    /// If there are no free entries at a lower index, this method will fail and
    /// return zero. This method will therefore never allocate a new segment.
    /// This method is atomic and can be called from background threads.
    pub unsafe fn internal_AllocateEntryBelow_Space_ptr_u32_b77f4(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
        threshold_index: u32,
    ) -> u32 {
        let mut freelist = SegmentedTable_FreelistHead::<ExternalPointerTableEntry, 536870912>::new();
        let mut success = false;
        while !success {
            freelist = __Cr___atomic_base_FreelistHead_0_a5c3a::__Cr_load_memory_order_const_e55e1(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            // Check that the next free entry is below the threshold.
            if freelist.is_empty() || freelist.next() >= threshold_index {
                return 0;
            }
            success = Self::internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_c6059(this, space, freelist);
        }
        let allocated_entry = freelist.next();
        allocated_entry
    }

    pub unsafe fn internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_c6059(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
        mut freelist: SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
    ) -> bool {
        // Another thread may currently be trying to allocate this same entry, so we
        // use an atomic compare-exchange to claim the entry. For that, we first need
        // to compute the new freelist head, which means we need to load the next
        // pointer from the topmost freelist entry. This entry may, however, just
        // have been claimed (and overwritten) by another thread and may therefore no
        // longer be a freelist entry. In this case, GetNextFreelistEntryIndex will
        // return an empty optional. If we see that, the CAS must fail though, and we
        // CHECK for that below. This way, we can detect invalid freelist entries
        // (e.g. if a freelist entry has been overwritten with another type of entry).
        let freelist_entry = SegmentedTable::<ExternalPointerTableEntry, 536870912>::at(
            this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
            freelist.next(),
        );
        let maybe_next_freelist_entry = ExternalPointerTableEntry::GetNextFreelistEntryIndex(freelist_entry);
        let next_freelist_entry = __Cr_optional_15d95::<u32>::__Cr_value_or_i32_i32_ref_const_557_e55d9(
            &raw const maybe_next_freelist_entry,
            &mut 0,
        );
        let new_freelist = SegmentedTable_FreelistHead::<ExternalPointerTableEntry, 536870912>::new_u32(
            next_freelist_entry,
            freelist.length().wrapping_sub(1),
        );
        let success = __Cr___atomic_base_FreelistHead_0_a5c3a::compare_exchange_strong_FreelistHead_ref(
            &raw mut (*space).freelist_head_.base,
            &raw mut freelist,
            new_freelist,
            memory_order_acq_rel,
        );
        // If the CAS succeeded, we must've had a valid freelist entry.
        // Note: the other direction is not implied: we can see a valid freelist
        // entry but still fail the CAS if another thread claimed the entry first but
        // hasn't overwritten it with new content yet.
        rt::check!(
            !success || maybe_next_freelist_entry.base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }

    pub unsafe fn internal_TryExtend_Space_ptr_92263(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
    ) -> __Cr_optional_FreelistHead_47de7 {
        // Freelist should be empty when calling this method.
        // The caller must lock the space's mutex before extending it.
        if ExternalEntityTable_Space::<ExternalPointerTableEntry, 536870912>::is_internal_read_only_space(space) {
            let next_segment_base = SegmentedTableBase::AllocateReadOnlySegment(&raw mut (*this).base.base);
            let next_segment = SegmentedTable_Segment::<ExternalPointerTableEntry, 536870912>::From(next_segment_base);
            let _cmp = CmpLTImpl_u32_u32(next_segment.last_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 }>(), Self::internal_kEndOfReadOnlyIndex_12ece);
            rt::check!(_cmp, V8_Fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist =
                SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_InitializeFreeList_Segment_1b5c5(
                    this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
                    next_segment,
                );
            Self::Extend(this, space, next_segment, freelist);
            return __Cr_optional_FreelistHead_47de7::__Cr_new_T_389_124fd(freelist);
        }
        // Allocate the new segment.
        let mut extended =
            SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_TryAllocateAndInitializeSegment_d3d8c(
                this as *mut SegmentedTable<ExternalPointerTableEntry, 536870912>,
            );
        if !extended.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_FreelistHead_47de7::__Cr_new_0c043();
        }
        let mut parts = *__Cr_optional_695cf::<
            __Cr_pair_Segment_FreelistHead_a23c3,
            __Cr___optional_move_base_pair_Segment_FreelistHead_1_c5ff6,
        >::__Cr_op_deref_6bdcb(&raw mut extended);
        let segment = __Cr_get_T_610_8d36b::<
            SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
            SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
        >(&raw mut parts);
        let freelist_head = __Cr_get_T_610_04e97::<
            SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
            SegmentedTable_FreelistHead<ExternalPointerTableEntry, 536870912>,
        >(&raw mut parts);
        Self::Extend(this, space, *segment, *freelist_head);
        __Cr_optional_FreelistHead_47de7::__Cr_new_T_389_124fd(*freelist_head)
    }

    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_3ff99(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<ExternalPointerTableEntry, 536870912>,
        callback: ExternalPointerTable_Verify_Lambda,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        let mut begin_1 = __Cr_set_Segment_6c00f::__Cr_begin_23251::<__Cr___tree_node_Segment_void_ptr_b157e>(
            &raw mut (*space).segments_,
        );
        let end_1 = __Cr_set_Segment_6c00f::__Cr_end_f4c17::<__Cr___tree_node_Segment_void_ptr_b157e>(
            &raw mut (*space).segments_,
        );
        while __Cr_op_ne_T_T_76893::<
            SegmentedTable_Segment<ExternalPointerTableEntry, 536870912>,
            __Cr___tree_node_Segment_void_ptr_b157e,
        >(begin_1, end_1)
        {
            let segment = *__tree_const_iterator_Segment_007c::__Cr_op_deref_const_d92db(&raw const begin_1);
            let mut i = segment.first_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 }>();
            while i <= segment.last_entry::<{ SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567 }>() {
                ExternalPointerTable_Verify_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_007c::op_inc(&raw mut begin_1);
        }
    }

    pub const internal_kEntriesPerSegment_3e019: usize =
        SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntriesPerSegment_23567;

    pub const internal_kEntrySize_12022: usize =
        SegmentedTable::<ExternalPointerTableEntry, 536870912>::internal_kEntrySize_f5a9e as usize;

    pub const internal_kNumReadOnlySegments_374f6: usize = (64 * KB) as usize / kSegmentSize;

    pub const internal_kEntryAllocationIsForbiddenMarker_b3aba: SegmentedTable_FreelistHead<
        ExternalPointerTableEntry,
        536870912,
    > = SegmentedTable_FreelistHead::<ExternalPointerTableEntry, 536870912> {
        next_: u32::MAX,
        length_: u32::MAX,
        _of: std::marker::PhantomData,
    };

    pub const internal_kTagAndMarkBitMask_fd103: usize = ExternalPointerTableEntry::kTagAndMarkBitMask;

    pub const internal_kEndOfReadOnlyIndex_12ece: u32 =
        (Self::internal_kEntriesPerSegment_3e019 * Self::internal_kNumReadOnlySegments_374f6) as u32;
}

impl ExternalEntityTable<TrustedPointerTableEntry, 67108864> {
    pub unsafe fn internal_AttachSpaceToReadOnlySegments_Space_ptr_cf7d6(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
    ) {
        rt::check!(SegmentedTableBase::kUseContiguousMemory, V8_Fatal, c"ExternalEntityTable::kUseContiguousMemory");
        (*space).is_internal_read_only_space_ = true;
        ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::set_allocate_black(space, true);
        // For the internal read-only segment, index 0 is reserved for the `null`
        // entry. This call also ensures that the first segment is initialized.
        {
            let _writable = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base));
            let null_entry = Self::internal_AllocateEntry_Space_ptr_e6ae3(this, space);
            let _cmp = base_CmpEQImpl_T_T_424_88ed3(null_entry, kInternalNullEntryIndex);
            rt::check!(_cmp, V8_Fatal, c"null_entry == kInternalNullEntryIndex");
            Self::internal_ZeroInternalNullEntry_c2ebf(this);
        }
    }

    pub unsafe fn internal_AllocateEntry_Space_ptr_e6ae3(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
    ) -> u32 {
        for _ in 0..ExternalEntityTable_AllocateEntry_kAllocationTries {
            let mut res = Self::internal_TryAllocateEntry_Space_ptr_d59d0(this, space);
            if res.__Cr_to_bool_const_b2e93() {
                return *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut res);
            }
            OnCriticalMemoryPressure();
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"ExternalEntityTable::AllocateEntry".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }

    pub unsafe fn internal_TryAllocateEntry_Space_ptr_d59d0(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
    ) -> __Cr_optional_15d95<u32> {
        // We currently don't want entry allocation to trigger garbage collection as
        // this may cause seemingly harmless pointer field assignments to trigger
        // garbage collection. This is especially true for lazily-initialized
        // external pointer slots which will typically only allocate the external
        // pointer table entry when the pointer is first set to a non-null value.
        let mut freelist = SegmentedTable_FreelistHead::<TrustedPointerTableEntry, 67108864>::new();
        loop {
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in Grow() to
            // prevent reordering of memory accesses, which could for example cause one
            // thread to read a freelist entry before it has been properly initialized.
            freelist = __Cr___atomic_base_FreelistHead_0_e805e::__Cr_load_memory_order_const_e55e1(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
                // Reload freelist head in case another thread already grew the table.
                freelist = __Cr___atomic_base_FreelistHead_0_e805e::__Cr_load_memory_order_const_e55e1(
                    &raw const (*space).freelist_head_.base,
                    memory_order_relaxed,
                );
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let mut maybe_freelist = Self::internal_TryExtend_Space_ptr_da073(this, space);
                    if maybe_freelist.__Cr_to_bool_const_b2e93() {
                        freelist = *__Cr_optional_FreelistHead_13bc8::__Cr_op_deref_67575(&raw mut maybe_freelist);
                    } else {
                        return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
                    }
                    // Extend() adds one segment to the space and so to its freelist.
                }
            }
            if Self::internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_7c79b(this, space, freelist) {
                break;
            }
        }
        let allocated_entry = freelist.next();
        __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(allocated_entry)
    }

    pub unsafe fn internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_7c79b(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
        mut freelist: SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
    ) -> bool {
        // Another thread may currently be trying to allocate this same entry, so we
        // use an atomic compare-exchange to claim the entry. For that, we first need
        // to compute the new freelist head, which means we need to load the next
        // pointer from the topmost freelist entry. This entry may, however, just
        // have been claimed (and overwritten) by another thread and may therefore no
        // longer be a freelist entry. In this case, GetNextFreelistEntryIndex will
        // return an empty optional. If we see that, the CAS must fail though, and we
        // CHECK for that below. This way, we can detect invalid freelist entries
        // (e.g. if a freelist entry has been overwritten with another type of entry).
        let freelist_entry = SegmentedTable::<TrustedPointerTableEntry, 67108864>::at(
            this as *mut SegmentedTable<TrustedPointerTableEntry, 67108864>,
            freelist.next(),
        );
        let maybe_next_freelist_entry = TrustedPointerTableEntry::GetNextFreelistEntryIndex(freelist_entry);
        let next_freelist_entry = __Cr_optional_15d95::<u32>::__Cr_value_or_i32_i32_ref_const_557_e55d9(
            &raw const maybe_next_freelist_entry,
            &mut 0,
        );
        let new_freelist = SegmentedTable_FreelistHead::<TrustedPointerTableEntry, 67108864>::new_u32(
            next_freelist_entry,
            freelist.length().wrapping_sub(1),
        );
        let success = __Cr___atomic_base_FreelistHead_0_e805e::compare_exchange_strong_FreelistHead_ref(
            &raw mut (*space).freelist_head_.base,
            &raw mut freelist,
            new_freelist,
            memory_order_acq_rel,
        );
        // If the CAS succeeded, we must've had a valid freelist entry.
        // Note: the other direction is not implied: we can see a valid freelist
        // entry but still fail the CAS if another thread claimed the entry first but
        // hasn't overwritten it with new content yet.
        rt::check!(
            !success || maybe_next_freelist_entry.base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }

    pub unsafe fn internal_TryExtend_Space_ptr_da073(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
    ) -> __Cr_optional_FreelistHead_13bc8 {
        // Freelist should be empty when calling this method.
        // The caller must lock the space's mutex before extending it.
        if ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::is_internal_read_only_space(space) {
            let next_segment_base = SegmentedTableBase::AllocateReadOnlySegment(&raw mut (*this).base.base);
            let next_segment = SegmentedTable_Segment::<TrustedPointerTableEntry, 67108864>::From(next_segment_base);
            let _cmp = CmpLTImpl_u32_u32(next_segment.last_entry::<{ SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_kEntriesPerSegment_9e1fe }>(), Self::internal_kEndOfReadOnlyIndex_4eac6);
            rt::check!(_cmp, V8_Fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist =
                SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_InitializeFreeList_Segment_c577f(
                    this as *mut SegmentedTable<TrustedPointerTableEntry, 67108864>,
                    next_segment,
                );
            Self::Extend(this, space, next_segment, freelist);
            return __Cr_optional_FreelistHead_13bc8::__Cr_new_T_389_124fd(freelist);
        }
        // Allocate the new segment.
        let mut extended =
            SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_TryAllocateAndInitializeSegment_bfea3(
                this as *mut SegmentedTable<TrustedPointerTableEntry, 67108864>,
            );
        if !extended.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_FreelistHead_13bc8::__Cr_new_0c043();
        }
        let mut parts = *__Cr_optional_695cf::<
            __Cr_pair_Segment_FreelistHead_c558a,
            __Cr___optional_move_base_pair_Segment_FreelistHead_1_724e3,
        >::__Cr_op_deref_6bdcb(&raw mut extended);
        let segment = __Cr_get_T_610_8d36b::<
            SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
            SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
        >(&raw mut parts);
        let freelist_head = __Cr_get_T_610_04e97::<
            SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
            SegmentedTable_FreelistHead<TrustedPointerTableEntry, 67108864>,
        >(&raw mut parts);
        Self::Extend(this, space, *segment, *freelist_head);
        __Cr_optional_FreelistHead_13bc8::__Cr_new_T_389_124fd(*freelist_head)
    }

    /// Sweeps the given space.
    ///
    /// This will free all unmarked entries to the freelist and unmark all live
    /// entries. The table is swept top-to-bottom so that the freelist ends up
    /// sorted. During sweeping, new entries must not be allocated.
    ///
    /// This is a generic implementation of table sweeping and requires that the
    /// Entry type implements the following additional methods:
    /// - bool IsMarked()
    /// - void Unmark()
    ///
    /// Returns the number of live entries after sweeping.
    pub unsafe fn GenericSweep(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
    ) -> u32 {
        Self::internal_GenericSweep_Lambda_Space_ptr_Lambda_297_a8c34(
            this,
            space,
            ExternalEntityTable_cae5_GenericSweep_Lambda { _empty: 0 },
        )
    }

    pub unsafe fn internal_GenericSweep_Lambda_Space_ptr_Lambda_297_a8c34(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
        callback: ExternalEntityTable_cae5_GenericSweep_Lambda,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        __Cr___atomic_base_FreelistHead_0_e805e::store_FreelistHead(
            &raw mut (*space).freelist_head_.base,
            Self::internal_kEntryAllocationIsForbiddenMarker_b407e,
            memory_order_relaxed,
        );
        // Here we can iterate over the segments collection without taking a lock
        // because no other thread can currently allocate entries in this space.
        let mut current_freelist_head: u32 = 0;
        let mut current_freelist_length: u32 = 0;
        let mut segments_to_deallocate = __Cr_vector_Segment_33801::new();
        let _segments_to_deallocate = rt::guard(&raw mut segments_to_deallocate);
        let range_1 = Reversed_set_Segment_ref::<TrustedPointerTableEntry, 67108864>(&raw mut (*space).segments_);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_fef81::<TrustedPointerTableEntry, 67108864>(begin_1, end_1) {
            {
                let segment = *begin_1.__Cr_op_deref_const_72505();
                // Remember the state of the freelist before this segment in case this
                // segment turns out to be completely empty and we deallocate it.
                let previous_freelist_head = current_freelist_head;
                let previous_freelist_length = current_freelist_length;
                // Process every entry in this segment, again going top to bottom.
                let mut write_range = rt::room!(SegmentedTable_6649_WritableRange);
                SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_GetWritableRange_Segment_86985(
                    &raw mut write_range,
                    this as *mut SegmentedTable<TrustedPointerTableEntry, 67108864>,
                    segment,
                );
                let mut it = SegmentedTable_6649_WritableRange::rbegin::<
                    { SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_kEntriesPerSegment_9e1fe },
                >(&raw const write_range);
                while op_ne_reverse_iterator_WriteIterator_ref::<TrustedPointerTableEntry, 67108864>(
                    it.base,
                    SegmentedTable_6649_WritableRange::rend::<
                        { SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_kEntriesPerSegment_9e1fe },
                    >(&raw const write_range)
                    .base,
                ) {
                    if !TrustedPointerTableEntry::IsMarked(it.base.__Cr_op_arrow_const_a55fd()) {
                        TrustedPointerTableEntry::MakeFreelistEntry(
                            it.base.__Cr_op_arrow_const_a55fd(),
                            current_freelist_head,
                        );
                        current_freelist_head = it.index();
                        current_freelist_length = current_freelist_length.wrapping_add(1);
                    } else {
                        TrustedPointerTableEntry::Unmark(it.base.__Cr_op_arrow_const_a55fd());
                    }
                    __Cr_reverse_iterator_WriteIterator_1bd15::__Cr_op_inc_17453(&raw mut it.base);
                }
                // If a segment is completely empty, free it.
                let free_entries = current_freelist_length.wrapping_sub(previous_freelist_length);
                let segment_is_empty = free_entries as usize == Self::internal_kEntriesPerSegment_58e89;
                if segment_is_empty && segment.base.number() as usize >= Self::internal_kNumReadOnlySegments_7f138 {
                    __Cr_vector_Segment_33801::__Cr_push_back_T_7444b(&raw mut segments_to_deallocate, segment);
                    // Restore the state of the freelist before this segment.
                    current_freelist_head = previous_freelist_head;
                    current_freelist_length = previous_freelist_length;
                }
            }
            reverse_iterator::<__tree_const_iterator_Segment_12e2>::__Cr_op_inc_1565f(&raw mut begin_1);
        }
        // We cannot remove the segments while iterating over the segments set, so
        // defer that until now.
        for segment in rt::values(
            __Cr_vector_Segment_33801::begin(&raw mut segments_to_deallocate).__i_,
            __Cr_vector_Segment_33801::end(&raw mut segments_to_deallocate).__i_,
        ) {
            // Segment zero is reserved.
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base, segment.base);
            __Cr_set_Segment_918ac::erase_Segment_ref(&raw mut (*space).segments_, &raw const segment);
        }
        let new_freelist = SegmentedTable_FreelistHead::<TrustedPointerTableEntry, 67108864>::new_u32(
            current_freelist_head,
            current_freelist_length,
        );
        __Cr___atomic_base_FreelistHead_0_e805e::store_FreelistHead(
            &raw mut (*space).freelist_head_.base,
            new_freelist,
            memory_order_release,
        );
        let num_live_entries = ExternalEntityTable_Space::<TrustedPointerTableEntry, 67108864>::capacity::<
            { Self::internal_kEntriesPerSegment_58e89 },
        >(space)
        .wrapping_sub(current_freelist_length);
        num_live_entries
    }

    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_0d8e8(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
        callback: TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        let mut begin_1 = __Cr_set_Segment_918ac::__Cr_begin_23251::<__Cr___tree_node_Segment_void_ptr_0e26b>(
            &raw mut (*space).segments_,
        );
        let end_1 = __Cr_set_Segment_918ac::__Cr_end_f4c17::<__Cr___tree_node_Segment_void_ptr_0e26b>(
            &raw mut (*space).segments_,
        );
        while __Cr_op_ne_T_T_76893::<
            SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
            __Cr___tree_node_Segment_void_ptr_0e26b,
        >(begin_1, end_1)
        {
            let segment = *__tree_const_iterator_Segment_12e2::__Cr_op_deref_const_d92db(&raw const begin_1);
            let mut i = segment.first_entry::<{ SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_kEntriesPerSegment_9e1fe }>();
            while i <= segment.last_entry::<{ SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_kEntriesPerSegment_9e1fe }>() {
                TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_12e2::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_1e2cd(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<TrustedPointerTableEntry, 67108864>,
        callback: TrustedPointerTable_Verify_Lambda,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        let mut begin_1 = __Cr_set_Segment_918ac::__Cr_begin_23251::<__Cr___tree_node_Segment_void_ptr_0e26b>(
            &raw mut (*space).segments_,
        );
        let end_1 = __Cr_set_Segment_918ac::__Cr_end_f4c17::<__Cr___tree_node_Segment_void_ptr_0e26b>(
            &raw mut (*space).segments_,
        );
        while __Cr_op_ne_T_T_76893::<
            SegmentedTable_Segment<TrustedPointerTableEntry, 67108864>,
            __Cr___tree_node_Segment_void_ptr_0e26b,
        >(begin_1, end_1)
        {
            let segment = *__tree_const_iterator_Segment_12e2::__Cr_op_deref_const_d92db(&raw const begin_1);
            let mut i = segment.first_entry::<{ SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_kEntriesPerSegment_9e1fe }>();
            while i <= segment.last_entry::<{ SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_kEntriesPerSegment_9e1fe }>() {
                TrustedPointerTable_Verify_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_12e2::op_inc(&raw mut begin_1);
        }
    }

    pub const internal_kEntriesPerSegment_58e89: usize =
        SegmentedTable::<TrustedPointerTableEntry, 67108864>::internal_kEntriesPerSegment_9e1fe;

    pub const internal_kNumReadOnlySegments_7f138: usize = (64 * KB) as usize / kSegmentSize;

    pub const internal_kEntryAllocationIsForbiddenMarker_b407e: SegmentedTable_FreelistHead<
        TrustedPointerTableEntry,
        67108864,
    > = SegmentedTable_FreelistHead::<TrustedPointerTableEntry, 67108864> {
        next_: u32::MAX,
        length_: u32::MAX,
        _of: std::marker::PhantomData,
    };

    pub const internal_kTagAndMarkBitMask_912d6: usize = TrustedPointerTableEntry::kTagAndMarkBitMask;

    pub const internal_kEndOfReadOnlyIndex_4eac6: u32 =
        (Self::internal_kEntriesPerSegment_58e89 * Self::internal_kNumReadOnlySegments_7f138) as u32;
}

impl ExternalEntityTable<CppHeapPointerTableEntry, 536870912> {
    pub unsafe fn internal_AllocateEntry_Space_ptr_17a84(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
    ) -> u32 {
        for _ in 0..ExternalEntityTable_AllocateEntry_kAllocationTries {
            let mut res = Self::internal_TryAllocateEntry_Space_ptr_e6972(this, space);
            if res.__Cr_to_bool_const_b2e93() {
                return *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut res);
            }
            OnCriticalMemoryPressure();
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"ExternalEntityTable::AllocateEntry".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }

    pub unsafe fn internal_TryAllocateEntry_Space_ptr_e6972(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
    ) -> __Cr_optional_15d95<u32> {
        // We currently don't want entry allocation to trigger garbage collection as
        // this may cause seemingly harmless pointer field assignments to trigger
        // garbage collection. This is especially true for lazily-initialized
        // external pointer slots which will typically only allocate the external
        // pointer table entry when the pointer is first set to a non-null value.
        let mut freelist = SegmentedTable_FreelistHead::<CppHeapPointerTableEntry, 536870912>::new();
        loop {
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in Grow() to
            // prevent reordering of memory accesses, which could for example cause one
            // thread to read a freelist entry before it has been properly initialized.
            freelist = __Cr___atomic_base_FreelistHead_0_a99c2::__Cr_load_memory_order_const_e55e1(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
                // Reload freelist head in case another thread already grew the table.
                freelist = __Cr___atomic_base_FreelistHead_0_a99c2::__Cr_load_memory_order_const_e55e1(
                    &raw const (*space).freelist_head_.base,
                    memory_order_relaxed,
                );
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let mut maybe_freelist = Self::internal_TryExtend_Space_ptr_ca11d(this, space);
                    if maybe_freelist.__Cr_to_bool_const_b2e93() {
                        freelist = *__Cr_optional_FreelistHead_95c3c::__Cr_op_deref_67575(&raw mut maybe_freelist);
                    } else {
                        return __Cr_optional_15d95::<u32>::__Cr_new_dfa05();
                    }
                    // Extend() adds one segment to the space and so to its freelist.
                }
            }
            if Self::internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_4d92a(this, space, freelist) {
                break;
            }
        }
        let allocated_entry = freelist.next();
        __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(allocated_entry)
    }

    pub unsafe fn internal_AllocateEntryBelow_Space_ptr_u32_a0e42(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
        threshold_index: u32,
    ) -> u32 {
        let mut freelist = SegmentedTable_FreelistHead::<CppHeapPointerTableEntry, 536870912>::new();
        let mut success = false;
        while !success {
            freelist = __Cr___atomic_base_FreelistHead_0_a99c2::__Cr_load_memory_order_const_e55e1(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            // Check that the next free entry is below the threshold.
            if freelist.is_empty() || freelist.next() >= threshold_index {
                return 0;
            }
            success = Self::internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_4d92a(this, space, freelist);
        }
        let allocated_entry = freelist.next();
        allocated_entry
    }

    pub unsafe fn internal_TryAllocateEntryFromFreelist_Space_ptr_FreelistHead_4d92a(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
        mut freelist: SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
    ) -> bool {
        // Another thread may currently be trying to allocate this same entry, so we
        // use an atomic compare-exchange to claim the entry. For that, we first need
        // to compute the new freelist head, which means we need to load the next
        // pointer from the topmost freelist entry. This entry may, however, just
        // have been claimed (and overwritten) by another thread and may therefore no
        // longer be a freelist entry. In this case, GetNextFreelistEntryIndex will
        // return an empty optional. If we see that, the CAS must fail though, and we
        // CHECK for that below. This way, we can detect invalid freelist entries
        // (e.g. if a freelist entry has been overwritten with another type of entry).
        let freelist_entry = SegmentedTable::<CppHeapPointerTableEntry, 536870912>::at(
            this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
            freelist.next(),
        );
        let maybe_next_freelist_entry = CppHeapPointerTableEntry::GetNextFreelistEntryIndex(freelist_entry);
        let next_freelist_entry = __Cr_optional_15d95::<u32>::__Cr_value_or_i32_i32_ref_const_557_e55d9(
            &raw const maybe_next_freelist_entry,
            &mut 0,
        );
        let new_freelist = SegmentedTable_FreelistHead::<CppHeapPointerTableEntry, 536870912>::new_u32(
            next_freelist_entry,
            freelist.length().wrapping_sub(1),
        );
        let success = __Cr___atomic_base_FreelistHead_0_a99c2::compare_exchange_strong_FreelistHead_ref(
            &raw mut (*space).freelist_head_.base,
            &raw mut freelist,
            new_freelist,
            memory_order_acq_rel,
        );
        // If the CAS succeeded, we must've had a valid freelist entry.
        // Note: the other direction is not implied: we can see a valid freelist
        // entry but still fail the CAS if another thread claimed the entry first but
        // hasn't overwritten it with new content yet.
        rt::check!(
            !success || maybe_next_freelist_entry.base.base.base.base.base.__Cr_has_value_const_bef97(),
            V8_Fatal,
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }

    pub unsafe fn internal_TryExtend_Space_ptr_ca11d(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
    ) -> __Cr_optional_FreelistHead_95c3c {
        // Freelist should be empty when calling this method.
        // The caller must lock the space's mutex before extending it.
        if ExternalEntityTable_Space::<CppHeapPointerTableEntry, 536870912>::is_internal_read_only_space(space) {
            let next_segment_base = SegmentedTableBase::AllocateReadOnlySegment(&raw mut (*this).base.base);
            let next_segment = SegmentedTable_Segment::<CppHeapPointerTableEntry, 536870912>::From(next_segment_base);
            let _cmp = CmpLTImpl_u32_u32(next_segment.last_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db }>(), Self::internal_kEndOfReadOnlyIndex_c256b);
            rt::check!(_cmp, V8_Fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist =
                SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_InitializeFreeList_Segment_8cb27(
                    this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
                    next_segment,
                );
            Self::Extend(this, space, next_segment, freelist);
            return __Cr_optional_FreelistHead_95c3c::__Cr_new_T_389_124fd(freelist);
        }
        // Allocate the new segment.
        let mut extended =
            SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_TryAllocateAndInitializeSegment_016a4(
                this as *mut SegmentedTable<CppHeapPointerTableEntry, 536870912>,
            );
        if !extended.__Cr_to_bool_const_d0cc5() {
            return __Cr_optional_FreelistHead_95c3c::__Cr_new_0c043();
        }
        let mut parts = *__Cr_optional_695cf::<
            __Cr_pair_Segment_FreelistHead_6d28f,
            __Cr___optional_move_base_pair_Segment_FreelistHead_1_c011c,
        >::__Cr_op_deref_6bdcb(&raw mut extended);
        let segment = __Cr_get_T_610_8d36b::<
            SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
            SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
        >(&raw mut parts);
        let freelist_head = __Cr_get_T_610_04e97::<
            SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
            SegmentedTable_FreelistHead<CppHeapPointerTableEntry, 536870912>,
        >(&raw mut parts);
        Self::Extend(this, space, *segment, *freelist_head);
        __Cr_optional_FreelistHead_95c3c::__Cr_new_T_389_124fd(*freelist_head)
    }

    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_2ff2a(
        this: *mut Self,
        space: *mut ExternalEntityTable_Space<CppHeapPointerTableEntry, 536870912>,
        callback: CppHeapPointerTable_Verify_Lambda,
    ) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*space).mutex_));
        let mut begin_1 = __Cr_set_Segment_bc791::__Cr_begin_23251::<__Cr___tree_node_Segment_void_ptr_06d8a>(
            &raw mut (*space).segments_,
        );
        let end_1 = __Cr_set_Segment_bc791::__Cr_end_f4c17::<__Cr___tree_node_Segment_void_ptr_06d8a>(
            &raw mut (*space).segments_,
        );
        while __Cr_op_ne_T_T_76893::<
            SegmentedTable_Segment<CppHeapPointerTableEntry, 536870912>,
            __Cr___tree_node_Segment_void_ptr_06d8a,
        >(begin_1, end_1)
        {
            let segment = *__tree_const_iterator_Segment_0c68::__Cr_op_deref_const_d92db(&raw const begin_1);
            let mut i = segment.first_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db }>();
            while i <= segment.last_entry::<{ SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db }>() {
                CppHeapPointerTable_Verify_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_0c68::op_inc(&raw mut begin_1);
        }
    }

    pub const internal_kEntriesPerSegment_c40f8: usize =
        SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntriesPerSegment_112db;

    pub const internal_kEntrySize_8e0f6: usize =
        SegmentedTable::<CppHeapPointerTableEntry, 536870912>::internal_kEntrySize_6c61f as usize;

    pub const internal_kNumReadOnlySegments_56804: usize = (64 * KB) as usize / kSegmentSize;

    pub const internal_kEntryAllocationIsForbiddenMarker_56a23: SegmentedTable_FreelistHead<
        CppHeapPointerTableEntry,
        536870912,
    > = SegmentedTable_FreelistHead::<CppHeapPointerTableEntry, 536870912> {
        next_: u32::MAX,
        length_: u32::MAX,
        _of: std::marker::PhantomData,
    };

    pub const internal_kTagAndMarkBitMask_0d7af: usize = CppHeapPointerTableEntry::kTagAndMarkBitMask;

    pub const internal_kEndOfReadOnlyIndex_c256b: u32 =
        (Self::internal_kEntriesPerSegment_c40f8 * Self::internal_kNumReadOnlySegments_56804) as u32;
}

pub const ExternalEntityTable_AllocateEntry_kAllocationTries: usize = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_cae5_GenericSweep_Lambda {
    pub _empty: u8,
}

/// *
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

pub const kSegmentSize: usize = SegmentedTableBase::kSegmentSize;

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
pub struct ExternalEntityTable_Space<Entry, const SIZE: usize> {
    /// The freelist used by this space.
    /// This contains both the index of the first entry in the freelist and the
    /// total length of the freelist as both values need to be updated together
    /// in a single atomic operation to stay consistent in the case of concurrent
    /// entry allocations.
    pub freelist_head_: __Cr_atomic_d82f7<
        SegmentedTable_FreelistHead<Entry, SIZE>,
        __Cr___atomic_base_65f19<
            SegmentedTable_FreelistHead<Entry, SIZE>,
            __Cr___cxx_atomic_base_impl_a07a1<SegmentedTable_FreelistHead<Entry, SIZE>>,
        >,
    >,
    /// The collection of segments belonging to this space.
    pub segments_: set<
        SegmentedTable_Segment<Entry, SIZE>,
        __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
        allocator<SegmentedTable_Segment<Entry, SIZE>>,
        __Cr___tree_16ad7<
            SegmentedTable_Segment<Entry, SIZE>,
            __Cr_less_755af<SegmentedTable_Segment<Entry, SIZE>>,
            allocator<SegmentedTable_Segment<Entry, SIZE>>,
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
    pub _of: std::marker::PhantomData<Entry>,
}

pub const kInternalNullEntryIndex: u32 = 0;
