// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/normal-page-inl.h, src/heap/normal-page.cc, src/heap/normal-page.h

use std::ptr;
use crate::lib::map::MapU32U32;
use crate::src::base::build_config::REGULAR_PAGE_SIZE;
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::check;
use crate::src::common::globals::{AccessMode, Executability, PageSize, TAGGED_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FIRST_CATEGORY, FreeList, FreeListCategory, FreeMode};
use crate::src::heap::heap::Heap;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::list::ListNode;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::paged_spaces::{OldSpace, PagedSpaceBase};
use crate::src::heap::slot_set::TypedSlotSet;
use crate::src::heap::spaces::{NextPage, Space};
use crate::src::objects::casting::{AllowFromWithPage, sbx_cast_ptr};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::allocation::VirtualMemory;
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::AllocationSpace};

/// A mutable page of `REGULAR_PAGE_SIZE` bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPage {
    pub base: MutablePage,
}

impl NormalPage {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MutablePage::destroy(this as *mut MutablePage); }

    /// Page size in bytes. This must be a multiple of the OS page size.
    pub const PAGE_SIZE: i32 = REGULAR_PAGE_SIZE;

    /// Checks whether an address is page aligned.
    #[inline]
    pub unsafe fn is_aligned_to_page_size(addr: usize) -> bool { MemoryChunk::is_aligned(addr) }

    #[inline]
    pub unsafe fn next_page_mut(this: *mut Self) -> *mut Self {
        ListNode::next_mut(&raw mut (*this).base.list_node) as *mut Self
    }

    #[inline]
    pub unsafe fn prev_page(this: *mut Self) -> *mut Self {
        ListNode::prev(&raw mut (*this).base.list_node) as *mut Self
    }

    #[inline]
    pub unsafe fn next_page(this: *const Self) -> *const Self { (*this).base.list_node.next() as *const Self }

    #[inline]
    pub unsafe fn free_list_category(this: *mut Self, type_: i32) -> *mut FreeListCategory {
        (*this).base.categories.offset(type_ as isize)
    }

    #[inline]
    pub unsafe fn active_system_pages(this: *mut Self) -> *mut ActiveSystemPages {
        (*this).base.active_system_pages.get()
    }

    #[inline]
    pub unsafe fn clear_typed_slots_in_free_memory<const REMEMBERED_SET: u32>(
        this: *mut Self,
        ranges: *const MapU32U32,
    ) {
        let typed_slot_set = MutablePage::typed_slot_set::<REMEMBERED_SET>(this as *mut MutablePage);
        if !typed_slot_set.is_null() {
            TypedSlotSet::clear_invalid_slots(typed_slot_set, ranges);
        }
    }

    #[inline]
    pub unsafe fn for_all_free_list_categories(this: *mut Self, callback: impl Fn(*mut FreeListCategory) + Copy) {
        for i in FIRST_CATEGORY..FreeList::NUMBER_OF_CATEGORIES {
            callback((*this).base.categories.offset(i as isize));
        }
    }
}

rt::forward!(NormalPage as NextPage<*mut NormalPage>: next_page(this: *mut Self) -> *mut Self = Self::next_page_mut);
rt::forward!(NormalPage as NextPage<*const NormalPage>: next_page(this: *const Self) -> *const Self = Self::next_page);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsNormalPage {
    pub _empty: u8,
}

impl CastTraitsNormalPage {
    #[inline]
    pub unsafe fn allow_from(page: *const BasePage) -> bool { BasePage::is_normal_page(page) }
}

rt::forward!(CastTraitsNormalPage as AllowFromWithPage: allow_from(page: *const BasePage) -> bool = Self::allow_from);

impl NormalPage {
    // Include the non-inl header before the rest of the headers.

    /// Returns the page containing a given address. The address ranges
    /// from [page_addr .. page_addr + PAGE_SIZE]. This only works if the object is
    /// in fact in a page.
    #[inline(always)]
    pub unsafe fn from_address(addr: usize) -> *mut Self {
        sbx_cast_ptr::<Self, BasePage, CastTraitsNormalPage>(MemoryChunk::metadata(MemoryChunk::from_address(addr)))
    }

    #[inline(always)]
    pub unsafe fn from_address_isolate(isolate: *const Isolate, addr: usize) -> *mut Self {
        sbx_cast_ptr::<Self, BasePage, CastTraitsNormalPage>(MemoryChunk::metadata_with_isolate_mut(
            MemoryChunk::from_address(addr),
            isolate,
        ))
    }

    #[inline(always)]
    pub unsafe fn from_heap_object(o: TaggedHeapObject) -> *mut Self { Self::from_address(o.base.ptr()) }

    /// Returns the page containing the address provided. The address can
    /// potentially point righter after the page. To be also safe for tagged values
    /// we subtract a hole word. The valid address ranges from
    /// [page_addr + area_start .. page_addr + PAGE_SIZE + TAGGED_SIZE].
    #[inline(always)]
    pub unsafe fn from_allocation_area_address(address: usize) -> *mut Self {
        Self::from_address(address.wrapping_sub(TAGGED_SIZE as usize))
    }

    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        space: *mut BaseSpace,
        size: usize,
        area_start: usize,
        area_end: usize,
        reservation: *mut VirtualMemory,
        executability: Executability,
        trusted_flags: *mut Flags<MemoryChunkFlag, usize>,
    ) {
        {
            rt::temp!(t, VirtualMemory);
            VirtualMemory::construct_move(t.p(), reservation);
            MutablePage::construct(
                this as *mut MutablePage,
                heap,
                space,
                size,
                area_start,
                area_end,
                t.live(),
                PageSize::Regular,
                executability,
            );
        }
        rt::dcheck!(!BasePage::is_large(this as *const BasePage));
        (*this).base.trusted_main_thread_flags =
            MutablePage::compute_initial_flags(this as *const MutablePage, executability);
        if bitand_4((*this).base.trusted_main_thread_flags, MemoryChunkFlag::BLACK_ALLOCATED).to_mask_type() != 0 {
            BasePage::set_is_black_allocated(this as *mut BasePage, true);
        }
        *trusted_flags = (*this).base.trusted_main_thread_flags;
    }

    pub unsafe fn allocate_free_list_categories(this: *mut Self) {
        rt::dcheck!((*this).base.categories.is_null());
        let p = rt::operator_new_array(FreeList::NUMBER_OF_CATEGORIES as usize * size_of::<FreeListCategory>())
            as *mut FreeListCategory;
        rt::construct_array(p, FreeList::NUMBER_OF_CATEGORIES as usize, |e_2| *e_2 = FreeListCategory::new());
        (*this).base.categories = p;
    }

    pub unsafe fn initialize_free_list_categories(this: *mut Self) {
        let mut i = FIRST_CATEGORY;
        while i <= FreeList::LAST_CATEGORY {
            FreeListCategory::initialize((*this).base.categories.offset(i as isize), i);
            i += 1;
        }
    }

    pub unsafe fn release_free_list_categories(this: *mut Self) {
        if !(*this).base.categories.is_null() {
            rt::operator_delete_array((*this).base.categories as *mut rt::c_void);
        }
        (*this).base.categories = ptr::null_mut();
    }

    pub unsafe fn convert_new_to_old(old_page: *mut Self, free_mode: FreeMode) -> *mut Self {
        rt::dcheck!(!old_page.is_null());
        rt::dcheck!(MemoryChunk::in_new_space(BasePage::chunk_mut(old_page as *mut BasePage)));
        MutablePage::reset_age_in_new_space(old_page as *mut MutablePage);
        let old_space = Heap::old_space(BasePage::heap(old_page as *const BasePage));
        BasePage::set_owner(old_page as *mut BasePage, old_space as *mut BaseSpace);
        MutablePage::clear_flags_non_executable(old_page as *mut MutablePage, MemoryChunk::ALL_FLAGS_MASK);
        rt::dcheck!(!matches!(BaseSpace::identity(old_space as *const BaseSpace), AllocationSpace::SHARED_SPACE));
        MutablePage::set_old_generation_page_flags(
            old_page as *mut MutablePage,
            IncrementalMarking::marking_mode(Heap::incremental_marking(BasePage::heap(old_page as *const BasePage))),
        );
        let new_page = PagedSpaceBase::initialize_page(old_space as *mut PagedSpaceBase, old_page as *mut MutablePage);
        OldSpace::add_promoted_page(old_space, new_page, free_mode);
        new_page
    }

    pub unsafe fn available_in_free_list(this: *mut Self) -> usize {
        let mut sum: usize = 0;
        Self::for_all_free_list_categories(this, {
            let sum = &raw mut sum;
            move |category: *mut FreeListCategory| {
                *sum = (*sum).wrapping_add(FreeListCategory::available(category) as usize);
            }
        });
        sum
    }

    pub unsafe fn mark_never_allocate_for_testing(this: *mut Self) {
        rt::dcheck!(!matches!(BasePage::owner_identity(this as *const BasePage), AllocationSpace::NEW_SPACE));
        rt::dcheck!(!BasePage::never_allocate_on_chunk(this as *const BasePage));
        BasePage::set_never_allocate_on_chunk(this as *mut BasePage, true);
        BasePage::set_never_evacuate(this as *mut BasePage);
        FreeList::evict_free_list_items(Space::free_list(MutablePage::owner(this as *const MutablePage)), this);
    }

    pub unsafe fn create_black_area(this: *mut Self, start: usize, end: usize) {
        // DCHECK(!v8_flags.black_allocated_pages);
        rt::dcheck!(!matches!(BasePage::owner_identity(this as *const BasePage), AllocationSpace::NEW_SPACE));
        // DCHECK(v8_flags.sticky_mark_bits || heap()->incremental_marking()->black_allocation());
        rt::dcheck!(Self::from_address(start) == this);
        rt::dcheck!(start < end);
        rt::dcheck!(Self::from_address(end.wrapping_sub(1)) == this);
        MarkingBitmap::set_range::<{ AccessMode::ATOMIC as i32 }>(
            MutablePage::marking_bitmap_mut(this as *mut MutablePage),
            MarkingBitmap::address_to_index(start),
            MarkingBitmap::limit_address_to_index(end),
        );
        MutablePage::increment_live_bytes_atomically(this as *mut MutablePage, end.wrapping_sub(start) as isize);
        Space::dyn_notify_black_area_created(MutablePage::owner(this as *const MutablePage), end.wrapping_sub(start));
    }

    pub unsafe fn destroy_black_area(this: *mut Self, start: usize, end: usize) {
        // DCHECK(!v8_flags.black_allocated_pages);
        rt::dcheck!(!matches!(BasePage::owner_identity(this as *const BasePage), AllocationSpace::NEW_SPACE));
        // DCHECK(v8_flags.sticky_mark_bits || heap()->incremental_marking()->black_allocation());
        rt::dcheck!(Self::from_address(start) == this);
        rt::dcheck!(start < end);
        rt::dcheck!(Self::from_address(end.wrapping_sub(1)) == this);
        MarkingBitmap::clear_range::<{ AccessMode::ATOMIC as i32 }>(
            MutablePage::marking_bitmap_mut(this as *mut MutablePage),
            MarkingBitmap::address_to_index(start),
            MarkingBitmap::limit_address_to_index(end),
        );
        MutablePage::increment_live_bytes_atomically(
            this as *mut MutablePage,
            (end.wrapping_sub(start) as isize).wrapping_neg(),
        );
        Space::dyn_notify_black_area_destroyed(MutablePage::owner(this as *const MutablePage), end.wrapping_sub(start));
    }

    pub unsafe fn clear_black_allocation(this: *mut Self) {
        MutablePage::clear_flag_unlocked(this as *mut MutablePage, MemoryChunkFlag::BLACK_ALLOCATED);
        BasePage::set_is_black_allocated(this as *mut BasePage, false);
    }

    pub unsafe fn mark_evacuation_candidate(this: *mut Self) {
        rt::dcheck!(!BasePage::never_evacuate(this as *const BasePage));
        // DCHECK_NULL(slot_set<OLD_TO_OLD>());
        // DCHECK_NULL(typed_slot_set<OLD_TO_OLD>());
        BasePage::set_is_evacuation_candidate(this as *mut BasePage, true);
        MutablePage::set_flag_maybe_executable(this as *mut MutablePage, MemoryChunkFlag::EVACUATION_CANDIDATE);
        FreeList::evict_free_list_items(Space::free_list(MutablePage::owner(this as *const MutablePage)), this);
    }

    pub unsafe fn clear_evacuation_candidate(this: *mut Self) {
        check!(BasePage::evacuation_was_aborted(this as *const BasePage), c"evacuation_was_aborted()");
        BasePage::set_evacuation_was_aborted(this as *mut BasePage, false);
        BasePage::set_is_evacuation_candidate(this as *mut BasePage, false);
        MutablePage::clear_flag_maybe_executable(this as *mut MutablePage, MemoryChunkFlag::EVACUATION_CANDIDATE);
        Self::initialize_free_list_categories(this);
    }

    pub unsafe fn abort_evacuation(this: *mut Self) {
        rt::dcheck!(!BasePage::evacuation_was_aborted(this as *const BasePage));
        BasePage::set_evacuation_was_aborted(this as *mut BasePage, true);
    }
}
