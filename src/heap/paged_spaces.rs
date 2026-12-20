// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/paged-spaces-inl.h, src/heap/paged-spaces.cc, src/heap/paged-spaces.h

use crate::include::v8_internal::{KB, kNullAddress};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::unique_ptr::{unique_ptr_FreeList, unique_ptr_ObjectIterator};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_CompactionSpace_0, optional_MutexGuard};
use crate::lib::__vector::vector::__Cr_vector_NormalPage_ptr_f8e8a;
use crate::lib::variant::variant_PageIterator_LargePageIterator;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_CheckOnFailure_isize;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::OS;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::code_memory_access::{WritableFreeSpace, WritableJitPage};
use crate::src::common::globals::{
    AllocationSpace, CODE_SPACE, CompactionSpaceKind, EXECUTABLE, Executability, NEW_SPACE, NOT_EXECUTABLE, OLD_SPACE,
    PtrComprCageBase, SHARED_SPACE, SHARED_TRUSTED_SPACE, TRUSTED_SPACE, compaction_space_kind,
};
use crate::src::copies::lib::__iterator::distance::distance_ConstPageIterator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::allocation_result::{AllocationOrigin, allocation_origin};
use crate::src::heap::allocation_stats::AllocationStats;
use crate::src::heap::base::active_system_pages::ActiveSystemPages;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::free_list::{FreeList, FreeListCategory, FreeMode, kDoNotLinkCategory, kLinkCategory};
use crate::src::heap::heap::{Heap, complete_sweeping_reason, heap_old_generation_expansion_notification_origin};
use crate::src::heap::list::{List, ListNode};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::main_allocator::{AllocatorPolicy, MainAllocator, PagedSpaceAllocatorPolicy};
use crate::src::heap::memory_allocator::{
    MemoryAllocator, MemoryAllocator_AllocationMode, MemoryAllocator_FreeMode, memory_allocator_allocation_mode,
    memory_allocator_free_mode,
};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::memory_chunk_layout::MemoryChunkLayout;
use crate::src::heap::minor_mark_sweep::YoungGenerationRememberedSetsMarkingWorklist_CollectItems_Lambda;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::scavenger::ScavengerCollector_CollectGarbage_Lambda_1732;
use crate::src::heap::spaces::{ConstPageRange, ObjectIterator, PageIteratorImpl, Space, SpaceWithLinearArea};
use crate::src::heap::sweeper::Sweeper;
use crate::src::objects::casting::SbxCast_NormalPage_MutablePage;
use crate::src::objects::heap_object::{HeapObject, IsFreeSpaceOrFiller};
use crate::src::objects::object_predicates::IsHeapObject;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object};
use crate::src::utils::allocation::Malloced;

impl HeapObjectRange_iterator {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            cage_base_: PtrComprCageBase::new(kNullAddress),
            cur_addr_: kNullAddress,
            cur_size_: 0,
            cur_end_: kNullAddress,
        }
    }

    #[inline]
    pub unsafe fn new_NormalPage_ptr(page: *const NormalPage) -> Self {
        let mut this = Self {
            cage_base_: PtrComprCageBase::new_Isolate_ptr(Isolate::FromHeap(BasePage::heap(page as *const BasePage))),
            cur_addr_: BasePage::area_start(page as *const BasePage),
            cur_size_: 0,
            cur_end_: BasePage::area_end(page as *const BasePage),
        };
        Self::AdvanceToNextObject(&raw mut this);
        this
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).cur_addr_ = (*this).cur_addr_.wrapping_add((*this).cur_size_ as usize);
        Self::AdvanceToNextObject(this);
        this
    }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let retval = *this;
        Self::op_inc(this);
        retval
    }

    #[inline]
    pub unsafe fn AdvanceToNextObject(this: *mut Self) {
        while (*this).cur_addr_ != (*this).cur_end_ {
            let obj = HeapObject::FromAddress((*this).cur_addr_);
            (*this).cur_size_ =
                *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut HeapObject::SafeSize(obj.op_arrow()));
            if IsFreeSpaceOrFiller(obj) {
                (*this).cur_addr_ = (*this).cur_addr_.wrapping_add((*this).cur_size_ as usize);
            } else {
                return;
            }
        }
        (*this).cur_addr_ = kNullAddress;
    }
}

impl HeapObjectRange {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> HeapObjectRange_iterator {
        HeapObjectRange_iterator::new_NormalPage_ptr((*this).page_)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> HeapObjectRange_iterator { HeapObjectRange_iterator::new() }
}

impl PagedSpaceObjectIterator {
    /// Advance to the next object, skipping free spaces and other fillers and
    /// skipping the special garbage section of which there is one per space.
    /// Returns nullptr when the iteration has ended.
    #[inline]
    pub unsafe fn Next(this: *mut Self) -> Tagged_HeapObject {
        loop {
            if HeapObjectRange_iterator::op_ne(&raw const (*this).cur_, (*this).end_) {
                return HeapObjectRange_iterator::op_deref(&mut HeapObjectRange_iterator::op_post_inc(
                    &raw mut (*this).cur_,
                    0,
                ));
            }
            if !Self::AdvanceToNextPage(this) {
                break;
            }
        }
        Tagged_HeapObject::new()
    }
}

impl PagedSpaceBase {
    #[inline]
    pub unsafe fn Contains(this: *const Self, o: Tagged_Object) -> bool {
        if !IsHeapObject(o) {
            return false;
        }
        BasePage::owner(BasePage::FromAddress_Isolate_ptr(
            Isolate::FromHeap(BaseSpace::heap(this as *const BaseSpace)),
            o.base.ptr(),
        )) as *const BaseSpace
            == this as *const BaseSpace
    }

    #[inline(always)]
    pub unsafe fn FreeInternal_0(this: *mut Self, start: usize, size_in_bytes: usize) -> usize {
        if size_in_bytes == 0 {
            return 0;
        }
        let wasted: usize = if (*this).executable_ != 0 {
            rt::local!(jit_page, WritableJitPage);
            WritableJitPage::ctor(jit_page, start, size_in_bytes);
            let _jit_page = rt::guard(jit_page);
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableJitPage::FreeRange(&raw mut free_space, jit_page, start, size_in_bytes);
            Heap::CreateFillerObjectAtBackground(BaseSpace::heap(this as *const BaseSpace), &raw const free_space);
            FreeList::Free(
                (*this).base.base.free_list_.op_arrow(),
                Isolate::FromHeap(BaseSpace::heap(this as *const BaseSpace)),
                &raw const free_space,
                kLinkCategory,
            )
        } else {
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableFreeSpace::ForNonExecutableMemory(&raw mut free_space, start, size_in_bytes);
            Heap::CreateFillerObjectAtBackground(BaseSpace::heap(this as *const BaseSpace), &raw const free_space);
            FreeList::Free(
                (*this).base.base.free_list_.op_arrow(),
                Isolate::FromHeap(BaseSpace::heap(this as *const BaseSpace)),
                &raw const free_space,
                kLinkCategory,
            )
        };
        let page = NormalPage::FromAddress(start);
        AllocationStats::DecreaseAllocatedBytes(
            &raw mut (*this).accounting_stats_,
            size_in_bytes,
            page as *const BasePage,
        );
        FreeList::increase_wasted_bytes(Space::free_list(this as *mut Space), wasted);
        size_in_bytes.wrapping_sub(wasted)
    }

    #[inline(always)]
    pub unsafe fn FreeInternal_1(this: *mut Self, start: usize, size_in_bytes: usize) -> usize {
        if size_in_bytes == 0 {
            return 0;
        }
        let wasted: usize = if (*this).executable_ != 0 {
            rt::local!(jit_page, WritableJitPage);
            WritableJitPage::ctor(jit_page, start, size_in_bytes);
            let _jit_page = rt::guard(jit_page);
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableJitPage::FreeRange(&raw mut free_space, jit_page, start, size_in_bytes);
            Heap::CreateFillerObjectAtBackground(BaseSpace::heap(this as *const BaseSpace), &raw const free_space);
            FreeList::Free(
                (*this).base.base.free_list_.op_arrow(),
                Isolate::FromHeap(BaseSpace::heap(this as *const BaseSpace)),
                &raw const free_space,
                kDoNotLinkCategory,
            )
        } else {
            let mut free_space = rt::room!(WritableFreeSpace);
            WritableFreeSpace::ForNonExecutableMemory(&raw mut free_space, start, size_in_bytes);
            Heap::CreateFillerObjectAtBackground(BaseSpace::heap(this as *const BaseSpace), &raw const free_space);
            FreeList::Free(
                (*this).base.base.free_list_.op_arrow(),
                Isolate::FromHeap(BaseSpace::heap(this as *const BaseSpace)),
                &raw const free_space,
                kDoNotLinkCategory,
            )
        };
        size_in_bytes.wrapping_sub(wasted)
    }

    /// Free a block of memory. During sweeping, we don't update the accounting
    /// stats and don't link the free list category.
    #[inline(always)]
    pub unsafe fn Free(this: *mut Self, start: usize, size_in_bytes: usize) -> usize {
        // during_sweep=
        Self::FreeInternal_0(this, start, size_in_bytes)
    }

    #[inline(always)]
    pub unsafe fn FreeDuringSweep(this: *mut Self, start: usize, size_in_bytes: usize) -> usize {
        // during_sweep=
        Self::FreeInternal_1(this, start, size_in_bytes)
    }
}

impl PagedSpaceObjectIterator {
    // ----------------------------------------------------------------------------
    // PagedSpaceObjectIterator

    /// Creates a new object iterator in a given space.
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, space: *const PagedSpaceBase) {
        *(this as *mut ObjectIterator) = ObjectIterator::new();
        (*this).base.vptr = &raw const PagedSpaceObjectIterator_VTABLE.0.0.slots as *const rt::Table;
        (*this).cur_ = HeapObjectRange_iterator::new();
        (*this).end_ = HeapObjectRange_iterator::new();
        (*this).space_ = space;
        (*this).page_range_ =
            ConstPageRange::new(PagedSpaceBase::first_page_const(space), std::ptr::null::<NormalPage>());
        (*this).current_page_ = ConstPageRange::begin(&raw mut (*this).page_range_);
        Heap::MakeHeapIterable(heap, complete_sweeping_reason::kHeapObjectIterator);
    }

    /// Slow path of next(), goes into the next page.  Returns false if the
    /// iteration has ended.
    /// We have hit the end of the page and should advance to the next block of
    /// objects.  This happens at the end of the page.
    pub unsafe fn AdvanceToNextPage(this: *mut Self) -> bool {
        if (*this).current_page_.op_eq(ConstPageRange::end(&raw mut (*this).page_range_)) {
            return false;
        }
        let cur_page = PageIteratorImpl::<NormalPage, *const NormalPage>::op_deref(&mut PageIteratorImpl::<
            NormalPage,
            *const NormalPage,
        >::internal_op_post_inc_i32_32e5e(
            &raw mut (*this).current_page_,
            0,
        ));
        let mut heap_objects = HeapObjectRange::new(cur_page);
        (*this).cur_ = HeapObjectRange::begin(&raw mut heap_objects);
        (*this).end_ = HeapObjectRange::end(&raw mut heap_objects);
        true
    }
}

impl PagedSpaceBase {
    // ----------------------------------------------------------------------------
    // PagedSpaceBase implementation

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        space: AllocationSpace,
        executable: Executability,
        mut free_list: unique_ptr_FreeList,
        compaction_space_kind: CompactionSpaceKind,
    ) {
        let _free_list = rt::guard(&raw mut free_list);
        SpaceWithLinearArea::ctor(
            this as *mut SpaceWithLinearArea,
            heap,
            space,
            unique_ptr_FreeList::new(&raw mut free_list),
        );
        *(this as *mut *const rt::Table) = &raw const PagedSpaceBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).executable_ = executable;
        (*this).compaction_space_kind_ = compaction_space_kind;
        AllocationStats::ctor(&raw mut (*this).accounting_stats_);
        Mutex::ctor(&raw mut (*this).space_mutex_);
        (*this).committed_physical_memory_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).size_at_last_gc_ = 0;
        (*this).area_size_ = MemoryChunkLayout::AllocatableMemoryInMemoryChunk(space);
        AllocationStats::Clear(&raw mut (*this).accounting_stats_);
    }

    pub unsafe fn InitializePage(this: *mut Self, mutable_page_metadata: *mut MutablePage) -> *mut NormalPage {
        let chunk = BasePage::Chunk(mutable_page_metadata as *mut BasePage);
        let page = SbxCast_NormalPage_MutablePage(mutable_page_metadata, SourceLocation::CurrentIfDebug());
        // Make sure that categories are initialized before freeing the area.
        MutablePage::ResetAllocationStatistics(page as *mut MutablePage);
        NormalPage::AllocateFreeListCategories(page);
        NormalPage::InitializeFreeListCategories(page);
        ListNode::<MutablePage>::Initialize(MutablePage::list_node(page as *mut MutablePage));
        MemoryChunk::InitializationMemoryFence(chunk);
        page
    }

    /// Cleans up the space, frees all pages in this space except those belonging
    /// to the initial chunk, uncommits addresses in the initial chunk.
    pub unsafe fn TearDown(this: *mut Self) {
        let is_marking =
            IsolateData::is_marking(Isolate::isolate_data(Heap::isolate((*(this as *mut BaseSpace)).heap_)));
        while !List::<MutablePage>::Empty(&raw const (*this).base.base.memory_chunk_list_) {
            let chunk = List::<MutablePage>::front(&raw mut (*this).base.base.memory_chunk_list_);
            List::<MutablePage>::Remove_MutablePage_ptr(&raw mut (*this).base.base.memory_chunk_list_, chunk);
            let mode: MemoryAllocator_FreeMode =
                if (*(this as *mut BaseSpace)).id_ == NEW_SPACE || (*(this as *mut BaseSpace)).id_ == OLD_SPACE {
                    memory_allocator_free_mode::kPool
                } else {
                    memory_allocator_free_mode::kImmediately
                };
            if mode == memory_allocator_free_mode::kPool && is_marking {
                MutablePage::ClearLiveness_1(chunk);
            }
            MemoryAllocator::Free(Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)), mode, chunk);
        }
        AllocationStats::Clear(&raw mut (*this).accounting_stats_);
    }

    /// Merges {other} into the current space. Note that this modifies {other},
    /// e.g., removes its bump pointer area and resets statistics.
    pub unsafe fn MergeCompactionSpace(this: *mut Self, other: *mut CompactionSpace) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(Self::mutex(this)));
        // Move over pages.
        let mut it = Self::begin(other as *mut Self);
        while it.internal_op_ne_T_const_55b61(Self::end(other as *mut Self)) {
            let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&mut PageIteratorImpl::<
                NormalPage,
                *mut NormalPage,
            >::internal_op_post_inc_i32_97e02(
                &raw mut it, 0
            ));
            // Relinking requires the category to be unlinked.
            Self::RemovePage(other as *mut Self, p);
            ((**(this as *const *const PagedSpaceBase_vtable)).AddPage)(this, p);
            // TODO(leszeks): Here we should allocation step, but:
            //   1. Allocation groups are currently not handled properly by the sampling
            //      allocation profiler, and
            //   2. Observers might try to take the space lock, which isn't reentrant.
            // We'll have to come up with a better solution for allocation stepping
            // before shipping, which will likely be using LocalHeap.
        }
        let is_from_client_heap =
            CompactionSpace::destination_heap(other) == compaction_space_destination_heap::kSharedSpaceHeap;
        let range_1 = CompactionSpace::GetNewPages(other);
        for p in rt::values(
            __Cr_vector_NormalPage_ptr_f8e8a::begin_const(range_1).__i_,
            __Cr_vector_NormalPage_ptr_f8e8a::end_const(range_1).__i_,
        ) {
            Heap::NotifyOldGenerationExpansion(
                BaseSpace::heap(this as *const BaseSpace),
                Heap::main_thread_local_heap(BaseSpace::heap(this as *const BaseSpace)),
                BaseSpace::identity(this as *const BaseSpace),
                p as *mut MutablePage,
                if is_from_client_heap {
                    heap_old_generation_expansion_notification_origin::kFromClientHeap
                } else {
                    heap_old_generation_expansion_notification_origin::kFromSameHeap
                },
            );
        }
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn CommittedPhysicalMemory(this: *const Self) -> usize {
        if !OS::HasLazyCommits() {
            return BaseSpace::CommittedMemory(this as *const BaseSpace);
        }
        Self::committed_physical_memory(this)
    }

    pub unsafe fn IncrementCommittedPhysicalMemory(this: *mut Self, increment_value: usize) {
        if !OS::HasLazyCommits() || increment_value == 0 {
            return;
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).committed_physical_memory_.base,
            increment_value,
            memory_order_relaxed,
        );
    }

    pub unsafe fn DecrementCommittedPhysicalMemory(this: *mut Self, decrement_value: usize) {
        if !OS::HasLazyCommits() || decrement_value == 0 {
            return;
        }
        __Cr___atomic_base_b8bb1::<usize>::fetch_sub_usize(
            &raw mut (*this).committed_physical_memory_.base,
            decrement_value,
            memory_order_relaxed,
        );
    }

    pub unsafe fn ContainsSlow(this: *const Self, addr: usize) -> bool {
        let chunk = MemoryChunk::FromAddress(addr);
        let mut begin_1 = Self::begin_const(this);
        let end_1 = Self::end_const(this);
        while begin_1.internal_op_ne_T_const_fff1b(end_1) {
            let page = PageIteratorImpl::<NormalPage, *const NormalPage>::op_deref(&raw mut begin_1);
            if BasePage::Chunk_const(page as *const BasePage) == chunk as *const MemoryChunk {
                return true;
            }
            PageIteratorImpl::<NormalPage, *const NormalPage>::internal_op_inc_91afd(&raw mut begin_1);
        }
        false
    }

    pub unsafe fn RefineAllocatedBytesAfterSweeping(this: *mut Self, page: *mut NormalPage) {
        rt::check!(MutablePage::SweepingDone(page as *const MutablePage), V8_Fatal, c"page->SweepingDone()");
        // The live_byte on the page was accounted in the space allocated
        // bytes counter. After sweeping allocated_bytes() contains the
        // accurate live byte count on the page.
        let old_counter = MutablePage::live_bytes(page as *const MutablePage);
        let new_counter = BasePage::allocated_bytes(page as *const BasePage);
        if old_counter > new_counter {
            let counter_diff = old_counter.wrapping_sub(new_counter);
            if BaseSpace::identity(this as *const BaseSpace) == NEW_SPACE {
                (*this).size_at_last_gc_ = (*this).size_at_last_gc_.wrapping_sub(counter_diff);
            }
            Self::DecreaseAllocatedBytes(this, counter_diff, page);
            ((**(this as *const *const PagedSpaceBase_vtable)).AdjustDifferenceInAllocatedBytes)(this, counter_diff);
        }
        if !FlagValues::sticky_mark_bits.to_bool() {
            // With sticky mark-bits the counter is reset on unmarking.
            MutablePage::SetLiveBytes(page as *mut MutablePage, 0);
        }
    }

    /// Remove a page if it has at least |size_in_bytes| bytes available that can
    /// be used for allocation.
    pub unsafe fn RemovePageSafe(this: *mut Self, size_in_bytes: i32) -> *mut NormalPage {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(Self::mutex(this)));
        let page = FreeList::GetPageForSize(Space::free_list(this as *mut Space), size_in_bytes as usize);
        if page.is_null() {
            return std::ptr::null_mut::<NormalPage>();
        }
        ((**(this as *const *const PagedSpaceBase_vtable)).RemovePage)(this, page);
        page
    }

    pub unsafe fn AddPageImpl(this: *mut Self, page: *mut NormalPage) {
        rt::check!(MutablePage::SweepingDone(page as *const MutablePage), V8_Fatal, c"page->SweepingDone()");
        BasePage::set_owner(page as *mut BasePage, this as *mut BaseSpace);
        List::<MutablePage>::PushBack_MutablePage_ptr(
            &raw mut (*this).base.base.memory_chunk_list_,
            page as *mut MutablePage,
        );
        BaseSpace::AccountCommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        Self::IncreaseCapacity(this, BasePage::area_size(page as *const BasePage));
        Self::IncreaseAllocatedBytes(this, BasePage::allocated_bytes(page as *const BasePage), page);
        Self::IncrementCommittedPhysicalMemory(this, MutablePage::CommittedPhysicalMemory(page as *const MutablePage));
    }

    /// Adds the page to this space and returns the number of bytes added to the
    /// free list of the space.
    pub unsafe fn AddPage(this: *mut Self, page: *mut NormalPage) -> usize {
        Self::AddPageImpl(this, page);
        Self::RelinkFreeListCategories(this, page)
    }

    pub unsafe fn RemovePage(this: *mut Self, page: *mut NormalPage) {
        rt::check!(MutablePage::SweepingDone(page as *const MutablePage), V8_Fatal, c"page->SweepingDone()");
        List::<MutablePage>::Remove_MutablePage_ptr(
            &raw mut (*this).base.base.memory_chunk_list_,
            page as *mut MutablePage,
        );
        Self::UnlinkFreeListCategories(this, page);
        // Pages are only removed from new space when they are promoted to old space
        // during a GC. This happens after sweeping as started and the allocation
        // counters have been reset.
        if BaseSpace::identity(this as *const BaseSpace) == NEW_SPACE {
            NormalPage::ReleaseFreeListCategories(page);
        } else {
            Self::DecreaseAllocatedBytes(this, BasePage::allocated_bytes(page as *const BasePage), page);
            FreeList::decrease_wasted_bytes(
                Space::free_list(this as *mut Space),
                BasePage::wasted_memory(page as *const BasePage),
            );
        }
        Self::DecreaseCapacity(this, BasePage::area_size(page as *const BasePage));
        BaseSpace::AccountUncommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        Self::DecrementCommittedPhysicalMemory(this, MutablePage::CommittedPhysicalMemory(page as *const MutablePage));
    }

    pub unsafe fn ResetFreeList(this: *mut Self) {
        let mut begin_1 = Self::begin(this);
        let end_1 = Self::end(this);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            FreeList::EvictFreeListItems((*this).base.base.free_list_.op_arrow(), page);
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
    }

    /// Expands the space by a single page and returns true on success.
    pub unsafe fn TryExpand(this: *mut Self, local_heap: *mut LocalHeap, origin: AllocationOrigin) -> bool {
        let accounted_size =
            MemoryChunkLayout::AllocatableMemoryInMemoryChunk(BaseSpace::identity(this as *const BaseSpace));
        if origin != allocation_origin::kGC && BaseSpace::identity(this as *const BaseSpace) != NEW_SPACE {
            let mut expansion_guard =
                LockGuard::<Mutex>::new(Heap::heap_expansion_mutex((*(this as *mut BaseSpace)).heap_));
            let _expansion_guard = rt::guard(&raw mut expansion_guard);
            if !Heap::IsOldGenerationExpansionAllowed(
                BaseSpace::heap(this as *const BaseSpace),
                accounted_size,
                &raw const expansion_guard,
            ) {
                return false;
            }
        }
        let allocation_mode: MemoryAllocator_AllocationMode = if BaseSpace::identity(this as *const BaseSpace)
            == NEW_SPACE
            || BaseSpace::identity(this as *const BaseSpace) == OLD_SPACE
        {
            memory_allocator_allocation_mode::kTryDelayedAndPooled
        } else {
            memory_allocator_allocation_mode::kRegular
        };
        let page = MemoryAllocator::AllocatePage(
            Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)),
            allocation_mode,
            this as *mut Space,
            Self::executable(this),
        );
        if page.is_null() {
            return false;
        }
        rt::local!(guard, PagedSpaceBase_ConcurrentAllocationMutex);
        PagedSpaceBase_ConcurrentAllocationMutex::ctor(guard, this);
        let _guard = rt::guard(guard);
        ((**(this as *const *const PagedSpaceBase_vtable)).AddPage)(this, page);
        if origin != allocation_origin::kGC && BaseSpace::identity(this as *const BaseSpace) != NEW_SPACE {
            Heap::NotifyOldGenerationExpansion(
                BaseSpace::heap(this as *const BaseSpace),
                local_heap,
                BaseSpace::identity(this as *const BaseSpace),
                page as *mut MutablePage,
                heap_old_generation_expansion_notification_origin::kFromSameHeap,
            );
        }
        Self::Free(this, BasePage::area_start(page as *const BasePage), BasePage::area_size(page as *const BasePage));
        ((**(this as *const *const PagedSpaceBase_vtable)).NotifyNewPage)(this, page);
        true
    }

    /// Returns the number of total pages in this space.
    pub unsafe fn CountTotalPages(this: *const Self) -> i32 {
        checked_cast_i32_CheckOnFailure_isize(distance_ConstPageIterator(
            Self::begin_const(this),
            Self::end_const(this),
        ))
    }

    /// Available bytes without growing.  These are the bytes on the free list.
    /// The bytes in the linear allocation area are not included in this total
    /// because updating the stats would slow down allocation.  New pages are
    /// immediately added to the free list so they show up here.
    pub unsafe fn Available(this: *const Self) -> usize {
        rt::local!(guard, PagedSpaceBase_ConcurrentAllocationMutex);
        PagedSpaceBase_ConcurrentAllocationMutex::ctor(guard, this);
        let _guard = rt::guard(guard);
        FreeList::Available((*this).base.base.free_list_.op_arrow())
    }

    /// Wasted bytes in this space.  These are just the bytes that were thrown away
    /// due to being too small to use for allocation.
    pub unsafe fn Waste(this: *const Self) -> usize { FreeList::wasted_bytes((*this).base.base.free_list_.op_arrow()) }

    pub unsafe fn RemovePageFromSpace(this: *mut Self, page: *mut NormalPage) {
        Self::RemovePageFromSpaceImpl(this, page);
    }

    pub unsafe fn RemovePageFromSpaceImpl(this: *mut Self, page: *mut NormalPage) {
        List::<MutablePage>::Remove_MutablePage_ptr(
            &raw mut (*this).base.base.memory_chunk_list_,
            page as *mut MutablePage,
        );
        FreeList::EvictFreeListItems((*this).base.base.free_list_.op_arrow(), page);
        if BaseSpace::identity(this as *const BaseSpace) == CODE_SPACE {
            Isolate::RemoveCodeMemoryChunk(
                Heap::isolate(BaseSpace::heap(this as *const BaseSpace)),
                page as *mut MutablePage,
            );
        }
        BaseSpace::AccountUncommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        Self::DecrementCommittedPhysicalMemory(this, MutablePage::CommittedPhysicalMemory(page as *const MutablePage));
        AllocationStats::DecreaseCapacity(
            &raw mut (*this).accounting_stats_,
            BasePage::area_size(page as *const BasePage),
        );
    }

    pub unsafe fn GetObjectIterator(this: *mut Self, heap: *mut Heap) -> unique_ptr_ObjectIterator {
        let p_1 = Malloced::op_new(size_of::<PagedSpaceObjectIterator>()) as *mut PagedSpaceObjectIterator;
        PagedSpaceObjectIterator::ctor(p_1, heap, this);
        unique_ptr_ObjectIterator::new_165(p_1 as *mut ObjectIterator)
    }

    pub unsafe fn AddRangeToActiveSystemPages(this: *mut Self, page: *mut NormalPage, start: usize, end: usize) {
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

    pub unsafe fn ReduceActiveSystemPages(
        this: *mut Self,
        page: *mut NormalPage,
        active_system_pages: ActiveSystemPages,
    ) {
        let reduced_pages = ActiveSystemPages::Reduce(NormalPage::active_system_pages(page), active_system_pages);
        Self::DecrementCommittedPhysicalMemory(
            this,
            reduced_pages.wrapping_mul(MemoryAllocator::GetCommitPageSize() as usize),
        );
    }

    pub unsafe fn UnlinkFreeListCategories(this: *mut Self, page: *mut NormalPage) {
        NormalPage::internal_ForAllFreeListCategories_Lambda_Lambda_38_b9b8d(
            page,
            PagedSpaceBase_UnlinkFreeListCategories_Lambda { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceBase_UnlinkFreeListCategories_Lambda {
    pub this_: *mut PagedSpaceBase,
}

impl PagedSpaceBase_UnlinkFreeListCategories_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FreeList::RemoveCategory(Space::free_list((*this).this_ as *mut Space), category);
    }
}

impl PagedSpaceBase {
    pub unsafe fn RelinkFreeListCategories(this: *mut Self, page: *mut NormalPage) -> usize {
        let mut added: usize = 0;
        NormalPage::internal_ForAllFreeListCategories_Lambda_Lambda_38_3fb61(
            page,
            PagedSpaceBase_RelinkFreeListCategories_Lambda { this_: this, added: &raw mut added },
        );
        FreeList::increase_wasted_bytes(
            Space::free_list(this as *mut Space),
            BasePage::wasted_memory(page as *const BasePage),
        );
        added
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceBase_RelinkFreeListCategories_Lambda {
    pub this_: *mut PagedSpaceBase,
    pub added: *mut usize,
}

impl PagedSpaceBase_RelinkFreeListCategories_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        *(*this).added = (*(*this).added).wrapping_add(FreeListCategory::available(category) as usize);
        FreeListCategory::Relink(category, Space::free_list((*this).this_ as *mut Space));
    }
}

impl PagedSpaceBase {
    /// Refills the free list from the corresponding free list filled by the
    /// sweeper.
    pub unsafe fn RefillFreeList(this: *mut Self) {
        // Any PagedSpace might invoke RefillFreeList.
        {
            rt::local!(range_1, __Cr_vector_NormalPage_ptr_f8e8a);
            Sweeper::GetAllSweptPagesSafe(range_1, Heap::sweeper(BaseSpace::heap(this as *const BaseSpace)), this);
            let _range_1 = rt::guard(range_1);
            for p in rt::values(
                __Cr_vector_NormalPage_ptr_f8e8a::begin(range_1).__i_,
                __Cr_vector_NormalPage_ptr_f8e8a::end(range_1).__i_,
            ) {
                // We regularly sweep NEVER_ALLOCATE_ON_PAGE pages. We drop the freelist
                // entries here to make them unavailable for allocations.
                if BasePage::never_allocate_on_chunk(p as *const BasePage) {
                    FreeList::EvictFreeListItems((*this).base.base.free_list_.op_arrow(), p);
                }
                rt::local!(guard, PagedSpaceBase_ConcurrentAllocationMutex);
                PagedSpaceBase_ConcurrentAllocationMutex::ctor(guard, this);
                let _guard = rt::guard(guard);
                Self::RefineAllocatedBytesAfterSweeping(this, p);
                Self::RelinkFreeListCategories(this, p);
            }
        }
    }
}

impl PagedSpace {
    pub unsafe fn CreateAllocatorPolicy(this: *mut Self, allocator: *mut MainAllocator) -> *mut AllocatorPolicy {
        let p_1 = rt::operator_new(size_of::<PagedSpaceAllocatorPolicy>()) as *mut PagedSpaceAllocatorPolicy;
        PagedSpaceAllocatorPolicy::ctor(p_1, this as *mut PagedSpaceBase, allocator);
        p_1 as *mut AllocatorPolicy
    }
}

impl CompactionSpace {
    // -----------------------------------------------------------------------------
    // CompactionSpace implementation

    pub unsafe fn NotifyNewPage(this: *mut Self, page: *mut NormalPage) {
        // Incremental marking can be running on the main thread isolate, so when
        // allocating a new page for the client's compaction space we can get a black
        // allocated page. This is fine, since the page is not observed the main
        // isolate until it's merged.
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_T_7444b(&raw mut (*this).new_pages_, page);
    }

    pub unsafe fn RefillFreeList(this: *mut Self) {
        let sweeper = Heap::sweeper(BaseSpace::heap(this as *const BaseSpace));
        let mut added: usize = 0;
        let mut p: *mut NormalPage = std::ptr::null_mut::<NormalPage>();
        while added <= PagedSpaceBase::kCompactionMemoryWanted
            && !({
                p = Sweeper::GetSweptPageSafe(sweeper, this as *mut PagedSpaceBase);
                p
            })
            .is_null()
        {
            // We regularly sweep NEVER_ALLOCATE_ON_PAGE pages. We drop the freelist
            // entries here to make them unavailable for allocations.
            if BasePage::never_allocate_on_chunk(p as *const BasePage) {
                FreeList::EvictFreeListItems(Space::free_list(this as *mut Space), p);
            }
            // Only during compaction pages can actually change ownership. This is
            // safe because there exists no other competing action on the page links
            // during compaction.
            let owner = MutablePage::owner(p as *const MutablePage) as *mut PagedSpace;
            let _guard = rt::scoped(LockGuard::<Mutex>::new(PagedSpaceBase::mutex(owner as *mut PagedSpaceBase)));
            PagedSpaceBase::RefineAllocatedBytesAfterSweeping(owner as *mut PagedSpaceBase, p);
            PagedSpaceBase::RemovePage(owner as *mut PagedSpaceBase, p);
            added = added.wrapping_add(PagedSpaceBase::AddPage(this as *mut PagedSpaceBase, p));
            added = added.wrapping_add(BasePage::wasted_memory(p as *const BasePage));
        }
    }
}

impl CompactionSpaceCollection {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, mut compaction_space_kind: CompactionSpaceKind) {
        CompactionSpace::ctor(
            &raw mut (*this).old_space_,
            heap,
            OLD_SPACE,
            NOT_EXECUTABLE,
            compaction_space_kind,
            compaction_space_destination_heap::kSameHeap,
        );
        CompactionSpace::ctor(
            &raw mut (*this).code_space_,
            heap,
            CODE_SPACE,
            EXECUTABLE,
            compaction_space_kind,
            compaction_space_destination_heap::kSameHeap,
        );
        __Cr_optional_695cf::<CompactionSpace, __optional_move_base_CompactionSpace_0>::ctor(
            &raw mut (*this).shared_space_,
        );
        CompactionSpace::ctor(
            &raw mut (*this).trusted_space_,
            heap,
            TRUSTED_SPACE,
            NOT_EXECUTABLE,
            compaction_space_kind,
            compaction_space_destination_heap::kSameHeap,
        );
        if Isolate::has_shared_space(Heap::isolate(heap)) {
            let dest_heap: CompactionSpace_DestinationHeap = if Isolate::is_shared_space_isolate(Heap::isolate(heap)) {
                compaction_space_destination_heap::kSameHeap
            } else {
                compaction_space_destination_heap::kSharedSpaceHeap
            };
            __Cr_optional_695cf::<CompactionSpace, __optional_move_base_CompactionSpace_0>::emplace_Heap_ptr_7081(
                &raw mut (*this).shared_space_,
                &mut Isolate::heap(Isolate::shared_space_isolate(Heap::isolate(heap))),
                &mut SHARED_SPACE,
                &mut NOT_EXECUTABLE,
                &raw mut compaction_space_kind,
                &raw const dest_heap,
            );
        }
    }
}

impl OldSpace {
    // -----------------------------------------------------------------------------
    // OldSpace implementation

    pub unsafe fn AddPromotedPage(this: *mut Self, page: *mut NormalPage, free_mode: FreeMode) {
        if (*v8_flags.p()).minor_ms.to_bool() {
            // Reset the page's allocated bytes. The page will be swept and the
            // allocated bytes will be updated to match the live bytes.
            BasePage::DecreaseAllocatedBytes(page as *mut BasePage, BasePage::area_size(page as *const BasePage));
        }
        PagedSpaceBase::AddPageImpl(this as *mut PagedSpaceBase, page);
        if free_mode == kLinkCategory {
            PagedSpaceBase::RelinkFreeListCategories(this as *mut PagedSpaceBase, page);
        }
    }

    pub unsafe fn RelinkQuarantinedPageFreeList(this: *mut Self, page: *mut NormalPage, filler_size_on_page: usize) {
        let _guard = rt::scoped(LockGuard::<Mutex>::new(PagedSpaceBase::mutex(this as *mut PagedSpaceBase)));
        PagedSpaceBase::DecreaseAllocatedBytes(this as *mut PagedSpaceBase, filler_size_on_page, page);
        PagedSpaceBase::RelinkFreeListCategories(this as *mut PagedSpaceBase, page);
    }
}

impl StickySpace {
    // -----------------------------------------------------------------------------
    // StickySpace implementation

    pub unsafe fn AdjustDifferenceInAllocatedBytes(this: *mut Self, diff: usize) {
        (*this).allocated_old_size_ = (*this).allocated_old_size_.wrapping_sub(diff);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectRange {
    pub page_: *const NormalPage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectRange_iterator {
    pub cage_base_: PtrComprCageBase,
    /// Current iteration point.
    pub cur_addr_: usize,
    pub cur_size_: u32,
    /// End iteration point.
    pub cur_end_: usize,
}

impl HeapObjectRange_iterator {
    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool { (*this).cur_addr_ == other.cur_addr_ }

    #[inline]
    pub unsafe fn op_ne(this: *const Self, other: Self) -> bool { !Self::op_eq(this, other) }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> Tagged_HeapObject { HeapObject::FromAddress((*this).cur_addr_) }
}

impl HeapObjectRange {
    #[inline]
    pub unsafe fn new(page: *const NormalPage) -> Self { Self { page_: page } }
}

/// Heap object iterator in paged spaces.
///
/// A PagedSpaceObjectIterator iterates objects from the bottom of the given
/// space to its top or from the bottom of the given page to its top.
///
/// If objects are allocated in the page during iteration the iterator may
/// or may not iterate over those objects.  The caller must create a new
/// iterator in order to be sure to visit these new objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceObjectIterator {
    pub base: ObjectIterator,
    pub cur_: HeapObjectRange_iterator,
    pub end_: HeapObjectRange_iterator,
    pub space_: *const PagedSpaceBase,
    pub page_range_: ConstPageRange,
    pub current_page_: PageIteratorImpl<NormalPage, *const NormalPage>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceObjectIterator_vtable {
    pub destroy: unsafe fn(*mut PagedSpaceObjectIterator),
    pub delete: unsafe fn(*mut PagedSpaceObjectIterator),
    pub Next: unsafe fn(*mut PagedSpaceObjectIterator) -> Tagged_HeapObject,
}

impl rt::Destroy for PagedSpaceObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut PagedSpaceObjectIterator) { PagedSpaceObjectIterator::dtor(this) }
}

pub static PagedSpaceObjectIterator_VTABLE: rt::Const<(rt::VTable<PagedSpaceObjectIterator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PagedSpaceObjectIterator_vtable {
            destroy: PagedSpaceObjectIterator::dtor,
            delete: |p0| unsafe {
                PagedSpaceObjectIterator::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            Next: PagedSpaceObjectIterator::Next,
        },
    },));

impl PagedSpaceObjectIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectIterator::dtor(this as *mut ObjectIterator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceBase_vtable {
    pub CommittedMemory: unsafe fn(*const PagedSpaceBase) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const PagedSpaceBase) -> usize,
    pub Size: unsafe fn(*const PagedSpaceBase) -> usize,
    pub destroy: unsafe fn(*mut PagedSpaceBase),
    pub delete: unsafe fn(*mut PagedSpaceBase),
    pub SizeOfObjects: unsafe fn(*const PagedSpaceBase) -> usize,
    pub Available: unsafe fn(*const PagedSpaceBase) -> usize,
    pub GetObjectIterator: unsafe fn(*mut PagedSpaceBase, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut PagedSpaceBase) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut PagedSpaceBase) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const PagedSpaceBase) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const PagedSpaceBase) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut PagedSpaceBase) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut PagedSpaceBase, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut PagedSpaceBase, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut PagedSpaceBase, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut PagedSpaceBase, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut PagedSpaceBase, *mut NormalPage),
    pub AddPage: unsafe fn(*mut PagedSpaceBase, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut PagedSpaceBase, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut PagedSpaceBase),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut PagedSpaceBase, usize),
    pub snapshotable: unsafe fn(*const PagedSpaceBase) -> bool,
    pub NotifyNewPage: unsafe fn(*mut PagedSpaceBase, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceBase {
    pub base: SpaceWithLinearArea,
    pub executable_: Executability,
    pub compaction_space_kind_: CompactionSpaceKind,
    pub area_size_: usize,
    /// Accounting information for this space.
    pub accounting_stats_: AllocationStats,
    /// Mutex guarding any concurrent access to the space.
    pub space_mutex_: Mutex,
    pub committed_physical_memory_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// Used for tracking bytes allocated since last gc in new space.
    pub size_at_last_gc_: usize,
}

pub static PagedSpaceBase_VTABLE: rt::Const<(rt::VTable<PagedSpaceBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PagedSpaceBase_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: PagedSpaceBase::CommittedPhysicalMemory,
        Size: PagedSpaceBase::Size,
        destroy: PagedSpaceBase::dtor,
        delete: |p0| unsafe {
            PagedSpaceBase::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
        Available: PagedSpaceBase::Available,
        GetObjectIterator: PagedSpaceBase::GetObjectIterator,
        first_page: PagedSpaceBase::first_page,
        last_page: PagedSpaceBase::last_page,
        first_page_2: PagedSpaceBase::first_page_const,
        last_page_2: PagedSpaceBase::last_page_const,
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: PagedSpaceBase::InitializePage,
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        CreateAllocatorPolicy: |p0, p1| rt::pure_virtual(),
        RemovePageFromSpace: PagedSpaceBase::RemovePageFromSpace,
        AddPage: PagedSpaceBase::AddPage,
        RemovePage: PagedSpaceBase::RemovePage,
        RefillFreeList: PagedSpaceBase::RefillFreeList,
        AdjustDifferenceInAllocatedBytes: PagedSpaceBase::AdjustDifferenceInAllocatedBytes,
        snapshotable: PagedSpaceBase::snapshotable,
        NotifyNewPage: PagedSpaceBase::NotifyNewPage,
    },
},));

impl PagedSpaceBase {
    pub const kCompactionMemoryWanted: usize = (500 * KB) as usize;

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const PagedSpaceBase_VTABLE.0.0.slots as *const rt::Table;
        Self::TearDown(this);
        Mutex::dtor(&raw mut (*this).space_mutex_);
        SpaceWithLinearArea::dtor(this as *mut SpaceWithLinearArea);
    }

    /// Does the space need executable memory?
    #[inline]
    pub unsafe fn executable(this: *const Self) -> Executability { (*this).executable_ }

    /// Current capacity without growing (Size() + Available()).
    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> usize {
        AllocationStats::Capacity(&raw const (*this).accounting_stats_)
    }

    /// Sets the capacity, the available space and the wasted space to zero.
    /// The stats are rebuilt during sweeping by adding each page to the
    /// capacity and the size when it is encountered.  As free spaces are
    /// discovered during the sweeping they are subtracted from the size and added
    /// to the available and wasted totals. The free list is cleared as well.
    #[inline]
    pub unsafe fn ClearAllocatorState(this: *mut Self) {
        AllocationStats::ClearSize(&raw mut (*this).accounting_stats_);
        if FlagValues::black_allocated_pages.to_bool() {
            FreeList::ResetForNonBlackAllocatedPages((*this).base.base.free_list_.op_arrow());
        } else {
            FreeList::Reset((*this).base.base.free_list_.op_arrow());
        }
    }

    /// Allocated bytes in this space.  Garbage bytes that were not found due to
    /// concurrent sweeping are counted as being allocated!  The bytes in the
    /// current linear allocation area (between top and limit) are also counted
    /// here.
    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { AllocationStats::Size(&raw const (*this).accounting_stats_) }

    #[inline]
    pub unsafe fn DecreaseAllocatedBytes(this: *mut Self, bytes: usize, page: *mut NormalPage) {
        AllocationStats::DecreaseAllocatedBytes(&raw mut (*this).accounting_stats_, bytes, page as *const BasePage);
    }

    #[inline]
    pub unsafe fn IncreaseAllocatedBytes(this: *mut Self, bytes: usize, page: *mut NormalPage) {
        AllocationStats::IncreaseAllocatedBytes(&raw mut (*this).accounting_stats_, bytes, page as *const BasePage);
    }

    #[inline]
    pub unsafe fn DecreaseCapacity(this: *mut Self, bytes: usize) {
        AllocationStats::DecreaseCapacity(&raw mut (*this).accounting_stats_, bytes);
    }

    #[inline]
    pub unsafe fn IncreaseCapacity(this: *mut Self, bytes: usize) {
        AllocationStats::IncreaseCapacity(&raw mut (*this).accounting_stats_, bytes);
    }

    /// Return size of allocatable area on a page in this space.
    #[inline]
    pub unsafe fn AreaSize(this: *const Self) -> i32 { (*this).area_size_ as i32 }

    #[inline]
    pub unsafe fn is_compaction_space(this: *const Self) -> bool {
        (*this).compaction_space_kind_ != compaction_space_kind::kNone
    }

    #[inline]
    pub unsafe fn mutex(this: *mut Self) -> *mut Mutex { &raw mut (*this).space_mutex_ }

    #[inline]
    pub unsafe fn first_page(this: *mut Self) -> *mut NormalPage {
        List::<MutablePage>::front(&raw mut (*this).base.base.memory_chunk_list_) as *mut NormalPage
    }

    #[inline]
    pub unsafe fn first_page_const(this: *const Self) -> *const NormalPage {
        List::<MutablePage>::front_const(&raw const (*this).base.base.memory_chunk_list_) as *const NormalPage
    }

    #[inline]
    pub unsafe fn last_page(this: *mut Self) -> *mut NormalPage {
        List::<MutablePage>::back(&raw mut (*this).base.base.memory_chunk_list_) as *mut NormalPage
    }

    #[inline]
    pub unsafe fn last_page_const(this: *const Self) -> *const NormalPage {
        List::<MutablePage>::back_const(&raw const (*this).base.base.memory_chunk_list_) as *const NormalPage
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

    #[inline]
    pub unsafe fn AdjustDifferenceInAllocatedBytes(this: *mut Self, diff: usize) {}

    /// PagedSpaces that should be included in snapshots have different, i.e.,
    /// smaller, initial pages.
    #[inline]
    pub unsafe fn snapshotable(this: *const Self) -> bool { true }

    /// Spaces can use this method to get notified about pages added to it.
    #[inline]
    pub unsafe fn NotifyNewPage(this: *mut Self, page: *mut NormalPage) {}

    #[inline]
    pub unsafe fn committed_physical_memory(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).committed_physical_memory_.base.base,
            memory_order_relaxed,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpaceBase_ConcurrentAllocationMutex {
    pub guard_: optional_MutexGuard,
}

impl rt::Destroy for PagedSpaceBase_ConcurrentAllocationMutex {
    #[inline(always)]
    unsafe fn destroy(this: *mut PagedSpaceBase_ConcurrentAllocationMutex) {
        PagedSpaceBase_ConcurrentAllocationMutex::dtor(this)
    }
}

impl PagedSpaceBase_ConcurrentAllocationMutex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { optional_MutexGuard::__Cr_dtor_02cad(&raw mut (*this).guard_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, space: *const PagedSpaceBase) {
        (*this).guard_ = optional_MutexGuard::__Cr_new_5e35f();
        if PagedSpaceBase::SupportsConcurrentAllocation(space) {
            optional_MutexGuard::emplace_Mutex_ptr_ref(
                &raw mut (*this).guard_,
                &mut &raw mut (*(space as *mut PagedSpaceBase)).space_mutex_,
            );
        }
    }
}

impl PagedSpaceBase {
    #[inline]
    pub unsafe fn SupportsConcurrentAllocation(this: *const Self) -> bool {
        !Self::is_compaction_space(this) && BaseSpace::identity(this as *const BaseSpace) != NEW_SPACE
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpace_vtable {
    pub CommittedMemory: unsafe fn(*const PagedSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const PagedSpace) -> usize,
    pub Size: unsafe fn(*const PagedSpace) -> usize,
    pub destroy: unsafe fn(*mut PagedSpace),
    pub delete: unsafe fn(*mut PagedSpace),
    pub SizeOfObjects: unsafe fn(*const PagedSpace) -> usize,
    pub Available: unsafe fn(*const PagedSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut PagedSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut PagedSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut PagedSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const PagedSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const PagedSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut PagedSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut PagedSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut PagedSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut PagedSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut PagedSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut PagedSpace, *mut NormalPage),
    pub AddPage: unsafe fn(*mut PagedSpace, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut PagedSpace, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut PagedSpace),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut PagedSpace, usize),
    pub snapshotable: unsafe fn(*const PagedSpace) -> bool,
    pub NotifyNewPage: unsafe fn(*mut PagedSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PagedSpace {
    pub base: PagedSpaceBase,
}

pub static PagedSpace_VTABLE: rt::Const<(rt::VTable<PagedSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PagedSpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: |p0| unsafe { PagedSpaceBase::CommittedPhysicalMemory(p0 as *const PagedSpaceBase) },
        Size: |p0| unsafe { PagedSpaceBase::Size(p0 as *const PagedSpaceBase) },
        destroy: PagedSpace::dtor,
        delete: |p0| unsafe {
            PagedSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
        Available: |p0| unsafe { PagedSpaceBase::Available(p0 as *const PagedSpaceBase) },
        GetObjectIterator: |p0, p1| unsafe { PagedSpaceBase::GetObjectIterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page_const(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page_const(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: |p0, p1| unsafe { PagedSpaceBase::InitializePage(p0 as *mut PagedSpaceBase, p1) },
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        CreateAllocatorPolicy: PagedSpace::CreateAllocatorPolicy,
        RemovePageFromSpace: |p0, p1| unsafe { PagedSpaceBase::RemovePageFromSpace(p0 as *mut PagedSpaceBase, p1) },
        AddPage: |p0, p1| unsafe { PagedSpaceBase::AddPage(p0 as *mut PagedSpaceBase, p1) },
        RemovePage: |p0, p1| unsafe { PagedSpaceBase::RemovePage(p0 as *mut PagedSpaceBase, p1) },
        RefillFreeList: |p0| unsafe { PagedSpaceBase::RefillFreeList(p0 as *mut PagedSpaceBase) },
        AdjustDifferenceInAllocatedBytes: |p0, p1| unsafe {
            PagedSpaceBase::AdjustDifferenceInAllocatedBytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        NotifyNewPage: |p0, p1| unsafe { PagedSpaceBase::NotifyNewPage(p0 as *mut PagedSpaceBase, p1) },
    },
},));

impl PagedSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PagedSpaceBase::dtor(this as *mut PagedSpaceBase); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        id: AllocationSpace,
        executable: Executability,
        mut free_list: unique_ptr_FreeList,
        compaction_space_kind: CompactionSpaceKind,
    ) {
        let _free_list = rt::guard(&raw mut free_list);
        PagedSpaceBase::ctor(
            this as *mut PagedSpaceBase,
            heap,
            id,
            executable,
            unique_ptr_FreeList::new(&raw mut free_list),
            compaction_space_kind,
        );
        *(this as *mut *const rt::Table) = &raw const PagedSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

// -----------------------------------------------------------------------------
// Compaction space that is used temporarily during compaction.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionSpace_vtable {
    pub CommittedMemory: unsafe fn(*const CompactionSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const CompactionSpace) -> usize,
    pub Size: unsafe fn(*const CompactionSpace) -> usize,
    pub destroy: unsafe fn(*mut CompactionSpace),
    pub delete: unsafe fn(*mut CompactionSpace),
    pub SizeOfObjects: unsafe fn(*const CompactionSpace) -> usize,
    pub Available: unsafe fn(*const CompactionSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut CompactionSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut CompactionSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut CompactionSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const CompactionSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const CompactionSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut CompactionSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut CompactionSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut CompactionSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut CompactionSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut CompactionSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut CompactionSpace, *mut NormalPage),
    pub AddPage: unsafe fn(*mut CompactionSpace, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut CompactionSpace, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut CompactionSpace),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut CompactionSpace, usize),
    pub snapshotable: unsafe fn(*const CompactionSpace) -> bool,
    pub NotifyNewPage: unsafe fn(*mut CompactionSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionSpace {
    pub base: PagedSpace,
    /// Pages that were allocated in this local space and need to be merged
    /// to the main space.
    pub new_pages_: __Cr_vector_NormalPage_ptr_f8e8a,
    pub destination_heap_: CompactionSpace_DestinationHeap,
}

pub static CompactionSpace_VTABLE: rt::Const<(rt::VTable<CompactionSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CompactionSpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: |p0| unsafe { PagedSpaceBase::CommittedPhysicalMemory(p0 as *const PagedSpaceBase) },
        Size: |p0| unsafe { PagedSpaceBase::Size(p0 as *const PagedSpaceBase) },
        destroy: CompactionSpace::dtor,
        delete: |p0| unsafe {
            CompactionSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
        Available: |p0| unsafe { PagedSpaceBase::Available(p0 as *const PagedSpaceBase) },
        GetObjectIterator: |p0, p1| unsafe { PagedSpaceBase::GetObjectIterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page_const(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page_const(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: |p0, p1| unsafe { PagedSpaceBase::InitializePage(p0 as *mut PagedSpaceBase, p1) },
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        CreateAllocatorPolicy: |p0, p1| unsafe { PagedSpace::CreateAllocatorPolicy(p0 as *mut PagedSpace, p1) },
        RemovePageFromSpace: |p0, p1| unsafe { PagedSpaceBase::RemovePageFromSpace(p0 as *mut PagedSpaceBase, p1) },
        AddPage: |p0, p1| unsafe { PagedSpaceBase::AddPage(p0 as *mut PagedSpaceBase, p1) },
        RemovePage: |p0, p1| unsafe { PagedSpaceBase::RemovePage(p0 as *mut PagedSpaceBase, p1) },
        RefillFreeList: CompactionSpace::RefillFreeList,
        AdjustDifferenceInAllocatedBytes: |p0, p1| unsafe {
            PagedSpaceBase::AdjustDifferenceInAllocatedBytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: CompactionSpace::snapshotable,
        NotifyNewPage: CompactionSpace::NotifyNewPage,
    },
},));

impl CompactionSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_dtor_6810b(&raw mut (*this).new_pages_);
        PagedSpace::dtor(this as *mut PagedSpace);
    }
}

/// Specifies to which heap the compaction space should be merged.
pub type CompactionSpace_DestinationHeap = i32;
pub mod compaction_space_destination_heap {
    /// Should be merged to the same heap.
    pub const kSameHeap: i32 = 0;
    /// Should be merged to the main isolate shared space.
    pub const kSharedSpaceHeap: i32 = 1;
}

impl CompactionSpace {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        id: AllocationSpace,
        executable: Executability,
        compaction_space_kind: CompactionSpaceKind,
        destination_heap: CompactionSpace_DestinationHeap,
    ) {
        PagedSpace::ctor(
            this as *mut PagedSpace,
            heap,
            id,
            executable,
            FreeList::CreateFreeList(),
            compaction_space_kind,
        );
        *(this as *mut *const rt::Table) = &raw const CompactionSpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).new_pages_ = __Cr_vector_NormalPage_ptr_f8e8a::new();
        (*this).destination_heap_ = destination_heap;
    }

    #[inline]
    pub unsafe fn GetNewPages(this: *mut Self) -> *const __Cr_vector_NormalPage_ptr_f8e8a {
        &raw const (*this).new_pages_
    }

    #[inline]
    pub unsafe fn destination_heap(this: *const Self) -> CompactionSpace_DestinationHeap { (*this).destination_heap_ }

    /// The space is temporary and not included in any snapshots.
    #[inline]
    pub unsafe fn snapshotable(this: *const Self) -> bool { false }
}

/// A collection of |CompactionSpace|s used by a single compaction task.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompactionSpaceCollection {
    pub _empty: [u8; 8],
    pub old_space_: CompactionSpace,
    pub code_space_: CompactionSpace,
    pub shared_space_: __Cr_optional_695cf<CompactionSpace, __optional_move_base_CompactionSpace_0>,
    pub trusted_space_: CompactionSpace,
}

impl CompactionSpaceCollection {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        CompactionSpace::dtor(&raw mut (*this).trusted_space_);
        __Cr_optional_695cf::<CompactionSpace, __optional_move_base_CompactionSpace_0>::__Cr_dtor_64a65(
            &raw mut (*this).shared_space_,
        );
        CompactionSpace::dtor(&raw mut (*this).code_space_);
        CompactionSpace::dtor(&raw mut (*this).old_space_);
    }

    #[inline]
    pub unsafe fn Get(this: *mut Self, space: AllocationSpace) -> *mut CompactionSpace {
        match space {
            OLD_SPACE => &raw mut (*this).old_space_,
            CODE_SPACE => &raw mut (*this).code_space_,
            SHARED_SPACE => {
                __Cr_optional_695cf::<CompactionSpace, __optional_move_base_CompactionSpace_0>::__Cr_op_deref_3969b(
                    &raw mut (*this).shared_space_,
                )
            }
            TRUSTED_SPACE => &raw mut (*this).trusted_space_,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

// -----------------------------------------------------------------------------
// Old generation regular object space.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldSpace_vtable {
    pub CommittedMemory: unsafe fn(*const OldSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const OldSpace) -> usize,
    pub Size: unsafe fn(*const OldSpace) -> usize,
    pub destroy: unsafe fn(*mut OldSpace),
    pub delete: unsafe fn(*mut OldSpace),
    pub SizeOfObjects: unsafe fn(*const OldSpace) -> usize,
    pub Available: unsafe fn(*const OldSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut OldSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut OldSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut OldSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const OldSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const OldSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut OldSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut OldSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut OldSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut OldSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut OldSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut OldSpace, *mut NormalPage),
    pub AddPage: unsafe fn(*mut OldSpace, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut OldSpace, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut OldSpace),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut OldSpace, usize),
    pub snapshotable: unsafe fn(*const OldSpace) -> bool,
    pub NotifyNewPage: unsafe fn(*mut OldSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldSpace {
    pub base: PagedSpace,
}

impl rt::Destroy for OldSpace {
    #[inline(always)]
    unsafe fn destroy(this: *mut OldSpace) { OldSpace::dtor(this) }
}

pub static OldSpace_VTABLE: rt::Const<(rt::VTable<OldSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OldSpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: |p0| unsafe { PagedSpaceBase::CommittedPhysicalMemory(p0 as *const PagedSpaceBase) },
        Size: |p0| unsafe { PagedSpaceBase::Size(p0 as *const PagedSpaceBase) },
        destroy: OldSpace::dtor,
        delete: |p0| unsafe {
            OldSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
        Available: |p0| unsafe { PagedSpaceBase::Available(p0 as *const PagedSpaceBase) },
        GetObjectIterator: |p0, p1| unsafe { PagedSpaceBase::GetObjectIterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page_const(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page_const(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: |p0, p1| unsafe { PagedSpaceBase::InitializePage(p0 as *mut PagedSpaceBase, p1) },
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        CreateAllocatorPolicy: |p0, p1| unsafe { PagedSpace::CreateAllocatorPolicy(p0 as *mut PagedSpace, p1) },
        RemovePageFromSpace: |p0, p1| unsafe { PagedSpaceBase::RemovePageFromSpace(p0 as *mut PagedSpaceBase, p1) },
        AddPage: |p0, p1| unsafe { PagedSpaceBase::AddPage(p0 as *mut PagedSpaceBase, p1) },
        RemovePage: |p0, p1| unsafe { PagedSpaceBase::RemovePage(p0 as *mut PagedSpaceBase, p1) },
        RefillFreeList: |p0| unsafe { PagedSpaceBase::RefillFreeList(p0 as *mut PagedSpaceBase) },
        AdjustDifferenceInAllocatedBytes: |p0, p1| unsafe {
            PagedSpaceBase::AdjustDifferenceInAllocatedBytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        NotifyNewPage: |p0, p1| unsafe { PagedSpaceBase::NotifyNewPage(p0 as *mut PagedSpaceBase, p1) },
    },
},));

impl OldSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PagedSpace::dtor(this as *mut PagedSpace); }

    /// Creates an old space object. The constructor does not allocate pages
    /// from OS.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        PagedSpace::ctor(
            this as *mut PagedSpace,
            heap,
            OLD_SPACE,
            NOT_EXECUTABLE,
            FreeList::CreateFreeList(),
            compaction_space_kind::kNone,
        );
        *(this as *mut *const rt::Table) = &raw const OldSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

// -----------------------------------------------------------------------------
// StickySpace is a paged space that contain mixed young and old objects. Note
// that its identity type is OLD_SPACE.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StickySpace_vtable {
    pub CommittedMemory: unsafe fn(*const StickySpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const StickySpace) -> usize,
    pub Size: unsafe fn(*const StickySpace) -> usize,
    pub destroy: unsafe fn(*mut StickySpace),
    pub delete: unsafe fn(*mut StickySpace),
    pub SizeOfObjects: unsafe fn(*const StickySpace) -> usize,
    pub Available: unsafe fn(*const StickySpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut StickySpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut StickySpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut StickySpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const StickySpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const StickySpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut StickySpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut StickySpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut StickySpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut StickySpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut StickySpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut StickySpace, *mut NormalPage),
    pub AddPage: unsafe fn(*mut StickySpace, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut StickySpace, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut StickySpace),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut StickySpace, usize),
    pub snapshotable: unsafe fn(*const StickySpace) -> bool,
    pub NotifyNewPage: unsafe fn(*mut StickySpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StickySpace {
    pub base: OldSpace,
    /// TODO(333906585): Consider tracking the young bytes instead.
    pub allocated_old_size_: usize,
}

pub static StickySpace_VTABLE: rt::Const<(rt::VTable<StickySpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StickySpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: |p0| unsafe { PagedSpaceBase::CommittedPhysicalMemory(p0 as *const PagedSpaceBase) },
        Size: |p0| unsafe { PagedSpaceBase::Size(p0 as *const PagedSpaceBase) },
        destroy: StickySpace::dtor,
        delete: |p0| unsafe {
            StickySpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
        Available: |p0| unsafe { PagedSpaceBase::Available(p0 as *const PagedSpaceBase) },
        GetObjectIterator: |p0, p1| unsafe { PagedSpaceBase::GetObjectIterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page_const(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page_const(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: |p0, p1| unsafe { PagedSpaceBase::InitializePage(p0 as *mut PagedSpaceBase, p1) },
        NotifyBlackAreaCreated: StickySpace::NotifyBlackAreaCreated,
        NotifyBlackAreaDestroyed: StickySpace::NotifyBlackAreaDestroyed,
        CreateAllocatorPolicy: |p0, p1| unsafe { PagedSpace::CreateAllocatorPolicy(p0 as *mut PagedSpace, p1) },
        RemovePageFromSpace: |p0, p1| unsafe { PagedSpaceBase::RemovePageFromSpace(p0 as *mut PagedSpaceBase, p1) },
        AddPage: |p0, p1| unsafe { PagedSpaceBase::AddPage(p0 as *mut PagedSpaceBase, p1) },
        RemovePage: |p0, p1| unsafe { PagedSpaceBase::RemovePage(p0 as *mut PagedSpaceBase, p1) },
        RefillFreeList: |p0| unsafe { PagedSpaceBase::RefillFreeList(p0 as *mut PagedSpaceBase) },
        AdjustDifferenceInAllocatedBytes: StickySpace::AdjustDifferenceInAllocatedBytes,
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        NotifyNewPage: |p0, p1| unsafe { PagedSpaceBase::NotifyNewPage(p0 as *mut PagedSpaceBase, p1) },
    },
},));

impl StickySpace {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Heap) {
        OldSpace::ctor(this as *mut OldSpace, p1);
        *(this as *mut *const rt::Table) = &raw const StickySpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).allocated_old_size_ = 0;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OldSpace::dtor(this as *mut OldSpace); }

    #[inline]
    pub unsafe fn From(space: *mut OldSpace) -> *mut Self { space as *mut Self }

    #[inline]
    pub unsafe fn young_objects_size(this: *const Self) -> usize {
        PagedSpaceBase::Size(this as *const PagedSpaceBase).wrapping_sub((*this).allocated_old_size_)
    }

    #[inline]
    pub unsafe fn old_objects_size(this: *const Self) -> usize { (*this).allocated_old_size_ }

    #[inline]
    pub unsafe fn set_old_objects_size(this: *mut Self, allocated_old_size: usize) {
        (*this).allocated_old_size_ = allocated_old_size;
    }

    #[inline]
    pub unsafe fn NotifyBlackAreaCreated(this: *mut Self, size: usize) {
        (*this).allocated_old_size_ = (*this).allocated_old_size_.wrapping_add(size);
    }

    #[inline]
    pub unsafe fn NotifyBlackAreaDestroyed(this: *mut Self, size: usize) {
        (*this).allocated_old_size_ = (*this).allocated_old_size_.wrapping_sub(size);
    }
}

// -----------------------------------------------------------------------------
// Old generation code object space.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSpace_vtable {
    pub CommittedMemory: unsafe fn(*const CodeSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const CodeSpace) -> usize,
    pub Size: unsafe fn(*const CodeSpace) -> usize,
    pub destroy: unsafe fn(*mut CodeSpace),
    pub delete: unsafe fn(*mut CodeSpace),
    pub SizeOfObjects: unsafe fn(*const CodeSpace) -> usize,
    pub Available: unsafe fn(*const CodeSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut CodeSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut CodeSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut CodeSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const CodeSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const CodeSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut CodeSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut CodeSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut CodeSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut CodeSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut CodeSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut CodeSpace, *mut NormalPage),
    pub AddPage: unsafe fn(*mut CodeSpace, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut CodeSpace, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut CodeSpace),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut CodeSpace, usize),
    pub snapshotable: unsafe fn(*const CodeSpace) -> bool,
    pub NotifyNewPage: unsafe fn(*mut CodeSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeSpace {
    pub base: PagedSpace,
}

pub static CodeSpace_VTABLE: rt::Const<(rt::VTable<CodeSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeSpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: |p0| unsafe { PagedSpaceBase::CommittedPhysicalMemory(p0 as *const PagedSpaceBase) },
        Size: |p0| unsafe { PagedSpaceBase::Size(p0 as *const PagedSpaceBase) },
        destroy: CodeSpace::dtor,
        delete: |p0| unsafe {
            CodeSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
        Available: |p0| unsafe { PagedSpaceBase::Available(p0 as *const PagedSpaceBase) },
        GetObjectIterator: |p0, p1| unsafe { PagedSpaceBase::GetObjectIterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page_const(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page_const(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: |p0, p1| unsafe { PagedSpaceBase::InitializePage(p0 as *mut PagedSpaceBase, p1) },
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        CreateAllocatorPolicy: |p0, p1| unsafe { PagedSpace::CreateAllocatorPolicy(p0 as *mut PagedSpace, p1) },
        RemovePageFromSpace: |p0, p1| unsafe { PagedSpaceBase::RemovePageFromSpace(p0 as *mut PagedSpaceBase, p1) },
        AddPage: |p0, p1| unsafe { PagedSpaceBase::AddPage(p0 as *mut PagedSpaceBase, p1) },
        RemovePage: |p0, p1| unsafe { PagedSpaceBase::RemovePage(p0 as *mut PagedSpaceBase, p1) },
        RefillFreeList: |p0| unsafe { PagedSpaceBase::RefillFreeList(p0 as *mut PagedSpaceBase) },
        AdjustDifferenceInAllocatedBytes: |p0, p1| unsafe {
            PagedSpaceBase::AdjustDifferenceInAllocatedBytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        NotifyNewPage: |p0, p1| unsafe { PagedSpaceBase::NotifyNewPage(p0 as *mut PagedSpaceBase, p1) },
    },
},));

impl CodeSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PagedSpace::dtor(this as *mut PagedSpace); }

    /// Creates a code space object. The constructor does not allocate pages from
    /// OS.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        PagedSpace::ctor(
            this as *mut PagedSpace,
            heap,
            CODE_SPACE,
            EXECUTABLE,
            FreeList::CreateFreeList(),
            compaction_space_kind::kNone,
        );
        *(this as *mut *const rt::Table) = &raw const CodeSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

// -----------------------------------------------------------------------------
// Shared space regular object space.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSpace_vtable {
    pub CommittedMemory: unsafe fn(*const SharedSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const SharedSpace) -> usize,
    pub Size: unsafe fn(*const SharedSpace) -> usize,
    pub destroy: unsafe fn(*mut SharedSpace),
    pub delete: unsafe fn(*mut SharedSpace),
    pub SizeOfObjects: unsafe fn(*const SharedSpace) -> usize,
    pub Available: unsafe fn(*const SharedSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut SharedSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut SharedSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut SharedSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const SharedSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const SharedSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut SharedSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut SharedSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut SharedSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut SharedSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut SharedSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut SharedSpace, *mut NormalPage),
    pub AddPage: unsafe fn(*mut SharedSpace, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut SharedSpace, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut SharedSpace),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut SharedSpace, usize),
    pub snapshotable: unsafe fn(*const SharedSpace) -> bool,
    pub NotifyNewPage: unsafe fn(*mut SharedSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedSpace {
    pub base: PagedSpace,
}

pub static SharedSpace_VTABLE: rt::Const<(rt::VTable<SharedSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SharedSpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: |p0| unsafe { PagedSpaceBase::CommittedPhysicalMemory(p0 as *const PagedSpaceBase) },
        Size: |p0| unsafe { PagedSpaceBase::Size(p0 as *const PagedSpaceBase) },
        destroy: SharedSpace::dtor,
        delete: |p0| unsafe {
            SharedSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
        Available: |p0| unsafe { PagedSpaceBase::Available(p0 as *const PagedSpaceBase) },
        GetObjectIterator: |p0, p1| unsafe { PagedSpaceBase::GetObjectIterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page_const(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page_const(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: |p0, p1| unsafe { PagedSpaceBase::InitializePage(p0 as *mut PagedSpaceBase, p1) },
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        CreateAllocatorPolicy: |p0, p1| unsafe { PagedSpace::CreateAllocatorPolicy(p0 as *mut PagedSpace, p1) },
        RemovePageFromSpace: |p0, p1| unsafe { PagedSpaceBase::RemovePageFromSpace(p0 as *mut PagedSpaceBase, p1) },
        AddPage: |p0, p1| unsafe { PagedSpaceBase::AddPage(p0 as *mut PagedSpaceBase, p1) },
        RemovePage: |p0, p1| unsafe { PagedSpaceBase::RemovePage(p0 as *mut PagedSpaceBase, p1) },
        RefillFreeList: |p0| unsafe { PagedSpaceBase::RefillFreeList(p0 as *mut PagedSpaceBase) },
        AdjustDifferenceInAllocatedBytes: |p0, p1| unsafe {
            PagedSpaceBase::AdjustDifferenceInAllocatedBytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        NotifyNewPage: |p0, p1| unsafe { PagedSpaceBase::NotifyNewPage(p0 as *mut PagedSpaceBase, p1) },
    },
},));

impl SharedSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PagedSpace::dtor(this as *mut PagedSpace); }

    /// Creates a shared space object. The constructor does not allocate pages from
    /// OS.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        PagedSpace::ctor(
            this as *mut PagedSpace,
            heap,
            SHARED_SPACE,
            NOT_EXECUTABLE,
            FreeList::CreateFreeList(),
            compaction_space_kind::kNone,
        );
        *(this as *mut *const rt::Table) = &raw const SharedSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

// -----------------------------------------------------------------------------
// Trusted space.
// Essentially another old space that, when the sandbox is enabled, will be
// located outside of the sandbox. As such an attacker cannot corrupt objects
// located in this space and therefore these objects can be considered trusted.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedSpace_vtable {
    pub CommittedMemory: unsafe fn(*const TrustedSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const TrustedSpace) -> usize,
    pub Size: unsafe fn(*const TrustedSpace) -> usize,
    pub destroy: unsafe fn(*mut TrustedSpace),
    pub delete: unsafe fn(*mut TrustedSpace),
    pub SizeOfObjects: unsafe fn(*const TrustedSpace) -> usize,
    pub Available: unsafe fn(*const TrustedSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut TrustedSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut TrustedSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut TrustedSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const TrustedSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const TrustedSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut TrustedSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut TrustedSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut TrustedSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut TrustedSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut TrustedSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut TrustedSpace, *mut NormalPage),
    pub AddPage: unsafe fn(*mut TrustedSpace, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut TrustedSpace, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut TrustedSpace),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut TrustedSpace, usize),
    pub snapshotable: unsafe fn(*const TrustedSpace) -> bool,
    pub NotifyNewPage: unsafe fn(*mut TrustedSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedSpace {
    pub base: PagedSpace,
}

pub static TrustedSpace_VTABLE: rt::Const<(rt::VTable<TrustedSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TrustedSpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: |p0| unsafe { PagedSpaceBase::CommittedPhysicalMemory(p0 as *const PagedSpaceBase) },
        Size: |p0| unsafe { PagedSpaceBase::Size(p0 as *const PagedSpaceBase) },
        destroy: TrustedSpace::dtor,
        delete: |p0| unsafe {
            TrustedSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
        Available: |p0| unsafe { PagedSpaceBase::Available(p0 as *const PagedSpaceBase) },
        GetObjectIterator: |p0, p1| unsafe { PagedSpaceBase::GetObjectIterator(p0 as *mut PagedSpaceBase, p1) },
        first_page: |p0| unsafe { PagedSpaceBase::first_page(p0 as *mut PagedSpaceBase) },
        last_page: |p0| unsafe { PagedSpaceBase::last_page(p0 as *mut PagedSpaceBase) },
        first_page_2: |p0| unsafe { PagedSpaceBase::first_page_const(p0 as *const PagedSpaceBase) },
        last_page_2: |p0| unsafe { PagedSpaceBase::last_page_const(p0 as *const PagedSpaceBase) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: |p0, p1| unsafe { PagedSpaceBase::InitializePage(p0 as *mut PagedSpaceBase, p1) },
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        CreateAllocatorPolicy: |p0, p1| unsafe { PagedSpace::CreateAllocatorPolicy(p0 as *mut PagedSpace, p1) },
        RemovePageFromSpace: |p0, p1| unsafe { PagedSpaceBase::RemovePageFromSpace(p0 as *mut PagedSpaceBase, p1) },
        AddPage: |p0, p1| unsafe { PagedSpaceBase::AddPage(p0 as *mut PagedSpaceBase, p1) },
        RemovePage: |p0, p1| unsafe { PagedSpaceBase::RemovePage(p0 as *mut PagedSpaceBase, p1) },
        RefillFreeList: |p0| unsafe { PagedSpaceBase::RefillFreeList(p0 as *mut PagedSpaceBase) },
        AdjustDifferenceInAllocatedBytes: |p0, p1| unsafe {
            PagedSpaceBase::AdjustDifferenceInAllocatedBytes(p0 as *mut PagedSpaceBase, p1)
        },
        snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
        NotifyNewPage: |p0, p1| unsafe { PagedSpaceBase::NotifyNewPage(p0 as *mut PagedSpaceBase, p1) },
    },
},));

impl TrustedSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PagedSpace::dtor(this as *mut PagedSpace); }

    /// Creates a trusted space object. The constructor does not allocate pages
    /// from OS.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        PagedSpace::ctor(
            this as *mut PagedSpace,
            heap,
            TRUSTED_SPACE,
            NOT_EXECUTABLE,
            FreeList::CreateFreeList(),
            compaction_space_kind::kNone,
        );
        *(this as *mut *const rt::Table) = &raw const TrustedSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpace_vtable {
    pub CommittedMemory: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub Size: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub destroy: unsafe fn(*mut SharedTrustedSpace),
    pub delete: unsafe fn(*mut SharedTrustedSpace),
    pub SizeOfObjects: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub Available: unsafe fn(*const SharedTrustedSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut SharedTrustedSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut SharedTrustedSpace) -> *mut NormalPage,
    pub last_page: unsafe fn(*mut SharedTrustedSpace) -> *mut NormalPage,
    pub first_page_2: unsafe fn(*const SharedTrustedSpace) -> *const NormalPage,
    pub last_page_2: unsafe fn(*const SharedTrustedSpace) -> *const NormalPage,
    pub memory_chunk_list: unsafe fn(*mut SharedTrustedSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut SharedTrustedSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut SharedTrustedSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut SharedTrustedSpace, usize),
    pub CreateAllocatorPolicy: unsafe fn(*mut SharedTrustedSpace, *mut MainAllocator) -> *mut AllocatorPolicy,
    pub RemovePageFromSpace: unsafe fn(*mut SharedTrustedSpace, *mut NormalPage),
    pub AddPage: unsafe fn(*mut SharedTrustedSpace, *mut NormalPage) -> usize,
    pub RemovePage: unsafe fn(*mut SharedTrustedSpace, *mut NormalPage),
    pub RefillFreeList: unsafe fn(*mut SharedTrustedSpace),
    pub AdjustDifferenceInAllocatedBytes: unsafe fn(*mut SharedTrustedSpace, usize),
    pub snapshotable: unsafe fn(*const SharedTrustedSpace) -> bool,
    pub NotifyNewPage: unsafe fn(*mut SharedTrustedSpace, *mut NormalPage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedSpace {
    pub base: PagedSpace,
}

pub static SharedTrustedSpace_VTABLE: rt::Const<(rt::VTable<SharedTrustedSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedTrustedSpace_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| unsafe {
                PagedSpaceBase::CommittedPhysicalMemory(p0 as *const PagedSpaceBase)
            },
            Size: |p0| unsafe { PagedSpaceBase::Size(p0 as *const PagedSpaceBase) },
            destroy: SharedTrustedSpace::dtor,
            delete: |p0| unsafe {
                SharedTrustedSpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: |p0| unsafe { Space::SizeOfObjects(p0 as *const Space) },
            Available: |p0| unsafe { PagedSpaceBase::Available(p0 as *const PagedSpaceBase) },
            GetObjectIterator: |p0, p1| unsafe { PagedSpaceBase::GetObjectIterator(p0 as *mut PagedSpaceBase, p1) },
            first_page: |p0| unsafe { PagedSpaceBase::first_page(p0 as *mut PagedSpaceBase) },
            last_page: |p0| unsafe { PagedSpaceBase::last_page(p0 as *mut PagedSpaceBase) },
            first_page_2: |p0| unsafe { PagedSpaceBase::first_page_const(p0 as *const PagedSpaceBase) },
            last_page_2: |p0| unsafe { PagedSpaceBase::last_page_const(p0 as *const PagedSpaceBase) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: |p0, p1| unsafe { PagedSpaceBase::InitializePage(p0 as *mut PagedSpaceBase, p1) },
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            CreateAllocatorPolicy: |p0, p1| unsafe { PagedSpace::CreateAllocatorPolicy(p0 as *mut PagedSpace, p1) },
            RemovePageFromSpace: |p0, p1| unsafe { PagedSpaceBase::RemovePageFromSpace(p0 as *mut PagedSpaceBase, p1) },
            AddPage: |p0, p1| unsafe { PagedSpaceBase::AddPage(p0 as *mut PagedSpaceBase, p1) },
            RemovePage: |p0, p1| unsafe { PagedSpaceBase::RemovePage(p0 as *mut PagedSpaceBase, p1) },
            RefillFreeList: |p0| unsafe { PagedSpaceBase::RefillFreeList(p0 as *mut PagedSpaceBase) },
            AdjustDifferenceInAllocatedBytes: |p0, p1| unsafe {
                PagedSpaceBase::AdjustDifferenceInAllocatedBytes(p0 as *mut PagedSpaceBase, p1)
            },
            snapshotable: |p0| unsafe { PagedSpaceBase::snapshotable(p0 as *const PagedSpaceBase) },
            NotifyNewPage: |p0, p1| unsafe { PagedSpaceBase::NotifyNewPage(p0 as *mut PagedSpaceBase, p1) },
        },
    },));

impl SharedTrustedSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PagedSpace::dtor(this as *mut PagedSpace); }

    /// Creates a trusted space object. The constructor does not allocate pages
    /// from OS.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        PagedSpace::ctor(
            this as *mut PagedSpace,
            heap,
            SHARED_TRUSTED_SPACE,
            NOT_EXECUTABLE,
            FreeList::CreateFreeList(),
            compaction_space_kind::kNone,
        );
        *(this as *mut *const rt::Table) = &raw const SharedTrustedSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

/// Iterates over the chunks (pages and large object pages) that can contain
/// pointers to new space or to evacuation candidates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldGenerationMemoryChunkIterator {
    pub heap_: *mut Heap,
    pub state_: OldGenerationMemoryChunkIterator_State,
    /// The current type of {iterator_} depends on {state_}.
    pub iterator_: variant_PageIterator_LargePageIterator,
}

impl OldGenerationMemoryChunkIterator {
    /// Applies `callback` to all `MutablePage` returned by the iterator.
    #[inline]
    pub unsafe fn internal_ForAll_Lambda_Heap_ptr_Lambda_561_d995e(
        heap: *mut Heap,
        callback: YoungGenerationRememberedSetsMarkingWorklist_CollectItems_Lambda,
    ) {
        let mut it = Self::new(heap);
        loop {
            let chunk = Self::next(&raw mut it);
            if chunk.is_null() {
                break;
            }
            YoungGenerationRememberedSetsMarkingWorklist_CollectItems_Lambda::call(&raw const callback, chunk);
        }
    }

    #[inline]
    pub unsafe fn internal_ForAll_Lambda_Heap_ptr_Lambda_561_0ea50(
        heap: *mut Heap,
        callback: ScavengerCollector_CollectGarbage_Lambda_1732,
    ) {
        let mut it = Self::new(heap);
        loop {
            let chunk = Self::next(&raw mut it);
            if chunk.is_null() {
                break;
            }
            ScavengerCollector_CollectGarbage_Lambda_1732::call(&raw const callback, chunk);
        }
    }
}

pub type OldGenerationMemoryChunkIterator_State = u32;
impl OldGenerationMemoryChunkIterator {
    pub const kOldSpace: OldGenerationMemoryChunkIterator_State = 0;
    pub const kCodeSpace: OldGenerationMemoryChunkIterator_State = 1;
    pub const kLargeObjectSpace: OldGenerationMemoryChunkIterator_State = 2;
    pub const kCodeLargeObjectSpace: OldGenerationMemoryChunkIterator_State = 3;
    pub const kTrustedSpace: OldGenerationMemoryChunkIterator_State = 4;
    pub const kTrustedLargeObjectSpace: OldGenerationMemoryChunkIterator_State = 5;
    pub const kFinished: OldGenerationMemoryChunkIterator_State = 6;
}
