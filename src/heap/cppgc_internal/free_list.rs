// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/free-list.cc, src/heap/cppgc-internal/free-list.h

use crate::include::cppgc::heap_statistics::HeapStatistics_FreeListStatistics;
use crate::lib::__algorithm::fill::fill_78a7;
use crate::lib::__bit::bit_floor::bit_floor_u32;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;
use crate::lib::array::__Cr_array_b7f31;
use crate::src::copies::base::bits::WhichPowerOfTwo_u32;
use crate::src::copies::lib::__algorithm::all_of::all_of_3fb6;
use crate::src::heap::cppgc_internal::globals::{kFreeListEntrySize, kFreeListGCInfoIndex, kPageSizeLog2};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;

pub unsafe fn BucketIndexForSize(size: u32) -> u32 { WhichPowerOfTwo_u32(bit_floor_u32(size)) as u32 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList_Entry {
    pub base: HeapObjectHeader,
    pub next_: *mut FreeList_Entry,
}

impl FreeList_Entry {
    #[inline]
    pub unsafe fn CreateAt(memory: *mut rt::c_void, size: usize) -> *mut Self {
        // Make sure the freelist header is writable. SET_MEMORY_ACCESSIBLE is not
        // needed as we write the whole payload of Entry.
        let p_1 = memory as *mut Self;
        Self::ctor(p_1, size);
        p_1
    }

    #[inline]
    pub unsafe fn Next(self) -> *mut Self { self.next_ }

    #[inline]
    pub unsafe fn SetNext(this: *mut Self, next: *mut Self) { (*this).next_ = next; }

    #[inline]
    pub unsafe fn Link(this: *mut Self, previous_next: *mut *mut Self) {
        (*this).next_ = *previous_next;
        *previous_next = this;
    }

    #[inline]
    pub unsafe fn Unlink(this: *mut Self, previous_next: *mut *mut Self) {
        *previous_next = (*this).next_;
        (*this).next_ = std::ptr::null_mut::<Self>();
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, size: usize) {
        HeapObjectHeader::ctor(this as *mut HeapObjectHeader, size, kFreeListGCInfoIndex);
        (*this).next_ = std::ptr::null_mut::<Self>();
        const { assert!(size_of::<Self>() == kFreeListEntrySize, "Sizes must match") };
    }
}

impl FreeList {
    pub unsafe fn ctor(this: *mut Self) {
        (*this).biggest_free_list_index_ = 0;
        Self::Clear(this);
    }

    pub unsafe fn ctor_FreeList_ref(this: *mut Self, other: *mut Self) {
        (*this).free_list_heads_ = (*other).free_list_heads_;
        (*this).free_list_tails_ = (*other).free_list_tails_;
        (*this).biggest_free_list_index_ = (*other).biggest_free_list_index_;
        Self::Clear(other);
    }

    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::Clear(this);
        Self::Append(this, other);
        this
    }

    /// Adds block to the freelist. The minimal block size is a words. Regular
    /// entries have two words and unusable filler entries have a single word.
    pub unsafe fn Add(this: *mut Self, block: FreeList_Block) { Self::AddReturningUnusedBounds(this, block); }

    /// Same as `Add()` but also returns the bounds of memory that is not required
    /// for free list management.
    pub unsafe fn AddReturningUnusedBounds(this: *mut Self, block: FreeList_Block) -> pair<*mut u8, *mut u8> {
        let size = block.size;
        if size < size_of::<FreeList_Entry>() {
            // Create wasted entry. This can happen when an almost emptied linear
            // allocation buffer is returned to the freelist.
            // This could be SET_MEMORY_ACCESSIBLE. Since there's no payload, the next
            // operating overwrites the memory completely, and we can thus avoid
            // zeroing it out.
            let filler = Filler::CreateAt(block.address, size);
            return pair::<*mut u8, *mut u8>::__Cr_new_T_T_155_a811d(
                filler.add(1) as *mut u8,
                filler.add(1) as *mut u8,
            );
        }
        let entry = FreeList_Entry::CreateAt(block.address, size);
        let index = BucketIndexForSize(size as u32) as usize;
        FreeList_Entry::Link(
            entry,
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*this).free_list_heads_, index),
        );
        (*this).biggest_free_list_index_ = (*this).biggest_free_list_index_.max(index);
        if (*entry).Next().is_null() {
            *__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*this).free_list_tails_, index) = entry;
        }
        pair::<*mut u8, *mut u8>::__Cr_new_T_T_155_a811d(entry.add(1) as *mut u8, (entry as *mut u8).add(size))
    }

    /// Append other freelist into this.
    pub unsafe fn Append(this: *mut Self, other: *mut Self) {
        // Newly created entries get added to the head.
        let mut index: usize = 0;
        while index
            < __Cr_array_b7f31::<*mut FreeList_Entry, 17>::__Cr_size_const_4e757(&raw const (*this).free_list_tails_)
        {
            let other_tail =
                *__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*other).free_list_tails_, index);
            let this_head =
                __Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*this).free_list_heads_, index);
            if !other_tail.is_null() {
                FreeList_Entry::SetNext(other_tail, *this_head);
                if (*this_head).is_null() {
                    *__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*this).free_list_tails_, index) =
                        other_tail;
                }
                *this_head =
                    *__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*other).free_list_heads_, index);
                *__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*other).free_list_heads_, index) =
                    std::ptr::null_mut::<FreeList_Entry>();
                *__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*other).free_list_tails_, index) =
                    std::ptr::null_mut::<FreeList_Entry>();
            }
            index = index.wrapping_add(1);
        }
        (*this).biggest_free_list_index_ = (*this).biggest_free_list_index_.max((*other).biggest_free_list_index_);
        (*other).biggest_free_list_index_ = 0;
    }

    /// Allocates entries which are at least of the provided size.
    pub unsafe fn Allocate(this: *mut Self, allocation_size: usize) -> FreeList_Block {
        // Try reusing a block from the largest bin. The underlying reasoning
        // being that we want to amortize this slow allocation call by carving
        // off as a large a free block as possible in one go; a block that will
        // service this block and let following allocations be serviced quickly
        // by bump allocation.
        // bucket_size represents minimal size of entries in a bucket.
        let mut bucket_size: usize = 1usize.wrapping_shl((*this).biggest_free_list_index_ as u32);
        let mut index = (*this).biggest_free_list_index_;
        while index > 0 {
            let entry =
                *__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*this).free_list_heads_, index);
            if allocation_size > bucket_size {
                // Final bucket candidate; check initial entry if it is able
                // to service this allocation. Do not perform a linear scan,
                // as it is considered too costly.
                if entry.is_null()
                    || HeapObjectHeader::AllocatedSize_0(entry as *const HeapObjectHeader) < allocation_size
                {
                    break;
                }
            }
            if !entry.is_null() {
                if (*entry).Next().is_null() {
                    *__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*this).free_list_tails_, index) =
                        std::ptr::null_mut::<FreeList_Entry>();
                }
                FreeList_Entry::Unlink(
                    entry,
                    __Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*this).free_list_heads_, index),
                );
                (*this).biggest_free_list_index_ = index;
                return FreeList_Block {
                    address: entry as *mut rt::c_void,
                    size: HeapObjectHeader::AllocatedSize_0(entry as *const HeapObjectHeader),
                };
            }
            index = index.wrapping_sub(1);
            bucket_size >>= 1;
        }
        (*this).biggest_free_list_index_ = index;
        FreeList_Block { address: std::ptr::null_mut::<rt::c_void>(), size: 0 }
    }

    pub unsafe fn Clear(this: *mut Self) {
        fill_78a7(
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::begin(&raw mut (*this).free_list_heads_),
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::end(&raw mut (*this).free_list_heads_),
            &std::ptr::null_mut::<rt::c_void>(),
        );
        fill_78a7(
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::begin(&raw mut (*this).free_list_tails_),
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::end(&raw mut (*this).free_list_tails_),
            &std::ptr::null_mut::<rt::c_void>(),
        );
        (*this).biggest_free_list_index_ = 0;
    }

    pub unsafe fn Size(this: *const Self) -> usize {
        let mut size: usize = 0;
        for mut entry in rt::values(
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::begin_const(&raw const (*this).free_list_heads_).__i_,
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::end_const(&raw const (*this).free_list_heads_).__i_,
        ) {
            while !entry.is_null() {
                size = size.wrapping_add(HeapObjectHeader::AllocatedSize_0(entry as *const HeapObjectHeader));
                entry = (*entry).Next();
            }
        }
        size
    }

    pub unsafe fn IsEmpty(this: *const Self) -> bool {
        all_of_3fb6(
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::cbegin(&raw const (*this).free_list_heads_),
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::cend(&raw const (*this).free_list_heads_),
            FreeList_IsEmpty_Lambda { _empty: 0 },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList_IsEmpty_Lambda {
    pub _empty: u8,
}

impl FreeList_IsEmpty_Lambda {
    #[inline]
    pub unsafe fn call_Entry(this: *const Self, entry: *const FreeList_Entry) -> bool { entry.is_null() }
}

impl FreeList {
    pub unsafe fn ContainsForTesting(this: *const Self, block: FreeList_Block) -> bool {
        for list in rt::values(
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::begin_const(&raw const (*this).free_list_heads_).__i_,
            __Cr_array_b7f31::<*mut FreeList_Entry, 17>::end_const(&raw const (*this).free_list_heads_).__i_,
        ) {
            let mut entry = list;
            while !entry.is_null() {
                if entry as *mut rt::c_void <= block.address
                    && (block.address as *mut u8).add(block.size)
                        <= (entry as *mut u8).add(HeapObjectHeader::AllocatedSize_0(entry as *const HeapObjectHeader))
                {
                    return true;
                }
                entry = (*entry).Next();
            }
        }
        false
    }

    pub unsafe fn IsConsistent(this: *const Self, index: usize) -> bool {
        // Check that freelist head and tail pointers are consistent, i.e.
        // - either both are nulls (no entries in the bucket);
        // - or both are non-nulls and the tail points to the end.
        ((*__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index_const(&raw const (*this).free_list_heads_, index))
            .is_null()
            && (*__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index_const(
                &raw const (*this).free_list_tails_,
                index,
            ))
            .is_null())
            || (!(*__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index_const(
                &raw const (*this).free_list_heads_,
                index,
            ))
            .is_null()
                && !(*__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index_const(
                    &raw const (*this).free_list_tails_,
                    index,
                ))
                .is_null()
                && (**__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index_const(
                    &raw const (*this).free_list_tails_,
                    index,
                ))
                .Next()
                .is_null())
    }

    pub unsafe fn CollectStatistics(this: *mut Self, free_list_stats: *mut HeapStatistics_FreeListStatistics) {
        let bucket_size = &raw mut (*free_list_stats).bucket_size;
        let free_count = &raw mut (*free_list_stats).free_count;
        let free_size = &raw mut (*free_list_stats).free_size;
        for i in 0..kPageSizeLog2 {
            let mut entry_count: usize = 0;
            let mut entry_size: usize = 0;
            let mut entry =
                *__Cr_array_b7f31::<*mut FreeList_Entry, 17>::op_index(&raw mut (*this).free_list_heads_, i);
            while !entry.is_null() {
                entry_count = entry_count.wrapping_add(1);
                entry_size =
                    entry_size.wrapping_add(HeapObjectHeader::AllocatedSize_0(entry as *const HeapObjectHeader));
                entry = (*entry).Next();
            }
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dc848(bucket_size, 1usize.wrapping_shl(i as u32));
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(free_count, entry_count);
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(free_size, entry_size);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Filler {
    pub base: HeapObjectHeader,
}

impl Filler {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, size: usize) {
        HeapObjectHeader::ctor(this as *mut HeapObjectHeader, size, kFreeListGCInfoIndex);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList {
    /// All |Entry|s in the nth list have size >= 2^n.
    pub free_list_heads_: __Cr_array_b7f31<*mut FreeList_Entry, 17>,
    pub free_list_tails_: __Cr_array_b7f31<*mut FreeList_Entry, 17>,
    pub biggest_free_list_index_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FreeList_Block {
    pub address: *mut rt::c_void,
    pub size: usize,
}

impl Filler {
    #[inline]
    pub unsafe fn CreateAt(memory: *mut rt::c_void, size: usize) -> *mut Self {
        // The memory area only needs to unpoisoned when running with ASAN. Zapped
        // values (DEBUG) or uninitialized values (MSAN) are overwritten below.
        let p_1 = memory as *mut Self;
        Self::ctor(p_1, size);
        p_1
    }
}
