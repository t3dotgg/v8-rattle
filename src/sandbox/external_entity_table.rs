// Copyright 2022 the V8 project authors. All rights reserved.
// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-entity-table-inl.h, src/sandbox/external-entity-table.h

use crate::include::v8_internal::KB;
use crate::lib::__atomic::memory_order::{
    memory_order_acq_rel, memory_order_acquire, memory_order_relaxed, memory_order_release,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::common::code_memory_access::RwxMemoryWriteScope;
use crate::src::copies::base::iterator::{
    base_Reversed_set_Segment_set_Segment_ref_104_3deef, base_Reversed_set_Segment_set_Segment_ref_104_e0fad,
};
use crate::src::copies::base::logging::{CmpEQImpl_u32_u32, CmpLTImpl_u32_u32};
use crate::src::copies::lib::__atomic::atomic::{
    __Cr___atomic_base_FreelistHead_0_a5c3a, __Cr___atomic_base_FreelistHead_0_a99c2,
    __Cr___atomic_base_FreelistHead_0_e805e, __Cr___atomic_base_FreelistHead_0_f9213, __Cr_atomic_FreelistHead_0e9c1,
    __Cr_atomic_FreelistHead_5eed6, __Cr_atomic_FreelistHead_6f2f9, __Cr_atomic_FreelistHead_8cadf,
};
use crate::src::copies::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_WriteIterator_WriteIterator_reverse_iterator_WriteIterator_ref_reverse_iter_7f4be,
    __Cr_op_ne_WriteIterator_WriteIterator_reverse_iterator_WriteIterator_ref_reverse_iter_a34f7,
    __Cr_reverse_iterator_WriteIterator_0a7da, __Cr_reverse_iterator_WriteIterator_1bd15, op_ne_a03a, op_ne_b235,
    reverse_iterator_d50b, reverse_iterator_d629,
};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_FreelistHead_13bc8, __Cr_optional_FreelistHead_47de7, __Cr_optional_FreelistHead_7a438,
    __Cr_optional_FreelistHead_95c3c, __Cr_optional_pair_Segment_FreelistHead_2cf83,
    __Cr_optional_pair_Segment_FreelistHead_40867, __Cr_optional_pair_Segment_FreelistHead_5b87a,
    __Cr_optional_pair_Segment_FreelistHead_cccce, optional_u32,
};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_Segment_007c, __tree_const_iterator_Segment_0c68, __tree_const_iterator_Segment_0f25,
    __tree_const_iterator_Segment_12e2, op_ne___tree_const_iterator_Segment_007c_ref,
    op_ne___tree_const_iterator_Segment_0c68_ref, op_ne___tree_const_iterator_Segment_0f25_ref,
    op_ne___tree_const_iterator_Segment_12e2_ref,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_93e90,
    __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_a00d1,
    __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_bb85b,
    __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_e9ec8,
    __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_2a560,
    __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_78bc5,
    __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_dc49c,
    __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_dd680,
};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_Segment_33801, __Cr_vector_Segment_ad8aa};
use crate::src::copies::lib::set::{
    __Cr_set_Segment_6c00f, __Cr_set_Segment_8024b, __Cr_set_Segment_918ac, __Cr_set_Segment_bc791,
};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::mark_compact::MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934;
use crate::src::init::v8::{V8, V8_kNoOOMDetails};
use crate::src::sandbox::cppheap_pointer_table::{CppHeapPointerTableEntry, CppHeapPointerTable_Verify_Lambda};
use crate::src::sandbox::external_pointer_table::{ExternalPointerTableEntry, ExternalPointerTable_Verify_Lambda};
use crate::src::sandbox::js_dispatch_table::{
    JSDispatchEntry, JSDispatchTable_Verify_Lambda,
    internal_JSDispatchTable_IterateActiveEntriesIn_Lambda_Lambda_454_2886c,
    internal_JSDispatchTable_IterateActiveEntriesIn_Lambda_Lambda_454_b6ed6,
};
use crate::src::sandbox::sandbox::IsTaggingMaskCompatible;
use crate::src::sandbox::segmented_table::{
    SegmentedTableBase, SegmentedTableBase_UnsealReadOnlySegmentScope, SegmentedTable_63dc,
    SegmentedTable_63dc_FreelistHead, SegmentedTable_63dc_Segment, SegmentedTable_6649,
    SegmentedTable_6649_FreelistHead, SegmentedTable_6649_Segment, SegmentedTable_6649_WritableRange,
    SegmentedTable_JSDispatchEntry_536870912, SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
    SegmentedTable_JSDispatchEntry_536870912_Segment, SegmentedTable_JSDispatchEntry_536870912_WritableRange,
    SegmentedTable_f810, SegmentedTable_f810_FreelistHead, SegmentedTable_f810_Segment,
};
use crate::src::sandbox::trusted_pointer_table::{
    TrustedPointerTableEntry, TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda,
    TrustedPointerTable_Verify_Lambda,
};
use crate::src::utils::allocation::OnCriticalMemoryPressure;

impl ExternalEntityTable_3b21_Space {
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        __Cr_set_Segment_bc791::dtor(&raw mut (*this).segments_);
    }
}

impl ExternalEntityTable_787a_Space {
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        __Cr_set_Segment_6c00f::dtor(&raw mut (*this).segments_);
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912_Space {
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        __Cr_set_Segment_8024b::dtor(&raw mut (*this).segments_);
    }
}

impl ExternalEntityTable_cae5_Space {
    pub unsafe fn dtor(this: *mut Self) {
        Mutex::dtor(&raw mut (*this).mutex_);
        __Cr_set_Segment_918ac::dtor(&raw mut (*this).segments_);
    }
}

impl ExternalEntityTable_3b21_Space {
    pub unsafe fn freelist_length(this: *const Self) -> u32 {
        let freelist =
            __Cr___atomic_base_FreelistHead_0_a99c2::load(&raw const (*this).freelist_head_.base, memory_order_relaxed);
        freelist.length()
    }
}

impl ExternalEntityTable_787a_Space {
    pub unsafe fn freelist_length(this: *const Self) -> u32 {
        let freelist =
            __Cr___atomic_base_FreelistHead_0_a5c3a::load(&raw const (*this).freelist_head_.base, memory_order_relaxed);
        freelist.length()
    }
}

impl ExternalEntityTable_3b21_Space {
    pub unsafe fn num_segments(this: *mut Self) -> u32 {
        __Cr_set_Segment_bc791::size(&raw const (*this).segments_) as u32
    }
}

impl ExternalEntityTable_787a_Space {
    pub unsafe fn num_segments(this: *mut Self) -> u32 {
        __Cr_set_Segment_6c00f::size(&raw const (*this).segments_) as u32
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912_Space {
    pub unsafe fn num_segments(this: *mut Self) -> u32 {
        __Cr_set_Segment_8024b::size(&raw const (*this).segments_) as u32
    }
}

impl ExternalEntityTable_cae5_Space {
    pub unsafe fn num_segments(this: *mut Self) -> u32 {
        __Cr_set_Segment_918ac::size(&raw const (*this).segments_) as u32
    }
}

impl ExternalEntityTable_787a_Space {
    pub unsafe fn Contains(this: *mut Self, index: u32) -> bool {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*this).mutex_));
        let segment = SegmentedTable_63dc_Segment::Containing(index);
        op_ne___tree_const_iterator_Segment_007c_ref(
            __Cr_set_Segment_6c00f::find(&raw mut (*this).segments_, &raw const segment),
            __Cr_set_Segment_6c00f::end(&raw mut (*this).segments_),
        )
    }
}

impl ExternalEntityTable_3b21 {
    pub unsafe fn Initialize(this: *mut Self) {
        rt::check!(
            IsTaggingMaskCompatible(Self::kTagAndMarkBitMask),
            V8_Fatal,
            c"IsTaggingMaskCompatible(kTagAndMarkBitMask)"
        );
        SegmentedTableBase::Initialize(
            this as *mut SegmentedTableBase,
            536870912,
            Self::kSegmentSize * Self::kNumReadOnlySegments,
            CppHeapPointerTableEntry::IsWriteProtected,
        );
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn Initialize(this: *mut Self) {
        rt::check!(
            IsTaggingMaskCompatible(Self::kTagAndMarkBitMask),
            V8_Fatal,
            c"IsTaggingMaskCompatible(kTagAndMarkBitMask)"
        );
        SegmentedTableBase::Initialize(
            this as *mut SegmentedTableBase,
            536870912,
            Self::kSegmentSize * Self::kNumReadOnlySegments,
            ExternalPointerTableEntry::IsWriteProtected,
        );
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn Initialize(this: *mut Self) {
        rt::check!(
            IsTaggingMaskCompatible(Self::kTagAndMarkBitMask),
            V8_Fatal,
            c"IsTaggingMaskCompatible(kTagAndMarkBitMask)"
        );
        SegmentedTableBase::Initialize(
            this as *mut SegmentedTableBase,
            536870912,
            Self::kSegmentSize * Self::kNumReadOnlySegments,
            JSDispatchEntry::IsWriteProtected,
        );
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn Initialize(this: *mut Self) {
        rt::check!(
            IsTaggingMaskCompatible(Self::kTagAndMarkBitMask),
            V8_Fatal,
            c"IsTaggingMaskCompatible(kTagAndMarkBitMask)"
        );
        SegmentedTableBase::Initialize(
            this as *mut SegmentedTableBase,
            67108864,
            Self::kSegmentSize * Self::kNumReadOnlySegments,
            TrustedPointerTableEntry::IsWriteProtected,
        );
    }
}

impl ExternalEntityTable_3b21 {
    pub unsafe fn TearDown(this: *mut Self) { SegmentedTableBase::TearDown(this as *mut SegmentedTableBase); }
}

impl ExternalEntityTable_787a {
    pub unsafe fn TearDown(this: *mut Self) { SegmentedTableBase::TearDown(this as *mut SegmentedTableBase); }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn TearDown(this: *mut Self) { SegmentedTableBase::TearDown(this as *mut SegmentedTableBase); }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn TearDown(this: *mut Self) { SegmentedTableBase::TearDown(this as *mut SegmentedTableBase); }
}

impl ExternalEntityTable_3b21 {
    pub unsafe fn TearDownSpace(this: *mut Self, space: *mut ExternalEntityTable_3b21_Space) {
        let range_1: *mut __Cr_set_Segment_bc791 = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_bc791::begin(range_1);
        let end_1 = __Cr_set_Segment_bc791::end(range_1);
        while op_ne___tree_const_iterator_Segment_0c68_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_0c68::op_deref(&raw const begin_1);
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base, segment.base);
            __tree_const_iterator_Segment_0c68::op_inc(&raw mut begin_1);
        }
        __Cr_set_Segment_bc791::clear(&raw mut (*space).segments_);
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn TearDownSpace(this: *mut Self, space: *mut ExternalEntityTable_787a_Space) {
        let range_1: *mut __Cr_set_Segment_6c00f = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_6c00f::begin(range_1);
        let end_1 = __Cr_set_Segment_6c00f::end(range_1);
        while op_ne___tree_const_iterator_Segment_007c_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_007c::op_deref(&raw const begin_1);
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base, segment.base);
            __tree_const_iterator_Segment_007c::op_inc(&raw mut begin_1);
        }
        __Cr_set_Segment_6c00f::clear(&raw mut (*space).segments_);
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn TearDownSpace(this: *mut Self, space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space) {
        let range_1: *mut __Cr_set_Segment_8024b = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_8024b::begin(range_1);
        let end_1 = __Cr_set_Segment_8024b::end(range_1);
        while op_ne___tree_const_iterator_Segment_0f25_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_0f25::op_deref(&raw const begin_1);
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base, segment.base);
            __tree_const_iterator_Segment_0f25::op_inc(&raw mut begin_1);
        }
        __Cr_set_Segment_8024b::clear(&raw mut (*space).segments_);
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn TearDownSpace(this: *mut Self, space: *mut ExternalEntityTable_cae5_Space) {
        let range_1: *mut __Cr_set_Segment_918ac = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_918ac::begin(range_1);
        let end_1 = __Cr_set_Segment_918ac::end(range_1);
        while op_ne___tree_const_iterator_Segment_12e2_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_12e2::op_deref(&raw const begin_1);
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base, segment.base);
            __tree_const_iterator_Segment_12e2::op_inc(&raw mut begin_1);
        }
        __Cr_set_Segment_918ac::clear(&raw mut (*space).segments_);
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn ZeroInternalNullEntry(this: *mut Self) {
        rt::memset_inline(
            SegmentedTable_63dc::at(this as *mut SegmentedTable_63dc, Self::kInternalNullEntryIndex) as *mut rt::c_void,
            0i32,
            size_of::<ExternalPointerTableEntry>(),
        );
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn ZeroInternalNullEntry(this: *mut Self) {
        let _write_scope = rt::scoped(RwxMemoryWriteScope::new(c"ZeroInternalNullEntry".as_ptr()));
        rt::memset_inline(
            SegmentedTable_JSDispatchEntry_536870912::at(
                this as *mut SegmentedTable_JSDispatchEntry_536870912,
                Self::kInternalNullEntryIndex,
            ) as *mut rt::c_void,
            0i32,
            size_of::<JSDispatchEntry>(),
        );
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn ZeroInternalNullEntry(this: *mut Self) {
        rt::memset_inline(
            SegmentedTable_6649::at(this as *mut SegmentedTable_6649, Self::kInternalNullEntryIndex) as *mut rt::c_void,
            0i32,
            size_of::<TrustedPointerTableEntry>(),
        );
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn AttachSpaceToReadOnlySegments(this: *mut Self, space: *mut ExternalEntityTable_787a_Space) {
        rt::check!(SegmentedTableBase::kUseContiguousMemory, V8_Fatal, c"ExternalEntityTable::kUseContiguousMemory");
        (*space).is_internal_read_only_space_ = true;
        ExternalEntityTable_787a_Space::set_allocate_black(space, true);
        // For the internal read-only segment, index 0 is reserved for the `null`
        // entry. This call also ensures that the first segment is initialized.
        {
            let _writable = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base));
            let null_entry = Self::AllocateEntry(this, space);
            let _cmp = CmpEQImpl_u32_u32(null_entry, Self::kInternalNullEntryIndex);
            rt::check!(_cmp, V8_Fatal, c"null_entry == kInternalNullEntryIndex");
            Self::ZeroInternalNullEntry(this);
        }
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn AttachSpaceToReadOnlySegments(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    ) {
        rt::check!(SegmentedTableBase::kUseContiguousMemory, V8_Fatal, c"ExternalEntityTable::kUseContiguousMemory");
        (*space).is_internal_read_only_space_ = true;
        ExternalEntityTable_JSDispatchEntry_536870912_Space::set_allocate_black(space, true);
        // For the internal read-only segment, index 0 is reserved for the `null`
        // entry. This call also ensures that the first segment is initialized.
        {
            let _writable = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base));
            let null_entry = Self::AllocateEntry(this, space);
            let _cmp = CmpEQImpl_u32_u32(null_entry, Self::kInternalNullEntryIndex);
            rt::check!(_cmp, V8_Fatal, c"null_entry == kInternalNullEntryIndex");
            Self::ZeroInternalNullEntry(this);
        }
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn AttachSpaceToReadOnlySegments(this: *mut Self, space: *mut ExternalEntityTable_cae5_Space) {
        rt::check!(SegmentedTableBase::kUseContiguousMemory, V8_Fatal, c"ExternalEntityTable::kUseContiguousMemory");
        (*space).is_internal_read_only_space_ = true;
        ExternalEntityTable_cae5_Space::set_allocate_black(space, true);
        // For the internal read-only segment, index 0 is reserved for the `null`
        // entry. This call also ensures that the first segment is initialized.
        {
            let _writable = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base));
            let null_entry = Self::AllocateEntry(this, space);
            let _cmp = CmpEQImpl_u32_u32(null_entry, Self::kInternalNullEntryIndex);
            rt::check!(_cmp, V8_Fatal, c"null_entry == kInternalNullEntryIndex");
            Self::ZeroInternalNullEntry(this);
        }
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn DetachSpaceFromReadOnlySegments(this: *mut Self, space: *mut ExternalEntityTable_787a_Space) {
        // Remove the RO segment from the space's segment list without freeing it.
        // The table itself manages the RO segment's lifecycle.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let segments_used = SegmentedTableBase::ResetReadOnlySegments(&raw mut (*this).base.base);
        __Cr_set_Segment_6c00f::clear(&raw mut (*space).segments_);
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn DetachSpaceFromReadOnlySegments(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    ) {
        // Remove the RO segment from the space's segment list without freeing it.
        // The table itself manages the RO segment's lifecycle.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let segments_used = SegmentedTableBase::ResetReadOnlySegments(&raw mut (*this).base.base);
        __Cr_set_Segment_8024b::clear(&raw mut (*space).segments_);
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn DetachSpaceFromReadOnlySegments(this: *mut Self, space: *mut ExternalEntityTable_cae5_Space) {
        // Remove the RO segment from the space's segment list without freeing it.
        // The table itself manages the RO segment's lifecycle.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let segments_used = SegmentedTableBase::ResetReadOnlySegments(&raw mut (*this).base.base);
        __Cr_set_Segment_918ac::clear(&raw mut (*space).segments_);
    }
}

impl ExternalEntityTable_3b21 {
    pub unsafe fn AllocateEntry(this: *mut Self, space: *mut ExternalEntityTable_3b21_Space) -> u32 {
        for _ in 0..ExternalEntityTable_3b21_AllocateEntry_kAllocationTries {
            let mut res = Self::TryAllocateEntry(this, space);
            if res.to_bool() {
                return *optional_u32::__Cr_op_deref_7b1ba(&raw mut res);
            }
            OnCriticalMemoryPressure();
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"ExternalEntityTable::AllocateEntry".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn AllocateEntry(this: *mut Self, space: *mut ExternalEntityTable_787a_Space) -> u32 {
        for _ in 0..ExternalEntityTable_787a_AllocateEntry_kAllocationTries {
            let mut res = Self::TryAllocateEntry(this, space);
            if res.to_bool() {
                return *optional_u32::__Cr_op_deref_7b1ba(&raw mut res);
            }
            OnCriticalMemoryPressure();
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"ExternalEntityTable::AllocateEntry".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn AllocateEntry(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    ) -> u32 {
        for _ in 0..ExternalEntityTable_JSDispatchEntry_536870912_AllocateEntry_kAllocationTries {
            let mut res = Self::TryAllocateEntry(this, space);
            if res.to_bool() {
                return *optional_u32::__Cr_op_deref_7b1ba(&raw mut res);
            }
            OnCriticalMemoryPressure();
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"ExternalEntityTable::AllocateEntry".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn AllocateEntry(this: *mut Self, space: *mut ExternalEntityTable_cae5_Space) -> u32 {
        for _ in 0..ExternalEntityTable_cae5_AllocateEntry_kAllocationTries {
            let mut res = Self::TryAllocateEntry(this, space);
            if res.to_bool() {
                return *optional_u32::__Cr_op_deref_7b1ba(&raw mut res);
            }
            OnCriticalMemoryPressure();
        }
        V8::FatalProcessOutOfMemory(
            std::ptr::null_mut::<Isolate>(),
            c"ExternalEntityTable::AllocateEntry".as_ptr(),
            V8_kNoOOMDetails.p(),
        )
    }
}

pub const ExternalEntityTable_JSDispatchEntry_536870912_AllocateEntry_kAllocationTries: usize = 2;

pub const ExternalEntityTable_cae5_AllocateEntry_kAllocationTries: usize = 2;

pub const ExternalEntityTable_3b21_AllocateEntry_kAllocationTries: usize = 2;

pub const ExternalEntityTable_787a_AllocateEntry_kAllocationTries: usize = 2;

impl ExternalEntityTable_3b21 {
    pub unsafe fn TryAllocateEntry(this: *mut Self, space: *mut ExternalEntityTable_3b21_Space) -> optional_u32 {
        // We currently don't want entry allocation to trigger garbage collection as
        // this may cause seemingly harmless pointer field assignments to trigger
        // garbage collection. This is especially true for lazily-initialized
        // external pointer slots which will typically only allocate the external
        // pointer table entry when the pointer is first set to a non-null value.
        let mut freelist = SegmentedTable_f810_FreelistHead::new();
        loop {
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in Grow() to
            // prevent reordering of memory accesses, which could for example cause one
            // thread to read a freelist entry before it has been properly initialized.
            freelist = __Cr___atomic_base_FreelistHead_0_a99c2::load(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
                // Reload freelist head in case another thread already grew the table.
                freelist = __Cr___atomic_base_FreelistHead_0_a99c2::load(
                    &raw const (*space).freelist_head_.base,
                    memory_order_relaxed,
                );
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let mut maybe_freelist = Self::TryExtend(this, space);
                    if maybe_freelist.to_bool() {
                        freelist = *__Cr_optional_FreelistHead_95c3c::op_deref(&raw mut maybe_freelist);
                    } else {
                        return optional_u32::new();
                    }
                }
            }
            if Self::TryAllocateEntryFromFreelist(this, space, freelist) {
                break;
            }
        }
        let allocated_entry: u32 = freelist.next();
        optional_u32::new_u32_0(allocated_entry)
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn TryAllocateEntry(this: *mut Self, space: *mut ExternalEntityTable_787a_Space) -> optional_u32 {
        // We currently don't want entry allocation to trigger garbage collection as
        // this may cause seemingly harmless pointer field assignments to trigger
        // garbage collection. This is especially true for lazily-initialized
        // external pointer slots which will typically only allocate the external
        // pointer table entry when the pointer is first set to a non-null value.
        let mut freelist = SegmentedTable_63dc_FreelistHead::new();
        loop {
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in Grow() to
            // prevent reordering of memory accesses, which could for example cause one
            // thread to read a freelist entry before it has been properly initialized.
            freelist = __Cr___atomic_base_FreelistHead_0_a5c3a::load(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
                // Reload freelist head in case another thread already grew the table.
                freelist = __Cr___atomic_base_FreelistHead_0_a5c3a::load(
                    &raw const (*space).freelist_head_.base,
                    memory_order_relaxed,
                );
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let mut maybe_freelist = Self::TryExtend(this, space);
                    if maybe_freelist.to_bool() {
                        freelist = *__Cr_optional_FreelistHead_47de7::op_deref(&raw mut maybe_freelist);
                    } else {
                        return optional_u32::new();
                    }
                }
            }
            if Self::TryAllocateEntryFromFreelist(this, space, freelist) {
                break;
            }
        }
        let allocated_entry: u32 = freelist.next();
        optional_u32::new_u32_0(allocated_entry)
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn TryAllocateEntry(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    ) -> optional_u32 {
        // We currently don't want entry allocation to trigger garbage collection as
        // this may cause seemingly harmless pointer field assignments to trigger
        // garbage collection. This is especially true for lazily-initialized
        // external pointer slots which will typically only allocate the external
        // pointer table entry when the pointer is first set to a non-null value.
        let mut freelist = SegmentedTable_JSDispatchEntry_536870912_FreelistHead::new();
        loop {
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in Grow() to
            // prevent reordering of memory accesses, which could for example cause one
            // thread to read a freelist entry before it has been properly initialized.
            freelist = __Cr___atomic_base_FreelistHead_0_f9213::load(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
                // Reload freelist head in case another thread already grew the table.
                freelist = __Cr___atomic_base_FreelistHead_0_f9213::load(
                    &raw const (*space).freelist_head_.base,
                    memory_order_relaxed,
                );
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let mut maybe_freelist = Self::TryExtend(this, space);
                    if maybe_freelist.to_bool() {
                        freelist = *__Cr_optional_FreelistHead_7a438::op_deref(&raw mut maybe_freelist);
                    } else {
                        return optional_u32::new();
                    }
                }
            }
            if Self::TryAllocateEntryFromFreelist(this, space, freelist) {
                break;
            }
        }
        let allocated_entry: u32 = freelist.next();
        optional_u32::new_u32_0(allocated_entry)
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn TryAllocateEntry(this: *mut Self, space: *mut ExternalEntityTable_cae5_Space) -> optional_u32 {
        // We currently don't want entry allocation to trigger garbage collection as
        // this may cause seemingly harmless pointer field assignments to trigger
        // garbage collection. This is especially true for lazily-initialized
        // external pointer slots which will typically only allocate the external
        // pointer table entry when the pointer is first set to a non-null value.
        let mut freelist = SegmentedTable_6649_FreelistHead::new();
        loop {
            // This is essentially DCLP (see
            // https://preshing.com/20130930/double-checked-locking-is-fixed-in-cpp11/)
            // and so requires an acquire load as well as a release store in Grow() to
            // prevent reordering of memory accesses, which could for example cause one
            // thread to read a freelist entry before it has been properly initialized.
            freelist = __Cr___atomic_base_FreelistHead_0_e805e::load(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            if freelist.is_empty() {
                // Freelist is empty. Need to take the lock, then attempt to allocate a
                // new segment if no other thread has done it in the meantime.
                let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
                // Reload freelist head in case another thread already grew the table.
                freelist = __Cr___atomic_base_FreelistHead_0_e805e::load(
                    &raw const (*space).freelist_head_.base,
                    memory_order_relaxed,
                );
                if freelist.is_empty() {
                    // Freelist is (still) empty so extend this space by another segment.
                    let mut maybe_freelist = Self::TryExtend(this, space);
                    if maybe_freelist.to_bool() {
                        freelist = *__Cr_optional_FreelistHead_13bc8::op_deref(&raw mut maybe_freelist);
                    } else {
                        return optional_u32::new();
                    }
                }
            }
            if Self::TryAllocateEntryFromFreelist(this, space, freelist) {
                break;
            }
        }
        let allocated_entry: u32 = freelist.next();
        optional_u32::new_u32_0(allocated_entry)
    }
}

impl ExternalEntityTable_3b21 {
    pub unsafe fn AllocateEntryBelow(
        this: *mut Self,
        space: *mut ExternalEntityTable_3b21_Space,
        threshold_index: u32,
    ) -> u32 {
        let mut freelist = SegmentedTable_f810_FreelistHead::new();
        let mut success: bool = false;
        while !success {
            freelist = __Cr___atomic_base_FreelistHead_0_a99c2::load(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            // Check that the next free entry is below the threshold.
            if freelist.is_empty() || freelist.next() >= threshold_index {
                return 0;
            }
            success = Self::TryAllocateEntryFromFreelist(this, space, freelist);
        }
        let allocated_entry: u32 = freelist.next();
        allocated_entry
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn AllocateEntryBelow(
        this: *mut Self,
        space: *mut ExternalEntityTable_787a_Space,
        threshold_index: u32,
    ) -> u32 {
        let mut freelist = SegmentedTable_63dc_FreelistHead::new();
        let mut success: bool = false;
        while !success {
            freelist = __Cr___atomic_base_FreelistHead_0_a5c3a::load(
                &raw const (*space).freelist_head_.base,
                memory_order_acquire,
            );
            // Check that the next free entry is below the threshold.
            if freelist.is_empty() || freelist.next() >= threshold_index {
                return 0;
            }
            success = Self::TryAllocateEntryFromFreelist(this, space, freelist);
        }
        let allocated_entry: u32 = freelist.next();
        allocated_entry
    }
}

impl ExternalEntityTable_3b21 {
    pub unsafe fn TryAllocateEntryFromFreelist(
        this: *mut Self,
        space: *mut ExternalEntityTable_3b21_Space,
        mut freelist: SegmentedTable_f810_FreelistHead,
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
        let freelist_entry: *mut CppHeapPointerTableEntry =
            SegmentedTable_f810::at(this as *mut SegmentedTable_f810, freelist.next());
        let maybe_next_freelist_entry = CppHeapPointerTableEntry::GetNextFreelistEntryIndex(freelist_entry);
        let next_freelist_entry = optional_u32::value_or_i32(&raw const maybe_next_freelist_entry, &mut 0);
        let new_freelist =
            SegmentedTable_f810_FreelistHead::new_u32(next_freelist_entry, freelist.length().wrapping_sub(1));
        let success = __Cr___atomic_base_FreelistHead_0_a99c2::compare_exchange_strong(
            &raw mut (*space).freelist_head_.base,
            &raw mut freelist,
            new_freelist,
            memory_order_acq_rel,
        );
        rt::check!(
            !success || maybe_next_freelist_entry.base.base.base.base.base.has_value(),
            V8_Fatal,
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn TryAllocateEntryFromFreelist(
        this: *mut Self,
        space: *mut ExternalEntityTable_787a_Space,
        mut freelist: SegmentedTable_63dc_FreelistHead,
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
        let freelist_entry: *mut ExternalPointerTableEntry =
            SegmentedTable_63dc::at(this as *mut SegmentedTable_63dc, freelist.next());
        let maybe_next_freelist_entry = ExternalPointerTableEntry::GetNextFreelistEntryIndex(freelist_entry);
        let next_freelist_entry = optional_u32::value_or_i32(&raw const maybe_next_freelist_entry, &mut 0);
        let new_freelist =
            SegmentedTable_63dc_FreelistHead::new_u32(next_freelist_entry, freelist.length().wrapping_sub(1));
        let success = __Cr___atomic_base_FreelistHead_0_a5c3a::compare_exchange_strong(
            &raw mut (*space).freelist_head_.base,
            &raw mut freelist,
            new_freelist,
            memory_order_acq_rel,
        );
        rt::check!(
            !success || maybe_next_freelist_entry.base.base.base.base.base.has_value(),
            V8_Fatal,
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn TryAllocateEntryFromFreelist(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
        mut freelist: SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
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
        let freelist_entry: *mut JSDispatchEntry = SegmentedTable_JSDispatchEntry_536870912::at(
            this as *mut SegmentedTable_JSDispatchEntry_536870912,
            freelist.next(),
        );
        let maybe_next_freelist_entry = JSDispatchEntry::GetNextFreelistEntryIndex(freelist_entry);
        let next_freelist_entry = optional_u32::value_or_i32(&raw const maybe_next_freelist_entry, &mut 0);
        let new_freelist = SegmentedTable_JSDispatchEntry_536870912_FreelistHead::new_u32(
            next_freelist_entry,
            freelist.length().wrapping_sub(1),
        );
        let success = __Cr___atomic_base_FreelistHead_0_f9213::compare_exchange_strong(
            &raw mut (*space).freelist_head_.base,
            &raw mut freelist,
            new_freelist,
            memory_order_acq_rel,
        );
        rt::check!(
            !success || maybe_next_freelist_entry.base.base.base.base.base.has_value(),
            V8_Fatal,
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn TryAllocateEntryFromFreelist(
        this: *mut Self,
        space: *mut ExternalEntityTable_cae5_Space,
        mut freelist: SegmentedTable_6649_FreelistHead,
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
        let freelist_entry: *mut TrustedPointerTableEntry =
            SegmentedTable_6649::at(this as *mut SegmentedTable_6649, freelist.next());
        let maybe_next_freelist_entry = TrustedPointerTableEntry::GetNextFreelistEntryIndex(freelist_entry);
        let next_freelist_entry = optional_u32::value_or_i32(&raw const maybe_next_freelist_entry, &mut 0);
        let new_freelist =
            SegmentedTable_6649_FreelistHead::new_u32(next_freelist_entry, freelist.length().wrapping_sub(1));
        let success = __Cr___atomic_base_FreelistHead_0_e805e::compare_exchange_strong(
            &raw mut (*space).freelist_head_.base,
            &raw mut freelist,
            new_freelist,
            memory_order_acq_rel,
        );
        rt::check!(
            !success || maybe_next_freelist_entry.base.base.base.base.base.has_value(),
            V8_Fatal,
            c"success implies maybe_next_freelist_entry.has_value()"
        );
        success
    }
}

impl ExternalEntityTable_3b21 {
    pub unsafe fn TryExtend(
        this: *mut Self,
        space: *mut ExternalEntityTable_3b21_Space,
    ) -> __Cr_optional_FreelistHead_95c3c {
        // The caller must lock the space's mutex before extending it.
        if ExternalEntityTable_3b21_Space::is_internal_read_only_space(space) {
            let next_segment_base = SegmentedTableBase::AllocateReadOnlySegment(&raw mut (*this).base.base);
            let next_segment = SegmentedTable_f810_Segment::From(next_segment_base);
            let _cmp = CmpLTImpl_u32_u32(next_segment.last_entry(), Self::kEndOfReadOnlyIndex);
            rt::check!(_cmp, V8_Fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist = SegmentedTable_f810::InitializeFreeList(this as *mut SegmentedTable_f810, next_segment);
            Self::Extend(this, space, next_segment, freelist);
            return __Cr_optional_FreelistHead_95c3c::new_FreelistHead_0(freelist);
        }
        // Allocate the new segment.
        let mut extended = SegmentedTable_f810::TryAllocateAndInitializeSegment(this as *mut SegmentedTable_f810);
        if !extended.to_bool() {
            return __Cr_optional_FreelistHead_95c3c::new();
        }
        let mut parts = *__Cr_optional_pair_Segment_FreelistHead_2cf83::op_deref(&raw mut extended);
        let segment: *mut SegmentedTable_f810_Segment =
            __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_e9ec8(&raw mut parts);
        let freelist_head: *mut SegmentedTable_f810_FreelistHead =
            __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_2a560(&raw mut parts);
        Self::Extend(this, space, *segment, *freelist_head);
        __Cr_optional_FreelistHead_95c3c::new_FreelistHead_ref_0(*freelist_head)
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn TryExtend(
        this: *mut Self,
        space: *mut ExternalEntityTable_787a_Space,
    ) -> __Cr_optional_FreelistHead_47de7 {
        // The caller must lock the space's mutex before extending it.
        if ExternalEntityTable_787a_Space::is_internal_read_only_space(space) {
            let next_segment_base = SegmentedTableBase::AllocateReadOnlySegment(&raw mut (*this).base.base);
            let next_segment = SegmentedTable_63dc_Segment::From(next_segment_base);
            let _cmp = CmpLTImpl_u32_u32(next_segment.last_entry(), Self::kEndOfReadOnlyIndex);
            rt::check!(_cmp, V8_Fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist = SegmentedTable_63dc::InitializeFreeList(this as *mut SegmentedTable_63dc, next_segment);
            Self::Extend(this, space, next_segment, freelist);
            return __Cr_optional_FreelistHead_47de7::new_FreelistHead_0(freelist);
        }
        // Allocate the new segment.
        let mut extended = SegmentedTable_63dc::TryAllocateAndInitializeSegment(this as *mut SegmentedTable_63dc);
        if !extended.to_bool() {
            return __Cr_optional_FreelistHead_47de7::new();
        }
        let mut parts = *__Cr_optional_pair_Segment_FreelistHead_40867::op_deref(&raw mut extended);
        let segment: *mut SegmentedTable_63dc_Segment =
            __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_93e90(&raw mut parts);
        let freelist_head: *mut SegmentedTable_63dc_FreelistHead =
            __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_dd680(&raw mut parts);
        Self::Extend(this, space, *segment, *freelist_head);
        __Cr_optional_FreelistHead_47de7::new_FreelistHead_ref_0(*freelist_head)
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn TryExtend(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
    ) -> __Cr_optional_FreelistHead_7a438 {
        // The caller must lock the space's mutex before extending it.
        if ExternalEntityTable_JSDispatchEntry_536870912_Space::is_internal_read_only_space(space) {
            let next_segment_base = SegmentedTableBase::AllocateReadOnlySegment(&raw mut (*this).base.base);
            let next_segment = SegmentedTable_JSDispatchEntry_536870912_Segment::From(next_segment_base);
            let _cmp = CmpLTImpl_u32_u32(next_segment.last_entry(), Self::kEndOfReadOnlyIndex);
            rt::check!(_cmp, V8_Fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist = SegmentedTable_JSDispatchEntry_536870912::InitializeFreeList(
                this as *mut SegmentedTable_JSDispatchEntry_536870912,
                next_segment,
            );
            Self::Extend(this, space, next_segment, freelist);
            return __Cr_optional_FreelistHead_7a438::new_FreelistHead_0(freelist);
        }
        // Allocate the new segment.
        let mut extended = SegmentedTable_JSDispatchEntry_536870912::TryAllocateAndInitializeSegment(
            this as *mut SegmentedTable_JSDispatchEntry_536870912,
        );
        if !extended.to_bool() {
            return __Cr_optional_FreelistHead_7a438::new();
        }
        let mut parts = *__Cr_optional_pair_Segment_FreelistHead_cccce::op_deref(&raw mut extended);
        let segment: *mut SegmentedTable_JSDispatchEntry_536870912_Segment =
            __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_bb85b(&raw mut parts);
        let freelist_head: *mut SegmentedTable_JSDispatchEntry_536870912_FreelistHead =
            __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_78bc5(&raw mut parts);
        Self::Extend(this, space, *segment, *freelist_head);
        __Cr_optional_FreelistHead_7a438::new_FreelistHead_ref_0(*freelist_head)
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn TryExtend(
        this: *mut Self,
        space: *mut ExternalEntityTable_cae5_Space,
    ) -> __Cr_optional_FreelistHead_13bc8 {
        // The caller must lock the space's mutex before extending it.
        if ExternalEntityTable_cae5_Space::is_internal_read_only_space(space) {
            let next_segment_base = SegmentedTableBase::AllocateReadOnlySegment(&raw mut (*this).base.base);
            let next_segment = SegmentedTable_6649_Segment::From(next_segment_base);
            let _cmp = CmpLTImpl_u32_u32(next_segment.last_entry(), Self::kEndOfReadOnlyIndex);
            rt::check!(_cmp, V8_Fatal, c"next_segment.last_entry() < kEndOfReadOnlyIndex");
            let freelist = SegmentedTable_6649::InitializeFreeList(this as *mut SegmentedTable_6649, next_segment);
            Self::Extend(this, space, next_segment, freelist);
            return __Cr_optional_FreelistHead_13bc8::new_FreelistHead_0(freelist);
        }
        // Allocate the new segment.
        let mut extended = SegmentedTable_6649::TryAllocateAndInitializeSegment(this as *mut SegmentedTable_6649);
        if !extended.to_bool() {
            return __Cr_optional_FreelistHead_13bc8::new();
        }
        let mut parts = *__Cr_optional_pair_Segment_FreelistHead_5b87a::op_deref(&raw mut extended);
        let segment: *mut SegmentedTable_6649_Segment =
            __Cr_get_0_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_a00d1(&raw mut parts);
        let freelist_head: *mut SegmentedTable_6649_FreelistHead =
            __Cr_get_1_Segment_FreelistHead_pair_Segment_FreelistHead_ref_610_dc49c(&raw mut parts);
        Self::Extend(this, space, *segment, *freelist_head);
        __Cr_optional_FreelistHead_13bc8::new_FreelistHead_ref_0(*freelist_head)
    }
}

impl ExternalEntityTable_3b21 {
    pub unsafe fn Extend(
        this: *mut Self,
        space: *mut ExternalEntityTable_3b21_Space,
        segment: SegmentedTable_f810_Segment,
        freelist: SegmentedTable_f810_FreelistHead,
    ) {
        // The caller must lock the space's mutex before extending it.
        __Cr_set_Segment_bc791::insert(&raw mut (*space).segments_, &raw const segment);
        rt::check!(
            SegmentedTableBase::kUseContiguousMemory || segment.base.number() != 0,
            V8_Fatal,
            c"!ExternalEntityTable::kUseContiguousMemory implies segment.number() != 0"
        );
        // This must be a release store to prevent reordering of earlier stores to
        // the freelist (for example during initialization of the segment) from being
        // reordered past this store. See AllocateEntry() for more details.
        __Cr___atomic_base_FreelistHead_0_a99c2::store(
            &raw mut (*space).freelist_head_.base,
            freelist,
            memory_order_release,
        );
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn Extend(
        this: *mut Self,
        space: *mut ExternalEntityTable_787a_Space,
        segment: SegmentedTable_63dc_Segment,
        freelist: SegmentedTable_63dc_FreelistHead,
    ) {
        // The caller must lock the space's mutex before extending it.
        __Cr_set_Segment_6c00f::insert(&raw mut (*space).segments_, &raw const segment);
        rt::check!(
            SegmentedTableBase::kUseContiguousMemory || segment.base.number() != 0,
            V8_Fatal,
            c"!ExternalEntityTable::kUseContiguousMemory implies segment.number() != 0"
        );
        // This must be a release store to prevent reordering of earlier stores to
        // the freelist (for example during initialization of the segment) from being
        // reordered past this store. See AllocateEntry() for more details.
        __Cr___atomic_base_FreelistHead_0_a5c3a::store(
            &raw mut (*space).freelist_head_.base,
            freelist,
            memory_order_release,
        );
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn Extend(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
        segment: SegmentedTable_JSDispatchEntry_536870912_Segment,
        freelist: SegmentedTable_JSDispatchEntry_536870912_FreelistHead,
    ) {
        // The caller must lock the space's mutex before extending it.
        __Cr_set_Segment_8024b::insert(&raw mut (*space).segments_, &raw const segment);
        rt::check!(
            SegmentedTableBase::kUseContiguousMemory || segment.base.number() != 0,
            V8_Fatal,
            c"!ExternalEntityTable::kUseContiguousMemory implies segment.number() != 0"
        );
        // This must be a release store to prevent reordering of earlier stores to
        // the freelist (for example during initialization of the segment) from being
        // reordered past this store. See AllocateEntry() for more details.
        __Cr___atomic_base_FreelistHead_0_f9213::store(
            &raw mut (*space).freelist_head_.base,
            freelist,
            memory_order_release,
        );
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn Extend(
        this: *mut Self,
        space: *mut ExternalEntityTable_cae5_Space,
        segment: SegmentedTable_6649_Segment,
        freelist: SegmentedTable_6649_FreelistHead,
    ) {
        // The caller must lock the space's mutex before extending it.
        __Cr_set_Segment_918ac::insert(&raw mut (*space).segments_, &raw const segment);
        rt::check!(
            SegmentedTableBase::kUseContiguousMemory || segment.base.number() != 0,
            V8_Fatal,
            c"!ExternalEntityTable::kUseContiguousMemory implies segment.number() != 0"
        );
        // This must be a release store to prevent reordering of earlier stores to
        // the freelist (for example during initialization of the segment) from being
        // reordered past this store. See AllocateEntry() for more details.
        __Cr___atomic_base_FreelistHead_0_e805e::store(
            &raw mut (*space).freelist_head_.base,
            freelist,
            memory_order_release,
        );
    }

    pub unsafe fn GenericSweep(this: *mut Self, space: *mut ExternalEntityTable_cae5_Space) -> u32 {
        Self::GenericSweep_Lambda(this, space, ExternalEntityTable_cae5_GenericSweep_Lambda { _empty: 0 })
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_cae5_GenericSweep_Lambda {
    pub _empty: u8,
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn GenericSweep_Lambda(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
        callback: MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        __Cr___atomic_base_FreelistHead_0_f9213::store(
            &raw mut (*space).freelist_head_.base,
            Self::kEntryAllocationIsForbiddenMarker,
            memory_order_relaxed,
        );
        // Here we can iterate over the segments collection without taking a lock
        // because no other thread can currently allocate entries in this space.
        let mut current_freelist_head: u32 = 0;
        let mut current_freelist_length: u32 = 0;
        let mut segments_to_deallocate = __Cr_vector_Segment_ad8aa::new();
        let _segments_to_deallocate = rt::guard(&raw mut segments_to_deallocate);
        let range_1 = base_Reversed_set_Segment_set_Segment_ref_104_3deef(&raw mut (*space).segments_);
        let mut begin_1: reverse_iterator_d50b = range_1.begin();
        let end_1: reverse_iterator_d50b = range_1.end();
        while op_ne_a03a(begin_1, end_1) {
            {
                let segment = *begin_1.op_deref();
                // Remember the state of the freelist before this segment in case this
                // segment turns out to be completely empty and we deallocate it.
                let previous_freelist_head = current_freelist_head;
                let previous_freelist_length = current_freelist_length;
                // Process every entry in this segment, again going top to bottom.
                let mut write_range = rt::room!(SegmentedTable_JSDispatchEntry_536870912_WritableRange);
                SegmentedTable_JSDispatchEntry_536870912::GetWritableRange(
                    &raw mut write_range,
                    this as *mut SegmentedTable_JSDispatchEntry_536870912,
                    segment,
                );
                let _write_range = rt::guard(&raw mut write_range);
                let mut it = SegmentedTable_JSDispatchEntry_536870912_WritableRange::rbegin(&raw const write_range);
                while __Cr_op_ne_WriteIterator_WriteIterator_reverse_iterator_WriteIterator_ref_reverse_iter_a34f7(
                    it.base,
                    SegmentedTable_JSDispatchEntry_536870912_WritableRange::rend(&raw const write_range).base,
                ) {
                    if !JSDispatchEntry::IsMarked(it.base.op_arrow()) {
                        JSDispatchEntry::MakeFreelistEntry(it.base.op_arrow(), current_freelist_head);
                        current_freelist_head = it.index();
                        current_freelist_length = current_freelist_length.wrapping_add(1);
                    } else {
                        MarkCompactCollector_ClearNonLiveReferences_Lambda_call_Lambda_2934::call(
                            &raw const callback,
                            it.base.op_deref(),
                        );
                        JSDispatchEntry::Unmark(it.base.op_arrow());
                    }
                    __Cr_reverse_iterator_WriteIterator_0a7da::op_inc(&raw mut it.base);
                }
                // If a segment is completely empty, free it.
                let free_entries: u32 = current_freelist_length.wrapping_sub(previous_freelist_length);
                let segment_is_empty: bool = free_entries as usize == Self::kEntriesPerSegment;
                if segment_is_empty && segment.base.number() as usize >= Self::kNumReadOnlySegments {
                    __Cr_vector_Segment_ad8aa::push_back(&raw mut segments_to_deallocate, &raw const segment);
                    // Restore the state of the freelist before this segment.
                    current_freelist_head = previous_freelist_head;
                    current_freelist_length = previous_freelist_length;
                }
            }
            reverse_iterator_d50b::op_inc(&raw mut begin_1);
        }
        // We cannot remove the segments while iterating over the segments set, so
        // defer that until now.
        for segment in rt::values(
            __Cr_vector_Segment_ad8aa::begin(&raw mut segments_to_deallocate).__i_,
            __Cr_vector_Segment_ad8aa::end(&raw mut segments_to_deallocate).__i_,
        ) {
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base, segment.base);
            __Cr_set_Segment_8024b::erase(&raw mut (*space).segments_, &raw const segment);
        }
        let new_freelist = SegmentedTable_JSDispatchEntry_536870912_FreelistHead::new_u32(
            current_freelist_head,
            current_freelist_length,
        );
        __Cr___atomic_base_FreelistHead_0_f9213::store(
            &raw mut (*space).freelist_head_.base,
            new_freelist,
            memory_order_release,
        );
        let num_live_entries: u32 =
            ExternalEntityTable_JSDispatchEntry_536870912_Space::capacity(space).wrapping_sub(current_freelist_length);
        num_live_entries
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn GenericSweep_Lambda(
        this: *mut Self,
        space: *mut ExternalEntityTable_cae5_Space,
        callback: ExternalEntityTable_cae5_GenericSweep_Lambda,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        __Cr___atomic_base_FreelistHead_0_e805e::store(
            &raw mut (*space).freelist_head_.base,
            Self::kEntryAllocationIsForbiddenMarker,
            memory_order_relaxed,
        );
        // Here we can iterate over the segments collection without taking a lock
        // because no other thread can currently allocate entries in this space.
        let mut current_freelist_head: u32 = 0;
        let mut current_freelist_length: u32 = 0;
        let mut segments_to_deallocate = __Cr_vector_Segment_33801::new();
        let _segments_to_deallocate = rt::guard(&raw mut segments_to_deallocate);
        let range_1 = base_Reversed_set_Segment_set_Segment_ref_104_e0fad(&raw mut (*space).segments_);
        let mut begin_1: reverse_iterator_d629 = range_1.begin();
        let end_1: reverse_iterator_d629 = range_1.end();
        while op_ne_b235(begin_1, end_1) {
            {
                let segment = *begin_1.op_deref();
                // Remember the state of the freelist before this segment in case this
                // segment turns out to be completely empty and we deallocate it.
                let previous_freelist_head = current_freelist_head;
                let previous_freelist_length = current_freelist_length;
                // Process every entry in this segment, again going top to bottom.
                let mut write_range = rt::room!(SegmentedTable_6649_WritableRange);
                SegmentedTable_6649::GetWritableRange(&raw mut write_range, this as *mut SegmentedTable_6649, segment);
                let mut it = SegmentedTable_6649_WritableRange::rbegin(&raw const write_range);
                while __Cr_op_ne_WriteIterator_WriteIterator_reverse_iterator_WriteIterator_ref_reverse_iter_7f4be(
                    it.base,
                    SegmentedTable_6649_WritableRange::rend(&raw const write_range).base,
                ) {
                    if !TrustedPointerTableEntry::IsMarked(it.base.op_arrow()) {
                        TrustedPointerTableEntry::MakeFreelistEntry(it.base.op_arrow(), current_freelist_head);
                        current_freelist_head = it.index();
                        current_freelist_length = current_freelist_length.wrapping_add(1);
                    } else {
                        TrustedPointerTableEntry::Unmark(it.base.op_arrow());
                    }
                    __Cr_reverse_iterator_WriteIterator_1bd15::op_inc(&raw mut it.base);
                }
                // If a segment is completely empty, free it.
                let free_entries: u32 = current_freelist_length.wrapping_sub(previous_freelist_length);
                let segment_is_empty: bool = free_entries as usize == Self::kEntriesPerSegment;
                if segment_is_empty && segment.base.number() as usize >= Self::kNumReadOnlySegments {
                    __Cr_vector_Segment_33801::push_back(&raw mut segments_to_deallocate, &raw const segment);
                    // Restore the state of the freelist before this segment.
                    current_freelist_head = previous_freelist_head;
                    current_freelist_length = previous_freelist_length;
                }
            }
            reverse_iterator_d629::op_inc(&raw mut begin_1);
        }
        // We cannot remove the segments while iterating over the segments set, so
        // defer that until now.
        for segment in rt::values(
            __Cr_vector_Segment_33801::begin(&raw mut segments_to_deallocate).__i_,
            __Cr_vector_Segment_33801::end(&raw mut segments_to_deallocate).__i_,
        ) {
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base, segment.base);
            __Cr_set_Segment_918ac::erase(&raw mut (*space).segments_, &raw const segment);
        }
        let new_freelist = SegmentedTable_6649_FreelistHead::new_u32(current_freelist_head, current_freelist_length);
        __Cr___atomic_base_FreelistHead_0_e805e::store(
            &raw mut (*space).freelist_head_.base,
            new_freelist,
            memory_order_release,
        );
        let num_live_entries: u32 =
            ExternalEntityTable_cae5_Space::capacity(space).wrapping_sub(current_freelist_length);
        num_live_entries
    }
}

impl ExternalEntityTable_3b21 {
    pub unsafe fn IterateEntriesIn_Lambda(
        this: *mut Self,
        space: *mut ExternalEntityTable_3b21_Space,
        callback: CppHeapPointerTable_Verify_Lambda,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let range_1: *mut __Cr_set_Segment_bc791 = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_bc791::begin(range_1);
        let end_1 = __Cr_set_Segment_bc791::end(range_1);
        while op_ne___tree_const_iterator_Segment_0c68_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_0c68::op_deref(&raw const begin_1);
            let mut i: u32 = segment.first_entry();
            while i <= segment.last_entry() {
                CppHeapPointerTable_Verify_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_0c68::op_inc(&raw mut begin_1);
        }
    }
}

impl ExternalEntityTable_787a {
    pub unsafe fn IterateEntriesIn_Lambda(
        this: *mut Self,
        space: *mut ExternalEntityTable_787a_Space,
        callback: ExternalPointerTable_Verify_Lambda,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let range_1: *mut __Cr_set_Segment_6c00f = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_6c00f::begin(range_1);
        let end_1 = __Cr_set_Segment_6c00f::end(range_1);
        while op_ne___tree_const_iterator_Segment_007c_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_007c::op_deref(&raw const begin_1);
            let mut i: u32 = segment.first_entry();
            while i <= segment.last_entry() {
                ExternalPointerTable_Verify_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_007c::op_inc(&raw mut begin_1);
        }
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_dd64b(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
        callback: internal_JSDispatchTable_IterateActiveEntriesIn_Lambda_Lambda_454_2886c,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let range_1: *mut __Cr_set_Segment_8024b = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_8024b::begin(range_1);
        let end_1 = __Cr_set_Segment_8024b::end(range_1);
        while op_ne___tree_const_iterator_Segment_0f25_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_0f25::op_deref(&raw const begin_1);
            let mut i: u32 = segment.first_entry();
            while i <= segment.last_entry() {
                internal_JSDispatchTable_IterateActiveEntriesIn_Lambda_Lambda_454_2886c::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_0f25::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_eed16(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
        callback: internal_JSDispatchTable_IterateActiveEntriesIn_Lambda_Lambda_454_b6ed6,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let range_1: *mut __Cr_set_Segment_8024b = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_8024b::begin(range_1);
        let end_1 = __Cr_set_Segment_8024b::end(range_1);
        while op_ne___tree_const_iterator_Segment_0f25_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_0f25::op_deref(&raw const begin_1);
            let mut i: u32 = segment.first_entry();
            while i <= segment.last_entry() {
                internal_JSDispatchTable_IterateActiveEntriesIn_Lambda_Lambda_454_b6ed6::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_0f25::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_d6375(
        this: *mut Self,
        space: *mut ExternalEntityTable_JSDispatchEntry_536870912_Space,
        callback: JSDispatchTable_Verify_Lambda,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let range_1: *mut __Cr_set_Segment_8024b = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_8024b::begin(range_1);
        let end_1 = __Cr_set_Segment_8024b::end(range_1);
        while op_ne___tree_const_iterator_Segment_0f25_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_0f25::op_deref(&raw const begin_1);
            let mut i: u32 = segment.first_entry();
            while i <= segment.last_entry() {
                JSDispatchTable_Verify_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_0f25::op_inc(&raw mut begin_1);
        }
    }
}

impl ExternalEntityTable_cae5 {
    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_0d8e8(
        this: *mut Self,
        space: *mut ExternalEntityTable_cae5_Space,
        callback: TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let range_1: *mut __Cr_set_Segment_918ac = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_918ac::begin(range_1);
        let end_1 = __Cr_set_Segment_918ac::end(range_1);
        while op_ne___tree_const_iterator_Segment_12e2_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_12e2::op_deref(&raw const begin_1);
            let mut i: u32 = segment.first_entry();
            while i <= segment.last_entry() {
                TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_12e2::op_inc(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_1e2cd(
        this: *mut Self,
        space: *mut ExternalEntityTable_cae5_Space,
        callback: TrustedPointerTable_Verify_Lambda,
    ) {
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*space).mutex_));
        let range_1: *mut __Cr_set_Segment_918ac = &raw mut (*space).segments_;
        let mut begin_1 = __Cr_set_Segment_918ac::begin(range_1);
        let end_1 = __Cr_set_Segment_918ac::end(range_1);
        while op_ne___tree_const_iterator_Segment_12e2_ref(begin_1, end_1) {
            let segment = *__tree_const_iterator_Segment_12e2::op_deref(&raw const begin_1);
            let mut i: u32 = segment.first_entry();
            while i <= segment.last_entry() {
                TrustedPointerTable_Verify_Lambda::call(&raw const callback, i);
                i = i.wrapping_add(1);
            }
            __tree_const_iterator_Segment_12e2::op_inc(&raw mut begin_1);
        }
    }
}

// *
// A thread-safe table with a fixed maximum size for storing references to
// objects located outside of the sandbox.
//
// An external entity table provides the basic mechanisms to ensure
// safe access to objects located outside the sandbox, but referenced
// from within it. When an external entity table is used, objects located
// inside the sandbox reference outside objects through indices into the table.
//
// The ExternalEntityTable class should be seen an an incomplete class that
// needs to be extended by a concrete implementation class, such as the
// ExternalPointerTable class, as it is lacking some functionality. In
// particular, while the ExternalEntityTable implements basic table memory
// management as well as entry allocation routines, it does not implement any
// logic for reclaiming entries such as garbage collection. This must be done
// by the child classes.
//
// For the purpose of memory management, the table is partitioned into Segments
// (for example 64kb memory chunks) that are grouped together in "Spaces". All
// segments in a space share a freelist, and so entry allocation and garbage
// collection happen on the level of spaces.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_3b21 {
    pub base: SegmentedTable_f810,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_787a {
    pub base: SegmentedTable_63dc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_JSDispatchEntry_536870912 {
    pub base: SegmentedTable_JSDispatchEntry_536870912,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_cae5 {
    pub base: SegmentedTable_6649,
}

impl ExternalEntityTable_3b21 {
    pub const kSegmentSize: usize = SegmentedTableBase::kSegmentSize;
}

impl ExternalEntityTable_787a {
    pub const kSegmentSize: usize = SegmentedTableBase::kSegmentSize;
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub const kSegmentSize: usize = SegmentedTableBase::kSegmentSize;
}

impl ExternalEntityTable_cae5 {
    pub const kSegmentSize: usize = SegmentedTableBase::kSegmentSize;
}

impl ExternalEntityTable_3b21 {
    pub const kEntriesPerSegment: usize = SegmentedTable_f810::kEntriesPerSegment;
}

impl ExternalEntityTable_787a {
    pub const kEntriesPerSegment: usize = SegmentedTable_63dc::kEntriesPerSegment;
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub const kEntriesPerSegment: usize = SegmentedTable_JSDispatchEntry_536870912::kEntriesPerSegment;
}

impl ExternalEntityTable_cae5 {
    pub const kEntriesPerSegment: usize = SegmentedTable_6649::kEntriesPerSegment;
}

impl ExternalEntityTable_3b21 {
    pub const kEntrySize: usize = SegmentedTable_f810::kEntrySize as usize;
}

impl ExternalEntityTable_787a {
    pub const kEntrySize: usize = SegmentedTable_63dc::kEntrySize as usize;
}

impl ExternalEntityTable_3b21 {
    pub const kNumReadOnlySegments: usize = (64 * KB) as usize / Self::kSegmentSize;
}

impl ExternalEntityTable_787a {
    pub const kNumReadOnlySegments: usize = (64 * KB) as usize / Self::kSegmentSize;
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub const kNumReadOnlySegments: usize = (64 * KB) as usize / Self::kSegmentSize;
}

impl ExternalEntityTable_cae5 {
    pub const kNumReadOnlySegments: usize = (64 * KB) as usize / Self::kSegmentSize;
}

// A collection of segments in an external entity table.
//
// For the purpose of memory management, a table is partitioned into segments
// of a fixed size (e.g. 64kb). A Space is a collection of segments that all
// share the same freelist. As such, entry allocation and freeing (e.g.
// through garbage collection) all happen on the level of spaces.
//
// Spaces allow implementing features such as:
// * Young generation GC support (a separate space is used for all entries
//   belonging to the young generation)
// * Having double-width entries in a table (a dedicated space is used that
//   contains only double-width entries)
// * Sharing one table between multiple isolates that perform GC independently
//   (each Isolate owns one space)
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_3b21_Space {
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_787a_Space {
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_JSDispatchEntry_536870912_Space {
    // The freelist used by this space.
    // This contains both the index of the first entry in the freelist and the
    // total length of the freelist as both values need to be updated together
    // in a single atomic operation to stay consistent in the case of concurrent
    // entry allocations.
    pub freelist_head_: __Cr_atomic_FreelistHead_5eed6,
    // The collection of segments belonging to this space.
    pub segments_: __Cr_set_Segment_8024b,
    // Whether this is the internal RO space, which has special semantics:
    // - read-only page permissions after initialization,
    // - the space is not swept since slots are live by definition,
    // - contains exactly one segment, located at offset 0, and
    // - the segment's lifecycle is managed by `owning_table_`.
    pub is_internal_read_only_space_: bool,
    // Mutex guarding access to the segments_ set.
    pub mutex_: Mutex,
    pub allocate_black_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTable_cae5_Space {
    // The freelist used by this space.
    // This contains both the index of the first entry in the freelist and the
    // total length of the freelist as both values need to be updated together
    // in a single atomic operation to stay consistent in the case of concurrent
    // entry allocations.
    pub freelist_head_: __Cr_atomic_FreelistHead_8cadf,
    // The collection of segments belonging to this space.
    pub segments_: __Cr_set_Segment_918ac,
    // Whether this is the internal RO space, which has special semantics:
    // - read-only page permissions after initialization,
    // - the space is not swept since slots are live by definition,
    // - contains exactly one segment, located at offset 0, and
    // - the segment's lifecycle is managed by `owning_table_`.
    pub is_internal_read_only_space_: bool,
    // Mutex guarding access to the segments_ set.
    pub mutex_: Mutex,
    pub allocate_black_: bool,
}

impl ExternalEntityTable_3b21_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).freelist_head_ = __Cr_atomic_FreelistHead_6f2f9::new(SegmentedTable_f810_FreelistHead::new());
        __Cr_set_Segment_bc791::ctor(&raw mut (*this).segments_);
        (*this).is_internal_read_only_space_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).allocate_black_ = false;
    }
}

impl ExternalEntityTable_787a_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).freelist_head_ = __Cr_atomic_FreelistHead_0e9c1::new(SegmentedTable_63dc_FreelistHead::new());
        __Cr_set_Segment_6c00f::ctor(&raw mut (*this).segments_);
        (*this).is_internal_read_only_space_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).allocate_black_ = false;
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).freelist_head_ =
            __Cr_atomic_FreelistHead_5eed6::new(SegmentedTable_JSDispatchEntry_536870912_FreelistHead::new());
        __Cr_set_Segment_8024b::ctor(&raw mut (*this).segments_);
        (*this).is_internal_read_only_space_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).allocate_black_ = false;
    }
}

impl ExternalEntityTable_cae5_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).freelist_head_ = __Cr_atomic_FreelistHead_8cadf::new(SegmentedTable_6649_FreelistHead::new());
        __Cr_set_Segment_918ac::ctor(&raw mut (*this).segments_);
        (*this).is_internal_read_only_space_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
        (*this).allocate_black_ = false;
    }
}

impl ExternalEntityTable_3b21_Space {
    // Returns the current capacity of this space.
    // The capacity of a space is the total number of entries it can contain.
    // The caller must lock the mutex.
    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> u32 {
        Self::num_segments(this).wrapping_mul(ExternalEntityTable_3b21::kEntriesPerSegment as u32)
    }
}

impl ExternalEntityTable_787a_Space {
    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> u32 {
        Self::num_segments(this).wrapping_mul(ExternalEntityTable_787a::kEntriesPerSegment as u32)
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912_Space {
    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> u32 {
        Self::num_segments(this).wrapping_mul(ExternalEntityTable_JSDispatchEntry_536870912::kEntriesPerSegment as u32)
    }
}

impl ExternalEntityTable_cae5_Space {
    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> u32 {
        Self::num_segments(this).wrapping_mul(ExternalEntityTable_cae5::kEntriesPerSegment as u32)
    }
}

impl ExternalEntityTable_3b21_Space {
    // Whether this space is attached to a table's internal read-only segment.
    #[inline]
    pub unsafe fn is_internal_read_only_space(this: *const Self) -> bool { (*this).is_internal_read_only_space_ }
}

impl ExternalEntityTable_787a_Space {
    #[inline]
    pub unsafe fn is_internal_read_only_space(this: *const Self) -> bool { (*this).is_internal_read_only_space_ }
}

impl ExternalEntityTable_JSDispatchEntry_536870912_Space {
    #[inline]
    pub unsafe fn is_internal_read_only_space(this: *const Self) -> bool { (*this).is_internal_read_only_space_ }
}

impl ExternalEntityTable_cae5_Space {
    #[inline]
    pub unsafe fn is_internal_read_only_space(this: *const Self) -> bool { (*this).is_internal_read_only_space_ }
}

impl ExternalEntityTable_3b21_Space {
    #[inline]
    pub unsafe fn allocate_black(this: *mut Self) -> bool { (*this).allocate_black_ }
}

impl ExternalEntityTable_787a_Space {
    #[inline]
    pub unsafe fn allocate_black(this: *mut Self) -> bool { (*this).allocate_black_ }
}

impl ExternalEntityTable_JSDispatchEntry_536870912_Space {
    #[inline]
    pub unsafe fn allocate_black(this: *mut Self) -> bool { (*this).allocate_black_ }
}

impl ExternalEntityTable_cae5_Space {
    #[inline]
    pub unsafe fn allocate_black(this: *mut Self) -> bool { (*this).allocate_black_ }
}

impl ExternalEntityTable_3b21_Space {
    #[inline]
    pub unsafe fn set_allocate_black(this: *mut Self, allocate_black: bool) {
        (*this).allocate_black_ = allocate_black;
    }
}

impl ExternalEntityTable_787a_Space {
    #[inline]
    pub unsafe fn set_allocate_black(this: *mut Self, allocate_black: bool) {
        (*this).allocate_black_ = allocate_black;
    }
}

impl ExternalEntityTable_JSDispatchEntry_536870912_Space {
    #[inline]
    pub unsafe fn set_allocate_black(this: *mut Self, allocate_black: bool) {
        (*this).allocate_black_ = allocate_black;
    }
}

impl ExternalEntityTable_cae5_Space {
    #[inline]
    pub unsafe fn set_allocate_black(this: *mut Self, allocate_black: bool) {
        (*this).allocate_black_ = allocate_black;
    }
}

impl ExternalEntityTable_3b21 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTable_f810::new() } }
}

impl ExternalEntityTable_787a {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTable_63dc::new() } }
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTable_JSDispatchEntry_536870912::new() } }
}

impl ExternalEntityTable_cae5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTable_6649::new() } }
}

impl ExternalEntityTable_3b21 {
    // Marker value for the freelist_head_ member to indicate that entry
    // allocation is currently forbidden, for example because the table is being
    // swept as part of a mark+sweep garbage collection. This value should never
    // occur as freelist_head_ value during normal operations and should be easy
    // to recognize.
    pub const kEntryAllocationIsForbiddenMarker: SegmentedTable_f810_FreelistHead =
        SegmentedTable_f810_FreelistHead { next_: u32::MAX, length_: u32::MAX };
}

impl ExternalEntityTable_787a {
    pub const kEntryAllocationIsForbiddenMarker: SegmentedTable_63dc_FreelistHead =
        SegmentedTable_63dc_FreelistHead { next_: u32::MAX, length_: u32::MAX };
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub const kEntryAllocationIsForbiddenMarker: SegmentedTable_JSDispatchEntry_536870912_FreelistHead =
        SegmentedTable_JSDispatchEntry_536870912_FreelistHead { next_: u32::MAX, length_: u32::MAX };
}

impl ExternalEntityTable_cae5 {
    pub const kEntryAllocationIsForbiddenMarker: SegmentedTable_6649_FreelistHead =
        SegmentedTable_6649_FreelistHead { next_: u32::MAX, length_: u32::MAX };
}

impl ExternalEntityTable_3b21 {
    pub const kTagAndMarkBitMask: usize = CppHeapPointerTableEntry::kTagAndMarkBitMask;
}

impl ExternalEntityTable_787a {
    pub const kTagAndMarkBitMask: usize = ExternalPointerTableEntry::kTagAndMarkBitMask;
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub const kTagAndMarkBitMask: usize = JSDispatchEntry::kTagAndMarkBitMask;
}

impl ExternalEntityTable_cae5 {
    pub const kTagAndMarkBitMask: usize = TrustedPointerTableEntry::kTagAndMarkBitMask;
}

impl ExternalEntityTable_787a {
    pub const kInternalNullEntryIndex: u32 = 0;
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub const kInternalNullEntryIndex: u32 = 0;
}

impl ExternalEntityTable_cae5 {
    pub const kInternalNullEntryIndex: u32 = 0;
}

impl ExternalEntityTable_3b21 {
    pub const kEndOfReadOnlyIndex: u32 = (Self::kEntriesPerSegment * Self::kNumReadOnlySegments) as u32;
}

impl ExternalEntityTable_787a {
    pub const kEndOfReadOnlyIndex: u32 = (Self::kEntriesPerSegment * Self::kNumReadOnlySegments) as u32;
}

impl ExternalEntityTable_JSDispatchEntry_536870912 {
    pub const kEndOfReadOnlyIndex: u32 = (Self::kEntriesPerSegment * Self::kNumReadOnlySegments) as u32;
}

impl ExternalEntityTable_cae5 {
    pub const kEndOfReadOnlyIndex: u32 = (Self::kEntriesPerSegment * Self::kNumReadOnlySegments) as u32;
}
