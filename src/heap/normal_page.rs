// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/normal-page-inl.h, src/heap/normal-page.cc, src/heap/normal-page.h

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
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunkFlag};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::casting::{AllowFromWithPage, sbx_cast_ptr};
use crate::src::objects::tagged::TaggedHeapObject;
use crate::src::utils::allocation::VirtualMemory;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::AllocationSpace};

/// A mutable page of `REGULAR_PAGE_SIZE` bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPage {
    pub base: MutablePage,
}

rt::derives!(NormalPage, base: MutablePage);

impl NormalPage {
    #[inline]
    pub unsafe fn destroy(&self) { MutablePage::destroy(self); }

    /// Page size in bytes. This must be a multiple of the OS page size.
    pub const PAGE_SIZE: i32 = REGULAR_PAGE_SIZE;

    /// Checks whether an address is page aligned.
    #[inline]
    pub unsafe fn is_aligned_to_page_size(addr: usize) -> bool { MemoryChunk::is_aligned(addr) }

    #[inline]
    pub unsafe fn next_page_mut(&self) -> Ptr<Self> { self.list_node.next_mut().cast() }

    #[inline]
    pub unsafe fn prev_page(&self) -> Ptr<Self> { self.list_node.prev().cast() }

    #[inline]
    pub unsafe fn next_page(&self) -> Ptr<Self> { self.list_node.next().cast() }

    #[inline]
    pub unsafe fn free_list_category(&self, type_: i32) -> Ptr<FreeListCategory> {
        self.categories.offset(type_ as isize)
    }

    #[inline]
    pub unsafe fn active_system_pages(&self) -> Ptr<ActiveSystemPages> { self.active_system_pages.get() }

    #[inline]
    pub unsafe fn clear_typed_slots_in_free_memory<const REMEMBERED_SET: u32>(&self, ranges: Ptr<MapU32U32>) {
        let typed_slot_set = self.typed_slot_set::<REMEMBERED_SET>();
        if !typed_slot_set.is_null() {
            typed_slot_set.clear_invalid_slots(ranges);
        }
    }

    #[inline]
    pub unsafe fn for_all_free_list_categories(&self, callback: impl Fn(Ptr<FreeListCategory>) + Copy) {
        for i in FIRST_CATEGORY..FreeList::NUMBER_OF_CATEGORIES {
            callback(self.categories.offset(i as isize));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraitsNormalPage {
    pub _empty: u8,
}

impl CastTraitsNormalPage {
    #[inline]
    pub unsafe fn allow_from(page: Ptr<BasePage>) -> bool { page.is_normal_page() }
}

rt::forward!(CastTraitsNormalPage as AllowFromWithPage: allow_from(page: Ptr<BasePage>) -> bool = Self::allow_from);

impl NormalPage {
    // Include the non-inl header before the rest of the headers.

    /// Returns the page containing a given address. The address ranges
    /// from [page_addr .. page_addr + PAGE_SIZE]. This only works if the object is
    /// in fact in a page.
    #[inline(always)]
    pub unsafe fn from_address(addr: usize) -> Ptr<Self> {
        sbx_cast_ptr::<Self, _, CastTraitsNormalPage>(MemoryChunk::from_address(addr).metadata())
    }

    #[inline(always)]
    pub unsafe fn from_address_isolate(isolate: Ptr<Isolate>, addr: usize) -> Ptr<Self> {
        sbx_cast_ptr::<Self, _, CastTraitsNormalPage>(
            MemoryChunk::from_address(addr).metadata_with_isolate_mut(isolate),
        )
    }

    #[inline(always)]
    pub unsafe fn from_heap_object(o: TaggedHeapObject) -> Ptr<Self> { Self::from_address(o.base.ptr()) }

    /// Returns the page containing the address provided. The address can
    /// potentially point righter after the page. To be also safe for tagged values
    /// we subtract a hole word. The valid address ranges from
    /// [page_addr + area_start .. page_addr + PAGE_SIZE + TAGGED_SIZE].
    #[inline(always)]
    pub unsafe fn from_allocation_area_address(address: usize) -> Ptr<Self> {
        Self::from_address(address.wrapping_sub(TAGGED_SIZE as usize))
    }

    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        space: Ptr<BaseSpace>,
        size: usize,
        area_start: usize,
        area_end: usize,
        reservation: Ptr<VirtualMemory>,
        executability: Executability,
        trusted_flags: Ptr<Flags<MemoryChunkFlag, usize>>,
    ) {
        {
            rt::object!(t = VirtualMemory::construct_move(reservation));
            MutablePage::construct(self, heap, space, size, area_start, area_end, t, PageSize::Regular, executability);
        }
        rt::dcheck!(!BasePage::is_large(self));
        self.m().trusted_main_thread_flags = self.compute_initial_flags(executability);
        if bitand_4(self.trusted_main_thread_flags, MemoryChunkFlag::BLACK_ALLOCATED).to_mask_type() != 0 {
            self.set_is_black_allocated(true);
        }
        *trusted_flags.m() = self.trusted_main_thread_flags;
    }

    pub unsafe fn allocate_free_list_categories(&self) {
        rt::dcheck!(self.categories.is_null());
        let p = rt::operator_new_array(FreeList::NUMBER_OF_CATEGORIES as usize * size_of::<FreeListCategory>())
            .cast::<FreeListCategory>();
        rt::construct_array(p, FreeList::NUMBER_OF_CATEGORIES as usize, |e_2| *e_2.m() = FreeListCategory::new());
        self.m().categories = p;
    }

    pub unsafe fn initialize_free_list_categories(&self) {
        let mut i = FIRST_CATEGORY;
        while i <= FreeList::LAST_CATEGORY {
            self.categories.offset(i as isize).initialize(i);
            i += 1;
        }
    }

    pub unsafe fn release_free_list_categories(&self) {
        if !self.categories.is_null() {
            rt::operator_delete_array(self.categories.cast::<rt::c_void>());
        }
        self.m().categories = Ptr::null();
    }

    pub unsafe fn convert_new_to_old(old_page: Ptr<Self>, free_mode: FreeMode) -> Ptr<Self> {
        rt::dcheck!(!old_page.is_null());
        rt::dcheck!(BasePage::chunk_mut(&*old_page).in_new_space());
        old_page.reset_age_in_new_space();
        let old_space = old_page.heap().old_space();
        old_page.set_owner(old_space.cast());
        old_page.clear_flags_non_executable(MemoryChunk::ALL_FLAGS_MASK);
        rt::dcheck!(!matches!(BaseSpace::identity(&*old_space), AllocationSpace::SHARED_SPACE));
        old_page.set_old_generation_page_flags(old_page.heap().incremental_marking().marking_mode());
        let new_page = old_space.initialize_page(old_page.cast());
        old_space.add_promoted_page(new_page, free_mode);
        new_page
    }

    pub unsafe fn available_in_free_list(&self) -> usize {
        let mut sum: usize = 0;
        self.for_all_free_list_categories({
            let sum = sum.p();
            move |category: Ptr<FreeListCategory>| {
                *sum.m() = (*sum).wrapping_add(category.available() as usize);
            }
        });
        sum
    }

    pub unsafe fn mark_never_allocate_for_testing(&self) {
        rt::dcheck!(!matches!(BasePage::owner_identity(self), AllocationSpace::NEW_SPACE));
        rt::dcheck!(!BasePage::never_allocate_on_chunk(self));
        self.set_never_allocate_on_chunk(true);
        self.set_never_evacuate();
        self.owner().free_list().evict_free_list_items(self.p());
    }

    pub unsafe fn create_black_area(&self, start: usize, end: usize) {
        // DCHECK(!v8_flags.black_allocated_pages);
        rt::dcheck!(!matches!(BasePage::owner_identity(self), AllocationSpace::NEW_SPACE));
        // DCHECK(v8_flags.sticky_mark_bits || heap()->incremental_marking()->black_allocation());
        rt::dcheck!(Self::from_address(start) == self.p());
        rt::dcheck!(start < end);
        rt::dcheck!(Self::from_address(end.wrapping_sub(1)) == self.p());
        self.marking_bitmap_mut().set_range::<{ AccessMode::ATOMIC as i32 }>(
            MarkingBitmap::address_to_index(start),
            MarkingBitmap::limit_address_to_index(end),
        );
        self.increment_live_bytes_atomically(end.wrapping_sub(start) as isize);
        self.owner().dyn_notify_black_area_created(end.wrapping_sub(start));
    }

    pub unsafe fn destroy_black_area(&self, start: usize, end: usize) {
        // DCHECK(!v8_flags.black_allocated_pages);
        rt::dcheck!(!matches!(BasePage::owner_identity(self), AllocationSpace::NEW_SPACE));
        // DCHECK(v8_flags.sticky_mark_bits || heap()->incremental_marking()->black_allocation());
        rt::dcheck!(Self::from_address(start) == self.p());
        rt::dcheck!(start < end);
        rt::dcheck!(Self::from_address(end.wrapping_sub(1)) == self.p());
        self.marking_bitmap_mut().clear_range::<{ AccessMode::ATOMIC as i32 }>(
            MarkingBitmap::address_to_index(start),
            MarkingBitmap::limit_address_to_index(end),
        );
        self.increment_live_bytes_atomically((end.wrapping_sub(start) as isize).wrapping_neg());
        self.owner().dyn_notify_black_area_destroyed(end.wrapping_sub(start));
    }

    pub unsafe fn clear_black_allocation(&self) {
        self.clear_flag_unlocked(MemoryChunkFlag::BLACK_ALLOCATED);
        self.set_is_black_allocated(false);
    }

    pub unsafe fn mark_evacuation_candidate(&self) {
        rt::dcheck!(!BasePage::never_evacuate(self));
        // DCHECK_NULL(slot_set<OLD_TO_OLD>());
        // DCHECK_NULL(typed_slot_set<OLD_TO_OLD>());
        self.set_is_evacuation_candidate(true);
        self.set_flag_maybe_executable(MemoryChunkFlag::EVACUATION_CANDIDATE);
        self.owner().free_list().evict_free_list_items(self.p());
    }

    pub unsafe fn clear_evacuation_candidate(&self) {
        check!(self.evacuation_was_aborted(), c"evacuation_was_aborted()");
        self.set_evacuation_was_aborted(false);
        self.set_is_evacuation_candidate(false);
        self.clear_flag_maybe_executable(MemoryChunkFlag::EVACUATION_CANDIDATE);
        self.initialize_free_list_categories();
    }

    pub unsafe fn abort_evacuation(&self) {
        rt::dcheck!(!BasePage::evacuation_was_aborted(self));
        self.set_evacuation_was_aborted(true);
    }
}
