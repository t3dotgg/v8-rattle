// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/free-list.cc, src/heap/cppgc-internal/free-list.h

use crate::include::cppgc::heap_statistics::FreeListStatistics;
use crate::lib::algorithm::all_of;
use crate::lib::array::array;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::type_traits::CallWithOpts;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::copies::base::bits::which_power_of_two_u32;
use crate::src::copies::lib::algorithm::fill_free_list_entry;
use crate::src::copies::lib::bit::bit_floor;
use crate::src::heap::cppgc_internal::globals::{AccessMode, FREE_LIST_ENTRY_SIZE, FREE_LIST_GC_INFO_INDEX, PAGE_SIZE_LOG2};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Filler {
    pub base: HeapObjectHeader,
}

impl Filler {
    #[inline]
    pub unsafe fn construct(this: *mut Self, size: usize) {
        HeapObjectHeader::construct(this as *mut HeapObjectHeader, size, FREE_LIST_GC_INFO_INDEX);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList {
    /// All |Entry|s in the nth list have size >= 2^n.
    pub free_list_heads: array<*mut FreeListEntry, 17>,
    pub free_list_tails: array<*mut FreeListEntry, 17>,
    pub biggest_free_list_index: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListBlock {
    pub address: *mut rt::c_void,
    pub size: usize,
}

impl Filler {
    #[inline]
    pub unsafe fn create_at(memory: *mut rt::c_void, size: usize) -> *mut Self {
        // The memory area only needs to unpoisoned when running with ASAN. Zapped
        // values (DEBUG) or uninitialized values (MSAN) are overwritten below.
        let p = memory as *mut Self;
        Self::construct(p, size);
        p
    }
}

pub unsafe fn bucket_index_for_size(size: u32) -> u32 { which_power_of_two_u32(bit_floor(size)) as u32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeListEntry {
    pub base: HeapObjectHeader,
    pub next: *mut FreeListEntry,
}

impl FreeListEntry {
    #[inline]
    pub unsafe fn create_at(memory: *mut rt::c_void, size: usize) -> *mut Self {
        // Make sure the freelist header is writable. SET_MEMORY_ACCESSIBLE is not
        // needed as we write the whole payload of Entry.
        let p = memory as *mut Self;
        Self::construct(p, size);
        p
    }

    #[inline]
    pub unsafe fn next(self) -> *mut Self { self.next }

    #[inline]
    pub unsafe fn set_next(this: *mut Self, next: *mut Self) { (*this).next = next; }

    #[inline]
    pub unsafe fn link(this: *mut Self, previous_next: *mut *mut Self) {
        (*this).next = *previous_next;
        *previous_next = this;
    }

    #[inline]
    pub unsafe fn unlink(this: *mut Self, previous_next: *mut *mut Self) {
        *previous_next = (*this).next;
        (*this).next = std::ptr::null_mut::<Self>();
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, size: usize) {
        HeapObjectHeader::construct(this as *mut HeapObjectHeader, size, FREE_LIST_GC_INFO_INDEX);
        (*this).next = std::ptr::null_mut::<Self>();
        const { assert!(size_of::<Self>() == FREE_LIST_ENTRY_SIZE, "Sizes must match") };
    }
}

impl FreeList {
    pub unsafe fn construct(this: *mut Self) {
        (*this).biggest_free_list_index = 0;
        Self::clear(this);
    }

    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).free_list_heads = (*other).free_list_heads;
        (*this).free_list_tails = (*other).free_list_tails;
        (*this).biggest_free_list_index = (*other).biggest_free_list_index;
        Self::clear(other);
    }

    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::clear(this);
        Self::append(this, other);
        this
    }

    /// Adds block to the freelist. The minimal block size is a words. Regular
    /// entries have two words and unusable filler entries have a single word.
    pub unsafe fn add(this: *mut Self, block: FreeListBlock) { Self::add_returning_unused_bounds(this, block); }

    /// Same as `Add()` but also returns the bounds of memory that is not required
    /// for free list management.
    pub unsafe fn add_returning_unused_bounds(this: *mut Self, block: FreeListBlock) -> pair<*mut u8, *mut u8> {
        let size = block.size;
        if size < size_of::<FreeListEntry>() {
            // Create wasted entry. This can happen when an almost emptied linear
            // allocation buffer is returned to the freelist.
            // This could be SET_MEMORY_ACCESSIBLE. Since there's no payload, the next
            // operating overwrites the memory completely, and we can thus avoid
            // zeroing it out.
            let filler = Filler::create_at(block.address, size);
            return pair::with_u1(filler.add(1) as *mut u8, filler.add(1) as *mut u8);
        }
        let entry = FreeListEntry::create_at(block.address, size);
        let index = bucket_index_for_size(size as u32) as usize;
        FreeListEntry::link(entry, array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*this).free_list_heads, index));
        (*this).biggest_free_list_index = (*this).biggest_free_list_index.max(index);
        if (*entry).next().is_null() {
            *array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*this).free_list_tails, index) = entry;
        }
        pair::with_u1(entry.add(1) as *mut u8, (entry as *mut u8).add(size))
    }

    /// Append other freelist into this.
    pub unsafe fn append(this: *mut Self, other: *mut Self) {
        // Newly created entries get added to the head.
        let mut index: usize = 0;
        while index < array::<*mut FreeListEntry, 17>::size_2(&raw const (*this).free_list_tails) {
            let other_tail = *array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*other).free_list_tails, index);
            let this_head = array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*this).free_list_heads, index);
            if !other_tail.is_null() {
                FreeListEntry::set_next(other_tail, *this_head);
                if (*this_head).is_null() {
                    *array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*this).free_list_tails, index) = other_tail;
                }
                *this_head = *array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*other).free_list_heads, index);
                *array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*other).free_list_heads, index) =
                    std::ptr::null_mut::<FreeListEntry>();
                *array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*other).free_list_tails, index) =
                    std::ptr::null_mut::<FreeListEntry>();
            }
            index += 1;
        }
        (*this).biggest_free_list_index = (*this).biggest_free_list_index.max((*other).biggest_free_list_index);
        (*other).biggest_free_list_index = 0;
    }

    /// Allocates entries which are at least of the provided size.
    pub unsafe fn allocate(this: *mut Self, allocation_size: usize) -> FreeListBlock {
        // Try reusing a block from the largest bin. The underlying reasoning
        // being that we want to amortize this slow allocation call by carving
        // off as a large a free block as possible in one go; a block that will
        // service this block and let following allocations be serviced quickly
        // by bump allocation.
        // bucket_size represents minimal size of entries in a bucket.
        let mut bucket_size: usize = 1usize.wrapping_shl((*this).biggest_free_list_index as u32);
        let mut index = (*this).biggest_free_list_index;
        while index > 0 {
            let entry = *array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*this).free_list_heads, index);
            if allocation_size > bucket_size {
                // Final bucket candidate; check initial entry if it is able
                // to service this allocation. Do not perform a linear scan,
                // as it is considered too costly.
                if entry.is_null()
                    || HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(
                        entry as *const HeapObjectHeader,
                    ) < allocation_size
                {
                    break;
                }
            }
            if !entry.is_null() {
                if (*entry).next().is_null() {
                    *array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*this).free_list_tails, index) =
                        std::ptr::null_mut::<FreeListEntry>();
                }
                FreeListEntry::unlink(
                    entry,
                    array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*this).free_list_heads, index),
                );
                (*this).biggest_free_list_index = index;
                return FreeListBlock {
                    address: entry as *mut rt::c_void,
                    size: HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(
                        entry as *const HeapObjectHeader,
                    ),
                };
            }
            index -= 1;
            bucket_size >>= 1;
        }
        (*this).biggest_free_list_index = index;
        FreeListBlock { address: std::ptr::null_mut::<rt::c_void>(), size: 0 }
    }

    pub unsafe fn clear(this: *mut Self) {
        fill_free_list_entry(
            array::<*mut FreeListEntry, 17>::begin_mut(&raw mut (*this).free_list_heads),
            array::<*mut FreeListEntry, 17>::end_mut(&raw mut (*this).free_list_heads),
            &std::ptr::null_mut::<rt::c_void>(),
        );
        fill_free_list_entry(
            array::<*mut FreeListEntry, 17>::begin_mut(&raw mut (*this).free_list_tails),
            array::<*mut FreeListEntry, 17>::end_mut(&raw mut (*this).free_list_tails),
            &std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).biggest_free_list_index = 0;
    }

    pub unsafe fn size(this: *const Self) -> usize {
        let mut size: usize = 0;
        for mut entry in rt::values(
            array::<*mut FreeListEntry, 17>::begin(&raw const (*this).free_list_heads).__i,
            array::<*mut FreeListEntry, 17>::end(&raw const (*this).free_list_heads).__i,
        ) {
            while !entry.is_null() {
                size = size.wrapping_add(HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(
                    entry as *const HeapObjectHeader,
                ));
                entry = (*entry).next();
            }
        }
        size
    }

    pub unsafe fn is_empty(this: *const Self) -> bool {
        all_of::<__wrap_iter<*const *mut FreeListEntry>, FreeListIsEmptyClosure>(
            array::<*mut FreeListEntry, 17>::cbegin(&raw const (*this).free_list_heads),
            array::<*mut FreeListEntry, 17>::cend(&raw const (*this).free_list_heads),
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
    pub unsafe fn call(this: *const Self, entry: *const FreeListEntry) -> bool { entry.is_null() }
}

rt::forward!(FreeListIsEmptyClosure as CallWithOpts<FreeListEntry, bool, 0, (), ()>: call(this: *const Self, entry: *const FreeListEntry) -> bool = Self::call);

impl FreeList {
    pub unsafe fn contains_for_testing(this: *const Self, block: FreeListBlock) -> bool {
        for list in rt::values(
            array::<*mut FreeListEntry, 17>::begin(&raw const (*this).free_list_heads).__i,
            array::<*mut FreeListEntry, 17>::end(&raw const (*this).free_list_heads).__i,
        ) {
            let mut entry = list;
            while !entry.is_null() {
                if entry as *mut rt::c_void <= block.address
                    && (block.address as *mut u8).add(block.size)
                        <= (entry as *mut u8).add(HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(
                            entry as *const HeapObjectHeader,
                        ))
                {
                    return true;
                }
                entry = (*entry).next();
            }
        }
        false
    }

    pub unsafe fn is_consistent(this: *const Self, index: usize) -> bool {
        // Check that freelist head and tail pointers are consistent, i.e.
        // - either both are nulls (no entries in the bucket);
        // - or both are non-nulls and the tail points to the end.
        ((*array::<*mut FreeListEntry, 17>::index(&raw const (*this).free_list_heads, index)).is_null()
            && (*array::<*mut FreeListEntry, 17>::index(&raw const (*this).free_list_tails, index)).is_null())
            || (!(*array::<*mut FreeListEntry, 17>::index(&raw const (*this).free_list_heads, index)).is_null()
                && !(*array::<*mut FreeListEntry, 17>::index(&raw const (*this).free_list_tails, index)).is_null()
                && (**array::<*mut FreeListEntry, 17>::index(&raw const (*this).free_list_tails, index))
                    .next()
                    .is_null())
    }

    pub unsafe fn collect_statistics(this: *mut Self, free_list_stats: *mut FreeListStatistics) {
        let bucket_size = &raw mut (*free_list_stats).bucket_size;
        let free_count = &raw mut (*free_list_stats).free_count;
        let free_size = &raw mut (*free_list_stats).free_size;
        for i in 0..PAGE_SIZE_LOG2 {
            let mut entry_count: usize = 0;
            let mut entry_size: usize = 0;
            let mut entry = *array::<*mut FreeListEntry, 17>::index_mut(&raw mut (*this).free_list_heads, i);
            while !entry.is_null() {
                entry_count = entry_count.wrapping_add(1);
                entry_size =
                    entry_size.wrapping_add(HeapObjectHeader::allocated_size::<{ AccessMode::NonAtomic as u8 }>(
                        entry as *const HeapObjectHeader,
                    ));
                entry = (*entry).next();
            }
            vector::<usize, allocator<usize>>::push_back_usize(bucket_size, 1 << i);
            vector::<usize, allocator<usize>>::push_back_copy_usize_2(free_count, entry_count);
            vector::<usize, allocator<usize>>::push_back_copy_usize_2(free_size, entry_size);
        }
    }
}
