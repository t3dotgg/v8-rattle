// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/trusted-pointer-table-inl.h, src/sandbox/trusted-pointer-table.cc, src/sandbox/trusted-pointer-table.h

use crate::include::v8_internal::{kNullAddress, kNullTrustedPointerHandle, kTrustedPointerHandleShift};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::memory_order::{memory_order_acquire, memory_order_relaxed, memory_order_release};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::copies::base::logging::{CmpEQImpl_5d94, CmpEQImpl_u32_u32};
use crate::src::copies::include::v8_internal::TrustedPointerTagRange;
use crate::src::copies::lib::__atomic::atomic::{__atomic_base_0b20, atomic_c8a1};
use crate::src::copies::lib::__optional::optional::optional_u32;
use crate::src::copies::lib::__vector::vector::vector_TrustedPointerRegistryEntry;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::mark_compact::MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::heap::read_only_spaces::ReadOnlyArtifacts;
use crate::src::logging::counters::{Counters, Histogram};
use crate::src::objects::casting::{Cast_HeapObject_Object_Tagged, Is_HeapObject_Object};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::sandbox::external_entity_table::{ExternalEntityTable_cae5, ExternalEntityTable_cae5_Space};
use crate::src::sandbox::sandbox::OutsideSandbox;
use crate::src::sandbox::segmented_table::{SegmentedTableBase_UnsealReadOnlySegmentScope, SegmentedTable_6649};
use crate::src::sandbox::tagged_payload::TaggedPayload_TrustedPointerTaggingScheme;
use crate::src::sandbox::trusted_pointer_scope::TrustedPointerPublishingScope;
use crate::src::sandbox::trusted_pointer_tag::{
    IsTrustedSpaceMigrationInProgressForObjectsWithTag, TrustedPointerTag, TrustedPointerTagFromInstanceType,
    kAllTrustedPointerTagsIncludingUnpublished, kCodeTrustedPointerTag, kTrustedPointerEvacuationEntryTag,
    kTrustedPointerFreeEntryTag, kTrustedPointerNullTag, kTrustedPointerTableMarkBit, kTrustedPointerTablePayloadMask,
    kTrustedPointerTablePayloadShift, kTrustedPointerTableTagMask, kTrustedPointerTableTagShift,
    kTrustedPointerZappedEntryTag, kUncompiledDataTrustedPointerTag, kUnpublishedTrustedPointerTag,
};

impl TrustedPointerTableEntry {
    #[inline]
    pub unsafe fn MakeTrustedPointerEntry(
        this: *mut Self,
        pointer: usize,
        tag: TrustedPointerTag,
        mark_as_alive: bool,
    ) {
        let mut payload = TaggedPayload_TrustedPointerTaggingScheme::new(pointer, tag);
        if mark_as_alive {
            TaggedPayload_TrustedPointerTaggingScheme::SetMarkBit(&raw mut payload);
        }
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, payload, memory_order_release);
    }

    #[inline]
    pub unsafe fn MakeFreelistEntry(this: *mut Self, next_entry_index: u32) {
        let payload =
            TaggedPayload_TrustedPointerTaggingScheme::new(next_entry_index as usize, kTrustedPointerFreeEntryTag);
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn MakeZappedEntry(this: *mut Self) {
        let payload = TaggedPayload_TrustedPointerTaggingScheme::new(kNullAddress, kTrustedPointerZappedEntryTag);
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn GetPointer(this: *const Self, tag_range: TrustedPointerTagRange) -> usize {
        __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_acquire)
            .Untag_TrustedPointerTagRange(tag_range)
    }

    #[inline]
    pub unsafe fn SetPointer(this: *mut Self, pointer: usize, tag: TrustedPointerTag) {
        let new_payload = TaggedPayload_TrustedPointerTaggingScheme::new(pointer, tag);
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, new_payload, memory_order_release);
    }

    #[inline]
    pub unsafe fn HasPointer(this: *const Self, tag_range: TrustedPointerTagRange) -> bool {
        let payload = __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_acquire);
        if !payload.ContainsPointer() {
            return false;
        }
        payload.IsTaggedWithTagIn(tag_range)
    }

    #[inline]
    pub unsafe fn GetMaybeUnpublished(this: *const Self, tag_range: TrustedPointerTagRange) -> usize {
        let payload = __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_acquire);
        if payload.IsTaggedWithTagIn(TrustedPointerTagRange::new(kUnpublishedTrustedPointerTag)) {
            return payload.Untag(kUnpublishedTrustedPointerTag);
        }
        payload.Untag_TrustedPointerTagRange(tag_range)
    }

    #[inline]
    pub unsafe fn GetIfPublished(this: *const Self, tag_range: TrustedPointerTagRange) -> usize {
        let payload = __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_acquire);
        if payload.IsTaggedWithTagIn(TrustedPointerTagRange::new(kUnpublishedTrustedPointerTag)) {
            return kNullAddress;
        }
        payload.Untag_TrustedPointerTagRange(tag_range)
    }

    #[inline]
    pub unsafe fn GetTag(this: *const Self) -> TrustedPointerTag {
        __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_relaxed).ExtractTag()
    }

    #[inline]
    pub unsafe fn Unpublish(this: *mut Self) {
        let mut old_payload = __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_relaxed);
        let mut new_payload = old_payload;
        loop {
            new_payload = old_payload;
            TaggedPayload_TrustedPointerTaggingScheme::SetTag(&raw mut new_payload, kUnpublishedTrustedPointerTag);
            if __atomic_base_0b20::compare_exchange_weak_memory_order(
                &raw mut (*this).payload_.base,
                &raw mut old_payload,
                new_payload,
                memory_order_release,
                memory_order_relaxed,
            ) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn Publish(this: *mut Self, tag: TrustedPointerTag) {
        let mut old_payload = __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_relaxed);
        let mut new_payload = old_payload;
        loop {
            rt::check!(
                old_payload.IsTaggedWith(kUnpublishedTrustedPointerTag),
                V8_Fatal,
                c"old_payload.IsTaggedWith(kUnpublishedTrustedPointerTag)"
            );
            new_payload = old_payload;
            TaggedPayload_TrustedPointerTaggingScheme::SetTag(&raw mut new_payload, tag);
            if __atomic_base_0b20::compare_exchange_weak_memory_order(
                &raw mut (*this).payload_.base,
                &raw mut old_payload,
                new_payload,
                memory_order_release,
                memory_order_relaxed,
            ) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn IsFreelistEntry(this: *const Self) -> bool {
        let payload = __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_relaxed);
        payload.ContainsFreelistLink()
    }

    #[inline]
    pub unsafe fn GetNextFreelistEntryIndex(this: *const Self) -> optional_u32 {
        __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_relaxed).ExtractFreelistLink()
    }

    #[inline]
    pub unsafe fn Mark(this: *mut Self) {
        let mut old_payload = __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_relaxed);
        while !old_payload.HasMarkBitSet() {
            let mut new_payload = old_payload;
            TaggedPayload_TrustedPointerTaggingScheme::SetMarkBit(&raw mut new_payload);
            if __atomic_base_0b20::compare_exchange_weak(
                &raw mut (*this).payload_.base,
                &raw mut old_payload,
                new_payload,
                memory_order_relaxed,
            ) {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn Unmark(this: *mut Self) {
        let mut payload = __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_relaxed);
        TaggedPayload_TrustedPointerTaggingScheme::ClearMarkBit(&raw mut payload);
        __atomic_base_0b20::store(&raw mut (*this).payload_.base, payload, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn IsMarked(this: *const Self) -> bool {
        __atomic_base_0b20::load(&raw const (*this).payload_.base, memory_order_relaxed).HasMarkBitSet()
    }
}

impl TrustedPointerTable {
    #[inline]
    pub unsafe fn Get(this: *const Self, handle: u32, tag_range: TrustedPointerTagRange) -> usize {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::GetPointer(
            SegmentedTable_6649::at_const(&raw const (*this).base.base, index),
            tag_range,
        )
    }

    #[inline]
    pub unsafe fn GetMaybeUnpublished(this: *const Self, handle: u32, tag_range: TrustedPointerTagRange) -> usize {
        let index = Self::HandleToIndex(this, handle);
        let entry: *const TrustedPointerTableEntry = SegmentedTable_6649::at_const(&raw const (*this).base.base, index);
        TrustedPointerTableEntry::GetMaybeUnpublished(entry, tag_range)
    }

    #[inline]
    pub unsafe fn GetIfPublished(this: *const Self, handle: u32, tag_range: TrustedPointerTagRange) -> usize {
        TrustedPointerTableEntry::GetIfPublished(
            SegmentedTable_6649::at_const(&raw const (*this).base.base, Self::HandleToIndex(this, handle)),
            tag_range,
        )
    }

    #[inline]
    pub unsafe fn Update(this: *mut Self, handle: u32, pointer: usize) {
        let index = Self::HandleToIndex(this, handle);
        let tag = TrustedPointerTableEntry::GetTag(SegmentedTable_6649::at(&raw mut (*this).base.base, index));
        Self::Validate(this, pointer, tag);
        TrustedPointerTableEntry::SetPointer(SegmentedTable_6649::at(&raw mut (*this).base.base, index), pointer, tag);
    }

    #[inline]
    pub unsafe fn AllocateAndInitializeEntry(
        this: *mut Self,
        space: *mut ExternalEntityTable_cae5_Space,
        pointer: usize,
        tag: TrustedPointerTag,
        scope: *mut TrustedPointerPublishingScope,
    ) -> u32 {
        Self::Validate(this, pointer, tag);
        let index = ExternalEntityTable_cae5::AllocateEntry(this as *mut ExternalEntityTable_cae5, space);
        TrustedPointerTableEntry::MakeTrustedPointerEntry(
            SegmentedTable_6649::at(&raw mut (*this).base.base, index),
            pointer,
            tag,
            ExternalEntityTable_cae5_Space::allocate_black(space),
        );
        if !scope.is_null() {
            TrustedPointerPublishingScope::TrackPointer(
                scope,
                SegmentedTable_6649::at(&raw mut (*this).base.base, index),
            );
        }
        Self::IndexToHandle(this, index)
    }

    #[inline]
    pub unsafe fn Mark(this: *mut Self, space: *mut ExternalEntityTable_cae5_Space, handle: u32) {
        // The null entry is immortal and immutable, so no need to mark it as alive.
        if handle == kNullTrustedPointerHandle {
            return;
        }
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::Mark(SegmentedTable_6649::at(&raw mut (*this).base.base, index));
    }

    #[inline]
    pub unsafe fn Zap(this: *mut Self, handle: u32) {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::MakeZappedEntry(SegmentedTable_6649::at(&raw mut (*this).base.base, index));
    }

    #[inline]
    pub unsafe fn Publish(this: *mut Self, handle: u32, tag: TrustedPointerTag) {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::Publish(SegmentedTable_6649::at(&raw mut (*this).base.base, index), tag);
    }

    #[inline]
    pub unsafe fn Unpublish(this: *mut Self, handle: u32) {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::Unpublish(SegmentedTable_6649::at(&raw mut (*this).base.base, index));
    }

    #[inline]
    pub unsafe fn IsUnpublished(this: *const Self, handle: u32) -> bool {
        let index = Self::HandleToIndex(this, handle);
        TrustedPointerTableEntry::HasPointer(
            SegmentedTable_6649::at_const(&raw const (*this).base.base, index),
            TrustedPointerTagRange::new(kUnpublishedTrustedPointerTag),
        )
    }

    pub unsafe fn IterateActiveEntriesIn_Lambda(
        this: *mut Self,
        space: *mut ExternalEntityTable_cae5_Space,
        mut callback: MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686,
    ) {
        ExternalEntityTable_cae5::internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_0d8e8(
            this as *mut ExternalEntityTable_cae5,
            space,
            TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda { this_: this, callback: &raw mut callback },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda {
    pub this_: *mut TrustedPointerTable,
    pub callback: *mut MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686,
}

impl TrustedPointerTable_IterateActiveEntriesIn_Lambda_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        if !TrustedPointerTableEntry::IsFreelistEntry(SegmentedTable_6649::at(
            &raw mut (*(*this).this_).base.base,
            index,
        )) {
            // We might see unpublished entries here and also need to handle them.
            let pointer = TrustedPointerTableEntry::GetPointer(
                SegmentedTable_6649::at(&raw mut (*(*this).this_).base.base, index),
                kAllTrustedPointerTagsIncludingUnpublished,
            );
            MarkCompactCollector_UpdatePointersInPointerTables_Lambda_call_Lambda_5686::call(
                (*this).callback,
                TrustedPointerTable::IndexToHandle((*this).this_, index),
                pointer,
            );
        }
    }
}

impl TrustedPointerTable {
    #[inline]
    pub unsafe fn HandleToIndex(this: *const Self, handle: u32) -> u32 {
        let index: u32 = handle.wrapping_shr(kTrustedPointerHandleShift);
        index
    }

    #[inline]
    pub unsafe fn IndexToHandle(this: *const Self, index: u32) -> u32 {
        let handle: u32 = index.wrapping_shl(kTrustedPointerHandleShift);
        handle
    }

    #[inline]
    pub unsafe fn Validate(this: *mut Self, pointer: usize, tag: TrustedPointerTag) {
        if IsTrustedSpaceMigrationInProgressForObjectsWithTag(tag) {
            // This CHECK is mostly just here to force tags to be taken out of the
            // IsTrustedSpaceMigrationInProgressForObjectsWithTag function once the
            // objects are fully migrated into trusted space.
            return;
        }
        if ReadOnlyHeap::Contains(pointer) {
            rt::check!(
                tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag,
                V8_Fatal,
                c"tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag"
            );
            return;
        }
        rt::check!(OutsideSandbox(pointer), V8_Fatal, c"OutsideSandbox(pointer)");
    }

    pub unsafe fn SetUpFromReadOnlyArtifacts(
        this: *mut Self,
        read_only_space: *mut ExternalEntityTable_cae5_Space,
        artifacts: *const ReadOnlyArtifacts,
    ) {
        let _unseal_scope =
            rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(&raw mut (*this).base.base.base));
        let range_1: *const vector_TrustedPointerRegistryEntry = ReadOnlyArtifacts::trusted_pointer_registry(artifacts);
        for registry_entry in rt::each(
            vector_TrustedPointerRegistryEntry::begin(range_1).__i_,
            vector_TrustedPointerRegistryEntry::end_const(range_1).__i_,
        ) {
            let handle = Self::AllocateAndInitializeEntry(
                this,
                read_only_space,
                (*registry_entry).value,
                (*registry_entry).tag,
                std::ptr::null_mut::<TrustedPointerPublishingScope>(),
            );
            let _cmp = CmpEQImpl_u32_u32(handle, (*registry_entry).handle);
            rt::check!(_cmp, V8_Fatal, c"handle == registry_entry.handle");
        }
    }

    pub unsafe fn Sweep(this: *mut Self, space: *mut ExternalEntityTable_cae5_Space, counters: *mut Counters) -> u32 {
        let num_live_entries = ExternalEntityTable_cae5::GenericSweep(this as *mut ExternalEntityTable_cae5, space);
        Histogram::AddSample(Counters::trusted_pointers_count(counters), num_live_entries as i32);
        num_live_entries
    }

    pub unsafe fn Verify(this: *mut Self, mut isolate: *mut Isolate, space: *mut ExternalEntityTable_cae5_Space) {
        ExternalEntityTable_cae5::internal_IterateEntriesIn_Lambda_Space_ptr_Lambda_367_1e2cd(
            this as *mut ExternalEntityTable_cae5,
            space,
            TrustedPointerTable_Verify_Lambda { this_: this, isolate: &raw mut isolate },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTable_Verify_Lambda {
    pub this_: *mut TrustedPointerTable,
    pub isolate: *mut *mut Isolate,
}

impl TrustedPointerTable_Verify_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, index: u32) {
        let entry: *mut TrustedPointerTableEntry = SegmentedTable_6649::at(&raw mut (*(*this).this_).base.base, index);
        let tag = TrustedPointerTableEntry::GetTag(entry);
        if tag == kTrustedPointerNullTag
            || tag == kTrustedPointerFreeEntryTag
            || tag == kTrustedPointerZappedEntryTag
            || tag == kUnpublishedTrustedPointerTag
        {
            return;
        }
        let pointer = TrustedPointerTableEntry::GetPointer(entry, TrustedPointerTagRange::new(tag));
        // 1. The pointer must point outside of the sandbox or be write-protected in
        // Read-Only space.
        if ReadOnlyHeap::Contains(pointer) {
            rt::check!(
                tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag,
                V8_Fatal,
                c"tag == kCodeTrustedPointerTag || tag == kUncompiledDataTrustedPointerTag"
            );
        } else {
            rt::check!(
                OutsideSandbox(pointer) || IsTrustedSpaceMigrationInProgressForObjectsWithTag(tag),
                V8_Fatal,
                c"OutsideSandbox(pointer) || IsTrustedSpaceMigrationInProgressForObjectsWithTag(tag)"
            );
        }
        // 2. The object must be a valid HeapObject.
        let obj_ptr = Tagged_Object::new_usize(pointer);
        rt::check!(Is_HeapObject_Object(obj_ptr), V8_Fatal, c"Is<HeapObject>(obj_ptr)");
        let obj = Cast_HeapObject_Object_Tagged(obj_ptr, SourceLocation::CurrentIfDebug());
        // 3. The tag must match the object's instance type.
        let is_shared = SharedFlag::base_new_bool_ref_758fd(
            (*this).this_ == Isolate::shared_trusted_pointer_table(*(*this).isolate),
        );
        let expected_tag = TrustedPointerTagFromInstanceType(
            Map::instance_type(HeapObject::map(obj.op_arrow()).op_arrow()),
            is_shared,
        );
        let _cmp = CmpEQImpl_5d94(tag, expected_tag);
        rt::check!(_cmp, V8_Fatal, c"tag == expected_tag");
    }
}

// *
// The entries of a TrustedPointerTable.
//
// Each entry contains an (absolute) pointer to a TrustedObject.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTableEntry {
    pub payload_: atomic_c8a1,
}

impl TrustedPointerTableEntry {
    pub const IsWriteProtected: bool = false;
}

// TrustedPointerTable entries consist of a single pointer-sized word
// containing a tag and marking bit together with the actual pointer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTableEntry_TrustedPointerTaggingScheme {
    pub _empty: u8,
}

impl TrustedPointerTableEntry_TrustedPointerTaggingScheme {
    pub const kMarkBit: usize = kTrustedPointerTableMarkBit;

    pub const kTagShift: usize = kTrustedPointerTableTagShift;

    pub const kTagMask: usize = kTrustedPointerTableTagMask;

    pub const kPayloadMask: usize = kTrustedPointerTablePayloadMask;

    pub const kPayloadShift: usize = kTrustedPointerTablePayloadShift;

    pub const kFreeEntryTag: TrustedPointerTag = kTrustedPointerFreeEntryTag;

    pub const kEvacuationEntryTag: TrustedPointerTag = kTrustedPointerEvacuationEntryTag;
}

impl TrustedPointerTableEntry {
    pub const kTagAndMarkBitMask: usize = TaggedPayload_TrustedPointerTaggingScheme::kTagAndMarkBitMask;
}

// *
// A table containing (full) pointers to TrustedObjects.
//
// When the sandbox is enabled, a trusted pointer table (TPT) is used to safely
// reference trusted heap objects located in one of the trusted spaces outside
// of the sandbox. The TPT guarantees that every access to an object via a
// trusted pointer (an index into the table) either results in an invalid
// pointer or a valid pointer to a valid (live) object of the expected type.
//
// The TPT is very similar to the external pointer table (EPT), but is used to
// reference V8 HeapObjects (located inside a V8 heap) rather than C++ objects
// (typically located on one of the system heaps). As such, the garbage
// collector needs to be aware of the table indirection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTable {
    pub base: ExternalEntityTable_cae5,
}

impl TrustedPointerTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: ExternalEntityTable_cae5::new() } }
}
