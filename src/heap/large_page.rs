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
use crate::src::heap::spaces::NextPage;
use crate::src::objects::casting::{AllowFromWithPage, sbx_cast_ptr};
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
    pub unsafe fn next_page_mut(this: *mut Self) -> *mut Self {
        sbx_cast_ptr::<Self, MutablePage, CastTraitsLargePage>(ListNode::next_mut(&raw mut (*this).base.list_node))
    }

    #[inline]
    pub unsafe fn next_page(this: *const Self) -> *const Self { (*this).base.list_node.next() as *const Self }
}

rt::forward!(LargePage as NextPage<*mut LargePage>: next_page(this: *mut Self) -> *mut Self = Self::next_page_mut);
rt::forward!(LargePage as NextPage<*const LargePage>: next_page(this: *const Self) -> *const Self = Self::next_page);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsLargePage {
    pub _empty: u8,
}

impl CastTraitsLargePage {
    #[inline]
    pub unsafe fn allow_from(page: *const BasePage) -> bool { BasePage::is_large(page) }
}

rt::forward!(CastTraitsLargePage as AllowFromWithPage: allow_from(page: *const BasePage) -> bool = Self::allow_from);

impl LargePage {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn from_heap_object(i: *mut Isolate, o: TaggedHeapObject) -> *mut Self {
        sbx_cast_ptr::<Self, BasePage, CastTraitsLargePage>(BasePage::from_heap_object_isolate(i, o))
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
        ListNode::initialize(MutablePage::list_node(this as *mut MutablePage));
        BasePage::set_is_large(this as *mut BasePage);
        rt::dcheck!(BasePage::is_large(this as *const BasePage));
        (*this).base.trusted_main_thread_flags = bitor(
            MutablePage::compute_initial_flags(this as *const MutablePage, executable),
            MemoryChunkFlag::LARGE_PAGE,
        );
        *trusted_flags = (*this).base.trusted_main_thread_flags;
    }

    pub unsafe fn clear_out_of_live_range_slots(this: *mut Self, free_start: usize) {
        // DCHECK_NULL(slot_set<OLD_TO_NEW>());
        // DCHECK_NULL(typed_slot_set<OLD_TO_NEW>());
        // DCHECK_NULL(slot_set<OLD_TO_NEW_BACKGROUND>());
        // DCHECK_NULL(typed_slot_set<OLD_TO_NEW_BACKGROUND>());
        // DCHECK_NULL(slot_set<OLD_TO_OLD>());
        // DCHECK_NULL(typed_slot_set<OLD_TO_OLD>());
        rt::dcheck!(!BasePage::is_trusted(this as *const BasePage));
        // DCHECK_NULL(slot_set<TRUSTED_TO_TRUSTED>());
        // DCHECK_NULL(typed_slot_set<TRUSTED_TO_TRUSTED>());
        // DCHECK_NULL(slot_set<TRUSTED_TO_SHARED_TRUSTED>());
        // DCHECK_NULL(typed_slot_set<TRUSTED_TO_SHARED_TRUSTED>());
        // area_end() might not be aligned to a full bucket size with large objects.
        // Align it to bucket size such that the following remove_range invocation just
        // drops the whole bucket and the bucket is reset to nullptr.
        let aligned_area_end = BasePage::chunk_address(this as *const BasePage).wrapping_add(
            BasicSlotSet::<4>::offset_for_bucket(MutablePage::buckets_in_slot_set(this as *const MutablePage)),
        );
        rt::dcheck!(BasePage::area_end(this as *const BasePage) <= aligned_area_end);
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range(
            this as *mut MutablePage,
            free_start,
            aligned_area_end,
            EmptyBucketMode::FREE_EMPTY_BUCKETS,
        );
        RememberedSet::<{ RememberedSetType::OLD_TO_SHARED as u32 }>::remove_range_typed(
            this as *mut MutablePage,
            free_start,
            BasePage::area_end(this as *const BasePage),
        );
    }
}
