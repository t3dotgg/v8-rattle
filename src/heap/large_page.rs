// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/large-page-inl.h, src/heap/large-page.cc, src/heap/large-page.h

use crate::include::v8_internal::MB;
use crate::src::base::flags::{Flags, bitor};
use crate::src::base::logging::fatal;
use crate::src::common::globals::{Executability, PageSize};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::basic_slot_set::{BasicSlotSet, EmptyBucketMode};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::Heap;
use crate::src::heap::list::ListNode;
use crate::src::heap::memory_chunk::MemoryChunkFlag;
use crate::src::heap::mutable_page::{MutablePage, RememberedSetType};
use crate::src::heap::remembered_set::RememberedSet;
use crate::src::heap::slot_set::TypedSlots;
use crate::src::objects::casting::sbx_cast_ptr;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::allocation::VirtualMemory;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargePage {
    pub base: MutablePage,
}

impl LargePage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MutablePage::destroy(this as *mut MutablePage); }

    /// A limit to guarantee that we do not overflow typed slot offset in the old
    /// to old remembered set. Note that this limit is higher than what assembler
    /// already imposes on x64 and ia32 architectures.
    pub const MAX_CODE_PAGE_SIZE: i32 = 512 * MB;

    #[inline]
    pub unsafe fn get_object(this: *const Self) -> TaggedHeapObject {
        HeapObject::from_address(BasePage::area_start(this as *const BasePage))
    }

    #[inline]
    pub unsafe fn next_page(this: *mut Self) -> *mut Self {
        sbx_cast_ptr::<MutablePage, Self, CastTraitsLargePage>(ListNode::<MutablePage>::next(
            &raw mut (*this).base.list_node,
        ))
    }

    #[inline]
    pub unsafe fn next_page_const(this: *const Self) -> *const Self {
        (*this).base.list_node.next_const() as *const Self
    }
}

pub trait NextPage<T>: Sized {
    unsafe fn next_page(this: T) -> T;
}

impl NextPage<*mut LargePage> for LargePage {
    #[inline(always)]
    unsafe fn next_page(this: *mut Self) -> *mut Self { LargePage::next_page(this) }
}

impl NextPage<*const LargePage> for LargePage {
    #[inline(always)]
    unsafe fn next_page(this: *const Self) -> *const Self { LargePage::next_page_const(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsLargePage {
    pub _empty: u8,
}

impl CastTraitsLargePage {
    #[inline]
    pub unsafe fn allow_from(page: *const BasePage) -> bool { BasePage::is_large(page) }
}

pub trait AllowFrom: Sized {
    unsafe fn allow_from(page: *const BasePage) -> bool;
}

impl AllowFrom for CastTraitsLargePage {
    #[inline(always)]
    unsafe fn allow_from(page: *const BasePage) -> bool { CastTraitsLargePage::allow_from(page) }
}

impl LargePage {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn from_heap_object(i: *mut Isolate, o: TaggedHeapObject) -> *mut Self {
        sbx_cast_ptr::<BasePage, Self, CastTraitsLargePage>(BasePage::from_heap_object_isolate(i, o))
    }

    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        space: *mut BaseSpace,
        chunk_size: usize,
        area_start: usize,
        area_end: usize,
        reservation: *mut VirtualMemory,
        executable: Executability,
        trusted_flags: *mut Flags<MemoryChunkFlag, usize>,
    ) {
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_move(t.p(), reservation);
            MutablePage::construct(
                this as *mut MutablePage,
                heap,
                space,
                chunk_size,
                area_start,
                area_end,
                t.live(),
                PageSize::Large,
                executable,
            );
        }
        const { assert!(Self::MAX_CODE_PAGE_SIZE <= TypedSlots::MAX_OFFSET) };
        if !matches!(executable, Executability::NOT_EXECUTABLE) && chunk_size > Self::MAX_CODE_PAGE_SIZE as usize {
            fatal!(c"Code page is too large.");
        }
        ListNode::<MutablePage>::initialize(MutablePage::list_node(this as *mut MutablePage));
        BasePage::set_is_large(this as *mut BasePage);
        (*this).base.trusted_main_thread_flags = bitor::<MemoryChunkFlag, usize>(
            MutablePage::compute_initial_flags(this as *const MutablePage, executable),
            MemoryChunkFlag::LARGE_PAGE,
        );
        *trusted_flags = (*this).base.trusted_main_thread_flags;
    }

    pub unsafe fn clear_out_of_live_range_slots(this: *mut Self, free_start: usize) {
        // area_end() might not be aligned to a full bucket size with large objects.
        // Align it to bucket size such that the following remove_range invocation just
        // drops the whole bucket and the bucket is reset to nullptr.
        let aligned_area_end = BasePage::chunk_address(this as *const BasePage).wrapping_add(
            BasicSlotSet::<4>::offset_for_bucket(MutablePage::buckets_in_slot_set(this as *const MutablePage)),
        );
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range::<3>(
            this as *mut MutablePage,
            free_start,
            aligned_area_end,
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range_typed::<3>(
            this as *mut MutablePage,
            free_start,
            BasePage::area_end(this as *const BasePage),
        );
    }
}
