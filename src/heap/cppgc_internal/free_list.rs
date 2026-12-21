// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/free-list.cc, src/heap/cppgc-internal/free-list.h

use crate::include::cppgc::heap_statistics::FreeListStatistics;
use crate::lib::algorithm::fill;
use crate::lib::array::array;
use crate::lib::utility::pair;
use crate::src::copies::base::bits::which_power_of_two_u32;
use crate::src::copies::lib::algorithm::all_of_free_list_entry;
use crate::src::copies::lib::bit::bit_floor;
use crate::src::heap::cppgc_internal::globals::{AccessMode, FREE_LIST_ENTRY_SIZE, FREE_LIST_GC_INFO_INDEX, PAGE_SIZE_LOG2};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::cppgc_internal::globals::PAGE_SIZE};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Filler {
    pub base: HeapObjectHeader,
}

rt::derives!(Filler, base: HeapObjectHeader);

impl Filler {
    #[inline]
    pub unsafe fn construct(&self, size: usize) { HeapObjectHeader::construct(self, size, FREE_LIST_GC_INFO_INDEX); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList {
    /// All |Entry|s in the nth list have size >= 2^n.
    pub free_list_heads: array<Ptr<FreeListEntry>, 17>,
    pub free_list_tails: array<Ptr<FreeListEntry>, 17>,
    pub biggest_free_list_index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListBlock {
    pub address: Ptr<rt::c_void>,
    pub size: usize,
}

impl Filler {
    #[inline]
    pub unsafe fn create_at(memory: Ptr<rt::c_void>, size: usize) -> Ptr<Self> {
        // The memory area only needs to unpoisoned when running with ASAN. Zapped
        // values (DEBUG) or uninitialized values (MSAN) are overwritten below.
        let p = memory.cast::<Self>();
        p.construct(size);
        p
    }
}

pub unsafe fn bucket_index_for_size(size: u32) -> u32 { which_power_of_two_u32(bit_floor(size)) as u32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListEntry {
    pub base: HeapObjectHeader,
    pub next: Ptr<FreeListEntry>,
}

rt::derives!(FreeListEntry, base: HeapObjectHeader);

impl FreeListEntry {
    #[inline]
    pub unsafe fn create_at(memory: Ptr<rt::c_void>, size: usize) -> Ptr<Self> {
        // Make sure the freelist header is writable. SET_MEMORY_ACCESSIBLE is not
        // needed as we write the whole payload of Entry.
        let p = memory.cast::<Self>();
        p.construct(size);
        p
    }

    #[inline]
    pub unsafe fn next(self) -> Ptr<Self> { self.next }

    #[inline]
    pub unsafe fn set_next(&self, next: Ptr<Self>) { self.m().next = next; }

    #[inline]
    pub unsafe fn link(&self, previous_next: Ptr<Ptr<Self>>) {
        self.m().next = *previous_next;
        *previous_next.m() = self.p();
    }

    #[inline]
    pub unsafe fn unlink(&self, previous_next: Ptr<Ptr<Self>>) {
        *previous_next.m() = self.next;
        self.m().next = Ptr::null();
    }

    #[inline]
    pub unsafe fn construct(&self, size: usize) {
        HeapObjectHeader::construct(self, size, FREE_LIST_GC_INFO_INDEX);
        self.m().next = Ptr::null();
        const { assert!(size_of::<Self>() == FREE_LIST_ENTRY_SIZE, "Sizes must match") };
    }
}

impl FreeList {
    pub unsafe fn construct(&self) {
        self.m().biggest_free_list_index = 0;
        self.clear();
    }

    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().free_list_heads = other.free_list_heads;
        self.m().free_list_tails = other.free_list_tails;
        self.m().biggest_free_list_index = other.biggest_free_list_index;
        other.clear();
    }

    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.clear();
        self.append(other);
        rt::dcheck!(other.is_empty());
        self.p()
    }

    /// Adds block to the freelist. The minimal block size is a words. Regular
    /// entries have two words and unusable filler entries have a single word.
    pub unsafe fn add(&self, block: FreeListBlock) { self.add_returning_unused_bounds(block); }

    /// Same as `Add()` but also returns the bounds of memory that is not required
    /// for free list management.
    pub unsafe fn add_returning_unused_bounds(&self, block: FreeListBlock) -> pair<Ptr<u8>, Ptr<u8>> {
        let size = block.size;
        rt::dcheck!(PAGE_SIZE > size);
        rt::dcheck!(size_of::<HeapObjectHeader>() <= size);
        if size < size_of::<FreeListEntry>() {
            // Create wasted entry. This can happen when an almost emptied linear
            // allocation buffer is returned to the freelist.
            // This could be SET_MEMORY_ACCESSIBLE. Since there's no payload, the next
            // operating overwrites the memory completely, and we can thus avoid
            // zeroing it out.
            let filler = Filler::create_at(block.address, size);
            rt::dcheck!(block.address.cast::<u8>().add(size) == HeapObjectHeader::object_end(&*filler));
            rt::dcheck!(filler.add(1).cast() == HeapObjectHeader::object_end(&*filler));
            return pair::with_u1(filler.add(1).cast(), filler.add(1).cast());
        }
        let entry = FreeListEntry::create_at(block.address, size);
        let index = bucket_index_for_size(size as u32) as usize;
        entry.link(self.free_list_heads.index_mut(index));
        self.m().biggest_free_list_index = self.biggest_free_list_index.max(index);
        if entry.next().is_null() {
            *self.free_list_tails.index_mut(index).m() = entry;
        }
        rt::dcheck!(HeapObjectHeader::object_end(&*entry) == entry.cast::<u8>().add(size));
        pair::with_u1(entry.add(1).cast(), entry.cast::<u8>().add(size))
    }

    /// Append other freelist into this.
    pub unsafe fn append(&self, other: Ptr<Self>) {
        rt::dcheck!(self.p() != other);
        // Newly created entries get added to the head.
        let mut index: usize = 0;
        while index < self.free_list_tails.size_2() {
            let other_tail = *other.free_list_tails.index_mut(index);
            let this_head = self.free_list_heads.index_mut(index);
            if !other_tail.is_null() {
                other_tail.set_next(*this_head);
                if (*this_head).is_null() {
                    *self.free_list_tails.index_mut(index).m() = other_tail;
                }
                *this_head.m() = *other.free_list_heads.index_mut(index);
                *other.free_list_heads.index_mut(index).m() = Ptr::null();
                *other.free_list_tails.index_mut(index).m() = Ptr::null();
            }
            index += 1;
        }
        self.m().biggest_free_list_index = self.biggest_free_list_index.max(other.biggest_free_list_index);
        other.m().biggest_free_list_index = 0;
        rt::dcheck!(other.is_empty());
    }

    /// Allocates entries which are at least of the provided size.
    pub unsafe fn allocate(&self, allocation_size: usize) -> FreeListBlock {
        // Try reusing a block from the largest bin. The underlying reasoning
        // being that we want to amortize this slow allocation call by carving
        // off as a large a free block as possible in one go; a block that will
        // service this block and let following allocations be serviced quickly
        // by bump allocation.
        // bucket_size represents minimal size of entries in a bucket.
        let mut bucket_size: usize = 1usize.wrapping_shl(self.biggest_free_list_index as u32);
        let mut index = self.biggest_free_list_index;
        while index > 0 {
            rt::dcheck!(self.is_consistent(index));
            let entry = *self.free_list_heads.index_mut(index);
            if allocation_size > bucket_size {
                // Final bucket candidate; check initial entry if it is able
                // to service this allocation. Do not perform a linear scan,
                // as it is considered too costly.
                if entry.is_null() || entry.allocated_size::<{ AccessMode::NonAtomic as u8 }>() < allocation_size {
                    break;
                }
            }
            if !entry.is_null() {
                if entry.next().is_null() {
                    // DCHECK_EQ(entry, free_list_tails[index]);
                    *self.free_list_tails.index_mut(index).m() = Ptr::null();
                }
                entry.unlink(self.free_list_heads.index_mut(index));
                self.m().biggest_free_list_index = index;
                return FreeListBlock {
                    address: entry.cast(),
                    size: entry.allocated_size::<{ AccessMode::NonAtomic as u8 }>(),
                };
            }
            index -= 1;
            bucket_size >>= 1;
        }
        self.m().biggest_free_list_index = index;
        FreeListBlock { address: Ptr::null(), size: 0 }
    }

    pub unsafe fn clear(&self) {
        fill::<_, Ptr<rt::c_void>, _>(
            self.free_list_heads.begin_mut(),
            self.free_list_heads.end_mut(),
            Ptr::to(&mut Ptr::null()),
        );
        fill::<_, Ptr<rt::c_void>, _>(
            self.free_list_tails.begin_mut(),
            self.free_list_tails.end_mut(),
            Ptr::to(&mut Ptr::null()),
        );
        self.m().biggest_free_list_index = 0;
    }

    pub unsafe fn size(&self) -> usize {
        let mut size: usize = 0;
        for mut entry in rt::values(self.free_list_heads.begin().__i, self.free_list_heads.end().__i) {
            while !entry.is_null() {
                size = size.wrapping_add(entry.allocated_size::<{ AccessMode::NonAtomic as u8 }>());
                entry = entry.next();
            }
        }
        size
    }

    pub unsafe fn is_empty(&self) -> bool {
        all_of_free_list_entry(
            self.free_list_heads.cbegin(),
            self.free_list_heads.cend(),
            FreeListIsEmptyClosure { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListIsEmptyClosure {
    pub _empty: u8,
}

impl FreeListIsEmptyClosure {
    #[inline]
    pub unsafe fn call(&self, entry: Ptr<FreeListEntry>) -> bool { entry.is_null() }
}

impl FreeList {
    pub unsafe fn contains_for_testing(&self, block: FreeListBlock) -> bool {
        for list in rt::values(self.free_list_heads.begin().__i, self.free_list_heads.end().__i) {
            let mut entry = list;
            while !entry.is_null() {
                if entry.cast() <= block.address
                    && block.address.cast::<u8>().add(block.size)
                        <= entry.cast::<u8>().add(entry.allocated_size::<{ AccessMode::NonAtomic as u8 }>())
                {
                    return true;
                }
                entry = entry.next();
            }
        }
        false
    }

    pub unsafe fn is_consistent(&self, index: usize) -> bool {
        // Check that freelist head and tail pointers are consistent, i.e.
        // - either both are nulls (no entries in the bucket);
        // - or both are non-nulls and the tail points to the end.
        ((*self.free_list_heads.index(index)).is_null() && (*self.free_list_tails.index(index)).is_null())
            || (!(*self.free_list_heads.index(index)).is_null()
                && !(*self.free_list_tails.index(index)).is_null()
                && (*self.free_list_tails.index(index)).next().is_null())
    }

    pub unsafe fn collect_statistics(&self, free_list_stats: Ptr<FreeListStatistics>) {
        let bucket_size = free_list_stats.bucket_size.p();
        let free_count = free_list_stats.free_count.p();
        let free_size = free_list_stats.free_size.p();
        // DCHECK(bucket_size.empty());
        // DCHECK(free_count.empty());
        // DCHECK(free_size.empty());
        for i in 0..PAGE_SIZE_LOG2 {
            let mut entry_count: usize = 0;
            let mut entry_size: usize = 0;
            let mut entry = *self.free_list_heads.index_mut(i);
            while !entry.is_null() {
                entry_count = entry_count.wrapping_add(1);
                entry_size = entry_size.wrapping_add(entry.allocated_size::<{ AccessMode::NonAtomic as u8 }>());
                entry = entry.next();
            }
            bucket_size.push_back_usize(1 << i);
            free_count.push_back_copy_usize_2(entry_count);
            free_size.push_back_copy_usize_2(entry_size);
        }
    }
}
