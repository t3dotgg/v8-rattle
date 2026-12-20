// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/normal-page-inl.h, src/heap/normal-page.cc, src/heap/normal-page.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::map::map_u32_u32;
use crate::src::base::build_config::kRegularPageSize;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{Executability, kTaggedSize, page_size};
use crate::src::copies::base::flags::op_and;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{
    FreeList, FreeListCategory, FreeList_EvictFreeListItems_Lambda, FreeMode, kFirstCategory,
};
use crate::src::heap::heap::Heap;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::list::ListNode;
use crate::src::heap::marking::MarkingBitmap;
use crate::src::heap::memory_chunk::{MemoryChunk, MemoryChunk_Flag};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::paged_spaces::{
    OldSpace, PagedSpaceBase, PagedSpaceBase_RelinkFreeListCategories_Lambda,
    PagedSpaceBase_UnlinkFreeListCategories_Lambda,
};
use crate::src::heap::slot_set::TypedSlotSet;
use crate::src::heap::spaces::{Space, Space_vtable};
use crate::src::objects::casting::SbxCast_NormalPage_BasePage;
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::utils::allocation::VirtualMemory;

impl NormalPage {
    // Include the non-inl header before the rest of the headers.

    /// Returns the page containing a given address. The address ranges
    /// from [page_addr .. page_addr + kPageSize]. This only works if the object is
    /// in fact in a page.
    #[inline(always)]
    pub unsafe fn FromAddress(addr: usize) -> *mut Self {
        SbxCast_NormalPage_BasePage(
            MemoryChunk::Metadata(MemoryChunk::FromAddress(addr)),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline(always)]
    pub unsafe fn FromAddress_Isolate_ptr(isolate: *const Isolate, addr: usize) -> *mut Self {
        SbxCast_NormalPage_BasePage(
            MemoryChunk::Metadata_Isolate_ptr(MemoryChunk::FromAddress(addr), isolate),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline(always)]
    pub unsafe fn FromHeapObject(o: Tagged_HeapObject) -> *mut Self { Self::FromAddress(o.base.ptr()) }

    /// Returns the page containing the address provided. The address can
    /// potentially point righter after the page. To be also safe for tagged values
    /// we subtract a hole word. The valid address ranges from
    /// [page_addr + area_start_ .. page_addr + kPageSize + kTaggedSize].
    #[inline(always)]
    pub unsafe fn FromAllocationAreaAddress(address: usize) -> *mut Self {
        Self::FromAddress(address.wrapping_sub(kTaggedSize as usize))
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_38_54a7f(
        this: *mut Self,
        callback: FreeList_EvictFreeListItems_Lambda,
    ) {
        for i in kFirstCategory..FreeList::kNumberOfCategories {
            FreeList_EvictFreeListItems_Lambda::call(&raw const callback, (*this).base.categories_.offset(i as isize));
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_38_aba8b(
        this: *mut Self,
        callback: NormalPage_AvailableInFreeList_Lambda,
    ) {
        for i in kFirstCategory..FreeList::kNumberOfCategories {
            NormalPage_AvailableInFreeList_Lambda::call(
                &raw const callback,
                (*this).base.categories_.offset(i as isize),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_38_b9b8d(
        this: *mut Self,
        callback: PagedSpaceBase_UnlinkFreeListCategories_Lambda,
    ) {
        for i in kFirstCategory..FreeList::kNumberOfCategories {
            PagedSpaceBase_UnlinkFreeListCategories_Lambda::call(
                &raw const callback,
                (*this).base.categories_.offset(i as isize),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_38_3fb61(
        this: *mut Self,
        callback: PagedSpaceBase_RelinkFreeListCategories_Lambda,
    ) {
        for i in kFirstCategory..FreeList::kNumberOfCategories {
            PagedSpaceBase_RelinkFreeListCategories_Lambda::call(
                &raw const callback,
                (*this).base.categories_.offset(i as isize),
            );
        }
    }

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        space: *mut BaseSpace,
        size: usize,
        area_start: usize,
        area_end: usize,
        reservation: *mut VirtualMemory,
        executability: Executability,
        trusted_flags: *mut Flags<MemoryChunk_Flag, usize>,
    ) {
        {
            rt::temp!(t_1, VirtualMemory);
            VirtualMemory::ctor_VirtualMemory_ref(t_1.p(), reservation);
            MutablePage::ctor(
                this as *mut MutablePage,
                heap,
                space,
                size,
                area_start,
                area_end,
                t_1.live(),
                page_size::kRegular,
                executability,
            );
        }
        (*this).base.trusted_main_thread_flags_ =
            MutablePage::ComputeInitialFlags(this as *const MutablePage, executability);
        if op_and((*this).base.trusted_main_thread_flags_, MemoryChunk::BLACK_ALLOCATED).to_usize() != 0 {
            BasePage::set_is_black_allocated(this as *mut BasePage, true);
        }
        *trusted_flags = (*this).base.trusted_main_thread_flags_;
    }

    pub unsafe fn AllocateFreeListCategories(this: *mut Self) {
        let p_1 = rt::operator_new(size_of::<[FreeListCategory; 24]>()) as *mut FreeListCategory;
        rt::construct_array(p_1, 24usize, |e_2| *e_2 = FreeListCategory::new());
        (*this).base.categories_ = p_1;
    }

    pub unsafe fn InitializeFreeListCategories(this: *mut Self) {
        let mut i = kFirstCategory;
        while i <= FreeList::kLastCategory {
            FreeListCategory::Initialize((*this).base.categories_.offset(i as isize), i);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn ReleaseFreeListCategories(this: *mut Self) {
        if !(*this).base.categories_.is_null() {
            rt::operator_delete((*this).base.categories_ as *mut rt::c_void);
        }
        (*this).base.categories_ = std::ptr::null_mut::<FreeListCategory>();
    }

    pub unsafe fn ConvertNewToOld(old_page: *mut Self, free_mode: FreeMode) -> *mut Self {
        MutablePage::ResetAgeInNewSpace(old_page as *mut MutablePage);
        let old_space = Heap::old_space(BasePage::heap(old_page as *const BasePage));
        BasePage::set_owner(old_page as *mut BasePage, old_space as *mut BaseSpace);
        MutablePage::ClearFlagsNonExecutable(old_page as *mut MutablePage, MemoryChunk::kAllFlagsMask);
        MutablePage::SetOldGenerationPageFlags(
            old_page as *mut MutablePage,
            IncrementalMarking::marking_mode(Heap::incremental_marking(BasePage::heap(old_page as *const BasePage))),
        );
        let new_page: *mut Self =
            PagedSpaceBase::InitializePage(old_space as *mut PagedSpaceBase, old_page as *mut MutablePage);
        OldSpace::AddPromotedPage(old_space, new_page, free_mode);
        new_page
    }

    pub unsafe fn AvailableInFreeList(this: *mut Self) -> usize {
        let mut sum: usize = 0;
        Self::internal_ForAllFreeListCategories_Lambda_Lambda_38_aba8b(
            this,
            NormalPage_AvailableInFreeList_Lambda { sum: &raw mut sum },
        );
        sum
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPage_AvailableInFreeList_Lambda {
    pub sum: *mut usize,
}

impl NormalPage_AvailableInFreeList_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        *(*this).sum = (*(*this).sum).wrapping_add(FreeListCategory::available(category) as usize);
    }
}

impl NormalPage {
    pub unsafe fn MarkNeverAllocateForTesting(this: *mut Self) {
        BasePage::set_never_allocate_on_chunk(this as *mut BasePage, true);
        BasePage::set_never_evacuate(this as *mut BasePage);
        FreeList::EvictFreeListItems(Space::free_list(MutablePage::owner(this as *const MutablePage)), this);
    }

    pub unsafe fn CreateBlackArea(this: *mut Self, start: usize, end: usize) {
        MarkingBitmap::SetRange_0(
            MutablePage::marking_bitmap(this as *mut MutablePage),
            MarkingBitmap::AddressToIndex(start),
            MarkingBitmap::LimitAddressToIndex(end),
        );
        MutablePage::IncrementLiveBytesAtomically(this as *mut MutablePage, end.wrapping_sub(start) as isize);
        let this_1 = MutablePage::owner(this as *const MutablePage);
        ((**(this_1 as *const *const Space_vtable)).NotifyBlackAreaCreated)(this_1, end.wrapping_sub(start));
    }

    pub unsafe fn DestroyBlackArea(this: *mut Self, start: usize, end: usize) {
        MarkingBitmap::ClearRange_0(
            MutablePage::marking_bitmap(this as *mut MutablePage),
            MarkingBitmap::AddressToIndex(start),
            MarkingBitmap::LimitAddressToIndex(end),
        );
        MutablePage::IncrementLiveBytesAtomically(
            this as *mut MutablePage,
            (end.wrapping_sub(start) as isize).wrapping_neg(),
        );
        let this_1 = MutablePage::owner(this as *const MutablePage);
        ((**(this_1 as *const *const Space_vtable)).NotifyBlackAreaDestroyed)(this_1, end.wrapping_sub(start));
    }

    pub unsafe fn ClearBlackAllocation(this: *mut Self) {
        MutablePage::ClearFlagUnlocked(this as *mut MutablePage, MemoryChunk::BLACK_ALLOCATED);
        BasePage::set_is_black_allocated(this as *mut BasePage, false);
    }

    pub unsafe fn MarkEvacuationCandidate(this: *mut Self) {
        BasePage::set_is_evacuation_candidate(this as *mut BasePage, true);
        MutablePage::SetFlagMaybeExecutable(this as *mut MutablePage, MemoryChunk::EVACUATION_CANDIDATE);
        FreeList::EvictFreeListItems(Space::free_list(MutablePage::owner(this as *const MutablePage)), this);
    }

    pub unsafe fn ClearEvacuationCandidate(this: *mut Self) {
        rt::check!(BasePage::evacuation_was_aborted(this as *const BasePage), V8_Fatal, c"evacuation_was_aborted()");
        BasePage::set_evacuation_was_aborted(this as *mut BasePage, false);
        BasePage::set_is_evacuation_candidate(this as *mut BasePage, false);
        MutablePage::ClearFlagMaybeExecutable(this as *mut MutablePage, MemoryChunk::EVACUATION_CANDIDATE);
        Self::InitializeFreeListCategories(this);
    }

    pub unsafe fn AbortEvacuation(this: *mut Self) {
        BasePage::set_evacuation_was_aborted(this as *mut BasePage, true);
    }
}

/// A mutable page of `kRegularPageSize` bytes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NormalPage {
    pub base: MutablePage,
}

impl NormalPage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MutablePage::dtor(this as *mut MutablePage); }

    /// Page size in bytes. This must be a multiple of the OS page size.
    pub const kPageSize: i32 = kRegularPageSize;

    /// Checks whether an address is page aligned.
    #[inline]
    pub unsafe fn IsAlignedToPageSize(addr: usize) -> bool { MemoryChunk::IsAligned(addr) }

    #[inline]
    pub unsafe fn next_page(this: *mut Self) -> *mut Self {
        ListNode::<MutablePage>::next(&raw mut (*this).base.list_node_) as *mut Self
    }

    #[inline]
    pub unsafe fn prev_page(this: *mut Self) -> *mut Self {
        ListNode::<MutablePage>::prev(&raw mut (*this).base.list_node_) as *mut Self
    }

    #[inline]
    pub unsafe fn next_page_const(this: *const Self) -> *const Self {
        (*this).base.list_node_.next_const() as *const Self
    }

    #[inline]
    pub unsafe fn free_list_category(this: *mut Self, type_: i32) -> *mut FreeListCategory {
        (*this).base.categories_.offset(type_ as isize)
    }

    #[inline]
    pub unsafe fn active_system_pages(this: *mut Self) -> *mut ActiveSystemPages {
        (*this).base.active_system_pages_.get()
    }

    #[inline]
    pub unsafe fn ClearTypedSlotsInFreeMemory<const N: usize>(this: *mut Self, ranges: *const map_u32_u32) {
        let typed_slot_set = MutablePage::internal_typed_slot_set_140_b3f8d::<N>(this as *mut MutablePage);
        if !typed_slot_set.is_null() {
            TypedSlotSet::ClearInvalidSlots(typed_slot_set, ranges);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastTraits_NormalPage {
    pub _empty: u8,
}

impl CastTraits_NormalPage {
    #[inline]
    pub unsafe fn AllowFrom(page: *const BasePage) -> bool { BasePage::IsNormalPage(page) }
}
