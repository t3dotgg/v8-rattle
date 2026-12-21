// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/off-heap-hash-table-inl.h, src/objects/off-heap-hash-table.h

use crate::lib::bit::bit_ceil;
use crate::src::common::globals::PtrComprCageBase;
use crate::src::objects::compressed_slots::OffHeapObjectSlot;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{InternalizedString, String};
use crate::src::objects::string_table::{OffHeapStringHashSet, StringTableData};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::utils::allocation::{aligned_alloc_with_retry, aligned_free};
use rt::{Place as _, Ptr, Text as _};

// Has to be the last include (doesn't have include guards):

/// A base class for building off-heap hash tables (e.g. the string table) that
/// stores tagged values.
///
/// It is a variable sized structure, with a "header" followed directly in memory
/// by the elements themselves. These are accessed as offsets from the elements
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
///  static constexpr int ENTRY_SIZE;
///
///  // The factor by which to decide if the table ought to shrink.
///  static constexpr int MAX_EMPTY_FACTOR;
///
///  // The minimum number of elements for new tables.
///  static constexpr int MIN_CAPACITY;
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
///  void set_key(InternalIndex index, Tagged<Object> key);
///
///  // Store an entire entry at {index}. The arity of this function must be
///  // ENTRY_SIZE + 1.
///  void Set(InternalIndex index, Tagged<Object>...);
///
///  // Copy an entry in this table at {from_index} into the entry in {to} at
///  // {to_index}, exclusive of the key.
///  void CopyEntryExcludingKeyInto(PtrComprCageBase, InternalIndex from_index,
///                                 Derived* to, InternalIndex to_index);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapHashTableBase {
    pub number_of_elements: i32,
    pub number_of_deleted_elements: i32,
    pub capacity: i32,
    pub elements: [u32; 1],
}

impl OffHeapHashTableBase {
    #[inline]
    pub unsafe fn empty_element() -> TaggedSmi { Smi::from_int(0) }

    #[inline]
    pub unsafe fn deleted_element() -> TaggedSmi { Smi::from_int(1) }

    #[inline]
    pub unsafe fn is_key(k: TaggedObject) -> bool {
        k.ne(Self::empty_element().base) && k.ne(Self::deleted_element().base)
    }

    #[inline]
    pub unsafe fn capacity(self) -> i32 { self.capacity }

    #[inline]
    pub unsafe fn number_of_elements(self) -> i32 { self.number_of_elements }

    #[inline]
    pub unsafe fn number_of_deleted_elements(self) -> i32 { self.number_of_deleted_elements }

    #[inline]
    // DCHECK_LT(offset, Derived::ENTRY_SIZE);
    pub unsafe fn slot(&self, index: InternalIndex, offset: i32) -> OffHeapObjectSlot {
        OffHeapObjectSlot::from_u32(self.elements.p().cast::<u32>().offset(
            index.as_uint32().wrapping_mul(OffHeapStringHashSet::ENTRY_SIZE as u32).wrapping_add(offset as u32)
                as isize,
        ))
    }

    #[inline]
    pub unsafe fn add_at_internalized_string(
        &self,
        cage_base: PtrComprCageBase,
        entry: InternalIndex,
        args: Tagged<InternalizedString>,
    ) {
        let derived_this = self.p().cast::<OffHeapStringHashSet>();
        // DCHECK_EQ(derived_this->GetKey(cage_base, entry), empty_element());
        // DCHECK_LT(number_of_elements + 1, capacity());
        // DCHECK(has_sufficient_capacity_to_add(1));
        derived_this.set(entry, Tagged::from_tagged(args));
        self.m().number_of_elements = self.number_of_elements.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn add_at_string(&self, cage_base: PtrComprCageBase, entry: InternalIndex, args: Tagged<String>) {
        let derived_this = self.p().cast::<OffHeapStringHashSet>();
        // DCHECK_EQ(derived_this->GetKey(cage_base, entry), empty_element());
        // DCHECK_LT(number_of_elements + 1, capacity());
        // DCHECK(has_sufficient_capacity_to_add(1));
        derived_this.set(entry, args);
        self.m().number_of_elements = self.number_of_elements.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn overwrite_deleted_at(
        &self,
        cage_base: PtrComprCageBase,
        entry: InternalIndex,
        args: Tagged<InternalizedString>,
    ) {
        let derived_this = self.p().cast::<OffHeapStringHashSet>();
        // DCHECK_EQ(derived_this->GetKey(cage_base, entry), deleted_element());
        // DCHECK_LT(number_of_elements + 1, capacity());
        // DCHECK(has_sufficient_capacity_to_add(capacity(), number_of_elements(), number_of_deleted_elements() - 1, 1));
        derived_this.set(entry, Tagged::from_tagged(args));
        self.m().number_of_elements = self.number_of_elements.wrapping_add(1);
        self.m().number_of_deleted_elements = self.number_of_deleted_elements.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn elements_removed(&self, count: i32) {
        // DCHECK_LE(count, number_of_elements);
        self.m().number_of_elements = self.number_of_elements.wrapping_sub(count);
        self.m().number_of_deleted_elements = self.number_of_deleted_elements.wrapping_add(count);
    }

    #[inline]
    pub unsafe fn get_size_excluding_header(self) -> usize {
        Self::get_size_excluding_header_with_capacity(self.capacity)
    }

    /// Returns probe entry.
    #[inline]
    pub unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        InternalIndex::new((hash & size.wrapping_sub(1)) as usize)
    }

    #[inline]
    pub unsafe fn next_probe(last: InternalIndex, number: u32, size: u32) -> InternalIndex {
        InternalIndex::new((last.as_uint32().wrapping_add(number) & size.wrapping_sub(1)) as usize)
    }

    #[inline]
    pub unsafe fn has_sufficient_capacity_to_add(self, number_of_additional_elements: i32) -> bool {
        Self::has_sufficient_capacity_to_add_with_number_of_elements(
            self.capacity(),
            self.number_of_elements(),
            self.number_of_deleted_elements(),
            number_of_additional_elements,
        )
    }

    #[inline]
    pub unsafe fn get_size_excluding_header_with_capacity(capacity: i32) -> usize {
        // Subtract sizeof(Tagged_t) from the result, as the member elements
        // already supplies the storage for the first element.
        (capacity as usize)
            .wrapping_mul(size_of::<u32>())
            .wrapping_mul(OffHeapStringHashSet::ENTRY_SIZE as usize)
            .wrapping_sub(size_of::<u32>())
    }

    // Include the non-inl header before the rest of the headers.

    pub unsafe fn construct(&self, capacity: i32) {
        self.m().number_of_elements = 0;
        self.m().number_of_deleted_elements = 0;
        self.m().capacity = capacity;
        memset_tagged_slot_base(
            self.slot(InternalIndex::new(0), 0).base.base,
            TaggedUnion::from_tagged_smi(Self::empty_element()),
            capacity.wrapping_mul(OffHeapStringHashSet::ENTRY_SIZE) as usize,
        );
    }

    #[inline]
    pub unsafe fn rehash_into(&self, cage_base: PtrComprCageBase, new_table: Ptr<OffHeapStringHashSet>) {
        // DCHECK_LT(number_of_elements(), new_table->capacity());
        // DCHECK(new_table->has_sufficient_capacity_to_add(number_of_elements()));
        let derived_this = self.p().cast::<OffHeapStringHashSet>();
        // Rehash the elements and copy them into new_table.
        let range = InternalIndexRange::new(self.capacity() as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let key = derived_this.get_key(cage_base, i);
                if !Self::is_key(key) {
                    break 'next;
                }
                let hash = OffHeapStringHashSet::hash(cage_base, key);
                let insertion_index = new_table.find_insertion_entry(cage_base, hash);
                new_table.set_key(insertion_index, key);
            }
            begin.inc();
        }
        new_table.m().number_of_elements = self.number_of_elements();
    }

    #[inline]
    pub unsafe fn should_resize_to_add(&self, additional_elements: i32, new_capacity: Ptr<i32>) -> bool {
        // DCHECK_NOT_NULL(new_capacity);
        // Grow or shrink table if needed. We first try to shrink the table, if it
        // is sufficiently empty; otherwise we make sure to grow it so that it has
        // enough space.
        let capacity_after_shrinking = Self::compute_capacity_with_shrink(
            self.capacity,
            self.number_of_elements.wrapping_add(additional_elements),
        );
        if capacity_after_shrinking < self.capacity {
            // DCHECK(has_sufficient_capacity_to_add(capacity_after_shrinking, number_of_elements, 0, additional_elements));
            *new_capacity.m() = capacity_after_shrinking;
            true
        } else if !self.has_sufficient_capacity_to_add(additional_elements) {
            *new_capacity.m() = Self::compute_capacity(self.number_of_elements.wrapping_add(additional_elements));
            true
        } else {
            *new_capacity.m() = -1;
            false
        }
    }

    #[inline]
    pub unsafe fn has_sufficient_capacity_to_add_with_number_of_elements(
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
    pub unsafe fn compute_capacity(at_least_space_for: i32) -> i32 {
        // Add 50% slack to make slot collisions sufficiently unlikely.
        // See matching computation in has_sufficient_capacity_to_add().
        let raw_capacity = at_least_space_for.wrapping_add(at_least_space_for >> 1);
        let capacity = bit_ceil(raw_capacity as u32) as i32;
        capacity.max(OffHeapStringHashSet::MIN_CAPACITY)
    }

    #[inline]
    pub unsafe fn compute_capacity_with_shrink(current_capacity: i32, at_least_space_for: i32) -> i32 {
        // Only shrink if the table is very empty to avoid performance penalty.
        // DCHECK_GE(current_capacity, Derived::MIN_CAPACITY);
        if at_least_space_for > current_capacity / OffHeapStringHashSet::MAX_EMPTY_FACTOR {
            return current_capacity;
        }
        // Recalculate the smaller capacity actually needed.
        let new_capacity = Self::compute_capacity(at_least_space_for);
        // DCHECK_GE(new_capacity, at_least_space_for);
        // Don't go lower than room for {MIN_CAPACITY} elements.
        if new_capacity < OffHeapStringHashSet::MIN_CAPACITY {
            return current_capacity;
        }
        new_capacity
    }

    #[inline]
    pub unsafe fn iterate_elements(&self, root: Root, visitor: Ptr<RootVisitor>) {
        let first_slot = self.slot(InternalIndex::new(0), 0);
        let end_slot = self.slot(InternalIndex::new(self.capacity as usize), 0);
        visitor.dyn_visit_compressed_root_pointers(root, Ptr::null(), first_slot, end_slot);
    }

    #[inline]
    pub unsafe fn iterate_elements_range(&self, root: Root, visitor: Ptr<RootVisitor>, start: i32, end: i32) {
        // DCHECK_LE(0, start);
        // DCHECK_LE(start, end);
        // DCHECK_LE(end, capacity);
        let first_slot = self.slot(InternalIndex::new(start as usize), 0);
        let end_slot = self.slot(InternalIndex::new(end as usize), 0);
        visitor.dyn_visit_compressed_root_pointers(root, Ptr::null(), first_slot, end_slot);
    }

    #[inline]
    pub unsafe fn find_entry<IsolateT: Copy, T: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        key: Ptr<T>,
        hash: u32,
    ) -> InternalIndex
    where
        PtrComprCageBase: New<IsolateT>,
        OffHeapStringHashSet: KeyIsMatch<IsolateT, T>,
    {
        let derived_this = self.p().cast::<OffHeapStringHashSet>();
        let mut count: u32 = 1;
        let mut entry = Self::first_probe(hash, self.capacity as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = derived_this.get_key(<PtrComprCageBase as New<IsolateT>>::new(isolate), entry);
                if element.eq(Self::empty_element().base) {
                    return InternalIndex::not_found();
                }
                if element.eq(Self::deleted_element().base) {
                    break 'next;
                }
                if <OffHeapStringHashSet as KeyIsMatch<IsolateT, T>>::key_is_match(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::next_probe(entry, count, self.capacity as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn find_insertion_entry(&self, cage_base: PtrComprCageBase, hash: u32) -> InternalIndex {
        // The derived class must guarantee the hash table is never full.
        // DCHECK(has_sufficient_capacity_to_add(1));
        let derived_this = self.p().cast::<OffHeapStringHashSet>();
        let mut count: u32 = 1;
        let mut entry = Self::first_probe(hash, self.capacity as u32);
        loop {
            // TODO(leszeks): Consider delaying the decompression until after the
            // comparisons against empty/deleted.
            let element = derived_this.get_key(cage_base, entry);
            if !Self::is_key(element) {
                return entry;
            }
            entry = Self::next_probe(entry, count, self.capacity as u32);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn find_entry_or_insertion_entry<IsolateT: Copy, T: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        key: Ptr<T>,
        hash: u32,
    ) -> InternalIndex
    where
        PtrComprCageBase: New<IsolateT>,
        OffHeapStringHashSet: KeyIsMatch<IsolateT, T>,
    {
        // The derived class must guarantee the hash table is never full.
        // DCHECK(has_sufficient_capacity_to_add(1));
        let derived_this = self.p().cast::<OffHeapStringHashSet>();
        let mut insertion_entry = InternalIndex::not_found();
        let mut count: u32 = 1;
        let mut entry = Self::first_probe(hash, self.capacity as u32);
        loop {
            'next: {
                // TODO(leszeks): Consider delaying the decompression until after the
                // comparisons against empty/deleted.
                let element = derived_this.get_key(<PtrComprCageBase as New<IsolateT>>::new(isolate), entry);
                if element.eq(Self::empty_element().base) {
                    // Empty entry, it's our insertion entry if there was no previous Hole.
                    if insertion_entry.is_not_found() {
                        return entry;
                    }
                    return insertion_entry;
                }
                if element.eq(Self::deleted_element().base) {
                    // Holes are potential insertion candidates, but we continue the search
                    // in case we find the actual matching entry.
                    if insertion_entry.is_not_found() {
                        insertion_entry = entry;
                    }
                    break 'next;
                }
                if <OffHeapStringHashSet as KeyIsMatch<IsolateT, T>>::key_is_match(isolate, key, element) {
                    return entry;
                }
            }
            entry = Self::next_probe(entry, count, self.capacity as u32);
            count = count.wrapping_add(1);
        }
    }

    /// Returns memory to hold a Derived, which may be inline inside Container. The
    /// offset of the elements field relative to Container must be passed for
    /// static layout checks.
    #[inline]
    pub unsafe fn allocate(capacity: i32) -> Ptr<rt::c_void> {
        // Make sure that the elements array is at the end of Container, with no
        // padding, so that subsequent elements can be accessed as offsets from
        // elements.
        // Make sure that elements is aligned when Container is aligned.
        aligned_alloc_with_retry(
            size_of::<StringTableData>().wrapping_add(Self::get_size_excluding_header_with_capacity(capacity)),
            align_of::<StringTableData>().max(align_of::<Ptr<rt::c_void>>()),
        )
    }

    #[inline]
    pub unsafe fn free(table: Ptr<rt::c_void>) { aligned_free(table); }
}

pub trait New<T>: Sized {
    unsafe fn new(isolate: Ptr<T>) -> PtrComprCageBase;
}

pub trait KeyIsMatch<IsolateT, StringTableKey>: Sized {
    unsafe fn key_is_match(isolate: Ptr<IsolateT>, key: Ptr<StringTableKey>, obj: TaggedObject) -> bool;
}
