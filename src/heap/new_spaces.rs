// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/new-spaces-inl.h, src/heap/new-spaces.cc, src/heap/new-spaces.h

use crate::include::v8_internal::{KB, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::__atomic_base_usize_0;
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_bc68b, __wrap_iter_const_pair_i32_usize_ptr, __wrap_iter_pair_i32_usize_ptr,
};
use crate::lib::__memory::unique_ptr::{unique_ptr_FreeList, unique_ptr_ObjectIterator};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_pair_usize_usize};
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::__vector::vector::vector_pair_i32_usize;
use crate::opaque::{ClearFreedMemoryModeTag, HeapObjectSizeTag};
use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{AllocationAlignment, NEW_SPACE, NOT_EXECUTABLE, compaction_space_kind};
use crate::src::copies::base::flags::op_or;
use crate::src::copies::lib::__utility::swap::swap_List_MutablePage;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::allocation_result::allocation_origin;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FreeList, FreeMode};
use crate::src::heap::heap::Heap;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::list::{List, ListNode};
use crate::src::heap::main_allocator::{
    AllocatorPolicy, MainAllocator, PagedNewSpaceAllocatorPolicy, SemiSpaceNewSpaceAllocatorPolicy,
};
use crate::src::heap::memory_allocator::{MemoryAllocator, memory_allocator_allocation_mode, memory_allocator_free_mode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::spaces::{ObjectIterator, PageIteratorImpl, PageRange, Space, SpaceWithLinearArea};
use crate::src::heap::zapping::{ShouldZapGarbage, ZapBlock, ZapValue};
use crate::src::objects::casting::SbxCast_NormalPage_MutablePage;
use crate::src::objects::heap_object::{HeapObject, IsFreeSpaceOrFiller};
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};
use crate::src::utils::allocation::Malloced;

impl SemiSpaceObjectIterator {
    // Include the non-inl header before the rest of the headers.

    /// Create an iterator over the objects in the given to-space.
    #[inline]
    pub unsafe fn new(space: *const SemiSpaceNewSpace) -> Self {
        let mut this = Self {
            base: ObjectIterator::new(),
            current_page_: SemiSpaceNewSpace::first_page_const(space),
            current_object_: 0,
        };
        this.base.vptr = &raw const SemiSpaceObjectIterator_VTABLE.0.0.slots as *const rt::Table;
        this.current_object_ = if !this.current_page_.is_null() {
            BasePage::area_start(this.current_page_ as *const BasePage)
        } else {
            kNullAddress
        };
        this
    }

    #[inline]
    pub unsafe fn Next(this: *mut Self) -> Tagged_HeapObject {
        if (*this).current_page_.is_null() {
            return Tagged_HeapObject::new();
        }
        loop {
            while (*this).current_object_ < BasePage::area_end((*this).current_page_ as *const BasePage) {
                let object = HeapObject::FromAddress((*this).current_object_);
                let mut object_size = HeapObject::SafeSize(object.op_arrow());
                let next_object = (*this).current_object_.wrapping_add(
                    *StrongAlias::<HeapObjectSizeTag, u32>::base_value_bcff7(&raw mut object_size) as usize,
                );
                (*this).current_object_ = next_object;
                if !IsFreeSpaceOrFiller(object) {
                    return object;
                }
            }
            (*this).current_page_ = NormalPage::next_page_const((*this).current_page_);
            if (*this).current_page_.is_null() {
                return Tagged_HeapObject::new();
            }
            (*this).current_object_ = BasePage::area_start((*this).current_page_ as *const BasePage);
        }
    }
}

impl SemiSpaceNewSpace {
    // -----------------------------------------------------------------------------
    // SemiSpaceNewSpace

    #[inline(always)]
    pub unsafe fn IncrementAllocationTop(this: *mut Self, new_top: usize) { (*this).allocation_top_ = new_top; }

    #[inline(always)]
    pub unsafe fn DecrementAllocationTop(this: *mut Self, new_top: usize) { (*this).allocation_top_ = new_top; }

    #[inline(always)]
    pub unsafe fn IsAddressBelowAgeMark(this: *const Self, address: usize) -> bool {
        // Note that we use MemoryChunk here on purpose to avoid the page metadata
        // table lookup for performance reasons.
        let chunk = MemoryChunk::FromAddress(address);
        if !MemoryChunk::InNewSpaceBelowAgeMark(chunk) {
            return false;
        }
        let age_mark = (*this).age_mark_;
        let on_age_mark_page = MemoryChunk::address(chunk) < age_mark
            && age_mark <= MemoryChunk::address(chunk).wrapping_add(NormalPage::kPageSize as usize);
        !on_age_mark_page || address < age_mark
    }

    #[inline(always)]
    pub unsafe fn ShouldBePromoted(this: *const Self, object: usize) -> bool {
        Self::IsAddressBelowAgeMark(this, object)
    }
}

impl SemiSpace {
    // -----------------------------------------------------------------------------
    // SemiSpace implementation

    pub unsafe fn InitializePage(this: *mut Self, mutable_page: *mut MutablePage) -> *mut NormalPage {
        let in_to_space = Self::id(this) != kFromSpace;
        let chunk = BasePage::Chunk(mutable_page as *mut BasePage);
        MutablePage::SetFlagNonExecutable(
            mutable_page,
            if in_to_space { MemoryChunk::TO_PAGE } else { MemoryChunk::FROM_PAGE },
        );
        let page = SbxCast_NormalPage_MutablePage(mutable_page, SourceLocation::CurrentIfDebug());
        ListNode::<MutablePage>::Initialize(MutablePage::list_node(page as *mut MutablePage));
        rt::check!(MutablePage::IsLivenessClear(page as *const MutablePage), V8_Fatal, c"page->IsLivenessClear()");
        MemoryChunk::InitializationMemoryFence(chunk);
        page
    }

    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, semispace: SemiSpaceId) {
        *(this as *mut Space) =
            Space::new(heap, NEW_SPACE, unique_ptr_FreeList::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()));
        (*this).base.base.vptr = &raw const SemiSpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).current_capacity_ = 0;
        (*this).committed_physical_memory_ = 0;
        (*this).id_ = semispace;
        (*this).current_page_ = std::ptr::null_mut::<NormalPage>();
        (*this).quarantined_pages_count_ = 0;
    }

    pub unsafe fn dtor(this: *mut Self) {
        let is_marking = IsolateData::is_marking(Isolate::isolate_data(Heap::isolate((*this).base.base.heap_)));
        while !List::<MutablePage>::Empty(&raw const (*this).base.memory_chunk_list_) {
            let page = List::<MutablePage>::front(&raw mut (*this).base.memory_chunk_list_);
            List::<MutablePage>::Remove_MutablePage_ptr(&raw mut (*this).base.memory_chunk_list_, page);
            if is_marking {
                MutablePage::ClearLiveness_1(page);
            }
            MemoryAllocator::Free(
                Heap::memory_allocator((*this).base.base.heap_),
                memory_allocator_free_mode::kPool,
                page,
            );
        }
        Space::dtor(this as *mut Space);
    }

    pub unsafe fn ContainsSlow(this: *const Self, address: usize) -> bool {
        let mut begin_1 = Self::begin_const(this);
        let end_1 = Self::end_const(this);
        while begin_1.internal_op_ne_T_const_fff1b(end_1) {
            let page = PageIteratorImpl::<NormalPage, *const NormalPage>::op_deref(&raw mut begin_1);
            if page as *const BasePage
                == BasePage::FromAddress_Isolate_ptr(Heap::isolate(BaseSpace::heap(this as *const BaseSpace)), address)
                    as *const BasePage
            {
                return true;
            }
            PageIteratorImpl::<NormalPage, *const NormalPage>::internal_op_inc_91afd(&raw mut begin_1);
        }
        false
    }

    pub unsafe fn ShrinkCapacityTo(this: *mut Self, capacity: usize) {
        // Only the to-space is allowed to have quarantined pages.
        let quarantined_pages: usize = if (*this).id_ == kToSpace { (*this).quarantined_pages_count_ } else { 0 };
        // Quarantined pages are not accounted against the capacity of the space.
        let pages_available_for_allocation = List::<MutablePage>::size(&raw const (*this).base.memory_chunk_list_)
            .wrapping_sub(quarantined_pages) as i32;
        let num_pages =
            ((capacity / NormalPage::kPageSize as usize) as i32).wrapping_sub(pages_available_for_allocation);
        if num_pages >= 0 {
            // The space is already smaller than it needs to be.
            return;
        }
        Self::RewindPages(this, num_pages.wrapping_neg());
    }

    pub unsafe fn Uncommit(this: *mut Self) {
        if !List::<MutablePage>::Empty(&raw const (*this).base.memory_chunk_list_) {
            Self::RewindPages(this, List::<MutablePage>::size(&raw const (*this).base.memory_chunk_list_) as i32);
        }
        (*this).current_page_ = std::ptr::null_mut::<NormalPage>();
        (*this).current_capacity_ = 0;
        (*this).quarantined_pages_count_ = 0;
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn CommittedPhysicalMemory(this: *const Self) -> usize {
        if !Self::IsCommitted(this) {
            return 0;
        }
        if !OS::HasLazyCommits() {
            return BaseSpace::CommittedMemory(this as *const BaseSpace);
        }
        (*this).committed_physical_memory_
    }

    pub unsafe fn AllocateFreshPage(this: *mut Self) -> bool {
        let new_page = MemoryAllocator::AllocatePage(
            Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)),
            memory_allocator_allocation_mode::kTryDelayedAndPooled,
            this as *mut Space,
            NOT_EXECUTABLE,
        );
        if new_page.is_null() {
            return false;
        }
        List::<MutablePage>::PushBack_MutablePage_ptr(
            &raw mut (*this).base.memory_chunk_list_,
            new_page as *mut MutablePage,
        );
        Self::IncrementCommittedPhysicalMemory(
            this,
            MutablePage::CommittedPhysicalMemory(new_page as *const MutablePage),
        );
        BaseSpace::AccountCommitted(this as *mut BaseSpace, NormalPage::kPageSize as usize);
        Heap::CreateFillerObjectAt(
            BaseSpace::heap(this as *const BaseSpace),
            BasePage::area_start(new_page as *const BasePage),
            BasePage::area_size(new_page as *const BasePage) as i32,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        true
    }

    pub unsafe fn RewindPages(this: *mut Self, mut num_pages: i32) {
        BaseSpace::AccountUncommitted(this as *mut BaseSpace, num_pages.wrapping_mul(NormalPage::kPageSize) as usize);
        let mut uncommitted_physical_memory: usize = 0;
        while num_pages > 0 {
            let last = Self::last_page(this) as *mut MutablePage;
            rt::check!(!last.is_null(), V8_Fatal, c"(last) != nullptr");
            uncommitted_physical_memory =
                uncommitted_physical_memory.wrapping_add(MutablePage::CommittedPhysicalMemory(last));
            List::<MutablePage>::Remove_MutablePage_ptr(&raw mut (*this).base.memory_chunk_list_, last);
            MemoryAllocator::Free(
                Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)),
                memory_allocator_free_mode::kPool,
                last,
            );
            num_pages = num_pages.wrapping_sub(1);
        }
        Self::DecrementCommittedPhysicalMemory(this, uncommitted_physical_memory);
    }

    /// Iterates all pages and properly initializes page flags for this space.
    pub unsafe fn FixPagesFlags(this: *mut Self) {
        let to_space_flags = op_or(
            MutablePage::YoungGenerationPageFlags(IncrementalMarking::marking_mode(Heap::incremental_marking(
                BaseSpace::heap(this as *const BaseSpace),
            ))),
            MemoryChunk::TO_PAGE,
        );
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            BasePage::set_owner(page as *mut BasePage, this as *mut BaseSpace);
            if (*this).id_ == kToSpace {
                MutablePage::SetFlagsNonExecutable(
                    page as *mut MutablePage,
                    to_space_flags,
                    MemoryChunk::kAllFlagsMask,
                );
            } else {
                // From space must preserve `NEW_SPACE_BELOW_AGE_MARK` which is used for
                // deciding on whether to copy or promote an object.
                MutablePage::SetFlagNonExecutable(page as *mut MutablePage, MemoryChunk::FROM_PAGE);
                MutablePage::ClearFlagNonExecutable(page as *mut MutablePage, MemoryChunk::TO_PAGE);
            }
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
    }

    pub unsafe fn RemovePage(this: *mut Self, page: *mut NormalPage) {
        if (*this).current_page_ == page {
            if !NormalPage::prev_page(page).is_null() {
                (*this).current_page_ = NormalPage::prev_page(page);
            }
        }
        List::<MutablePage>::Remove_MutablePage_ptr(&raw mut (*this).base.memory_chunk_list_, page as *mut MutablePage);
        BaseSpace::AccountUncommitted(this as *mut BaseSpace, NormalPage::kPageSize as usize);
        Self::DecrementCommittedPhysicalMemory(this, MutablePage::CommittedPhysicalMemory(page as *const MutablePage));
    }

    pub unsafe fn MovePageToTheEnd(this: *mut Self, page: *mut NormalPage) {
        List::<MutablePage>::Remove_MutablePage_ptr(&raw mut (*this).base.memory_chunk_list_, page as *mut MutablePage);
        List::<MutablePage>::PushBack_MutablePage_ptr(
            &raw mut (*this).base.memory_chunk_list_,
            page as *mut MutablePage,
        );
        (*this).current_page_ = page;
    }

    pub unsafe fn Swap(from: *mut Self, to: *mut Self) {
        // We swap all properties but id_.
        swap_List_MutablePage(&raw mut (*from).base.memory_chunk_list_, &raw mut (*to).base.memory_chunk_list_);
        __Cr_swap_T_T_41_4e003::<*mut NormalPage>(&raw mut (*from).current_page_, &raw mut (*to).current_page_);
        __Cr_swap_T_T_41_4e003::<usize>(
            &raw mut (*from).committed_physical_memory_,
            &raw mut (*to).committed_physical_memory_,
        );
        // Swap committed atomic counters.
        let to_commited = __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*to).base.base.committed_.base.base,
            memory_order_seq_cst,
        );
        __atomic_base_usize_0::store(
            &raw mut (*to).base.base.committed_.base.base,
            __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
                &raw const (*from).base.base.committed_.base.base,
                memory_order_seq_cst,
            ),
            memory_order_seq_cst,
        );
        __atomic_base_usize_0::store(
            &raw mut (*from).base.base.committed_.base.base,
            to_commited,
            memory_order_seq_cst,
        );
        __Cr_swap_T_T_41_4e003::<usize>(
            &raw mut (*from).quarantined_pages_count_,
            &raw mut (*to).quarantined_pages_count_,
        );
        // Swapping the `memory_cunk_list_` essentially swaps out the pages (actual
        // payload) from to and from space.
        Self::FixPagesFlags(to);
        Self::FixPagesFlags(from);
    }

    pub unsafe fn AdvancePage(this: *mut Self, target_capacity: usize) -> bool {
        let mut next_page: *mut NormalPage;
        if !(*this).current_page_.is_null() {
            next_page = NormalPage::next_page((*this).current_page_);
        } else {
            // Start allocating on the first page but skip the quarantined pages.
            next_page = Self::first_page(this);
            for _ in 0..(*this).quarantined_pages_count_ {
                next_page = NormalPage::next_page(next_page);
            }
        }
        if next_page.is_null() && (*this).current_capacity_ < target_capacity {
            if !Self::AllocateFreshPage(this) {
                return false;
            }
            next_page = Self::last_page(this);
        }
        if next_page.is_null() {
            return false;
        }
        (*this).current_page_ = next_page;
        AsAtomicImpl::<isize>::Relaxed_Store_usize(
            &raw mut (*this).current_capacity_,
            (*this).current_capacity_.wrapping_add(NormalPage::kPageSize as usize),
        );
        true
    }

    pub unsafe fn IncrementCommittedPhysicalMemory(this: *mut Self, increment_value: usize) {
        if !OS::HasLazyCommits() {
            return;
        }
        (*this).committed_physical_memory_ = (*this).committed_physical_memory_.wrapping_add(increment_value);
    }

    pub unsafe fn DecrementCommittedPhysicalMemory(this: *mut Self, decrement_value: usize) {
        if !OS::HasLazyCommits() {
            return;
        }
        (*this).committed_physical_memory_ = (*this).committed_physical_memory_.wrapping_sub(decrement_value);
    }

    pub unsafe fn AddRangeToActiveSystemPages(this: *mut Self, start: usize, end: usize) {
        let page = Self::current_page(this);
        let chunk = BasePage::Chunk(page as *mut BasePage);
        let added_pages = ActiveSystemPages::Add(
            NormalPage::active_system_pages(page),
            MemoryChunk::Offset(chunk, start),
            MemoryChunk::Offset(chunk, end),
            MemoryAllocator::GetCommitPageSizeBits() as usize,
        );
        Self::IncrementCommittedPhysicalMemory(
            this,
            added_pages.wrapping_mul(MemoryAllocator::GetCommitPageSize() as usize),
        );
    }

    pub unsafe fn GetObjectIterator(this: *mut Self, heap: *mut Heap) -> unique_ptr_ObjectIterator {
        // Use the SemiSpaceNewSpace::NewObjectIterator to iterate the ToSpace.
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn Reset(this: *mut Self) {
        (*this).current_page_ = std::ptr::null_mut::<NormalPage>();
        (*this).current_capacity_ = 0;
        (*this).quarantined_pages_count_ = 0;
    }

    pub unsafe fn MoveQuarantinedPage(this: *mut Self, metadata: *mut NormalPage) {
        let from_space = SemiSpaceNewSpace::from_space(Heap::semi_space_new_space((*this).base.base.heap_));
        Self::RemovePage(from_space, metadata);
        BasePage::set_is_quarantined(metadata as *mut BasePage, false);
        MutablePage::ClearFlagNonExecutable(metadata as *mut MutablePage, MemoryChunk::FROM_PAGE);
        MutablePage::SetFlagNonExecutable(metadata as *mut MutablePage, MemoryChunk::TO_PAGE);
        BasePage::set_owner(metadata as *mut BasePage, this as *mut BaseSpace);
        BaseSpace::AccountCommitted(this as *mut BaseSpace, NormalPage::kPageSize as usize);
        Self::IncrementCommittedPhysicalMemory(
            this,
            MutablePage::CommittedPhysicalMemory(metadata as *const MutablePage),
        );
        List::<MutablePage>::PushFront_MutablePage_ptr(
            &raw mut (*this).base.memory_chunk_list_,
            metadata as *mut MutablePage,
        );
        (*this).quarantined_pages_count_ = (*this).quarantined_pages_count_.wrapping_add(1);
    }
}

impl NewSpace {
    // -----------------------------------------------------------------------------
    // NewSpace implementation

    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        SpaceWithLinearArea::ctor(
            this as *mut SpaceWithLinearArea,
            heap,
            NEW_SPACE,
            unique_ptr_FreeList::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
        );
        *(this as *mut *const rt::Table) = &raw const NewSpace_VTABLE.0.0.slots as *const rt::Table;
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    /// Promotes a young generation page to the old generation.
    ///
    /// Does not clear `will_be_promoted()` to allow for different collector
    /// handling.
    pub unsafe fn PromotePageToOldSpace(this: *mut Self, page: *mut NormalPage, free_mode: FreeMode) {
        if BasePage::is_quarantined(page as *const BasePage) {
            BasePage::set_is_quarantined(page as *mut BasePage, false);
        }
        if BasePage::evacuation_was_aborted(page as *const BasePage) {
            BasePage::set_evacuation_was_aborted(page as *mut BasePage, false);
        }
        BasePage::set_will_be_promoted(page as *mut BasePage, false);
        BasePage::set_never_allocate_on_chunk(page as *mut BasePage, false);
        ((**(this as *const *const NewSpace_vtable)).RemovePage)(this, page);
        NormalPage::ConvertNewToOld(page, free_mode);
    }
}

impl SemiSpaceNewSpace {
    // -----------------------------------------------------------------------------
    // SemiSpaceNewSpace implementation

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        initial_semispace_capacity: usize,
        min_semispace_capacity: usize,
        max_semispace_capacity: usize,
    ) {
        NewSpace::ctor(this as *mut NewSpace, heap);
        *(this as *mut *const rt::Table) = &raw const SemiSpaceNewSpace_VTABLE.0.0.slots as *const rt::Table;
        SemiSpace::ctor(&raw mut (*this).to_space_, heap, kToSpace);
        SemiSpace::ctor(&raw mut (*this).from_space_, heap, kFromSpace);
        (*this).allocation_top_ = kNullAddress;
        (*this).parked_allocation_buffers_ = vector_pair_i32_usize::new();
        (*this).quarantined_size_ = 0;
        (*this).size_after_last_gc_ = 0;
        (*this).minimum_capacity_ = min_semispace_capacity;
        (*this).maximum_capacity_ = max_semispace_capacity;
        (*this).age_mark_ = kNullAddress;
        (*this).target_capacity_ = initial_semispace_capacity;
    }

    /// Grow the capacity of the semispaces.  Assumes that they are not at
    /// their maximum capacity.
    pub unsafe fn Grow(this: *mut Self, new_capacity: usize) { (*this).target_capacity_ = new_capacity; }

    pub unsafe fn GrowToMaximumCapacityForTesting(this: *mut Self) { Self::Grow(this, (*this).maximum_capacity_); }

    /// Sets the age mark to the current top pointer. It also sets proper page
    /// flags for all pages before the age mark.
    pub unsafe fn SetAgeMarkAndBelowAgeMarkPageFlags(this: *mut Self) {
        (*this).age_mark_ = Self::allocation_top(this);
        let mut current_page = SemiSpace::first_page(Self::to_space(this));
        let mut i: usize = 0;
        while i < (*this).to_space_.quarantined_pages_count_ {
            MutablePage::SetFlagNonExecutable(current_page as *mut MutablePage, MemoryChunk::NEW_SPACE_BELOW_AGE_MARK);
            current_page = NormalPage::next_page(current_page);
            i = i.wrapping_add(1);
        }
        if (*this).age_mark_ != 0 {
            let age_mark_page = NormalPage::FromAllocationAreaAddress((*this).age_mark_);
            // Mark all pages up to (and including) the one containing mark.
            while current_page != age_mark_page {
                MutablePage::SetFlagNonExecutable(
                    current_page as *mut MutablePage,
                    MemoryChunk::NEW_SPACE_BELOW_AGE_MARK,
                );
                current_page = NormalPage::next_page(current_page);
            }
            MutablePage::SetFlagNonExecutable(current_page as *mut MutablePage, MemoryChunk::NEW_SPACE_BELOW_AGE_MARK);
        }
    }

    /// Shrink the capacity of the semispaces.
    pub unsafe fn Shrink(this: *mut Self, new_capacity: usize) {
        (*this).target_capacity_ = new_capacity;
        SemiSpace::ShrinkCapacityTo(&raw mut (*this).to_space_, new_capacity);
        if Self::allocation_top(this) != 0 {}
        SemiSpace::Uncommit(&raw mut (*this).from_space_);
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn CommittedPhysicalMemory(this: *const Self) -> usize {
        if !OS::HasLazyCommits() {
            return Self::CommittedMemory(this);
        }
        let mut size = SemiSpace::CommittedPhysicalMemory(&raw const (*this).to_space_);
        if SemiSpace::IsCommitted(&raw const (*this).from_space_) {
            size = size.wrapping_add(SemiSpace::CommittedPhysicalMemory(&raw const (*this).from_space_));
        }
        size
    }

    /// Try to switch the active semispace to a new, empty, page.
    /// Returns false if this isn't possible or reasonable (i.e., there
    /// are no pages, or the current page is already empty), or true
    /// if successful.
    pub unsafe fn AddFreshPage(this: *mut Self) -> bool {
        if SemiSpace::AdvancePage(&raw mut (*this).to_space_, (*this).target_capacity_) {
            Self::ResetAllocationTopToCurrentPageStart(this);
            return true;
        }
        false
    }

    pub unsafe fn AllocateOnNewPageBeyondCapacity(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> optional_pair_usize_usize {
        if !SemiSpace::AllocateFreshPage(&raw mut (*this).to_space_) {
            return optional_pair_usize_usize::__Cr_new_nullopt_t_5c5bd(nullopt);
        }
        Self::Allocate(this, size_in_bytes, alignment)
    }

    pub unsafe fn AddParkedAllocationBuffer(
        this: *mut Self,
        size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> bool {
        let mut parked_size: i32 = 0;
        let mut start: usize = 0;
        let mut it = vector_pair_i32_usize::begin(&raw mut (*this).parked_allocation_buffers_);
        while !__Cr_op_eq_T_T_bc68b::<pair<i32, usize>>(
            it,
            vector_pair_i32_usize::end(&raw mut (*this).parked_allocation_buffers_),
        ) {
            parked_size = (*it.op_arrow()).first;
            start = (*it.op_arrow()).second;
            let filler_size = MainAllocator::GetFillToAlign(start, alignment);
            if size_in_bytes.wrapping_add(filler_size) <= parked_size {
                vector_pair_i32_usize::__Cr_erase_T_56839(
                    &raw mut (*this).parked_allocation_buffers_,
                    __wrap_iter_const_pair_i32_usize_ptr::new_T_56(it),
                );
                let page = NormalPage::FromAddress(start);
                // We move a page with a parked allocation to the end of the pages list
                // to maintain the invariant that the last page is the used one.
                SemiSpace::MovePageToTheEnd(&raw mut (*this).to_space_, page);
                Self::SetAllocationTop(this, start);
                return true;
            } else {
                __wrap_iter_pair_i32_usize_ptr::__Cr_op_post_inc_i32_623ed(&raw mut it, 0);
            }
        }
        false
    }

    pub unsafe fn ResetParkedAllocationBuffers(this: *mut Self) {
        vector_pair_i32_usize::__Cr_clear_b473f(&raw mut (*this).parked_allocation_buffers_);
    }

    pub unsafe fn GetSpaceRemainingOnCurrentPageForTesting(this: *mut Self) -> i32 {
        if Self::allocation_top(this) == 0 {
            return 0;
        }
        SemiSpace::page_high(&raw const (*this).to_space_).wrapping_sub(Self::allocation_top(this)) as i32
    }

    pub unsafe fn FillCurrentPageForTesting(this: *mut Self) {
        let remaining = Self::GetSpaceRemainingOnCurrentPageForTesting(this);
        Heap::CreateFillerObjectAt(
            BaseSpace::heap(this as *const BaseSpace),
            Self::allocation_top(this),
            remaining,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        Self::IncrementAllocationTop(this, SemiSpace::page_high(&raw const (*this).to_space_));
    }

    pub unsafe fn MakeIterable(this: *mut Self) {
        Self::MakeAllPagesInFromSpaceIterable(this);
        Self::MakeUnusedPagesInToSpaceIterable(this);
    }

    pub unsafe fn MakeAllPagesInFromSpaceIterable(this: *mut Self) {
        if !Self::IsFromSpaceCommitted(this) {
            return;
        }
        // Fix all pages in the "from" semispace.
        let range_1 = Self::from_space(this);
        let mut begin_1 = SemiSpace::begin(range_1);
        let end_1 = SemiSpace::end(range_1);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            Heap::CreateFillerObjectAt(
                BaseSpace::heap(this as *const BaseSpace),
                BasePage::area_start(page as *const BasePage),
                BasePage::area_size(page as *const BasePage) as i32,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
    }

    pub unsafe fn MakeUnusedPagesInToSpaceIterable(this: *mut Self) {
        if SemiSpace::current_page(Self::to_space(this)).is_null() {
            return;
        }
        let mut it =
            PageIteratorImpl::<NormalPage, *mut NormalPage>::new(SemiSpace::current_page(Self::to_space(this)));
        // Fix the remaining unused pages in the "to" semispace.
        let mut page =
            PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(
                PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut it),
            );
        while !page.is_null() {
            Heap::CreateFillerObjectAt(
                BaseSpace::heap(this as *const BaseSpace),
                BasePage::area_start(page as *const BasePage),
                BasePage::area_size(page as *const BasePage) as i32,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(PageIteratorImpl::<
                NormalPage,
                *mut NormalPage,
            >::internal_op_inc_eee87(
                &raw mut it
            ));
        }
    }

    /// Used for conservative stack scanning to determine if a page with pinned
    /// objects should remain in new space or move to old space.
    pub unsafe fn ShouldPageBePromoted(this: *const Self, chunk: *const MemoryChunk) -> bool {
        if !MemoryChunk::InNewSpaceBelowAgeMark(chunk) {
            return false;
        }
        // If the page contains the current age mark, it contains both objects in the
        // interemediate generation (that could be promoted to old space) and new
        // objects (that should remain in new space). When pinning an intermediate
        // generation object on this page, we don't yet know whether or not the page
        // will also contain pinned new objects (that will prevent us from promoting
        // the page). Thus, we conservatively keep the page in new space. Pinned
        // objects on it will either die or be promoted in the next GC cycle.
        !BasePage::ContainsLimit(
            MemoryChunk::Metadata_Isolate_ptr_const(chunk, Heap::isolate(BaseSpace::heap(this as *const BaseSpace))),
            (*this).age_mark_,
        )
    }

    pub unsafe fn GetObjectIterator(this: *mut Self, heap: *mut Heap) -> unique_ptr_ObjectIterator {
        unique_ptr_ObjectIterator::new_165(rt::new_at(
            Malloced::op_new(size_of::<SemiSpaceObjectIterator>()) as *mut SemiSpaceObjectIterator,
            SemiSpaceObjectIterator::new(this),
        ) as *mut ObjectIterator)
    }

    pub unsafe fn Contains(this: *const Self, object: Tagged_HeapObject) -> bool {
        // Don't delegate to SemiSpace to avoid the repeated metadata lookup.
        let owner = BasePage::owner(BasePage::FromHeapObject_Isolate_ptr(
            Heap::isolate(BaseSpace::heap(this as *const BaseSpace)),
            object,
        )) as *const BaseSpace;
        owner == &raw const (*this).to_space_ as *const BaseSpace
            || owner == &raw const (*this).from_space_ as *const BaseSpace
    }

    pub unsafe fn ContainsSlow(this: *const Self, a: usize) -> bool {
        SemiSpace::ContainsSlow(&raw const (*this).from_space_, a)
            || SemiSpace::ContainsSlow(&raw const (*this).to_space_, a)
    }

    /// Return the allocated bytes in the active semispace.
    pub unsafe fn Size(this: *const Self) -> usize {
        let top = Self::allocation_top(this);
        let quarantined = Self::QuarantinedSize(this);
        if top != 0 {
            quarantined
                .wrapping_add(
                    (SemiSpace::current_capacity(&raw const (*this).to_space_)
                        .wrapping_sub(NormalPage::kPageSize as usize)
                        / NormalPage::kPageSize as usize)
                        .wrapping_mul(MemoryChunkLayout::AllocatableMemoryInDataPage()),
                )
                .wrapping_add(top.wrapping_sub(SemiSpace::page_low(&raw const (*this).to_space_)))
        } else {
            quarantined
        }
    }

    /// Return the available bytes without growing.
    pub unsafe fn Available(this: *const Self) -> usize {
        Self::Capacity(this).wrapping_sub(Self::Size(this).wrapping_sub(Self::QuarantinedSize(this)))
    }

    pub unsafe fn AllocatedSinceLastGC(this: *const Self) -> usize {
        let current_size = Self::Size(this);
        current_size.wrapping_sub((*this).size_after_last_gc_)
    }

    pub unsafe fn GarbageCollectionPrologue(this: *mut Self) { Self::ResetParkedAllocationBuffers(this); }

    /// Invoked at the beginning of a GC to swap from- and to-space.
    pub unsafe fn SwapSemiSpaces(this: *mut Self) {
        // Flip the semispaces. After flipping, to space is empty and from space has
        // live objects.
        SemiSpace::Swap(&raw mut (*this).from_space_, &raw mut (*this).to_space_);
        SemiSpace::Reset(&raw mut (*this).to_space_);
        SemiSpace::Reset(&raw mut (*this).from_space_);
        (*this).quarantined_size_ = 0;
        (*this).allocation_top_ = kNullAddress;
    }

    pub unsafe fn GarbageCollectionEpilogue(this: *mut Self) {
        Self::SetAgeMarkAndBelowAgeMarkPageFlags(this);
        (*this).size_after_last_gc_ = Self::Size(this);
        if ShouldZapGarbage() || (*v8_flags.p()).clear_free_memory.to_bool() {
            Self::ZapUnusedMemory(this);
        }
        // Shrink from-space down to target_capacity_ if necessary.
        SemiSpace::ShrinkCapacityTo(&raw mut (*this).from_space_, (*this).target_capacity_);
        // to-space always fits into target_capacity_ after the GC.
        Self::MakeAllPagesInFromSpaceIterable(this);
    }

    pub unsafe fn ZapUnusedMemory(this: *mut Self) {
        if !Self::IsFromSpaceCommitted(this) {
            return;
        }
        let mut range_1 =
            PageRange::new(SemiSpace::first_page(Self::from_space(this)), std::ptr::null_mut::<NormalPage>());
        let mut begin_1 = PageRange::begin(&raw mut range_1);
        let end_1 = PageRange::end(&raw mut range_1);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            ZapBlock(
                BasePage::area_start(page as *const BasePage),
                BasePage::HighWaterMark(page as *const BasePage)
                    .wrapping_sub(BasePage::area_start(page as *const BasePage)),
                ZapValue(),
            );
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
    }

    /// Removes a page from the space. Assumes the page is in the `from_space` semi
    /// space.
    pub unsafe fn RemovePage(this: *mut Self, page: *mut NormalPage) {
        SemiSpace::RemovePage(Self::from_space(this), page);
    }

    pub unsafe fn IsPromotionCandidate(this: *const Self, page: *const MutablePage) -> bool {
        !BasePage::Contains(page as *const BasePage, Self::age_mark(this))
    }

    pub unsafe fn Allocate(
        this: *mut Self,
        mut size_in_bytes: i32,
        alignment: AllocationAlignment,
    ) -> optional_pair_usize_usize {
        size_in_bytes = size_in_bytes;
        let top = Self::allocation_top(this);
        if top != 0 {
            let high = SemiSpace::page_high(&raw const (*this).to_space_);
            let filler_size = MainAllocator::GetFillToAlign(top, alignment);
            let aligned_size_in_bytes = size_in_bytes.wrapping_add(filler_size);
            if top.wrapping_add(aligned_size_in_bytes as usize) <= high {
                Self::IncrementAllocationTop(this, high);
                return optional_pair_usize_usize::__Cr_new_T_389_979e9(pair::<usize, usize>::__Cr_new_T_T_155_a811d(
                    top, high,
                ));
            }
            let remaining_in_page = high.wrapping_sub(top) as i32;
            Heap::CreateFillerObjectAt(
                BaseSpace::heap(this as *const BaseSpace),
                top,
                remaining_in_page,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            Self::SetAllocationTop(this, high);
            // We park unused allocation buffer space of allocations happening from the
            // mutator.
            if (*v8_flags.p()).allocation_buffer_parking.to_bool()
                && Heap::gc_state(BaseSpace::heap(this as *const BaseSpace)) == Heap::NOT_IN_GC
                && remaining_in_page >= NewSpace::kAllocationBufferParkingThreshold
            {
                vector_pair_i32_usize::__Cr_push_back_T_780bf(
                    &raw mut (*this).parked_allocation_buffers_,
                    pair::<i32, usize>::__Cr_new_T_T_155_a811d(remaining_in_page, top),
                );
            }
        }
        if Self::AddFreshPage(this) {
            let start = Self::allocation_top(this);
            let end = SemiSpace::page_high(&raw const (*this).to_space_);
            Self::IncrementAllocationTop(this, end);
            return optional_pair_usize_usize::__Cr_new_T_389_979e9(pair::<usize, usize>::__Cr_new_T_T_155_a811d(
                start, end,
            ));
        }
        if (*v8_flags.p()).allocation_buffer_parking.to_bool()
            && Self::AddParkedAllocationBuffer(this, size_in_bytes, alignment)
        {
            let start = Self::allocation_top(this);
            let end = SemiSpace::page_high(&raw const (*this).to_space_);
            Self::IncrementAllocationTop(this, end);
            return optional_pair_usize_usize::__Cr_new_T_389_979e9(pair::<usize, usize>::__Cr_new_T_T_155_a811d(
                start, end,
            ));
        }
        optional_pair_usize_usize::__Cr_new_nullopt_t_5c5bd(nullopt)
    }

    /// Frees the given memory region. Will be resuable for allocation if this was
    /// the last allocation.
    pub unsafe fn Free(this: *mut Self, start: usize, end: usize) {
        Heap::CreateFillerObjectAt(
            BaseSpace::heap(this as *const BaseSpace),
            start,
            end.wrapping_sub(start) as i32,
            StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
            __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
        );
        if end == Self::allocation_top(this) {
            Self::DecrementAllocationTop(this, start);
        }
    }

    pub unsafe fn CreateAllocatorPolicy(this: *mut Self, allocator: *mut MainAllocator) -> *mut AllocatorPolicy {
        let p_1 =
            rt::operator_new(size_of::<SemiSpaceNewSpaceAllocatorPolicy>()) as *mut SemiSpaceNewSpaceAllocatorPolicy;
        SemiSpaceNewSpaceAllocatorPolicy::ctor(p_1, this, allocator);
        p_1 as *mut AllocatorPolicy
    }

    pub unsafe fn MoveQuarantinedPage(this: *mut Self, metadata: *mut NormalPage) {
        SemiSpace::MoveQuarantinedPage(&raw mut (*this).to_space_, metadata);
    }
}

impl PagedSpaceForNewSpace {
    // -----------------------------------------------------------------------------
    // PagedSpaceForNewSpace implementation

    /// Creates an old space object. The constructor does not allocate pages
    /// from OS.
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        initial_capacity: usize,
        min_capacity: usize,
        max_capacity: usize,
    ) {
        PagedSpaceBase::ctor(
            this as *mut PagedSpaceBase,
            heap,
            NEW_SPACE,
            NOT_EXECUTABLE,
            FreeList::CreateFreeListForNewSpace(),
            compaction_space_kind::kNone,
        );
        *(this as *mut *const rt::Table) = &raw const PagedSpaceForNewSpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).min_capacity_ = min_capacity;
        (*this).max_capacity_ = max_capacity;
        (*this).target_capacity_ = initial_capacity;
        (*this).current_capacity_ = 0;
        (*this).last_lab_page_ = std::ptr::null_mut::<NormalPage>();
    }

    pub unsafe fn InitializePage(this: *mut Self, mutable_page_metadata: *mut MutablePage) -> *mut NormalPage {
        let chunk = BasePage::Chunk(mutable_page_metadata as *mut BasePage);
        let page = SbxCast_NormalPage_MutablePage(mutable_page_metadata, SourceLocation::CurrentIfDebug());
        // Make sure that categories are initialized before freeing the area.
        MutablePage::ResetAllocationStatistics(page as *mut MutablePage);
        MutablePage::SetFlagNonExecutable(page as *mut MutablePage, MemoryChunk::TO_PAGE);
        MutablePage::ClearLiveness_1(page as *mut MutablePage);
        NormalPage::AllocateFreeListCategories(page);
        NormalPage::InitializeFreeListCategories(page);
        ListNode::<MutablePage>::Initialize(MutablePage::list_node(page as *mut MutablePage));
        MemoryChunk::InitializationMemoryFence(chunk);
        page
    }

    /// Grow the capacity of the space.
    pub unsafe fn Grow(this: *mut Self, new_capacity: usize) { (*this).target_capacity_ = new_capacity; }

    pub unsafe fn GrowToMaximumCapacityForTesting(this: *mut Self) { Self::Grow(this, (*this).max_capacity_); }

    /// Shrink the capacity of the space.
    pub unsafe fn StartShrinking(this: *mut Self, new_target_capacity: usize) -> bool {
        if new_target_capacity > (*this).target_capacity_ {
            return false;
        }
        (*this).target_capacity_ = new_target_capacity;
        true
    }

    pub unsafe fn FinishShrinking(this: *mut Self) {
        if (*this).current_capacity_ > (*this).target_capacity_ {
            // After a minor GC current_capacity_ could be still above max_capacity_
            // when not enough pages got promoted or died.
            (*this).target_capacity_ = (*this).current_capacity_.min((*this).max_capacity_);
        }
    }

    pub unsafe fn AddPage(this: *mut Self, page: *mut NormalPage) -> usize {
        (*this).current_capacity_ = (*this).current_capacity_.wrapping_add(NormalPage::kPageSize as usize);
        PagedSpaceBase::AddPage(this as *mut PagedSpaceBase, page)
    }

    pub unsafe fn RemovePage(this: *mut Self, page: *mut NormalPage) {
        (*this).current_capacity_ = (*this).current_capacity_.wrapping_sub(NormalPage::kPageSize as usize);
        PagedSpaceBase::RemovePage(this as *mut PagedSpaceBase, page);
    }

    pub unsafe fn RemovePageFromSpace(this: *mut Self, page: *mut NormalPage) {
        (*this).current_capacity_ = (*this).current_capacity_.wrapping_sub(NormalPage::kPageSize as usize);
        PagedSpaceBase::RemovePageFromSpaceImpl(this as *mut PagedSpaceBase, page);
    }

    pub unsafe fn ShouldReleaseEmptyPage(this: *const Self) -> bool {
        (*this).current_capacity_ > (*this).target_capacity_
    }

    /// Allocates pages as long as current capacity is below the target capacity.
    pub unsafe fn AllocatePageUpToCapacityForTesting(this: *mut Self) {
        while (*this).current_capacity_ < (*this).target_capacity_ {
            if !Self::AllocatePage(this) {
                return;
            }
        }
    }

    pub unsafe fn AllocatePage(this: *mut Self) -> bool {
        // Verify that the free space map is already initialized. Otherwise, new free
        // list entries will be invalid.
        PagedSpaceBase::TryExpand(
            this as *mut PagedSpaceBase,
            Heap::main_thread_local_heap(BaseSpace::heap(this as *const BaseSpace)),
            allocation_origin::kRuntime,
        )
    }

    pub unsafe fn IsPromotionCandidate(this: *const Self, page: *const MutablePage) -> bool {
        if page == (*this).last_lab_page_ as *const MutablePage {
            return false;
        }
        MutablePage::AllocatedLabSize(page)
            <= (NormalPage::kPageSize.wrapping_mul((*v8_flags.p()).minor_ms_page_promotion_max_lab_threshold.to_i32())
                / 100) as usize
    }

    pub unsafe fn AllocatedSinceLastGC(this: *const Self) -> usize {
        PagedSpaceBase::Size(this as *const PagedSpaceBase).wrapping_sub((*this).base.size_at_last_gc_)
    }

    /// Return the available bytes without growing.
    pub unsafe fn Available(this: *const Self) -> usize { PagedSpaceBase::Available(this as *const PagedSpaceBase) }
}

impl PagedNewSpace {
    // -----------------------------------------------------------------------------
    // PagedNewSpace implementation

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        initial_capacity: usize,
        min_capacity: usize,
        max_capacity: usize,
    ) {
        NewSpace::ctor(this as *mut NewSpace, heap);
        *(this as *mut *const rt::Table) = &raw const PagedNewSpace_VTABLE.0.0.slots as *const rt::Table;
        PagedSpaceForNewSpace::ctor(&raw mut (*this).paged_space_, heap, initial_capacity, min_capacity, max_capacity);
    }

    pub unsafe fn dtor(this: *mut Self) {
        PagedSpaceForNewSpace::TearDown(&raw mut (*this).paged_space_);
        PagedSpaceForNewSpace::dtor(&raw mut (*this).paged_space_);
        NewSpace::dtor(this as *mut NewSpace);
    }

    pub unsafe fn CreateAllocatorPolicy(this: *mut Self, allocator: *mut MainAllocator) -> *mut AllocatorPolicy {
        let p_1 = rt::operator_new(size_of::<PagedNewSpaceAllocatorPolicy>()) as *mut PagedNewSpaceAllocatorPolicy;
        PagedNewSpaceAllocatorPolicy::ctor(p_1, this, allocator);
        p_1 as *mut AllocatorPolicy
    }

    pub unsafe fn Contains(this: *const Self, object: Tagged_HeapObject) -> bool {
        PagedSpaceBase::Contains(
            &raw const (*this).paged_space_.base,
            Tagged_Object::new_TaggedImpl_1_usize(object.base),
        )
    }
}

pub type SemiSpaceId = u32;
pub const kFromSpace: SemiSpaceId = 0;
pub const kToSpace: SemiSpaceId = 1;

/// -----------------------------------------------------------------------------
/// SemiSpace in young generation
///
/// A SemiSpace is a contiguous chunk of memory holding page-like memory chunks.
/// The mark-compact collector  uses the memory of the first page in the from
/// space as a marking stack when tracing live objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpace_vtable {
    pub CommittedMemory: unsafe fn(*const SemiSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const SemiSpace) -> usize,
    pub Size: unsafe fn(*const SemiSpace) -> usize,
    pub destroy: unsafe fn(*mut SemiSpace),
    pub delete: unsafe fn(*mut SemiSpace),
    pub SizeOfObjects: unsafe fn(*const SemiSpace) -> usize,
    pub Available: unsafe fn(*const SemiSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut SemiSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut SemiSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut SemiSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const SemiSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const SemiSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut SemiSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut SemiSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut SemiSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut SemiSpace, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpace {
    pub base: Space,
    /// The currently committed space capacity.
    pub current_capacity_: usize,
    pub committed_physical_memory_: usize,
    pub id_: SemiSpaceId,
    pub current_page_: *mut NormalPage,
    /// The number of quarantined pages in this space. Those pages are at the front
    /// of memory_chunk_list_.
    pub quarantined_pages_count_: usize,
}

pub static SemiSpace_VTABLE: rt::Const<(rt::VTable<SemiSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SemiSpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: SemiSpace::CommittedPhysicalMemory,
        Size: SemiSpace::Size,
        destroy: SemiSpace::dtor,
        delete: |p0| unsafe {
            SemiSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: SemiSpace::SizeOfObjects,
        Available: SemiSpace::Available,
        GetObjectIterator: SemiSpace::GetObjectIterator,
        first_page: SemiSpace::first_page,
        last_page: SemiSpace::last_page,
        first_page_2: SemiSpace::first_page_const,
        last_page_2: SemiSpace::last_page_const,
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: SemiSpace::InitializePage,
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
    },
},));

impl SemiSpace {
    #[inline]
    pub unsafe fn IsCommitted(this: *const Self) -> bool {
        !List::<MutablePage>::Empty(&raw const (*this).base.memory_chunk_list_)
    }

    /// Returns the start address of the first page of the space.
    #[inline]
    pub unsafe fn space_start(this: *const Self) -> usize {
        let page = Self::first_page_const(this);
        if !page.is_null() { BasePage::area_start(page as *const BasePage) } else { kNullAddress }
    }

    #[inline]
    pub unsafe fn current_page(this: *const Self) -> *mut NormalPage { (*this).current_page_ }

    /// Returns the start address of the current page of the space.
    #[inline]
    pub unsafe fn page_low(this: *const Self) -> usize {
        BasePage::area_start((*this).current_page_ as *const BasePage)
    }

    /// Returns one past the end address of the current page of the space.
    #[inline]
    pub unsafe fn page_high(this: *const Self) -> usize { BasePage::area_end((*this).current_page_ as *const BasePage) }

    /// Returns the current capacity of the semispace.
    #[inline]
    pub unsafe fn current_capacity(this: *const Self) -> usize { (*this).current_capacity_ }

    /// Returns the current capacity of the semispace using an atomic load.
    #[inline]
    pub unsafe fn current_capacity_safe(this: *const Self) -> usize {
        AsAtomicImpl::<isize>::Relaxed_Load_const_usize(&raw const (*this).current_capacity_)
    }

    #[inline]
    pub unsafe fn id(this: *const Self) -> SemiSpaceId { (*this).id_ }

    // If we don't have these here then SemiSpace will be abstract.  However
    // they should never be called:

    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn SizeOfObjects(this: *const Self) -> usize { Self::Size(this) }

    #[inline]
    pub unsafe fn Available(this: *const Self) -> usize { rt::fatal!(V8_Fatal, c"unreachable code") }

    #[inline]
    pub unsafe fn first_page(this: *mut Self) -> *mut NormalPage {
        SbxCast_NormalPage_MutablePage(
            List::<MutablePage>::front(&raw mut (*this).base.memory_chunk_list_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn last_page(this: *mut Self) -> *mut NormalPage {
        SbxCast_NormalPage_MutablePage(
            List::<MutablePage>::back(&raw mut (*this).base.memory_chunk_list_),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn first_page_const(this: *const Self) -> *const NormalPage {
        List::<MutablePage>::front_const(&raw const (*this).base.memory_chunk_list_) as *const NormalPage
    }

    #[inline]
    pub unsafe fn last_page_const(this: *const Self) -> *const NormalPage {
        List::<MutablePage>::back_const(&raw const (*this).base.memory_chunk_list_) as *const NormalPage
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PageIteratorImpl<NormalPage, *mut NormalPage> {
        PageIteratorImpl::<NormalPage, *mut NormalPage>::new(Self::first_page(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> PageIteratorImpl<NormalPage, *mut NormalPage> {
        PageIteratorImpl::<NormalPage, *mut NormalPage>::new(std::ptr::null_mut::<NormalPage>())
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> PageIteratorImpl<NormalPage, *const NormalPage> {
        PageIteratorImpl::<NormalPage, *const NormalPage>::new(Self::first_page_const(this))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> PageIteratorImpl<NormalPage, *const NormalPage> {
        PageIteratorImpl::<NormalPage, *const NormalPage>::new(std::ptr::null::<NormalPage>())
    }
}

/// A SemiSpaceObjectIterator is an ObjectIterator that iterates over the active
/// semispace of the heap's new space.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceObjectIterator {
    pub base: ObjectIterator,
    pub current_page_: *const NormalPage,
    pub current_object_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceObjectIterator_vtable {
    pub destroy: unsafe fn(*mut SemiSpaceObjectIterator),
    pub delete: unsafe fn(*mut SemiSpaceObjectIterator),
    pub Next: unsafe fn(*mut SemiSpaceObjectIterator) -> Tagged_HeapObject,
}

pub static SemiSpaceObjectIterator_VTABLE: rt::Const<(rt::VTable<SemiSpaceObjectIterator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SemiSpaceObjectIterator_vtable {
            destroy: SemiSpaceObjectIterator::dtor,
            delete: |p0| unsafe {
                SemiSpaceObjectIterator::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            Next: SemiSpaceObjectIterator::Next,
        },
    },));

impl SemiSpaceObjectIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectIterator::dtor(this as *mut ObjectIterator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewSpace_vtable {
    pub CommittedMemory: unsafe fn(*const NewSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const NewSpace) -> usize,
    pub Size: unsafe fn(*const NewSpace) -> usize,
    pub destroy: unsafe fn(*mut NewSpace),
    pub delete: unsafe fn(*mut NewSpace),
    pub SizeOfObjects: unsafe fn(*const NewSpace) -> usize,
    pub Available: unsafe fn(*const NewSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut NewSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut NewSpace) -> *mut MutablePage,
    pub last_page: unsafe fn(*mut NewSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const NewSpace) -> *const MutablePage,
    pub last_page_2: unsafe fn(*const NewSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut NewSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut NewSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut NewSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut NewSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut NewSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub Contains: unsafe fn(*const NewSpace, usize) -> bool,
    pub ContainsSlow: unsafe fn(*const NewSpace, usize) -> bool,
    pub Capacity: unsafe fn(*const NewSpace) -> usize,
    pub TotalCapacity: unsafe fn(*const NewSpace) -> usize,
    pub MinimumCapacity: unsafe fn(*const NewSpace) -> usize,
    pub MaximumCapacity: unsafe fn(*const NewSpace) -> usize,
    pub AllocatedSinceLastGC: unsafe fn(*const NewSpace) -> usize,
    pub Grow: unsafe fn(*mut NewSpace, usize),
    pub MakeIterable: unsafe fn(*mut NewSpace),
    pub begin: unsafe fn(*mut NewSpace) -> PageIteratorImpl<NormalPage, *mut NormalPage>,
    pub end: unsafe fn(*mut NewSpace) -> PageIteratorImpl<NormalPage, *mut NormalPage>,
    pub begin_2: unsafe fn(*const NewSpace) -> PageIteratorImpl<NormalPage, *const NormalPage>,
    pub end_2: unsafe fn(*const NewSpace) -> PageIteratorImpl<NormalPage, *const NormalPage>,
    pub first_allocatable_address: unsafe fn(*const NewSpace) -> usize,
    pub GarbageCollectionPrologue: unsafe fn(*mut NewSpace),
    pub GarbageCollectionEpilogue: unsafe fn(*mut NewSpace),
    pub IsPromotionCandidate: unsafe fn(*const NewSpace, *const MutablePage) -> bool,
    pub GrowToMaximumCapacityForTesting: unsafe fn(*mut NewSpace),
    pub RemovePage: unsafe fn(*mut NewSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewSpace {
    pub base: SpaceWithLinearArea,
    pub mutex_: Mutex,
}

pub static NewSpace_VTABLE: rt::Const<(rt::VTable<NewSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NewSpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: |p0| rt::pure_virtual(),
        Size: |p0| rt::pure_virtual(),
        destroy: NewSpace::dtor,
        delete: |p0| unsafe {
            NewSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
        Available: |p0| rt::pure_virtual(),
        GetObjectIterator: |p0, p1| rt::pure_virtual(),
        first_page: |p0| unsafe { Space::first_page(p0 as *mut Space) },
        last_page: |p0| unsafe { Space::last_page(p0 as *mut Space) },
        first_page_2: |p0| unsafe { Space::first_page_const(p0 as *const Space) },
        last_page_2: |p0| unsafe { Space::last_page_const(p0 as *const Space) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        CreateAllocatorPolicy: |p0, p1| rt::pure_virtual(),
        Contains: |p0, p1| rt::pure_virtual(),
        ContainsSlow: |p0, p1| rt::pure_virtual(),
        Capacity: |p0| rt::pure_virtual(),
        TotalCapacity: |p0| rt::pure_virtual(),
        MinimumCapacity: |p0| rt::pure_virtual(),
        MaximumCapacity: |p0| rt::pure_virtual(),
        AllocatedSinceLastGC: |p0| rt::pure_virtual(),
        Grow: |p0, p1| rt::pure_virtual(),
        MakeIterable: |p0| rt::pure_virtual(),
        begin: |p0| rt::pure_virtual(),
        end: |p0| rt::pure_virtual(),
        begin_2: |p0| rt::pure_virtual(),
        end_2: |p0| rt::pure_virtual(),
        first_allocatable_address: |p0| rt::pure_virtual(),
        GarbageCollectionPrologue: NewSpace::GarbageCollectionPrologue,
        GarbageCollectionEpilogue: |p0| rt::pure_virtual(),
        IsPromotionCandidate: |p0, p1| rt::pure_virtual(),
        GrowToMaximumCapacityForTesting: |p0| rt::pure_virtual(),
        RemovePage: |p0, p1| rt::pure_virtual(),
    },
},));

impl NewSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const NewSpace_VTABLE.0.0.slots as *const rt::Table;
        Mutex::dtor(&raw mut (*this).mutex_);
        SpaceWithLinearArea::dtor(this as *mut SpaceWithLinearArea);
    }

    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).mutex_ }

    #[inline]
    pub unsafe fn GarbageCollectionPrologue(this: *mut Self) {}

    pub const kAllocationBufferParkingThreshold: i32 = 4 * KB;
}

// -----------------------------------------------------------------------------
// The young generation space.
//
// The new space consists of a contiguous pair of semispaces.  It simply
// forwards most functions to the appropriate semispace.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceNewSpace_vtable {
    pub CommittedMemory: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub Size: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub destroy: unsafe fn(*mut SemiSpaceNewSpace),
    pub delete: unsafe fn(*mut SemiSpaceNewSpace),
    pub SizeOfObjects: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub Available: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut SemiSpaceNewSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut SemiSpaceNewSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut SemiSpaceNewSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const SemiSpaceNewSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const SemiSpaceNewSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut SemiSpaceNewSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut SemiSpaceNewSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut SemiSpaceNewSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut SemiSpaceNewSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut SemiSpaceNewSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub Contains: unsafe fn(*const SemiSpaceNewSpace, usize) -> bool,
    pub ContainsSlow: unsafe fn(*const SemiSpaceNewSpace, usize) -> bool,
    pub Capacity: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub TotalCapacity: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub MinimumCapacity: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub MaximumCapacity: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub AllocatedSinceLastGC: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub Grow: unsafe fn(*mut SemiSpaceNewSpace, usize),
    pub MakeIterable: unsafe fn(*mut SemiSpaceNewSpace),
    pub begin: unsafe fn(*mut SemiSpaceNewSpace) -> PageIteratorImpl<NormalPage, *mut NormalPage>,
    pub end: unsafe fn(*mut SemiSpaceNewSpace) -> PageIteratorImpl<NormalPage, *mut NormalPage>,
    pub begin_2: unsafe fn(*const SemiSpaceNewSpace) -> PageIteratorImpl<NormalPage, *const NormalPage>,
    pub end_2: unsafe fn(*const SemiSpaceNewSpace) -> PageIteratorImpl<NormalPage, *const NormalPage>,
    pub first_allocatable_address: unsafe fn(*const SemiSpaceNewSpace) -> usize,
    pub GarbageCollectionPrologue: unsafe fn(*mut SemiSpaceNewSpace),
    pub GarbageCollectionEpilogue: unsafe fn(*mut SemiSpaceNewSpace),
    pub IsPromotionCandidate: unsafe fn(*const SemiSpaceNewSpace, *const MutablePage) -> bool,
    pub GrowToMaximumCapacityForTesting: unsafe fn(*mut SemiSpaceNewSpace),
    pub RemovePage: unsafe fn(*mut SemiSpaceNewSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SemiSpaceNewSpace {
    pub base: NewSpace,
    /// The semispaces.
    pub to_space_: SemiSpace,
    pub from_space_: SemiSpace,
    /// Bump pointer for allocation. to_space_.page_low() <= allocation_top_ <=
    /// to_space.page_high() always holds.
    pub allocation_top_: usize,
    pub parked_allocation_buffers_: vector_pair_i32_usize,
    /// Current overall size of objects that were quarantined in the last GC.
    pub quarantined_size_: usize,
    /// Size right after the last GC. Used for computing `AllocatedSinceLastGC()`.
    pub size_after_last_gc_: usize,
    /// The minimum semi space capacity. A semi space cannot shrink below this
    /// size.
    pub minimum_capacity_: usize,
    /// The maximum capacity of a semi space. A space cannot grow beyond that size.
    pub maximum_capacity_: usize,
    /// Used to govern object promotion during mark-compact collection.
    pub age_mark_: usize,
    /// The target capacity of a semi space.
    pub target_capacity_: usize,
}

pub static SemiSpaceNewSpace_VTABLE: rt::Const<(rt::VTable<SemiSpaceNewSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SemiSpaceNewSpace_vtable {
            CommittedMemory: SemiSpaceNewSpace::CommittedMemory,
            CommittedPhysicalMemory: SemiSpaceNewSpace::CommittedPhysicalMemory,
            Size: SemiSpaceNewSpace::Size,
            destroy: SemiSpaceNewSpace::dtor,
            delete: |p0| unsafe {
                SemiSpaceNewSpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: SemiSpaceNewSpace::SizeOfObjects,
            Available: SemiSpaceNewSpace::Available,
            GetObjectIterator: SemiSpaceNewSpace::GetObjectIterator,
            first_page: SemiSpaceNewSpace::first_page,
            last_page: SemiSpaceNewSpace::last_page,
            first_page_2: SemiSpaceNewSpace::first_page_const,
            last_page_2: SemiSpaceNewSpace::last_page_const,
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            CreateAllocatorPolicy: SemiSpaceNewSpace::CreateAllocatorPolicy,
            Contains: |p0, p1| unsafe { SemiSpaceNewSpace::Contains(p0, rt::same_bytes(p1)) },
            ContainsSlow: SemiSpaceNewSpace::ContainsSlow,
            Capacity: SemiSpaceNewSpace::Capacity,
            TotalCapacity: SemiSpaceNewSpace::TotalCapacity,
            MinimumCapacity: SemiSpaceNewSpace::MinimumCapacity,
            MaximumCapacity: SemiSpaceNewSpace::MaximumCapacity,
            AllocatedSinceLastGC: SemiSpaceNewSpace::AllocatedSinceLastGC,
            Grow: SemiSpaceNewSpace::Grow,
            MakeIterable: SemiSpaceNewSpace::MakeIterable,
            begin: SemiSpaceNewSpace::begin,
            end: SemiSpaceNewSpace::end,
            begin_2: SemiSpaceNewSpace::begin_const,
            end_2: SemiSpaceNewSpace::end_const,
            first_allocatable_address: SemiSpaceNewSpace::first_allocatable_address,
            GarbageCollectionPrologue: SemiSpaceNewSpace::GarbageCollectionPrologue,
            GarbageCollectionEpilogue: SemiSpaceNewSpace::GarbageCollectionEpilogue,
            IsPromotionCandidate: SemiSpaceNewSpace::IsPromotionCandidate,
            GrowToMaximumCapacityForTesting: SemiSpaceNewSpace::GrowToMaximumCapacityForTesting,
            RemovePage: SemiSpaceNewSpace::RemovePage,
        },
    },));

impl SemiSpaceNewSpace {
    #[inline]
    pub unsafe fn From(space: *mut NewSpace) -> *mut Self { space as *mut Self }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_pair_i32_usize::__Cr_dtor_6810b(&raw mut (*this).parked_allocation_buffers_);
        SemiSpace::dtor(&raw mut (*this).from_space_);
        SemiSpace::dtor(&raw mut (*this).to_space_);
        NewSpace::dtor(this as *mut NewSpace);
    }

    #[inline]
    pub unsafe fn SizeOfObjects(this: *const Self) -> usize { Self::Size(this) }

    /// Return the allocatable capacity of a semispace.
    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> usize {
        let actual_capacity = SemiSpace::current_capacity(&raw const (*this).to_space_).max((*this).target_capacity_);
        (actual_capacity / NormalPage::kPageSize as usize)
            .wrapping_mul(MemoryChunkLayout::AllocatableMemoryInDataPage())
    }

    /// Return the capacity of pages currently used for allocations. This is
    /// a capped overapproximation of the size of objects.
    #[inline]
    pub unsafe fn CurrentCapacitySafe(this: *const Self) -> usize {
        (SemiSpace::current_capacity_safe(&raw const (*this).to_space_) / NormalPage::kPageSize as usize)
            .wrapping_mul(MemoryChunkLayout::AllocatableMemoryInDataPage())
    }

    /// Return the current size of a semispace, allocatable and non-allocatable
    /// memory.
    #[inline]
    pub unsafe fn TotalCapacity(this: *const Self) -> usize { (*this).target_capacity_ }

    /// Committed memory for NewSpace is the committed memory of both semi-spaces
    /// combined.
    #[inline]
    pub unsafe fn CommittedMemory(this: *const Self) -> usize {
        BaseSpace::CommittedMemory(&raw const (*this).from_space_.base.base)
            .wrapping_add(BaseSpace::CommittedMemory(&raw const (*this).to_space_.base.base))
    }

    #[inline]
    pub unsafe fn ReachedTargetCapacity(this: *const Self) -> bool {
        (*this).to_space_.current_capacity_ >= (*this).target_capacity_
    }

    /// Return the maximum capacity of a semispace.
    #[inline]
    pub unsafe fn MaximumCapacity(this: *const Self) -> usize { (*this).maximum_capacity_ }

    /// Returns the minimum capacity of a semispace.
    #[inline]
    pub unsafe fn MinimumCapacity(this: *const Self) -> usize { (*this).minimum_capacity_ }

    /// Return the address of the first allocatable address in the active
    /// semispace. This may be the address where the first object resides.
    #[inline]
    pub unsafe fn first_allocatable_address(this: *const Self) -> usize {
        SemiSpace::space_start(&raw const (*this).to_space_)
    }

    /// Get the age mark of the inactive semispace.
    #[inline]
    pub unsafe fn age_mark(this: *const Self) -> usize { (*this).age_mark_ }

    #[inline]
    pub unsafe fn first_page(this: *mut Self) -> *mut NormalPage { SemiSpace::first_page(&raw mut (*this).to_space_) }

    #[inline]
    pub unsafe fn last_page(this: *mut Self) -> *mut NormalPage { SemiSpace::last_page(&raw mut (*this).to_space_) }

    #[inline]
    pub unsafe fn first_page_const(this: *const Self) -> *const NormalPage {
        SemiSpace::first_page_const(&raw const (*this).to_space_)
    }

    #[inline]
    pub unsafe fn last_page_const(this: *const Self) -> *const NormalPage {
        SemiSpace::last_page_const(&raw const (*this).to_space_)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PageIteratorImpl<NormalPage, *mut NormalPage> {
        SemiSpace::begin(&raw mut (*this).to_space_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> PageIteratorImpl<NormalPage, *mut NormalPage> {
        SemiSpace::end(&raw mut (*this).to_space_)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> PageIteratorImpl<NormalPage, *const NormalPage> {
        SemiSpace::begin_const(&raw const (*this).to_space_)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> PageIteratorImpl<NormalPage, *const NormalPage> {
        SemiSpace::end_const(&raw const (*this).to_space_)
    }

    #[inline]
    pub unsafe fn from_space(this: *mut Self) -> *mut SemiSpace { &raw mut (*this).from_space_ }

    #[inline]
    pub unsafe fn from_space_const(this: *const Self) -> *const SemiSpace { &raw const (*this).from_space_ }

    #[inline]
    pub unsafe fn to_space(this: *mut Self) -> *mut SemiSpace { &raw mut (*this).to_space_ }

    #[inline]
    pub unsafe fn to_space_const(this: *const Self) -> *const SemiSpace { &raw const (*this).to_space_ }

    #[inline]
    pub unsafe fn QuarantinedSize(this: *const Self) -> usize { (*this).quarantined_size_ }

    #[inline]
    pub unsafe fn QuarantinedPageCount(this: *const Self) -> usize { (*this).to_space_.quarantined_pages_count_ }

    #[inline]
    pub unsafe fn SetQuarantinedSize(this: *mut Self, quarantined_size: usize) {
        (*this).quarantined_size_ = quarantined_size;
    }

    #[inline]
    pub unsafe fn IsFromSpaceCommitted(this: *const Self) -> bool {
        SemiSpace::IsCommitted(&raw const (*this).from_space_)
    }

    #[inline]
    pub unsafe fn ResetAllocationTopToCurrentPageStart(this: *mut Self) {
        (*this).allocation_top_ = if !SemiSpace::current_page(&raw const (*this).to_space_).is_null() {
            SemiSpace::page_low(&raw const (*this).to_space_)
        } else {
            kNullAddress
        };
    }

    #[inline]
    pub unsafe fn SetAllocationTop(this: *mut Self, top: usize) { (*this).allocation_top_ = top; }

    #[inline]
    pub unsafe fn allocation_top(this: *const Self) -> usize { (*this).allocation_top_ }
}

// -----------------------------------------------------------------------------
// PagedNewSpace

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceForNewSpace_vtable {
    pub CommittedMemory: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub Size: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub destroy: unsafe fn(*mut PagedSpaceForNewSpace),
    pub delete: unsafe fn(*mut PagedSpaceForNewSpace),
    pub SizeOfObjects: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub Available: unsafe fn(*const PagedSpaceForNewSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut PagedSpaceForNewSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut PagedSpaceForNewSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut PagedSpaceForNewSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const PagedSpaceForNewSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const PagedSpaceForNewSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut PagedSpaceForNewSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut PagedSpaceForNewSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut PagedSpaceForNewSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut PagedSpaceForNewSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut PagedSpaceForNewSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut PagedSpaceForNewSpace, *mut NormalPage),
    pub AddPage: unsafe fn(*mut PagedSpaceForNewSpace, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut PagedSpaceForNewSpace, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut PagedSpaceForNewSpace),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut PagedSpaceForNewSpace, usize),
    pub snapshotable: unsafe fn(*const PagedSpaceForNewSpace) -> bool,
    pub NotifyNewPage: unsafe fn(*mut PagedSpaceForNewSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceForNewSpace {
    pub base: PagedSpaceBase,
    pub min_capacity_: usize,
    pub max_capacity_: usize,
    pub target_capacity_: usize,
    pub current_capacity_: usize,
    pub last_lab_page_: *mut NormalPage,
}

pub static PagedSpaceForNewSpace_VTABLE: rt::Const<(rt::VTable<PagedSpaceForNewSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PagedSpaceForNewSpace_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| unsafe {
                PagedSpaceBase::CommittedPhysicalMemory(p0 as *const PagedSpaceBase)
            },
            Size: |p0| unsafe { PagedSpaceBase::Size(p0 as *const PagedSpaceBase) },
            destroy: PagedSpaceForNewSpace::dtor,
            delete: |p0| unsafe {
                PagedSpaceForNewSpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
            Available: PagedSpaceForNewSpace::Available,
            GetObjectIterator: |p0, p1| unsafe { PagedSpaceBase::GetObjectIterator(p0 as *mut PagedSpaceBase, p1) },
            first_page: |p0| unsafe { PagedSpaceBase::first_page(p0 as *mut PagedSpaceBase) },
            last_page: |p0| unsafe { PagedSpaceBase::last_page(p0 as *mut PagedSpaceBase) },
            first_page_2: |p0| unsafe { PagedSpaceBase::first_page_const(p0 as *const PagedSpaceBase) },
            last_page_2: |p0| unsafe { PagedSpaceBase::last_page_const(p0 as *const PagedSpaceBase) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: PagedSpaceForNewSpace::InitializePage,
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            CreateAllocatorPolicy: PagedSpaceForNewSpace::CreateAllocatorPolicy,
            RemovePageFromSpace: PagedSpaceForNewSpace::RemovePageFromSpace,
            AddPage: PagedSpaceForNewSpace::AddPage,
            RemovePage: PagedSpaceForNewSpace::RemovePage,
            RefillFreeList: |p0| unsafe { PagedSpaceBase::RefillFreeList(p0 as *mut PagedSpaceBase) },
            AdjustDifferenceInAllocatedBytes: |p0, p1| unsafe {
                PagedSpaceBase::AdjustDifferenceInAllocatedBytes(p0 as *mut PagedSpaceBase, p1)
            },
            snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
            NotifyNewPage: |p0, p1| unsafe { PagedSpaceBase::NotifyNewPage(p0 as *mut PagedSpaceBase, p1) },
        },
    },));

impl PagedSpaceForNewSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PagedSpaceBase::dtor(this as *mut PagedSpaceBase); }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) { PagedSpaceBase::TearDown(this as *mut PagedSpaceBase); }

    /// Return the minimum capacity of the space.
    #[inline]
    pub unsafe fn MinimumCapacity(this: *const Self) -> usize { (*this).min_capacity_ }

    /// Return the maximum capacity of the space.
    #[inline]
    pub unsafe fn MaximumCapacity(this: *const Self) -> usize { (*this).max_capacity_ }

    #[inline]
    pub unsafe fn TotalCapacity(this: *const Self) -> usize { (*this).target_capacity_ }

    /// Return the address of the first allocatable address in the active
    /// semispace. This may be the address where the first object resides.
    #[inline]
    pub unsafe fn first_allocatable_address(this: *const Self) -> usize {
        BasePage::area_start(PagedSpaceBase::first_page_const(this as *const PagedSpaceBase) as *const BasePage)
    }

    /// Reset the allocation pointer.
    #[inline]
    pub unsafe fn GarbageCollectionEpilogue(this: *mut Self) {
        (*this).base.size_at_last_gc_ = PagedSpaceBase::Size(this as *const PagedSpaceBase);
        (*this).last_lab_page_ = std::ptr::null_mut::<NormalPage>();
    }

    #[inline]
    pub unsafe fn MakeIterable(this: *mut Self) {
        FreeList::RepairLists(Space::free_list(this as *mut Space), BaseSpace::heap(this as *const BaseSpace));
    }

    #[inline]
    pub unsafe fn UsableCapacity(this: *const Self) -> usize {
        (*this).current_capacity_.wrapping_sub(FreeList::wasted_bytes((*(this as *const Space)).free_list_.op_arrow()))
    }

    #[inline]
    pub unsafe fn CreateAllocatorPolicy(this: *mut Self, allocator: *mut MainAllocator) -> *mut AllocatorPolicy {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// TODO(v8:12612): PagedNewSpace is a bridge between the NewSpace interface and
/// the PagedSpaceForNewSpace implementation. Once we settle on a single new
/// space implementation, we can merge these 3 classes into 1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedNewSpace_vtable {
    pub CommittedMemory: unsafe fn(*const PagedNewSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const PagedNewSpace) -> usize,
    pub Size: unsafe fn(*const PagedNewSpace) -> usize,
    pub destroy: unsafe fn(*mut PagedNewSpace),
    pub delete: unsafe fn(*mut PagedNewSpace),
    pub SizeOfObjects: unsafe fn(*const PagedNewSpace) -> usize,
    pub Available: unsafe fn(*const PagedNewSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut PagedNewSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut PagedNewSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut PagedNewSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const PagedNewSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const PagedNewSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut PagedNewSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut PagedNewSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut PagedNewSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut PagedNewSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut PagedNewSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub Contains: unsafe fn(*const PagedNewSpace, usize) -> bool,
    pub ContainsSlow: unsafe fn(*const PagedNewSpace, usize) -> bool,
    pub Capacity: unsafe fn(*const PagedNewSpace) -> usize,
    pub TotalCapacity: unsafe fn(*const PagedNewSpace) -> usize,
    pub MinimumCapacity: unsafe fn(*const PagedNewSpace) -> usize,
    pub MaximumCapacity: unsafe fn(*const PagedNewSpace) -> usize,
    pub AllocatedSinceLastGC: unsafe fn(*const PagedNewSpace) -> usize,
    pub Grow: unsafe fn(*mut PagedNewSpace, usize),
    pub MakeIterable: unsafe fn(*mut PagedNewSpace),
    pub begin: unsafe fn(*mut PagedNewSpace) -> PageIteratorImpl<NormalPage, *mut NormalPage>,
    pub end: unsafe fn(*mut PagedNewSpace) -> PageIteratorImpl<NormalPage, *mut NormalPage>,
    pub begin_2: unsafe fn(*const PagedNewSpace) -> PageIteratorImpl<NormalPage, *const NormalPage>,
    pub end_2: unsafe fn(*const PagedNewSpace) -> PageIteratorImpl<NormalPage, *const NormalPage>,
    pub first_allocatable_address: unsafe fn(*const PagedNewSpace) -> usize,
    pub GarbageCollectionPrologue: unsafe fn(*mut PagedNewSpace),
    pub GarbageCollectionEpilogue: unsafe fn(*mut PagedNewSpace),
    pub IsPromotionCandidate: unsafe fn(*const PagedNewSpace, *const MutablePage) -> bool,
    pub GrowToMaximumCapacityForTesting: unsafe fn(*mut PagedNewSpace),
    pub RemovePage: unsafe fn(*mut PagedNewSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedNewSpace {
    pub base: NewSpace,
    pub paged_space_: PagedSpaceForNewSpace,
}

pub static PagedNewSpace_VTABLE: rt::Const<(rt::VTable<PagedNewSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PagedNewSpace_vtable {
        CommittedMemory: PagedNewSpace::CommittedMemory,
        CommittedPhysicalMemory: PagedNewSpace::CommittedPhysicalMemory,
        Size: PagedNewSpace::Size,
        destroy: PagedNewSpace::dtor,
        delete: |p0| unsafe {
            PagedNewSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: PagedNewSpace::SizeOfObjects,
        Available: PagedNewSpace::Available,
        GetObjectIterator: PagedNewSpace::GetObjectIterator,
        first_page: PagedNewSpace::first_page,
        last_page: PagedNewSpace::last_page,
        first_page_2: PagedNewSpace::first_page_const,
        last_page_2: PagedNewSpace::last_page_const,
        memory_chunk_list: PagedNewSpace::memory_chunk_list,
        InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        CreateAllocatorPolicy: PagedNewSpace::CreateAllocatorPolicy,
        Contains: |p0, p1| unsafe { PagedNewSpace::Contains(p0, rt::same_bytes(p1)) },
        ContainsSlow: PagedNewSpace::ContainsSlow,
        Capacity: PagedNewSpace::Capacity,
        TotalCapacity: PagedNewSpace::TotalCapacity,
        MinimumCapacity: PagedNewSpace::MinimumCapacity,
        MaximumCapacity: PagedNewSpace::MaximumCapacity,
        AllocatedSinceLastGC: PagedNewSpace::AllocatedSinceLastGC,
        Grow: PagedNewSpace::Grow,
        MakeIterable: PagedNewSpace::MakeIterable,
        begin: PagedNewSpace::begin,
        end: PagedNewSpace::end,
        begin_2: PagedNewSpace::begin_const,
        end_2: PagedNewSpace::end_const,
        first_allocatable_address: PagedNewSpace::first_allocatable_address,
        GarbageCollectionPrologue: |p0| unsafe { NewSpace::GarbageCollectionPrologue(p0 as *mut NewSpace) },
        GarbageCollectionEpilogue: PagedNewSpace::GarbageCollectionEpilogue,
        IsPromotionCandidate: PagedNewSpace::IsPromotionCandidate,
        GrowToMaximumCapacityForTesting: PagedNewSpace::GrowToMaximumCapacityForTesting,
        RemovePage: PagedNewSpace::RemovePage,
    },
},));

impl PagedNewSpace {
    #[inline]
    pub unsafe fn From(space: *mut NewSpace) -> *mut Self { space as *mut Self }

    #[inline]
    pub unsafe fn ContainsSlow(this: *const Self, a: usize) -> bool {
        PagedSpaceBase::ContainsSlow(&raw const (*this).paged_space_.base, a)
    }

    /// Grow the capacity of the space.
    #[inline]
    pub unsafe fn Grow(this: *mut Self, new_capacity: usize) {
        PagedSpaceForNewSpace::Grow(&raw mut (*this).paged_space_, new_capacity);
    }

    /// Shrink the capacity of the space.
    #[inline]
    pub unsafe fn StartShrinking(this: *mut Self, new_target_capacity: usize) -> bool {
        PagedSpaceForNewSpace::StartShrinking(&raw mut (*this).paged_space_, new_target_capacity)
    }

    #[inline]
    pub unsafe fn FinishShrinking(this: *mut Self) {
        PagedSpaceForNewSpace::FinishShrinking(&raw mut (*this).paged_space_);
    }

    /// Return the allocated bytes in the active space.
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { PagedSpaceBase::Size(&raw const (*this).paged_space_.base) }

    #[inline]
    pub unsafe fn SizeOfObjects(this: *const Self) -> usize {
        Space::SizeOfObjects(&raw const (*this).paged_space_.base.base.base)
    }

    /// Return the allocatable capacity of the space.
    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> usize {
        PagedSpaceBase::Capacity(&raw const (*this).paged_space_.base)
    }

    /// Return the current size of the space, allocatable and non-allocatable
    /// memory.
    #[inline]
    pub unsafe fn TotalCapacity(this: *const Self) -> usize {
        PagedSpaceForNewSpace::TotalCapacity(&raw const (*this).paged_space_)
    }

    /// Committed memory for PagedNewSpace.
    #[inline]
    pub unsafe fn CommittedMemory(this: *const Self) -> usize {
        BaseSpace::CommittedMemory(&raw const (*this).paged_space_.base.base.base.base)
    }

    /// Approximate amount of physical memory committed for this space.
    #[inline]
    pub unsafe fn CommittedPhysicalMemory(this: *const Self) -> usize {
        PagedSpaceBase::CommittedPhysicalMemory(&raw const (*this).paged_space_.base)
    }

    /// Return the available bytes without growing.
    #[inline]
    pub unsafe fn Available(this: *const Self) -> usize {
        PagedSpaceForNewSpace::Available(&raw const (*this).paged_space_)
    }

    #[inline]
    pub unsafe fn AllocatedSinceLastGC(this: *const Self) -> usize {
        PagedSpaceForNewSpace::AllocatedSinceLastGC(&raw const (*this).paged_space_)
    }

    /// Return the maximum capacity of the space.
    #[inline]
    pub unsafe fn MinimumCapacity(this: *const Self) -> usize {
        PagedSpaceForNewSpace::MinimumCapacity(&raw const (*this).paged_space_)
    }

    /// Return the maximum capacity of the space.
    #[inline]
    pub unsafe fn MaximumCapacity(this: *const Self) -> usize {
        PagedSpaceForNewSpace::MaximumCapacity(&raw const (*this).paged_space_)
    }

    /// Return the address of the first allocatable address in the active
    /// semispace. This may be the address where the first object resides.
    #[inline]
    pub unsafe fn first_allocatable_address(this: *const Self) -> usize {
        PagedSpaceForNewSpace::first_allocatable_address(&raw const (*this).paged_space_)
    }

    #[inline]
    pub unsafe fn first_page(this: *mut Self) -> *mut NormalPage {
        PagedSpaceBase::first_page(&raw mut (*this).paged_space_.base)
    }

    #[inline]
    pub unsafe fn last_page(this: *mut Self) -> *mut NormalPage {
        PagedSpaceBase::last_page(&raw mut (*this).paged_space_.base)
    }

    #[inline]
    pub unsafe fn first_page_const(this: *const Self) -> *const NormalPage {
        PagedSpaceBase::first_page_const(&raw const (*this).paged_space_.base)
    }

    #[inline]
    pub unsafe fn last_page_const(this: *const Self) -> *const NormalPage {
        PagedSpaceBase::last_page_const(&raw const (*this).paged_space_.base)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PageIteratorImpl<NormalPage, *mut NormalPage> {
        PagedSpaceBase::begin(&raw mut (*this).paged_space_.base)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> PageIteratorImpl<NormalPage, *mut NormalPage> {
        PagedSpaceBase::end(&raw mut (*this).paged_space_.base)
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> PageIteratorImpl<NormalPage, *const NormalPage> {
        PagedSpaceBase::begin_const(&raw const (*this).paged_space_.base)
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> PageIteratorImpl<NormalPage, *const NormalPage> {
        PagedSpaceBase::end_const(&raw const (*this).paged_space_.base)
    }

    #[inline]
    pub unsafe fn GetObjectIterator(this: *mut Self, heap: *mut Heap) -> unique_ptr_ObjectIterator {
        PagedSpaceBase::GetObjectIterator(&raw mut (*this).paged_space_.base, heap)
    }

    #[inline]
    pub unsafe fn GarbageCollectionEpilogue(this: *mut Self) {
        PagedSpaceForNewSpace::GarbageCollectionEpilogue(&raw mut (*this).paged_space_);
    }

    #[inline]
    pub unsafe fn IsPromotionCandidate(this: *const Self, page: *const MutablePage) -> bool {
        PagedSpaceForNewSpace::IsPromotionCandidate(&raw const (*this).paged_space_, page)
    }

    #[inline]
    pub unsafe fn GrowToMaximumCapacityForTesting(this: *mut Self) {
        PagedSpaceForNewSpace::GrowToMaximumCapacityForTesting(&raw mut (*this).paged_space_);
    }

    #[inline]
    pub unsafe fn paged_space(this: *mut Self) -> *mut PagedSpaceForNewSpace { &raw mut (*this).paged_space_ }

    #[inline]
    pub unsafe fn paged_space_const(this: *const Self) -> *const PagedSpaceForNewSpace {
        &raw const (*this).paged_space_
    }

    #[inline]
    pub unsafe fn MakeIterable(this: *mut Self) { PagedSpaceForNewSpace::MakeIterable(&raw mut (*this).paged_space_); }

    /// All operations on `memory_chunk_list_` should go through `paged_space_`.
    #[inline]
    pub unsafe fn memory_chunk_list(this: *mut Self) -> *mut List<MutablePage> {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ShouldReleaseEmptyPage(this: *mut Self) -> bool {
        PagedSpaceForNewSpace::ShouldReleaseEmptyPage(&raw const (*this).paged_space_)
    }

    #[inline]
    pub unsafe fn RemovePage(this: *mut Self, page: *mut NormalPage) {
        PagedSpaceForNewSpace::RemovePage(&raw mut (*this).paged_space_, page);
    }
}
