// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/external-pointer-table-inl.h, src/sandbox/external-pointer-table.cc, src/sandbox/external-pointer-table.h

use crate::include::v8_internal::{
    ExternalPointerTag, IsManagedExternalPointerType, kExternalPointerEvacuationEntryTag, kExternalPointerFreeEntryTag,
    kExternalPointerIndexShift, kExternalPointerMarkBit, kExternalPointerPayloadMask, kExternalPointerTagMask,
    kExternalPointerTagShift, kExternalPointerZappedEntryTag, kNullAddress, kNullExternalPointerHandle,
};
use crate::lib::__atomic::memory_order::{
    memory_order_acq_rel, memory_order_acquire, memory_order_relaxed, memory_order_release,
};
use crate::lib::__vector::vector::vector_usize;
use crate::src::base::atomic_utils::AsAtomic32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::MutexGuard;
use crate::src::copies::base::logging::CmpEQImpl_u32_u32;
use crate::src::copies::include::v8_internal::ExternalPointerTagRange;
use crate::src::copies::lib::__atomic::atomic::{__Cr___atomic_base_FreelistHead_0_a5c3a, __atomic_base_42d4, atomic_26d2};
use crate::src::copies::lib::__iterator::reverse_iterator::{op_ne_213d, reverse_iterator_6fff};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_Stream_ptr, op_eq___wrap_iter_Stream_ptr_ref};
use crate::src::copies::lib::__optional::optional::{
    optional_DisallowSandboxAccess, optional_pair_Segment_CompactionResult, optional_u32,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Segment_1f246, vector_ExternalPointerRegistryEntry, vector_Stream,
};
use crate::src::copies::lib::set::{__Cr_set_Segment_6c00f, swap_Segment_92de};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::read_only_spaces::ReadOnlyArtifacts;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::sandbox::compactible_external_entity_table::{
    CompactibleExternalEntityTable_d881, CompactibleExternalEntityTable_d881_CompactionResult,
    CompactibleExternalEntityTable_d881_Space, EvacuateMarkMode, evacuate_mark_mode,
};
use crate::src::sandbox::external_entity_table::{ExternalEntityTable_787a, ExternalEntityTable_787a_Space};
use crate::src::sandbox::segmented_table::{
    SegmentedTableBase, SegmentedTableBase_UnsealReadOnlySegmentScope, SegmentedTable_63dc,
    SegmentedTable_63dc_FreelistHead,
};
use crate::src::sandbox::tagged_payload::TaggedPayload_c6e9;

impl ExternalPointerTableEntry {
    #[inline]
    pub unsafe fn MakeExternalPointerEntry(
        this: *mut Self,
        value: usize,
        tag: ExternalPointerTag,
        mark_as_alive: bool,
    ) {
        let mut new_payload = TaggedPayload_c6e9::new(value, tag);
        if mark_as_alive {
            TaggedPayload_c6e9::SetMarkBit(&raw mut new_payload);
        }
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_release);
    }

    #[inline]
    pub unsafe fn GetExternalPointer(this: *const Self, tag_range: ExternalPointerTagRange) -> usize {
        let payload = __atomic_base_42d4::load(&raw const (*this).payload_.base, memory_order_acquire);
        payload.Untag_ExternalPointerTagRange(tag_range)
    }

    #[inline]
    pub unsafe fn HasExternalPointer(this: *const Self, tag_range: ExternalPointerTagRange) -> bool {
        let payload = __atomic_base_42d4::load(&raw const (*this).payload_.base, memory_order_relaxed);
        payload.IsTaggedWithTagIn(tag_range)
    }

    #[inline]
    pub unsafe fn ExchangeExternalPointer(this: *mut Self, value: usize, tag: ExternalPointerTag) -> usize {
        let mut old_payload = __atomic_base_42d4::load(&raw const (*this).payload_.base, memory_order_relaxed);
        loop {
            let mut new_payload = TaggedPayload_c6e9::new(value, tag);
            if old_payload.HasMarkBitSet() {
                TaggedPayload_c6e9::SetMarkBit(&raw mut new_payload);
            }
            if __atomic_base_42d4::compare_exchange_weak_memory_order(
                &raw mut (*this).payload_.base,
                &raw mut old_payload,
                new_payload,
                memory_order_release,
                memory_order_relaxed,
            ) {
                return old_payload.Untag(tag);
            }
        }
    }

    #[inline]
    pub unsafe fn SetExternalPointer(this: *mut Self, value: usize, tag: ExternalPointerTag) {
        Self::ExchangeExternalPointer(this, value, tag);
    }

    #[inline]
    pub unsafe fn GetExternalPointerTag(this: *const Self) -> ExternalPointerTag {
        let payload = __atomic_base_42d4::load(&raw const (*this).payload_.base, memory_order_relaxed);
        payload.ExtractTag()
    }

    #[inline]
    pub unsafe fn ExtractManagedResourceOrNull(this: *const Self) -> usize {
        let payload = __atomic_base_42d4::load(&raw const (*this).payload_.base, memory_order_relaxed);
        let tag: ExternalPointerTag = payload.ExtractTag();
        if IsManagedExternalPointerType(ExternalPointerTagRange::new(tag)) {
            return payload.Untag(tag);
        }
        kNullAddress
    }

    #[inline]
    pub unsafe fn MakeZappedEntry(this: *mut Self) {
        let new_payload = TaggedPayload_c6e9::new(kNullAddress, kExternalPointerZappedEntryTag);
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        // The next freelist entry is stored in the lower bits of the entry.
        let new_payload = TaggedPayload_c6e9::new(next_entry_index as usize, kExternalPointerFreeEntryTag);
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> optional_u32 {
        let payload = __atomic_base_42d4::load(&raw const (*this).payload_.base, memory_order_relaxed);
        payload.ExtractFreelistLink()
    }

    #[inline]
    pub unsafe fn Mark(this: *mut Self, tag_range: ExternalPointerTagRange) -> bool {
        let mut old_payload = __atomic_base_42d4::load(&raw const (*this).payload_.base, memory_order_relaxed);
        loop {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(old_payload.IsTaggedWithTagIn(tag_range), V8_Fatal, c"old_payload.IsTaggedWithTagIn(tag_range)");
            if old_payload.HasMarkBitSet() {
                return false;
            }
            let mut new_payload = old_payload;
            TaggedPayload_c6e9::SetMarkBit(&raw mut new_payload);
            if __atomic_base_42d4::compare_exchange_weak(
                &raw mut (*this).payload_.base,
                &raw mut old_payload,
                new_payload,
                memory_order_relaxed,
            ) {
                return true;
            }
        }
    }

    #[inline]
    pub unsafe fn MakeEvacuationEntry(this: *mut Self, handle_location: usize) {
        let new_payload = TaggedPayload_c6e9::new(handle_location, kExternalPointerEvacuationEntryTag);
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn Evacuate(this: *mut Self, dest: *mut Self, mode: EvacuateMarkMode) {
        let mut payload = __atomic_base_42d4::load(&raw const (*this).payload_.base, memory_order_relaxed);
        match mode {
            evacuate_mark_mode::kLeaveUnmarked => {
                let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                    &raw mut no_sandbox_access,
                    c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                );
                rt::check!(!payload.HasMarkBitSet(), V8_Fatal, c"!payload.HasMarkBitSet()");
            }
            evacuate_mark_mode::kClearMark => {
                TaggedPayload_c6e9::ClearMarkBit(&raw mut payload);
            }
            _ => {}
        }
        __atomic_base_42d4::store(&raw mut (*dest).payload_.base, payload, memory_order_relaxed);
        // The destination entry takes ownership of the pointer.
        Self::MakeZappedEntry(this);
    }
}

impl ExternalPointerTable {
    #[inline]
    pub unsafe fn Get(this: *const Self, handle: u32, tag_range: ExternalPointerTagRange) -> usize {
        let index = Self::HandleToIndex(handle);
        ExternalPointerTableEntry::GetExternalPointer(
            SegmentedTable_63dc::at_const(&raw const (*this).base.base.base, index),
            tag_range,
        )
    }

    #[inline]
    pub unsafe fn Set(this: *mut Self, handle: u32, value: usize, tag: ExternalPointerTag) {
        let index = Self::HandleToIndex(handle);
        Self::FreeManagedResourceIfPresent(this, index);
        ExternalPointerTableEntry::SetExternalPointer(
            SegmentedTable_63dc::at(&raw mut (*this).base.base.base, index),
            value,
            tag,
        );
    }

    #[inline]
    pub unsafe fn Exchange(this: *mut Self, handle: u32, value: usize, tag: ExternalPointerTag) -> usize {
        let index = Self::HandleToIndex(handle);
        Self::FreeManagedResourceIfPresent(this, index);
        ExternalPointerTableEntry::ExchangeExternalPointer(
            SegmentedTable_63dc::at(&raw mut (*this).base.base.base, index),
            value,
            tag,
        )
    }

    #[inline]
    pub unsafe fn GetTag(this: *const Self, handle: u32) -> ExternalPointerTag {
        let index = Self::HandleToIndex(handle);
        ExternalPointerTableEntry::GetExternalPointerTag(SegmentedTable_63dc::at_const(
            &raw const (*this).base.base.base,
            index,
        ))
    }

    #[inline]
    pub unsafe fn Zap(this: *mut Self, handle: u32) {
        // Zapping the null entry is a nop. This is useful as we reset the handle of
        // managed resources to the kNullExternalPointerHandle when the entry is
        // deleted. See SweepAndCompact.
        if handle == kNullExternalPointerHandle {
            return;
        }
        let index = Self::HandleToIndex(handle);
        ExternalPointerTableEntry::MakeZappedEntry(SegmentedTable_63dc::at(&raw mut (*this).base.base.base, index));
    }

    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        space: *mut ExternalPointerTable_Space,
        initial_value: usize,
        tag: ExternalPointerTag,
    ) -> u32 {
        let index = CompactibleExternalEntityTable_d881::AllocateEntry(
            this as *mut CompactibleExternalEntityTable_d881,
            space as *mut CompactibleExternalEntityTable_d881_Space,
        );
        ExternalPointerTableEntry::MakeExternalPointerEntry(
            SegmentedTable_63dc::at(&raw mut (*this).base.base.base, index),
            initial_value,
            tag,
            ExternalEntityTable_787a_Space::allocate_black(space as *mut ExternalEntityTable_787a_Space),
        );
        let handle = Self::IndexToHandle(index);
        Self::TakeOwnershipOfManagedResourceIfNecessary(this, initial_value, handle, tag);
        handle
    }

    #[inline]
    pub unsafe fn Mark(
        this: *mut Self,
        space: *mut ExternalPointerTable_Space,
        handle: u32,
        handle_location: usize,
        tag_range: ExternalPointerTagRange,
    ) {
        // If the handle is null, it doesn't have an EPT entry; no mark is needed.
        if handle == kNullExternalPointerHandle {
            return;
        }
        let index = Self::HandleToIndex(handle);
        // Bail out in case the entry was already marked.
        if !ExternalPointerTableEntry::Mark(SegmentedTable_63dc::at(&raw mut (*this).base.base.base, index), tag_range)
        {
            return;
        }
        // If the table is being compacted and the entry is inside the evacuation
        // area, then allocate and set up an evacuation entry for it. Only one such
        // entry must exist for any given `handle_location` which is ensured by
        // properly bailing out on marked entries above.
        CompactibleExternalEntityTable_d881::MaybeCreateEvacuationEntry(
            this as *mut CompactibleExternalEntityTable_d881,
            space as *mut CompactibleExternalEntityTable_d881_Space,
            index,
            handle_location,
        );
    }

    #[inline]
    pub unsafe fn Evacuate(
        this: *mut Self,
        from_space: *mut ExternalPointerTable_Space,
        to_space: *mut ExternalPointerTable_Space,
        handle: u32,
        handle_location: usize,
        mode: EvacuateMarkMode,
        tag_range: ExternalPointerTagRange,
    ) -> u32 {
        rt::check!(Self::IsValidHandle(handle), V8_Fatal, c"IsValidHandle(handle)");
        // If the handle is null, it doesn't have an EPT entry; no evacuation is
        // needed.
        if handle == kNullExternalPointerHandle {
            return kNullExternalPointerHandle;
        }
        let from_index = Self::HandleToIndex(handle);
        // The handle may legitimately already point into old space.
        if !ExternalEntityTable_787a_Space::Contains(from_space as *mut ExternalEntityTable_787a_Space, from_index) {
            let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
            optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                &raw mut no_sandbox_access,
                c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
            );
            rt::check!(
                ExternalPointerTableEntry::HasExternalPointer(
                    SegmentedTable_63dc::at(&raw mut (*this).base.base.base, from_index),
                    tag_range
                ),
                V8_Fatal,
                c"at(from_index).HasExternalPointer(tag_range)"
            );
            return handle;
        }
        let mut old_payload = ExternalPointerTableEntry::GetRawPayload(SegmentedTable_63dc::at(
            &raw mut (*this).base.base.base,
            from_index,
        ));
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(old_payload.IsTaggedWithTagIn(tag_range), V8_Fatal, c"old_payload.IsTaggedWithTagIn(tag_range)");
        let to_index = CompactibleExternalEntityTable_d881::AllocateEntry(
            this as *mut CompactibleExternalEntityTable_d881,
            to_space as *mut CompactibleExternalEntityTable_d881_Space,
        );
        let new_handle = Self::IndexToHandle(to_index);
        let zapped_payload = TaggedPayload_c6e9::new(kNullAddress, kExternalPointerZappedEntryTag);
        let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
        optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
            &raw mut no_sandbox_access,
            c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
        );
        rt::check!(
            __atomic_base_42d4::compare_exchange_strong(
                &raw mut (*SegmentedTable_63dc::at(&raw mut (*this).base.base.base, from_index)).payload_.base,
                &raw mut old_payload,
                zapped_payload,
                memory_order_acq_rel
            ),
            V8_Fatal,
            c"at(from_index) .payload_.compare_exchange_strong(old_payload, zapped_payload, std::memory_order_acq_rel)"
        );
        match mode {
            evacuate_mark_mode::kLeaveUnmarked => {
                let mut no_sandbox_access = optional_DisallowSandboxAccess::new();
                optional_DisallowSandboxAccess::__Cr_emplace_i8_array_ref_0_i8_array_ref_467_946bd(
                    &raw mut no_sandbox_access,
                    c"No sandbox access during SBXCHECK".as_ptr() as *const [i8; 34],
                );
                rt::check!(!old_payload.HasMarkBitSet(), V8_Fatal, c"!old_payload.HasMarkBitSet()");
            }
            evacuate_mark_mode::kClearMark => {
                TaggedPayload_c6e9::ClearMarkBit(&raw mut old_payload);
            }
            _ => {}
        }
        ExternalPointerTableEntry::SetRawPayload(
            SegmentedTable_63dc::at(&raw mut (*this).base.base.base, to_index),
            old_payload,
        );
        let addr = ExternalPointerTableEntry::ExtractManagedResourceOrNull(SegmentedTable_63dc::at(
            &raw mut (*this).base.base.base,
            to_index,
        ));
        if addr != 0 {
            let resource = addr as *mut ExternalPointerTable_ManagedResource;
            (*resource).ept_entry_ = new_handle;
        }
        AsAtomic32::Relaxed_Store_u32(handle_location as *mut u32, new_handle);
        new_handle
    }

    // static
    #[inline]
    pub unsafe fn IsValidHandle(handle: u32) -> bool {
        let index: u32 = handle.wrapping_shr(kExternalPointerIndexShift);
        handle == index.wrapping_shl(kExternalPointerIndexShift)
    }

    // static
    #[inline]
    pub unsafe fn HandleToIndex(handle: u32) -> u32 {
        let index: u32 = handle.wrapping_shr(kExternalPointerIndexShift);
        index
    }

    // static
    #[inline]
    pub unsafe fn IndexToHandle(index: u32) -> u32 {
        let handle: u32 = index.wrapping_shl(kExternalPointerIndexShift);
        handle
    }
}

impl ExternalPointerTable_Space {
    #[inline]
    pub unsafe fn NotifyExternalPointerFieldInvalidated(
        this: *mut Self,
        field_address: usize,
        tag_range: ExternalPointerTagRange,
    ) {
        CompactibleExternalEntityTable_d881_Space::AddInvalidatedField(
            this as *mut CompactibleExternalEntityTable_d881_Space,
            field_address,
        );
    }
}

impl ExternalPointerTable_ManagedResource {
    #[inline]
    pub unsafe fn ZapExternalPointerTableEntry(this: *mut Self) {
        if !(*this).owning_table_.is_null() {
            ExternalPointerTable::Zap((*this).owning_table_, (*this).ept_entry_);
        }
        (*this).ept_entry_ = kNullExternalPointerHandle;
    }

    #[inline]
    pub unsafe fn ClearExternalPointerTableEntry(this: *mut Self) {
        if !(*this).owning_table_.is_null() && (*this).ept_entry_ != kNullExternalPointerHandle {
            let index = ExternalPointerTable::HandleToIndex((*this).ept_entry_);
            ExternalPointerTableEntry::SetExternalPointer(
                SegmentedTable_63dc::at(&raw mut (*(*this).owning_table_).base.base.base, index),
                kNullAddress,
                ExternalPointerTable::GetTag((*this).owning_table_, (*this).ept_entry_),
            );
        }
        (*this).ept_entry_ = kNullExternalPointerHandle;
    }
}

impl ExternalPointerTable {
    #[inline]
    pub unsafe fn TakeOwnershipOfManagedResourceIfNecessary(
        this: *mut Self,
        value: usize,
        handle: u32,
        tag: ExternalPointerTag,
    ) {
        if IsManagedExternalPointerType(ExternalPointerTagRange::new(tag)) && value != kNullAddress {
            let resource = value as *mut ExternalPointerTable_ManagedResource;
            (*resource).owning_table_ = this;
            (*resource).ept_entry_ = handle;
        }
    }

    #[inline]
    pub unsafe fn FreeManagedResourceIfPresent(this: *mut Self, entry_index: u32) {
        // In the future, this would be where we actually delete the external
        // resource. Currently, the deletion still happens elsewhere, and so here we
        // instead set the resource's handle to the null handle so that the resource
        // does not attempt to zap its entry when it is eventually destroyed.
        let addr = ExternalPointerTableEntry::ExtractManagedResourceOrNull(SegmentedTable_63dc::at(
            &raw mut (*this).base.base.base,
            entry_index,
        ));
        if addr != 0 {
            let resource = addr as *mut ExternalPointerTable_ManagedResource;
            (*resource).ept_entry_ = kNullExternalPointerHandle;
        }
    }

    #[inline]
    pub unsafe fn RelocateManagedResourceIfPresent(this: *mut Self, old_index: u32, new_index: u32) {
        let addr = ExternalPointerTableEntry::ExtractManagedResourceOrNull(SegmentedTable_63dc::at(
            &raw mut (*this).base.base.base,
            new_index,
        ));
        if addr != 0 {
            let resource = addr as *mut ExternalPointerTable_ManagedResource;
            (*resource).ept_entry_ = Self::IndexToHandle(new_index);
        }
    }
}

impl ExternalEntityTableCompactionTraits_ExternalPointerTableEntry {
    #[inline]
    pub unsafe fn IsValidHandle(handle: u32) -> bool { ExternalPointerTable::IsValidHandle(handle) }

    #[inline]
    pub unsafe fn HandleToIndex(handle: u32) -> u32 { ExternalPointerTable::HandleToIndex(handle) }

    #[inline]
    pub unsafe fn IndexToHandle(index: u32) -> u32 { ExternalPointerTable::IndexToHandle(index) }

    pub unsafe fn FreeEntry_97ee(base_table: *mut CompactibleExternalEntityTable_d881, index: u32) {
        let table = base_table as *mut ExternalPointerTable;
        ExternalPointerTable::FreeManagedResourceIfPresent(table, index);
    }

    pub unsafe fn RelocateAuxiliaryEntryData_3c81(
        base_table: *mut CompactibleExternalEntityTable_d881,
        old_index: u32,
        new_index: u32,
    ) {
        let table = base_table as *mut ExternalPointerTable;
        ExternalPointerTable::RelocateManagedResourceIfPresent(table, old_index, new_index);
    }
}

impl ExternalPointerTable {
    pub unsafe fn SetUpFromReadOnlyArtifacts(
        this: *mut Self,
        read_only_space: *mut ExternalPointerTable_Space,
        artifacts: *const ReadOnlyArtifacts,
    ) {
        let _unseal_scope =
            rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base.base.base));
        let range_1: *const vector_ExternalPointerRegistryEntry =
            ReadOnlyArtifacts::external_pointer_registry(artifacts);
        for registry_entry in rt::each(
            vector_ExternalPointerRegistryEntry::begin(range_1).__i_,
            vector_ExternalPointerRegistryEntry::end_const(range_1).__i_,
        ) {
            let handle =
                Self::AllocateAndInitializeEntry(this, read_only_space, (*registry_entry).value, (*registry_entry).tag);
            let _cmp = CmpEQImpl_u32_u32(handle, (*registry_entry).handle);
            rt::check!(_cmp, V8_Fatal, c"handle == registry_entry.handle");
        }
    }
}

// An iterator over a set of sets of segments that returns a total ordering of
// segments in highest to lowest address order.  This lets us easily build a
// sorted singly-linked freelist.
//
// When given a single set of segments, it's the same as iterating over
// std::set<Segment> in reverse order.
//
// With multiple segment sets, we still produce a total order.  Sets are
// annotated so that we can associate some data with their segments.  This is
// useful when evacuating the young ExternalPointerTable::Space into the old
// generation in a major collection, as both spaces could have been compacting,
// with different starts to the evacuation area.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentsIterator_Segment_CompactionResult {
    pub streams_: vector_Stream,
}

impl rt::Destroy for SegmentsIterator_Segment_CompactionResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut SegmentsIterator_Segment_CompactionResult) {
        SegmentsIterator_Segment_CompactionResult::dtor(this)
    }
}

impl SegmentsIterator_Segment_CompactionResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Stream::dtor(&raw mut (*this).streams_); }

    #[inline]
    pub unsafe fn new() -> Self { Self { streams_: vector_Stream::new() } }

    #[inline]
    pub unsafe fn AddSegments(
        this: *mut Self,
        segments: *const __Cr_set_Segment_6c00f,
        mut data: CompactibleExternalEntityTable_d881_CompactionResult,
    ) {
        vector_Stream::emplace_back_4414(
            &raw mut (*this).streams_,
            &mut __Cr_set_Segment_6c00f::rbegin(segments),
            &mut __Cr_set_Segment_6c00f::rend(segments),
            &raw mut data,
        );
    }

    #[inline]
    pub unsafe fn Next(this: *mut Self) -> optional_pair_Segment_CompactionResult {
        let mut stream: i32 = -1;
        let mut min_stream: i32 = -1;
        let mut result = optional_pair_Segment_CompactionResult::new();
        let mut begin_1 = vector_Stream::begin(&raw mut (*this).streams_);
        let end_1 = vector_Stream::end(&raw mut (*this).streams_);
        while !op_eq___wrap_iter_Stream_ptr_ref(begin_1, end_1) {
            let mut parts = *begin_1.op_deref();
            stream = stream.wrapping_add(1);
            if op_ne_213d(parts.iter, parts.end) {
                let mut segment = *parts.iter.op_deref();
                if !result.to_bool()
                    || (*optional_pair_Segment_CompactionResult::value(&raw mut result)).first.base.op_lt(segment.base)
                {
                    min_stream = stream;
                    optional_pair_Segment_CompactionResult::emplace_Segment_ref_813f(
                        &raw mut result,
                        &raw mut segment,
                        &raw mut parts.data,
                    );
                }
            }
            __wrap_iter_Stream_ptr::op_inc(&raw mut begin_1);
        }
        if result.to_bool() {
            reverse_iterator_6fff::op_post_inc(
                &raw mut (*vector_Stream::op_index(&raw mut (*this).streams_, min_stream as usize)).iter,
                0,
            );
            return result;
        }
        optional_pair_Segment_CompactionResult::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentsIterator_Segment_CompactionResult_Stream {
    pub iter: reverse_iterator_6fff,
    pub end: reverse_iterator_6fff,
    pub data: CompactibleExternalEntityTable_d881_CompactionResult,
}

impl SegmentsIterator_Segment_CompactionResult_Stream {
    #[inline]
    pub unsafe fn new(
        iter: reverse_iterator_6fff,
        end: reverse_iterator_6fff,
        data: CompactibleExternalEntityTable_d881_CompactionResult,
    ) -> Self {
        Self { iter, end, data }
    }
}

impl ExternalPointerTable {
    pub unsafe fn EvacuateAndSweepAndCompact(
        this: *mut Self,
        space: *mut ExternalPointerTable_Space,
        from_space: *mut ExternalPointerTable_Space,
        counters: *mut Counters,
    ) -> u32 {
        // Lock the space. Technically this is not necessary since no other thread can
        // allocate entries at this point, but some of the methods we call on the
        // space assert that the lock is held.
        let _guard = rt::scoped(MutexGuard::new(&raw mut (*(space as *mut ExternalEntityTable_787a_Space)).mutex_));
        // Same for the invalidated fields mutex.
        let _invalidated_fields_guard = rt::scoped(MutexGuard::new(&raw mut (*space).base.invalidated_fields_mutex_));
        // There must not be any entry allocations while the table is being swept as
        // that would not be safe. Set the freelist to this special marker value to
        // easily catch any violation of this requirement.
        __Cr___atomic_base_FreelistHead_0_a5c3a::store(
            &raw mut (*(space as *mut ExternalEntityTable_787a_Space)).freelist_head_.base,
            ExternalEntityTable_787a::kEntryAllocationIsForbiddenMarker,
            memory_order_relaxed,
        );
        let mut segments_iter = SegmentsIterator_Segment_CompactionResult::new();
        let _segments_iter = rt::guard(&raw mut segments_iter);
        let counter = Counters::external_pointer_table_compaction_outcome(counters);
        let space_compaction = CompactibleExternalEntityTable_d881::FinishCompaction(
            this as *mut CompactibleExternalEntityTable_d881,
            space as *mut CompactibleExternalEntityTable_d881_Space,
            counter,
        );
        SegmentsIterator_Segment_CompactionResult::AddSegments(
            &raw mut segments_iter,
            &raw const (*(space as *mut ExternalEntityTable_787a_Space)).segments_,
            space_compaction,
        );
        // If from_space is present, take its segments and add them to the sweep
        // iterator.  Wait until after the sweep to actually give from_space's
        // segments to the other space, to avoid invalidating the iterator.
        let mut from_space_segments = rt::room!(__Cr_set_Segment_6c00f);
        __Cr_set_Segment_6c00f::ctor(&raw mut from_space_segments);
        let _from_space_segments = rt::guard(&raw mut from_space_segments);
        if !from_space.is_null() {
            let _from_space_guard =
                rt::scoped(MutexGuard::new(&raw mut (*(from_space as *mut ExternalEntityTable_787a_Space)).mutex_));
            let _from_space_invalidated_fields_guard =
                rt::scoped(MutexGuard::new(&raw mut (*from_space).base.invalidated_fields_mutex_));
            swap_Segment_92de(
                &raw mut (*(from_space as *mut ExternalEntityTable_787a_Space)).segments_,
                &raw mut from_space_segments,
            );
            let from_space_compaction = CompactibleExternalEntityTable_d881::FinishCompaction(
                this as *mut CompactibleExternalEntityTable_d881,
                from_space as *mut CompactibleExternalEntityTable_d881_Space,
                counter,
            );
            SegmentsIterator_Segment_CompactionResult::AddSegments(
                &raw mut segments_iter,
                &raw const from_space_segments,
                from_space_compaction,
            );
            let empty_freelist = SegmentedTable_63dc_FreelistHead::new();
            __Cr___atomic_base_FreelistHead_0_a5c3a::store(
                &raw mut (*(from_space as *mut ExternalEntityTable_787a_Space)).freelist_head_.base,
                empty_freelist,
                memory_order_relaxed,
            );
            let range_1: *mut vector_usize = &raw mut (*from_space).base.invalidated_fields_;
            for field in
                rt::values(vector_usize::__Cr_begin_0d1a4(range_1).__i_, vector_usize::__Cr_end_cc3a1(range_1).__i_)
            {
                vector_usize::__Cr_push_back_usize_ref_dd770(
                    &raw mut (*space).base.invalidated_fields_,
                    &raw const field,
                );
            }
            CompactibleExternalEntityTable_d881_Space::ClearInvalidatedFields(
                from_space as *mut CompactibleExternalEntityTable_d881_Space,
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
        let mut segments_to_deallocate = __Cr_vector_Segment_1f246::new();
        let _segments_to_deallocate = rt::guard(&raw mut segments_to_deallocate);
        loop {
            let mut current = SegmentsIterator_Segment_CompactionResult::Next(&raw mut segments_iter);
            if !current.to_bool() {
                break;
            }
            let segment = (*optional_pair_Segment_CompactionResult::op_arrow(&raw mut current)).first;
            let compaction = (*optional_pair_Segment_CompactionResult::op_arrow(&raw mut current)).second;
            let segment_will_be_evacuated: bool =
                compaction.success && segment.first_entry() >= compaction.start_of_evacuation_area;
            if CompactibleExternalEntityTable_d881::SweepAndCompactSegment(
                this as *mut CompactibleExternalEntityTable_d881,
                space as *mut CompactibleExternalEntityTable_d881_Space,
                segment,
                compaction.start_of_evacuation_area,
                segment_will_be_evacuated,
                &raw mut current_freelist_head,
                &raw mut current_freelist_length,
            ) {
                __Cr_vector_Segment_1f246::push_back(&raw mut segments_to_deallocate, &raw const segment);
            }
        }
        __Cr_set_Segment_6c00f::merge_less_Segment(
            &raw mut (*(space as *mut ExternalEntityTable_787a_Space)).segments_,
            &raw mut from_space_segments,
        );
        // We cannot deallocate the segments during the above loop, so do it now.
        for segment in rt::values(
            __Cr_vector_Segment_1f246::begin(&raw mut segments_to_deallocate).__i_,
            __Cr_vector_Segment_1f246::end(&raw mut segments_to_deallocate).__i_,
        ) {
            // Ensure any managed resources in deallocated segments are freed even if
            // their evacuation bailed out.
            let mut i: u32 = segment.last_entry();
            while i >= segment.first_entry() {
                Self::FreeManagedResourceIfPresent(this, i);
                i = i.wrapping_sub(1);
            }
            SegmentedTableBase::FreeTableSegment(&raw mut (*this).base.base.base.base, segment.base);
            __Cr_set_Segment_6c00f::erase(
                &raw mut (*(space as *mut ExternalEntityTable_787a_Space)).segments_,
                &raw const segment,
            );
        }
        CompactibleExternalEntityTable_d881_Space::ClearInvalidatedFields(
            space as *mut CompactibleExternalEntityTable_d881_Space,
        );
        let new_freelist = SegmentedTable_63dc_FreelistHead::new_u32(current_freelist_head, current_freelist_length);
        __Cr___atomic_base_FreelistHead_0_a5c3a::store(
            &raw mut (*(space as *mut ExternalEntityTable_787a_Space)).freelist_head_.base,
            new_freelist,
            memory_order_release,
        );
        let num_live_entries: u32 =
            ExternalEntityTable_787a_Space::capacity(space as *mut ExternalEntityTable_787a_Space)
                .wrapping_sub(current_freelist_length);
        Histogram::AddSample(Counters::external_pointers_count(counters), num_live_entries as i32);
        num_live_entries
    }

    pub unsafe fn SweepAndCompact(
        this: *mut Self,
        space: *mut ExternalPointerTable_Space,
        counters: *mut Counters,
    ) -> u32 {
        Self::EvacuateAndSweepAndCompact(this, space, std::ptr::null_mut::<ExternalPointerTable_Space>(), counters)
    }

    pub unsafe fn Sweep(this: *mut Self, space: *mut ExternalPointerTable_Space, counters: *mut Counters) -> u32 {
        Self::SweepAndCompact(this, space, counters)
    }

    pub unsafe fn Verify(this: *mut Self, isolate: *mut Isolate, space: *mut ExternalPointerTable_Space) {
        ExternalEntityTable_787a::IterateEntriesIn_Lambda(
            &raw mut (*this).base.base,
            space as *mut ExternalEntityTable_787a_Space,
            ExternalPointerTable_Verify_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTable_Verify_Lambda {
    pub this_: *mut ExternalPointerTable,
}

impl ExternalPointerTable_Verify_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        let payload = ExternalPointerTableEntry::GetRawPayload(SegmentedTable_63dc::at(
            &raw mut (*(*this).this_).base.base.base,
            index,
        ));
        let tag: ExternalPointerTag = payload.ExtractTag();
        if tag == kExternalPointerFreeEntryTag
            || tag == kExternalPointerEvacuationEntryTag
            || tag == kExternalPointerZappedEntryTag
        {
            return;
        }
        let pointer: usize = payload.Untag(tag);
        if pointer == kNullAddress {}
    }
}

// *
// The entries of an ExternalPointerTable.
//
// Each entry consists of a single pointer-sized word containing the external
// pointer, the marking bit, and a type tag. An entry can either be:
// - A "regular" entry, containing the external pointer together with a type
//   tag and the marking bit in the unused upper bits, or
// - A freelist entry, tagged with the kExternalPointerFreeEntryTag and
//   containing the index of the next free entry in the lower 32 bits, or
// - An evacuation entry, tagged with the kExternalPointerEvacuationEntryTag
//   and containing the address of the ExternalPointerSlot referencing the
//   entry that will be evacuated into this entry. See the compaction
//   algorithm overview for more details about these entries.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTableEntry {
    // ExternalPointerTable entries consist of a single pointer-sized word
    // containing a tag and marking bit together with the actual content (e.g. an
    // external pointer).
    pub payload_: atomic_26d2,
}

impl ExternalPointerTableEntry {
    pub const IsWriteProtected: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme {
    pub _empty: u8,
}

impl ExternalPointerTableEntry_ExternalPointerTablePayloadTaggingScheme {
    pub const kMarkBit: usize = kExternalPointerMarkBit;

    pub const kTagShift: usize = kExternalPointerTagShift;

    pub const kTagMask: usize = kExternalPointerTagMask;

    pub const kPayloadMask: usize = kExternalPointerPayloadMask;

    pub const kPayloadShift: usize = 0;

    pub const kFreeEntryTag: ExternalPointerTag = kExternalPointerFreeEntryTag;

    pub const kEvacuationEntryTag: ExternalPointerTag = kExternalPointerEvacuationEntryTag;
}

impl ExternalPointerTableEntry {
    pub const kTagAndMarkBitMask: usize = TaggedPayload_c6e9::kTagAndMarkBitMask;

    #[inline]
    pub unsafe fn GetRawPayload(this: *const Self) -> TaggedPayload_c6e9 {
        __atomic_base_42d4::load(&raw const (*this).payload_.base, memory_order_relaxed)
    }

    #[inline]
    pub unsafe fn SetRawPayload(this: *mut Self, new_payload: TaggedPayload_c6e9) {
        __atomic_base_42d4::store(&raw mut (*this).payload_.base, new_payload, memory_order_relaxed);
    }
}

// *
// Trait used to implement table compaction for ExternalPointerTableEntry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalEntityTableCompactionTraits_ExternalPointerTableEntry {
    pub _empty: u8,
}

impl ExternalEntityTableCompactionTraits_ExternalPointerTableEntry {
    pub const kNullHandle: u32 = kNullExternalPointerHandle;
}

// *
// A table storing pointers to objects outside the V8 heap.
//
// When V8_ENABLE_SANDBOX, its primary use is for pointing to objects outside
// the sandbox, as described below.
// When V8_COMPRESS_POINTERS, external pointer tables are used to store all
// tagged external pointer fields as 32-bit handles, reducing object size and
// easing alignment requirements in heap object fields via indirection.
//
// A table's role for the V8 Sandbox:
// --------------------------------
// An external pointer table provides the basic mechanisms to ensure
// memory-safe access to objects located outside the sandbox, but referenced
// from within it. When an external pointer table is used, objects located
// inside the sandbox reference outside objects through indices into the table.
//
// Type safety can be ensured by using type-specific tags for the external
// pointers. These tags will be ORed into the unused top bits of the pointer
// when storing them and will be ANDed away when loading the pointer later
// again. If a pointer of the wrong type is accessed, some of the top bits will
// remain in place, rendering the pointer inaccessible.
//
// Temporal memory safety is achieved through garbage collection of the table,
// which ensures that every entry is either an invalid pointer or a valid
// pointer pointing to a live object.
//
// Spatial memory safety can, if necessary, be ensured either by storing the
// size of the referenced object together with the object itself outside the
// sandbox, or by storing both the pointer and the size in one (double-width)
// table entry.
//
// Table memory management:
// ------------------------
// The garbage collection algorithm works as follows:
// - One bit of every entry is reserved for the marking bit.
// - Every store to an entry automatically sets the marking bit when ORing
//   with the tag. This avoids the need for write barriers.
// - Every load of an entry automatically removes the marking bit when ANDing
//   with the inverted tag.
// - When the GC marking visitor finds a live object with an external pointer,
//   it marks the corresponding entry as alive through Mark(), which sets the
//   marking bit using an atomic CAS operation.
// - When marking is finished, SweepAndCompact() iterates over a Space once
//   while the mutator is stopped and builds a freelist from all dead entries
//   while also possibly clearing the marking bit from any live entry.
//
// Generational collection for tables:
// -----------------------------------
// Young-generation objects with external pointer slots allocate their
// ExternalPointerTable entries in a spatially partitioned young external
// pointer space.  There are two different mechanisms:
// - When using the semi-space nursery, promoting an object evacuates its EPT
//   entries to the old external pointer space.
// - For the in-place MinorMS nursery, possibly-concurrent marking populates
//   the SURVIVOR_TO_EXTERNAL_POINTER remembered sets.  In the pause, promoted
//   objects use this remembered set to evacuate their EPT entries to the old
//   external pointer space.  Survivors have their EPT entries are left in
//   place.
// In a full collection, segments from the young EPT space are eagerly promoted
// during the pause, leaving the young generation empty.
//
// Table compaction:
// -----------------
// Additionally, the external pointer table supports compaction.
// For details about the compaction algorithm see the
// CompactibleExternalEntityTable class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTable {
    pub base: CompactibleExternalEntityTable_d881,
}

impl ExternalPointerTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: CompactibleExternalEntityTable_d881::new() } }
}

// The Spaces used by an ExternalPointerTable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTable_Space {
    pub base: CompactibleExternalEntityTable_d881_Space,
}

impl ExternalPointerTable_Space {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CompactibleExternalEntityTable_d881_Space::ctor(this as *mut CompactibleExternalEntityTable_d881_Space);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompactibleExternalEntityTable_d881_Space::dtor(this as *mut CompactibleExternalEntityTable_d881_Space);
    }

    // Not atomic.  Mutators and concurrent marking must be paused.
    #[inline]
    pub unsafe fn AssertEmpty(this: *mut Self) {
        rt::check!(
            __Cr_set_Segment_6c00f::empty(&raw const (*(this as *mut ExternalEntityTable_787a_Space)).segments_),
            V8_Fatal,
            c"segments_.empty()"
        );
    }
}

// A resource outside of the V8 heap whose lifetime is tied to something
// inside the V8 heap. This class makes that relationship explicit.
//
// Knowing about such objects is important for the sandbox to guarantee
// memory safety. In particular, it is necessary to prevent issues where the
// external resource is destroyed before the entry in the
// ExternalPointerTable (EPT) that references it is freed. In that case, the
// EPT entry would then contain a dangling pointer which could be abused by
// an attacker to cause a use-after-free outside of the sandbox.
//
// Currently, this is solved by remembering the EPT entry in the external
// object and zapping/invalidating it when the resource is destroyed. An
// alternative approach that might be preferable in the future would be to
// destroy the external resource only when the EPT entry is freed. This would
// avoid the need to manually keep track of the entry, for example.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTable_ManagedResource {
    pub owning_table_: *mut ExternalPointerTable,
    pub ept_entry_: u32,
}

impl ExternalPointerTable_ManagedResource {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { owning_table_: std::ptr::null_mut::<ExternalPointerTable>(), ept_entry_: kNullExternalPointerHandle }
    }
}
