// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/off-heap-hash-table-inl.h, src/objects/off-heap-hash-table.h

use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::objects::compressed_slots::OffHeapCompressedObjectSlot;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    InternalizedString, SeqOneByteString, SeqSubStringKey, SeqTwoByteString, SequentialStringKey, String_,
};
use crate::src::objects::string_table::{InternalizedStringKey, StringTable_Data, StringTable_OffHeapStringHashSet};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::visitors::{Root, RootVisitor, RootVisitor_vtable};
use crate::src::snapshot::deserializer::StringTableInsertionKey;
use crate::src::utils::allocation::{AlignedAllocWithRetry, AlignedFree};

impl OffHeapHashTableBase_OffHeapStringHashSet {
    // Include the non-inl header before the rest of the headers.

    pub unsafe fn ctor(this: *mut Self, capacity: i32) {
        (*this).number_of_elements_ = 0;
        (*this).number_of_deleted_elements_ = 0;
        (*this).capacity_ = capacity;
        MemsetTagged_T::<OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>>>(
            Self::slot(this, InternalIndex::new(0), 0).base.base,
            Tagged_MaybeObject::internal_new_Tagged_Smi_674_269b3(Self::empty_element()),
            capacity.wrapping_mul(StringTable_OffHeapStringHashSet::kEntrySize) as usize,
        );
    }

    #[inline]
    pub unsafe fn RehashInto(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        new_table: *mut StringTable_OffHeapStringHashSet,
    ) {
        let derived_this = this as *mut StringTable_OffHeapStringHashSet;
        // Rehash the elements and copy them into new_table.
        let mut range_1 = InternalIndex_Range::new((*this).capacity() as usize);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = InternalIndex::op_deref(&raw mut begin_1);
                let key = StringTable_OffHeapStringHashSet::GetKey(derived_this, cage_base, i);
                if !Self::IsKey(key) {
                    break 'next;
                }
                let hash = StringTable_OffHeapStringHashSet::Hash(cage_base, key);
                let insertion_index = Self::FindInsertionEntry(new_table as *const Self, cage_base, hash);
                StringTable_OffHeapStringHashSet::SetKey(new_table, insertion_index, key);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        (*new_table).base.number_of_elements_ = (*this).number_of_elements();
    }

    #[inline]
    pub unsafe fn ShouldResizeToAdd(this: *mut Self, additional_elements: i32, new_capacity: *mut i32) -> bool {
        // Grow or shrink table if needed. We first try to shrink the table, if it
        // is sufficiently empty; otherwise we make sure to grow it so that it has
        // enough space.
        let capacity_after_shrinking = Self::ComputeCapacityWithShrink(
            (*this).capacity_,
            (*this).number_of_elements_.wrapping_add(additional_elements),
        );
        if capacity_after_shrinking < (*this).capacity_ {
            *new_capacity = capacity_after_shrinking;
            true
        } else if !(*this).HasSufficientCapacityToAdd(additional_elements) {
            *new_capacity = Self::ComputeCapacity((*this).number_of_elements_.wrapping_add(additional_elements));
            true
        } else {
            *new_capacity = -1;
            false
        }
    }

    #[inline]
    pub unsafe fn HasSufficientCapacityToAdd_i32(
        capacity: i32,
        number_of_elements: i32,
        number_of_deleted_elements: i32,
        number_of_additional_elements: i32,
    ) -> bool {
        let nof = number_of_elements.wrapping_add(number_of_additional_elements);
        // Return true if:
        //   50% is still free after adding number_of_additional_elements elements and
        //   at most 50% of the free elements are deleted elements.
        if nof < capacity && number_of_deleted_elements <= capacity.wrapping_sub(nof) / 2 {
            let needed_free = nof / 2;
            if nof.wrapping_add(needed_free) <= capacity {
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn ComputeCapacity(at_least_space_for: i32) -> i32 {
        // Add 50% slack to make slot collisions sufficiently unlikely.
        // See matching computation in HasSufficientCapacityToAdd().
        let raw_capacity = at_least_space_for.wrapping_add(at_least_space_for >> 1);
        let capacity = bit_ceil_u32(raw_capacity as u32) as i32;
        capacity.max(StringTable_OffHeapStringHashSet::kMinCapacity)
    }

    #[inline]
    pub unsafe fn ComputeCapacityWithShrink(current_capacity: i32, at_least_space_for: i32) -> i32 {
        // Only shrink if the table is very empty to avoid performance penalty.
        if at_least_space_for > current_capacity / StringTable_OffHeapStringHashSet::kMaxEmptyFactor {
            return current_capacity;
        }
        // Recalculate the smaller capacity actually needed.
        let new_capacity = Self::ComputeCapacity(at_least_space_for);
        // Don't go lower than room for {kMinCapacity} elements.
        if new_capacity < StringTable_OffHeapStringHashSet::kMinCapacity {
            return current_capacity;
        }
        new_capacity
    }

    #[inline]
    pub unsafe fn IterateElements(this: *mut Self, root: Root, visitor: *mut RootVisitor) {
        let first_slot = Self::slot(this, InternalIndex::new(0), 0);
        let end_slot = Self::slot(this, InternalIndex::new((*this).capacity_ as usize), 0);
        ((**(visitor as *const *const RootVisitor_vtable)).VisitCompressedRootPointers)(
            visitor,
            root,
            std::ptr::null::<i8>(),
            rt::same_bytes(first_slot),
            rt::same_bytes(end_slot),
        );
    }

    #[inline]
    pub unsafe fn IterateElementsRange(this: *mut Self, root: Root, visitor: *mut RootVisitor, start: i32, end: i32) {
        let first_slot = Self::slot(this, InternalIndex::new(start as usize), 0);
        let end_slot = Self::slot(this, InternalIndex::new(end as usize), 0);
        ((**(visitor as *const *const RootVisitor_vtable)).VisitCompressedRootPointers)(
            visitor,
            root,
            std::ptr::null::<i8>(),
            rt::same_bytes(first_slot),
            rt::same_bytes(end_slot),
        );
    }

    #[inline]
    pub unsafe fn FindEntry_Isolate_ba48(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut InternalizedStringKey,
        hash: u32,
    ) -> InternalIndex {
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    return InternalIndex::NotFound();
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_InternalizedStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_Isolate_38ec(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqOneByteString>,
        hash: u32,
    ) -> InternalIndex {
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    return InternalIndex::NotFound();
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_SeqOneByteSubStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_Isolate_9e53(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqTwoByteString>,
        hash: u32,
    ) -> InternalIndex {
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    return InternalIndex::NotFound();
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_SeqTwoByteSubStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_Isolate_OneByteStringKey_ptr(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u8>,
        hash: u32,
    ) -> InternalIndex {
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    return InternalIndex::NotFound();
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_OneByteStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_Isolate_TwoByteStringKey_ptr(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u16>,
        hash: u32,
    ) -> InternalIndex {
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    return InternalIndex::NotFound();
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_TwoByteStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_Isolate_f5a5(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut StringTableInsertionKey,
        hash: u32,
    ) -> InternalIndex {
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    return InternalIndex::NotFound();
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_StringTableInsertionKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_LocalIsolate_eeef(
        this: *const Self,
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u8>,
        hash: u32,
    ) -> InternalIndex {
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    return InternalIndex::NotFound();
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_LocalIsolate_OneByteStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_LocalIsolate_692c(
        this: *const Self,
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u16>,
        hash: u32,
    ) -> InternalIndex {
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    return InternalIndex::NotFound();
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_LocalIsolate_TwoByteStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_LocalIsolate_378a(
        this: *const Self,
        isolate: *mut LocalIsolate,
        key: *mut StringTableInsertionKey,
        hash: u32,
    ) -> InternalIndex {
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    return InternalIndex::NotFound();
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_LocalIsolate_3220(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindInsertionEntry(this: *const Self, cage_base: PtrComprCageBase, hash: u32) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            // TODO(leszeks): Consider delaying the decompression until after the
            // comparisons against empty/deleted.
            let element = StringTable_OffHeapStringHashSet::GetKey(derived_this, cage_base, entry);
            if !Self::IsKey(element) {
                return entry;
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntryOrInsertionEntry_Isolate_9fcb(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut InternalizedStringKey,
        hash: u32,
    ) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut insertion_entry = InternalIndex::NotFound();
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_InternalizedStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntryOrInsertionEntry_Isolate_cfeb(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqOneByteString>,
        hash: u32,
    ) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut insertion_entry = InternalIndex::NotFound();
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_SeqOneByteSubStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntryOrInsertionEntry_Isolate_b36f(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<SeqTwoByteString>,
        hash: u32,
    ) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut insertion_entry = InternalIndex::NotFound();
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_SeqTwoByteSubStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntryOrInsertionEntry_Isolate_OneByteStringKey_ptr(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u8>,
        hash: u32,
    ) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut insertion_entry = InternalIndex::NotFound();
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_OneByteStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntryOrInsertionEntry_Isolate_TwoByteStringKey_ptr(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut SequentialStringKey<u16>,
        hash: u32,
    ) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut insertion_entry = InternalIndex::NotFound();
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_TwoByteStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntryOrInsertionEntry_Isolate_ab2a(
        this: *const Self,
        isolate: *mut Isolate,
        key: *mut StringTableInsertionKey,
        hash: u32,
    ) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut insertion_entry = InternalIndex::NotFound();
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_Isolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_Isolate_StringTableInsertionKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntryOrInsertionEntry_LocalIsolate_d0bd(
        this: *const Self,
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u8>,
        hash: u32,
    ) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut insertion_entry = InternalIndex::NotFound();
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_LocalIsolate_OneByteStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntryOrInsertionEntry_LocalIsolate_662b(
        this: *const Self,
        isolate: *mut LocalIsolate,
        key: *mut SequentialStringKey<u16>,
        hash: u32,
    ) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut insertion_entry = InternalIndex::NotFound();
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_LocalIsolate_TwoByteStringKey(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntryOrInsertionEntry_LocalIsolate_7d2a(
        this: *const Self,
        isolate: *mut LocalIsolate,
        key: *mut StringTableInsertionKey,
        hash: u32,
    ) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        let derived_this = this as *const StringTable_OffHeapStringHashSet;
        let mut insertion_entry = InternalIndex::NotFound();
        let mut count: u32 = 1;
        let mut entry = Self::FirstProbe(hash, (*this).capacity_ as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = StringTable_OffHeapStringHashSet::GetKey(
                    derived_this,
                    PtrComprCageBase::new_LocalIsolate_ptr(isolate),
                    entry,
                );
                if element.base.op_eq::<1>(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.base.op_eq::<1>(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if StringTable_OffHeapStringHashSet::KeyIsMatch_LocalIsolate_3220(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::NextProbe(entry, count, (*this).capacity_ as u32);
            count = count.wrapping_add(1);
        }
    }

    /// Returns memory to hold a Derived, which may be inline inside Container. The
    /// offset of the elements_ field relative to Container must be passed for
    /// static layout checks.
    #[inline]
    pub unsafe fn Allocate_Data_20(capacity: i32) -> *mut rt::c_void {
        // Make sure that the elements_ array is at the end of Container, with no
        // padding, so that subsequent elements can be accessed as offsets from
        // elements_.
        // Make sure that elements_ is aligned when Container is aligned.
        AlignedAllocWithRetry(
            size_of::<StringTable_Data>().wrapping_add(Self::GetSizeExcludingHeader(capacity)),
            align_of::<StringTable_Data>().max(align_of::<*mut rt::c_void>()),
        )
    }

    #[inline]
    pub unsafe fn Free(table: *mut rt::c_void) { AlignedFree(table); }

    #[inline]
    pub unsafe fn empty_element() -> Tagged_Smi { Smi::FromInt(0) }

    #[inline]
    pub unsafe fn deleted_element() -> Tagged_Smi { Smi::FromInt(1) }

    #[inline]
    pub unsafe fn IsKey(k: Tagged_Object) -> bool {
        k.base.op_ne::<1>(Self::empty_element().base) && k.base.op_ne::<1>(Self::deleted_element().base)
    }

    #[inline]
    pub unsafe fn capacity(self) -> i32 { self.capacity_ }

    #[inline]
    pub unsafe fn number_of_elements(self) -> i32 { self.number_of_elements_ }

    #[inline]
    pub unsafe fn number_of_deleted_elements(self) -> i32 { self.number_of_deleted_elements_ }

    #[inline]
    pub unsafe fn slot(
        this: *const Self,
        index: InternalIndex,
        offset: i32,
    ) -> OffHeapCompressedObjectSlot<V8HeapCompressionSchemeImpl<MainCage>> {
        OffHeapCompressedObjectSlot::<V8HeapCompressionSchemeImpl<MainCage>>::new_u32_ptr(
            (&raw const (*this).elements_ as *const u32).offset(
                index
                    .as_uint32()
                    .wrapping_mul(StringTable_OffHeapStringHashSet::kEntrySize as u32)
                    .wrapping_add(offset as u32) as isize,
            ),
        )
    }

    #[inline]
    pub unsafe fn AddAt_Tagged_InternalizedString(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        entry: InternalIndex,
        args: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
    ) {
        let derived_this = this as *mut StringTable_OffHeapStringHashSet;
        StringTable_OffHeapStringHashSet::Set(
            derived_this,
            entry,
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(args),
        );
        (*this).number_of_elements_ = (*this).number_of_elements_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn AddAt_Tagged_String_(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        entry: InternalIndex,
        args: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    ) {
        let derived_this = this as *mut StringTable_OffHeapStringHashSet;
        StringTable_OffHeapStringHashSet::Set(derived_this, entry, args);
        (*this).number_of_elements_ = (*this).number_of_elements_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn OverwriteDeletedAt_Tagged_InternalizedString(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        entry: InternalIndex,
        args: internal_Tagged_c3d49<InternalizedString, Tagged_HeapObject>,
    ) {
        let derived_this = this as *mut StringTable_OffHeapStringHashSet;
        StringTable_OffHeapStringHashSet::Set(
            derived_this,
            entry,
            internal_Tagged_c3d49::<String_, Tagged_HeapObject>::internal_new_T_768_2b277::<InternalizedString>(args),
        );
        (*this).number_of_elements_ = (*this).number_of_elements_.wrapping_add(1);
        (*this).number_of_deleted_elements_ = (*this).number_of_deleted_elements_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn ElementsRemoved(this: *mut Self, count: i32) {
        (*this).number_of_elements_ = (*this).number_of_elements_.wrapping_sub(count);
        (*this).number_of_deleted_elements_ = (*this).number_of_deleted_elements_.wrapping_add(count);
    }

    #[inline]
    pub unsafe fn GetSizeExcludingHeader_const(self) -> usize { Self::GetSizeExcludingHeader(self.capacity_) }

    /// Returns probe entry.
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        InternalIndex::new((hash & size.wrapping_sub(1)) as usize)
    }

    #[inline]
    pub unsafe fn NextProbe(last: InternalIndex, number: u32, size: u32) -> InternalIndex {
        InternalIndex::new((last.as_uint32().wrapping_add(number) & size.wrapping_sub(1)) as usize)
    }

    #[inline]
    pub unsafe fn HasSufficientCapacityToAdd(self, number_of_additional_elements: i32) -> bool {
        Self::HasSufficientCapacityToAdd_i32(
            self.capacity(),
            self.number_of_elements(),
            self.number_of_deleted_elements(),
            number_of_additional_elements,
        )
    }

    #[inline]
    pub unsafe fn GetSizeExcludingHeader(capacity: i32) -> usize {
        // Subtract sizeof(Tagged_t) from the result, as the member elements_
        // already supplies the storage for the first element.
        (capacity as usize)
            .wrapping_mul(size_of::<u32>())
            .wrapping_mul(StringTable_OffHeapStringHashSet::kEntrySize as usize)
            .wrapping_sub(size_of::<u32>())
    }
}

// Has to be the last include (doesn't have include guards):

/// A base class for building off-heap hash tables (e.g. the string table) that
/// stores tagged values.
///
/// It is a variable sized structure, with a "header" followed directly in memory
/// by the elements themselves. These are accessed as offsets from the elements_
/// field, which itself provides storage for the first element.
///
/// The elements themselves are stored as an open-addressed hash table, with
/// quadratic probing and Smi 0 and Smi 1 as the empty and deleted sentinels,
/// respectively.
///
/// It is a CRTP class whose derived class must provide the following
/// definitions:
///
///  // The number of elements per table entry.
///  static constexpr int kEntrySize;
///
///  // The factor by which to decide if the table ought to shrink.
///  static constexpr int kMaxEmptyFactor;
///
///  // The minimum number of elements for new tables.
///  static constexpr int kMinCapacity;
///
///  // Computes the hash of a key {obj}.
///  static uint32_t Hash(Tagged<Object> obj);
///
///  // Returns whether the lookup key {key} matches the key element {obj}.
///  template <typename IsolateT, typename Key>
///  static bool KeyIsMatch(IsolateT* isolate, Key key, Tagged<Object> obj);
///
///  // Load the key object at entry {index}, decompressing it if needed.
///  Tagged<Object> GetKey(PtrComprCageBase, InternalIndex index);
///
///  // Store the key object at the entry {index}.
///  void SetKey(InternalIndex index, Tagged<Object> key);
///
///  // Store an entire entry at {index}. The arity of this function must be
///  // kEntrySize + 1.
///  void Set(InternalIndex index, Tagged<Object>...);
///
///  // Copy an entry in this table at {from_index} into the entry in {to} at
///  // {to_index}, exclusive of the key.
///  void CopyEntryExcludingKeyInto(PtrComprCageBase, InternalIndex from_index,
///                                 Derived* to, InternalIndex to_index);
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapHashTableBase_OffHeapStringHashSet {
    pub number_of_elements_: i32,
    pub number_of_deleted_elements_: i32,
    pub capacity_: i32,
    pub elements_: [u32; 1],
}
