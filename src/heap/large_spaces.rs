// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/large-spaces.cc, src/heap/large-spaces.h

use crate::include::v8_callbacks::kGCCallbackScheduleIdleGarbageCollection;
use crate::lib::__algorithm::max::max_usize;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__functional::function::__Cr_function_8eaa9;
use crate::lib::__memory::unique_ptr::{unique_ptr_FreeList, unique_ptr_ObjectIterator};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::ClearFreedMemoryModeTag;
use crate::src::base::macros::RoundUp_usize;
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationHint, AllocationSpace, CODE_LO_SPACE, EXECUTABLE, Executability, LO_SPACE, NEW_LO_SPACE, NOT_EXECUTABLE,
    SHARED_LO_SPACE, SHARED_TRUSTED_LO_SPACE, TRUSTED_LO_SPACE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, v8_flags};
use crate::src::heap::allocation_observer::{AllocationCounter, AllocationObserver};
use crate::src::heap::allocation_result::{AllocationResult, allocation_origin};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::heap::{Heap, heap_old_generation_expansion_notification_origin};
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::large_page::LargePage;
use crate::src::heap::list::List;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::marking_state::{MarkingState, MarkingStateBase};
use crate::src::heap::memory_allocator::{MemoryAllocator, MemoryAllocator_FreeMode, memory_allocator_free_mode};
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::spaces::{ObjectIterator, PageIteratorImpl, Space};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::heap_object::{HeapObject, IsFreeSpaceOrFiller};
use crate::src::objects::tagged::Tagged_HeapObject;
use crate::src::utils::allocation::Malloced;

impl LargeObjectSpaceObjectIterator {
    // -----------------------------------------------------------------------------
    // LargeObjectSpaceObjectIterator

    pub unsafe fn ctor(this: *mut Self, space: *mut LargeObjectSpace) {
        *(this as *mut ObjectIterator) = ObjectIterator::new();
        (*this).base.vptr = &raw const LargeObjectSpaceObjectIterator_VTABLE.0.0.slots as *const rt::Table;
        (*this).current_ = LargeObjectSpace::first_page(space);
    }

    pub unsafe fn Next(this: *mut Self) -> Tagged_HeapObject {
        while !(*this).current_.is_null() {
            let object = LargePage::GetObject((*this).current_);
            (*this).current_ = LargePage::next_page((*this).current_);
            if !IsFreeSpaceOrFiller(object) {
                return object;
            }
        }
        Tagged_HeapObject::new()
    }
}

impl LargeObjectSpace {
    // -----------------------------------------------------------------------------
    // OldLargeObjectSpace

    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, id: AllocationSpace) {
        *(this as *mut Space) =
            Space::new(heap, id, unique_ptr_FreeList::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()));
        (*this).base.base.vptr = &raw const LargeObjectSpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).page_count_ = 0;
        (*this).objects_size_ = __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        RecursiveMutex::ctor(&raw mut (*this).allocation_mutex_);
        (*this).allocation_counter_ = AllocationCounter::new();
    }

    /// Available bytes for objects in this space.
    pub unsafe fn Available(this: *const Self) -> usize {
        // We return zero here since we cannot take advantage of already allocated
        // large object memory.
        0
    }

    /// Releases internal resources, frees objects in this space.
    pub unsafe fn TearDown(this: *mut Self) {
        while !List::<MutablePage>::Empty(&raw const (*this).base.memory_chunk_list_) {
            let page: *mut LargePage = Self::first_page(this);
            if (*v8_flags.p()).log.to_bool() {
                V8FileLogger::DeleteEvent(
                    Isolate::v8_file_logger(Heap::isolate(BaseSpace::heap(this as *const BaseSpace))),
                    c"LargeObjectChunk".as_ptr(),
                    BasePage::ChunkAddress(page as *const BasePage) as *mut rt::c_void,
                );
            }
            List::<MutablePage>::Remove_MutablePage_ptr(
                &raw mut (*this).base.memory_chunk_list_,
                page as *mut MutablePage,
            );
            MemoryAllocator::Free(
                Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)),
                memory_allocator_free_mode::kImmediately,
                page as *mut MutablePage,
            );
        }
    }

    pub unsafe fn AdvanceAndInvokeAllocationObservers(this: *mut Self, soon_object: usize, object_size: usize) {
        if !Heap::IsAllocationObserverActive(BaseSpace::heap(this as *const BaseSpace)) {
            return;
        }
        if object_size >= AllocationCounter::NextBytes(&raw const (*this).allocation_counter_) {
            // Ensure that there is a valid object
            Heap::CreateFillerObjectAt(
                (*this).base.base.heap_,
                soon_object,
                object_size as i32,
                StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
            );
            AllocationCounter::InvokeAllocationObservers(
                &raw mut (*this).allocation_counter_,
                soon_object,
                object_size,
                object_size,
            );
        }
        // Large objects can be accounted immediately since no LAB is involved.
        AllocationCounter::AdvanceAllocationObservers(&raw mut (*this).allocation_counter_, object_size);
    }

    pub unsafe fn AddAllocationObserver(this: *mut Self, observer: *mut AllocationObserver) {
        AllocationCounter::AddAllocationObserver(&raw mut (*this).allocation_counter_, observer);
    }

    pub unsafe fn RemoveAllocationObserver(this: *mut Self, observer: *mut AllocationObserver) {
        AllocationCounter::RemoveAllocationObserver(&raw mut (*this).allocation_counter_, observer);
    }
}

impl OldLargeObjectSpace {
    pub unsafe fn AllocateRaw(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        object_size: i32,
        hint: AllocationHint,
    ) -> AllocationResult {
        Self::AllocateRaw_Executability(this, local_heap, object_size, NOT_EXECUTABLE, hint)
    }

    pub unsafe fn AllocateRaw_Executability(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        object_size_in_bytes: i32,
        executable: Executability,
        hint: AllocationHint,
    ) -> AllocationResult {
        let object_size = object_size_in_bytes as u32;
        // Check if we want to force a GC before growing the old space further.
        // If so, fail the allocation.
        if !Heap::ShouldExpandOldGenerationOnSlowAllocation(
            BaseSpace::heap(this as *const BaseSpace),
            local_heap,
            allocation_origin::kRuntime,
        ) || !Heap::CanExpandOldGeneration(BaseSpace::heap(this as *const BaseSpace), object_size as usize)
        {
            return AllocationResult::Failure();
        }
        Heap::StartIncrementalMarkingIfAllocationLimitIsReached(
            BaseSpace::heap(this as *const BaseSpace),
            local_heap,
            Heap::GCFlagsForIncrementalMarking(BaseSpace::heap(this as *const BaseSpace)),
            kGCCallbackScheduleIdleGarbageCollection,
        );
        let page =
            LargeObjectSpace::AllocateLargePage(this as *mut LargeObjectSpace, object_size_in_bytes, executable, hint);
        if page.is_null() {
            return AllocationResult::Failure();
        }
        let object = LargePage::GetObject(page);
        if FlagValues::sticky_mark_bits.to_bool()
            || IncrementalMarking::black_allocation(Heap::incremental_marking(BaseSpace::heap(
                this as *const BaseSpace,
            )))
        {
            MarkingStateBase::<MarkingState, 0>::TryMarkAndAccountLiveBytes_u32(
                Heap::marking_state(BaseSpace::heap(this as *const BaseSpace))
                    as *mut MarkingStateBase<MarkingState, 0>,
                object,
                object_size,
            );
        }
        MemoryChunk::InitializationMemoryFence(BasePage::Chunk(page as *mut BasePage));
        Heap::NotifyOldGenerationExpansion(
            BaseSpace::heap(this as *const BaseSpace),
            local_heap,
            BaseSpace::identity(this as *const BaseSpace),
            page as *mut MutablePage,
            heap_old_generation_expansion_notification_origin::kFromSameHeap,
        );
        if LocalHeap::is_main_thread(local_heap) && BaseSpace::identity(this as *const BaseSpace) != SHARED_LO_SPACE {
            LargeObjectSpace::AdvanceAndInvokeAllocationObservers(
                this as *mut LargeObjectSpace,
                object.address(),
                object_size as usize,
            );
        }
        AllocationResult::FromObject(object)
    }
}

impl LargeObjectSpace {
    pub unsafe fn AllocateLargePage(
        this: *mut Self,
        object_size: i32,
        executable: Executability,
        hint: AllocationHint,
    ) -> *mut LargePage {
        let mut expansion_guard = LockGuard::<Mutex>::new(Heap::heap_expansion_mutex((*this).base.base.heap_));
        let _expansion_guard = rt::guard(&raw mut expansion_guard);
        if BaseSpace::identity(this as *const BaseSpace) != NEW_LO_SPACE
            && !Heap::IsOldGenerationExpansionAllowed(
                BaseSpace::heap(this as *const BaseSpace),
                object_size as usize,
                &raw const expansion_guard,
            )
        {
            return std::ptr::null_mut::<LargePage>();
        }
        let page = MemoryAllocator::AllocateLargePage(
            Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)),
            this,
            object_size as usize,
            executable,
            hint,
        );
        if page.is_null() {
            return std::ptr::null_mut::<LargePage>();
        }
        {
            let _guard =
                rt::scoped(LockGuard::<RecursiveMutex>::new_RecursiveMutex_ptr(&raw mut (*this).allocation_mutex_));
            ((**(this as *const *const LargeObjectSpace_vtable)).AddPage)(this, page, object_size as usize);
        }
        page
    }

    /// Approximate amount of physical memory committed for this space.
    pub unsafe fn CommittedPhysicalMemory(this: *const Self) -> usize {
        // On a platform that provides lazy committing of memory, we over-account
        // the actually committed memory. There is no easy way right now to support
        // precise accounting of committed memory in large object space.
        BaseSpace::CommittedMemory(this as *const BaseSpace)
    }
}

impl OldLargeObjectSpace {
    pub unsafe fn PromoteNewLargeObject(this: *mut Self, page: *mut LargePage) {
        let this_1 = MutablePage::owner(page as *const MutablePage) as *mut LargeObjectSpace;
        ((**(this_1 as *const *const LargeObjectSpace_vtable)).RemovePage)(this_1, page);
        MutablePage::ClearFlagNonExecutable(page as *mut MutablePage, MemoryChunk::FROM_PAGE);
        ((**(this as *const *const LargeObjectSpace_vtable)).AddPage)(
            this as *mut LargeObjectSpace,
            page,
            HeapObject::Size(LargePage::GetObject(page).op_arrow()) as usize,
        );
        MutablePage::SetOldGenerationPageFlags(
            page as *mut MutablePage,
            IncrementalMarking::marking_mode(Heap::incremental_marking(BaseSpace::heap(this as *const BaseSpace))),
        );
    }
}

impl LargeObjectSpace {
    pub unsafe fn AddPage(this: *mut Self, page: *mut LargePage, object_size: usize) {
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*this).size_.base,
            BasePage::size(page as *const BasePage) as i32 as usize,
        );
        BaseSpace::AccountCommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(&raw mut (*this).objects_size_.base, object_size);
        (*this).page_count_ = (*this).page_count_.wrapping_add(1);
        List::<MutablePage>::PushBack_MutablePage_ptr(
            &raw mut (*this).base.memory_chunk_list_,
            page as *mut MutablePage,
        );
        BasePage::set_owner(page as *mut BasePage, this as *mut BaseSpace);
    }

    pub unsafe fn RemovePage(this: *mut Self, page: *mut LargePage) {
        __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(
            &raw mut (*this).size_.base,
            BasePage::size(page as *const BasePage) as i32 as usize,
        );
        BaseSpace::AccountUncommitted(this as *mut BaseSpace, BasePage::size(page as *const BasePage));
        (*this).page_count_ = (*this).page_count_.wrapping_sub(1);
        List::<MutablePage>::Remove_MutablePage_ptr(&raw mut (*this).base.memory_chunk_list_, page as *mut MutablePage);
        BasePage::set_owner(page as *mut BasePage, std::ptr::null_mut::<BaseSpace>());
    }

    pub unsafe fn ShrinkPageToObjectSize(
        this: *mut Self,
        page: *mut LargePage,
        object: Tagged_HeapObject,
        object_size: usize,
    ) {
        let chunk = BasePage::Chunk(page as *mut BasePage);
        let used_committed_size = RoundUp_usize(
            MemoryChunk::Offset(chunk, object.address()).wrapping_add(object_size),
            MemoryAllocator::GetCommitPageSize(),
        );
        // Object shrunk since last GC.
        if object_size < BasePage::area_size(page as *const BasePage) {
            LargePage::ClearOutOfLiveRangeSlots(page, object.address().wrapping_add(object_size));
            let new_area_end = BasePage::area_start(page as *const BasePage).wrapping_add(object_size);
            // Object shrunk enough that we can even free some OS pages.
            if used_committed_size < BasePage::size(page as *const BasePage) {
                let bytes_to_free = BasePage::size(page as *const BasePage).wrapping_sub(used_committed_size);
                MemoryAllocator::PartialFreeMemory(
                    Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)),
                    page as *mut BasePage,
                    MemoryChunk::address(chunk).wrapping_add(used_committed_size),
                    bytes_to_free,
                    new_area_end,
                );
                __Cr___atomic_base_b8bb1::<usize>::op_sub_assign(&raw mut (*this).size_.base, bytes_to_free);
                BaseSpace::AccountUncommitted(this as *mut BaseSpace, bytes_to_free);
            } else {
                // Can't free OS page but keep object area up-to-date.
                BasePage::set_area_end(page as *mut BasePage, new_area_end);
            }
        }
    }

    pub unsafe fn UpdateAccountingAfterResizingObject(this: *mut Self, old_object_size: usize, new_object_size: usize) {
        let old_size_committed = RoundUp_usize(old_object_size, MemoryAllocator::GetCommitPageSize());
        let new_size_committed = RoundUp_usize(new_object_size, MemoryAllocator::GetCommitPageSize());
        __Cr___atomic_base_b8bb1::<usize>::op_add_assign(
            &raw mut (*this).size_.base,
            new_size_committed.wrapping_sub(old_size_committed),
        );
        BaseSpace::AccountCommitted(this as *mut BaseSpace, new_size_committed.wrapping_sub(old_size_committed));
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).objects_size_.base,
            new_object_size.wrapping_sub(old_object_size),
            memory_order_seq_cst,
        );
    }

    /// Checks whether a heap object is in this space; O(1).
    pub unsafe fn Contains(this: *const Self, object: Tagged_HeapObject) -> bool {
        let chunk =
            BasePage::FromHeapObject_Isolate_ptr(Heap::isolate(BaseSpace::heap(this as *const BaseSpace)), object);
        let owned = BasePage::owner(chunk) as *const BaseSpace == this as *const BaseSpace;
        owned
    }

    /// Checks whether an address is in the object area in this space. Iterates all
    /// objects in the space. May be slow.
    pub unsafe fn ContainsSlow(this: *const Self, addr: usize) -> bool {
        let chunk = MemoryChunk::FromAddress(addr);
        let mut begin_1 = Self::begin_const(this);
        let end_1 = Self::end_const(this);
        while begin_1.internal_op_ne_T_const_fff1b(end_1) {
            let page = PageIteratorImpl::<LargePage, *const LargePage>::op_deref(&raw mut begin_1);
            if BasePage::Chunk_const(page as *const BasePage) == chunk as *const MemoryChunk {
                return true;
            }
            PageIteratorImpl::<LargePage, *const LargePage>::internal_op_inc_3275c(&raw mut begin_1);
        }
        false
    }

    pub unsafe fn GetObjectIterator(this: *mut Self, heap: *mut Heap) -> unique_ptr_ObjectIterator {
        let p_1 = Malloced::op_new(size_of::<LargeObjectSpaceObjectIterator>()) as *mut LargeObjectSpaceObjectIterator;
        LargeObjectSpaceObjectIterator::ctor(p_1, this);
        unique_ptr_ObjectIterator::new_165(p_1 as *mut ObjectIterator)
    }
}

impl OldLargeObjectSpace {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        LargeObjectSpace::ctor(this as *mut LargeObjectSpace, heap, LO_SPACE);
        *(this as *mut *const rt::Table) = &raw const OldLargeObjectSpace_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn ctor_AllocationSpace(this: *mut Self, heap: *mut Heap, id: AllocationSpace) {
        LargeObjectSpace::ctor(this as *mut LargeObjectSpace, heap, id);
        *(this as *mut *const rt::Table) = &raw const OldLargeObjectSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl NewLargeObjectSpace {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, capacity: usize) {
        LargeObjectSpace::ctor(this as *mut LargeObjectSpace, heap, NEW_LO_SPACE);
        *(this as *mut *const rt::Table) = &raw const NewLargeObjectSpace_VTABLE.0.0.slots as *const rt::Table;
        (*this).capacity_ = capacity;
    }

    pub unsafe fn AllocateRaw(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        mut object_size: i32,
        hint: AllocationHint,
    ) -> AllocationResult {
        object_size = object_size;
        // Do not allocate more objects if promoting the existing object would exceed
        // the old generation capacity.
        if !Heap::CanExpandOldGeneration(
            BaseSpace::heap(this as *const BaseSpace),
            LargeObjectSpace::SizeOfObjects(this as *const LargeObjectSpace),
        ) {
            return AllocationResult::Failure();
        }
        // Allocation for the first object must succeed independent from the capacity.
        if LargeObjectSpace::SizeOfObjects(this as *const LargeObjectSpace) > 0
            && object_size as usize > Self::Available(this)
        {
            if !Heap::ShouldExpandYoungGenerationOnSlowAllocation(
                BaseSpace::heap(this as *const BaseSpace),
                object_size as usize,
            ) {
                return AllocationResult::Failure();
            }
        }
        let page =
            LargeObjectSpace::AllocateLargePage(this as *mut LargeObjectSpace, object_size, NOT_EXECUTABLE, hint);
        if page.is_null() {
            return AllocationResult::Failure();
        }
        // The size of the first object may exceed the capacity.
        (*this).capacity_ =
            *max_usize(&raw const (*this).capacity_, &LargeObjectSpace::SizeOfObjects(this as *const LargeObjectSpace));
        let result = LargePage::GetObject(page);
        let chunk = BasePage::Chunk(page as *mut BasePage);
        MutablePage::SetFlagNonExecutable(page as *mut MutablePage, MemoryChunk::TO_PAGE);
        if (*v8_flags.p()).minor_ms.to_bool() {
            MutablePage::ClearLiveness_1(page as *mut MutablePage);
        }
        MemoryChunk::InitializationMemoryFence(chunk);
        LargeObjectSpace::AdvanceAndInvokeAllocationObservers(
            this as *mut LargeObjectSpace,
            result.address(),
            object_size as usize,
        );
        AllocationResult::FromObject(result)
    }

    /// Available bytes for objects in this space.
    pub unsafe fn Available(this: *const Self) -> usize {
        // Due to resizing of large objects, SizeOfObjects() can become larger than
        // capacity_.
        let size_of_objects: usize = LargeObjectSpace::SizeOfObjects(this as *const LargeObjectSpace);
        if (*this).capacity_ > size_of_objects { (*this).capacity_.wrapping_sub(size_of_objects) } else { 0 }
    }

    pub unsafe fn Flip(this: *mut Self) {
        let mut page: *mut LargePage = LargeObjectSpace::first_page(this as *mut LargeObjectSpace);
        while !page.is_null() {
            MutablePage::SetFlagNonExecutable(page as *mut MutablePage, MemoryChunk::FROM_PAGE);
            MutablePage::ClearFlagNonExecutable(page as *mut MutablePage, MemoryChunk::TO_PAGE);
            page = LargePage::next_page(page);
        }
    }

    pub unsafe fn FreeDeadObjects(this: *mut Self, is_dead: *const __Cr_function_8eaa9<*mut Tagged_HeapObject, bool>) {
        let mut surviving_object_size: usize = 0;
        let free_mode: MemoryAllocator_FreeMode = if (*v8_flags.p()).large_page_pool.to_bool() {
            memory_allocator_free_mode::kDelayThenPool
        } else {
            memory_allocator_free_mode::kImmediately
        };
        let mut it = LargeObjectSpace::begin(this as *mut LargeObjectSpace);
        while it.internal_op_ne_T_const_55b61(LargeObjectSpace::end(this as *mut LargeObjectSpace)) {
            let page = PageIteratorImpl::<LargePage, *mut LargePage>::op_deref(&raw mut it);
            PageIteratorImpl::<LargePage, *mut LargePage>::internal_op_post_inc_i32_b3744(&raw mut it, 0);
            let object = LargePage::GetObject(page);
            if __Cr_function_8eaa9::<*mut Tagged_HeapObject, bool>::__Cr_call_T_const_bc355(is_dead, object) {
                LargeObjectSpace::RemovePage(this as *mut LargeObjectSpace, page);
                MemoryAllocator::Free(
                    Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)),
                    free_mode,
                    page as *mut MutablePage,
                );
            } else {
                surviving_object_size =
                    surviving_object_size.wrapping_add(HeapObject::Size(object.op_arrow()) as usize);
            }
        }
        // Right-trimming does not update the objects_size_ counter. We are lazily
        // updating it after every GC.
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
            &raw mut (*this).base.objects_size_,
            surviving_object_size,
        );
        MemoryAllocator::ReleaseDelayedPages(Heap::memory_allocator(BaseSpace::heap(this as *const BaseSpace)));
    }

    pub unsafe fn SetCapacity(this: *mut Self, capacity: usize) {
        (*this).capacity_ = capacity.max(LargeObjectSpace::SizeOfObjects(this as *const LargeObjectSpace));
    }
}

impl CodeLargeObjectSpace {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        OldLargeObjectSpace::ctor_AllocationSpace(this as *mut OldLargeObjectSpace, heap, CODE_LO_SPACE);
        *(this as *mut *const rt::Table) = &raw const CodeLargeObjectSpace_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn AllocateRaw(
        this: *mut Self,
        local_heap: *mut LocalHeap,
        object_size: i32,
        hint: AllocationHint,
    ) -> AllocationResult {
        OldLargeObjectSpace::AllocateRaw_Executability(
            this as *mut OldLargeObjectSpace,
            local_heap,
            object_size,
            EXECUTABLE,
            hint,
        )
    }

    pub unsafe fn AddPage(this: *mut Self, page: *mut LargePage, object_size: usize) {
        LargeObjectSpace::AddPage(this as *mut LargeObjectSpace, page, object_size);
    }

    pub unsafe fn RemovePage(this: *mut Self, page: *mut LargePage) {
        Isolate::RemoveCodeMemoryChunk(
            Heap::isolate(BaseSpace::heap(this as *const BaseSpace)),
            page as *mut MutablePage,
        );
        LargeObjectSpace::RemovePage(this as *mut LargeObjectSpace, page);
    }
}

impl SharedLargeObjectSpace {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        OldLargeObjectSpace::ctor_AllocationSpace(this as *mut OldLargeObjectSpace, heap, SHARED_LO_SPACE);
        *(this as *mut *const rt::Table) = &raw const SharedLargeObjectSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl SharedTrustedLargeObjectSpace {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        OldLargeObjectSpace::ctor_AllocationSpace(this as *mut OldLargeObjectSpace, heap, SHARED_TRUSTED_LO_SPACE);
        *(this as *mut *const rt::Table) =
            &raw const SharedTrustedLargeObjectSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl TrustedLargeObjectSpace {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap) {
        OldLargeObjectSpace::ctor_AllocationSpace(this as *mut OldLargeObjectSpace, heap, TRUSTED_LO_SPACE);
        *(this as *mut *const rt::Table) = &raw const TrustedLargeObjectSpace_VTABLE.0.0.slots as *const rt::Table;
    }
}

// -----------------------------------------------------------------------------
// Large objects ( > kMaxRegularHeapObjectSize ) are allocated and managed by
// the large object space. Large objects do not move during garbage collections.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpace_vtable {
    pub CommittedMemory: unsafe fn(*const LargeObjectSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const LargeObjectSpace) -> usize,
    pub Size: unsafe fn(*const LargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut LargeObjectSpace),
    pub delete: unsafe fn(*mut LargeObjectSpace),
    pub SizeOfObjects: unsafe fn(*const LargeObjectSpace) -> usize,
    pub Available: unsafe fn(*const LargeObjectSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut LargeObjectSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut LargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut LargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const LargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const LargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut LargeObjectSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut LargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut LargeObjectSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut LargeObjectSpace, usize),
    pub AddPage: unsafe fn(*mut LargeObjectSpace, *mut LargePage, usize),
    pub RemovePage: unsafe fn(*mut LargeObjectSpace, *mut LargePage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpace {
    pub base: Space,
    /// allocated bytes
    pub size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// number of chunks
    pub page_count_: i32,
    /// size of objects
    pub objects_size_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    /// The mutex has to be recursive because profiler tick might happen while
    /// holding this lock, then the profiler will try to iterate the call stack
    /// which might end up calling CodeLargeObjectSpace::FindPage() and thus
    /// trying to lock the mutex for a second time.
    pub allocation_mutex_: RecursiveMutex,
    pub allocation_counter_: AllocationCounter,
}

pub static LargeObjectSpace_VTABLE: rt::Const<(rt::VTable<LargeObjectSpace_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LargeObjectSpace_vtable {
        CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
        CommittedPhysicalMemory: LargeObjectSpace::CommittedPhysicalMemory,
        Size: LargeObjectSpace::Size,
        destroy: LargeObjectSpace::dtor,
        delete: |p0| unsafe {
            LargeObjectSpace::dtor(p0);
            Malloced::op_delete(p0 as *mut rt::c_void);
        },
        SizeOfObjects: LargeObjectSpace::SizeOfObjects,
        Available: LargeObjectSpace::Available,
        GetObjectIterator: LargeObjectSpace::GetObjectIterator,
        first_page: LargeObjectSpace::first_page,
        last_page: |p0| unsafe { Space::last_page(p0 as *mut Space) },
        first_page_2: LargeObjectSpace::first_page_const,
        last_page_2: |p0| unsafe { Space::last_page_const(p0 as *const Space) },
        memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
        InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
        NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
        NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
        AddPage: LargeObjectSpace::AddPage,
        RemovePage: LargeObjectSpace::RemovePage,
    },
},));

impl LargeObjectSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const LargeObjectSpace_VTABLE.0.0.slots as *const rt::Table;
        Self::TearDown(this);
        AllocationCounter::dtor(&raw mut (*this).allocation_counter_);
        RecursiveMutex::dtor(&raw mut (*this).allocation_mutex_);
        Space::dtor(this as *mut Space);
    }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).size_.base.base)
    }

    #[inline]
    pub unsafe fn SizeOfObjects(this: *const Self) -> usize {
        __atomic_base_usize_0::to_usize(&raw const (*this).objects_size_.base.base)
    }

    #[inline]
    pub unsafe fn PageCount(this: *const Self) -> i32 { (*this).page_count_ }

    /// Checks whether the space is empty.
    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::first_page_const(this).is_null() }

    #[inline]
    pub unsafe fn first_page(this: *mut Self) -> *mut LargePage {
        List::<MutablePage>::front(&raw mut (*this).base.memory_chunk_list_) as *mut LargePage
    }

    #[inline]
    pub unsafe fn first_page_const(this: *const Self) -> *const LargePage {
        List::<MutablePage>::front_const(&raw const (*this).base.memory_chunk_list_) as *const LargePage
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> PageIteratorImpl<LargePage, *mut LargePage> {
        PageIteratorImpl::<LargePage, *mut LargePage>::new(Self::first_page(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> PageIteratorImpl<LargePage, *mut LargePage> {
        PageIteratorImpl::<LargePage, *mut LargePage>::new(std::ptr::null_mut::<LargePage>())
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> PageIteratorImpl<LargePage, *const LargePage> {
        PageIteratorImpl::<LargePage, *const LargePage>::new(Self::first_page_const(this))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> PageIteratorImpl<LargePage, *const LargePage> {
        PageIteratorImpl::<LargePage, *const LargePage>::new(std::ptr::null::<LargePage>())
    }

    #[inline]
    pub unsafe fn set_objects_size(this: *mut Self, objects_size: usize) {
        __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::op_assign(
            &raw mut (*this).objects_size_,
            objects_size,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldLargeObjectSpace_vtable {
    pub CommittedMemory: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub Size: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut OldLargeObjectSpace),
    pub delete: unsafe fn(*mut OldLargeObjectSpace),
    pub SizeOfObjects: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub Available: unsafe fn(*const OldLargeObjectSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut OldLargeObjectSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut OldLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut OldLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const OldLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const OldLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut OldLargeObjectSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut OldLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut OldLargeObjectSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut OldLargeObjectSpace, usize),
    pub AddPage: unsafe fn(*mut OldLargeObjectSpace, *mut LargePage, usize),
    pub RemovePage: unsafe fn(*mut OldLargeObjectSpace, *mut LargePage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OldLargeObjectSpace {
    pub base: LargeObjectSpace,
}

pub static OldLargeObjectSpace_VTABLE: rt::Const<(rt::VTable<OldLargeObjectSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: OldLargeObjectSpace_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| unsafe {
                LargeObjectSpace::CommittedPhysicalMemory(p0 as *const LargeObjectSpace)
            },
            Size: |p0| unsafe { LargeObjectSpace::Size(p0 as *const LargeObjectSpace) },
            destroy: OldLargeObjectSpace::dtor,
            delete: |p0| unsafe {
                OldLargeObjectSpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: |p0| unsafe { LargeObjectSpace::SizeOfObjects(p0 as *const LargeObjectSpace) },
            Available: |p0| unsafe { LargeObjectSpace::Available(p0 as *const LargeObjectSpace) },
            GetObjectIterator: |p0, p1| unsafe { LargeObjectSpace::GetObjectIterator(p0 as *mut LargeObjectSpace, p1) },
            first_page: |p0| unsafe { LargeObjectSpace::first_page(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page_const(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page_const(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            AddPage: |p0, p1, p2| unsafe { LargeObjectSpace::AddPage(p0 as *mut LargeObjectSpace, p1, p2) },
            RemovePage: |p0, p1| unsafe { LargeObjectSpace::RemovePage(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

impl OldLargeObjectSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LargeObjectSpace::dtor(this as *mut LargeObjectSpace); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeObjectSpace_vtable {
    pub CommittedMemory: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub Size: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut SharedLargeObjectSpace),
    pub delete: unsafe fn(*mut SharedLargeObjectSpace),
    pub SizeOfObjects: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub Available: unsafe fn(*const SharedLargeObjectSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut SharedLargeObjectSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut SharedLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut SharedLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const SharedLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const SharedLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut SharedLargeObjectSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut SharedLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut SharedLargeObjectSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut SharedLargeObjectSpace, usize),
    pub AddPage: unsafe fn(*mut SharedLargeObjectSpace, *mut LargePage, usize),
    pub RemovePage: unsafe fn(*mut SharedLargeObjectSpace, *mut LargePage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

pub static SharedLargeObjectSpace_VTABLE: rt::Const<(rt::VTable<SharedLargeObjectSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedLargeObjectSpace_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| unsafe {
                LargeObjectSpace::CommittedPhysicalMemory(p0 as *const LargeObjectSpace)
            },
            Size: |p0| unsafe { LargeObjectSpace::Size(p0 as *const LargeObjectSpace) },
            destroy: SharedLargeObjectSpace::dtor,
            delete: |p0| unsafe {
                SharedLargeObjectSpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: |p0| unsafe { LargeObjectSpace::SizeOfObjects(p0 as *const LargeObjectSpace) },
            Available: |p0| unsafe { LargeObjectSpace::Available(p0 as *const LargeObjectSpace) },
            GetObjectIterator: |p0, p1| unsafe { LargeObjectSpace::GetObjectIterator(p0 as *mut LargeObjectSpace, p1) },
            first_page: |p0| unsafe { LargeObjectSpace::first_page(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page_const(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page_const(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            AddPage: |p0, p1, p2| unsafe { LargeObjectSpace::AddPage(p0 as *mut LargeObjectSpace, p1, p2) },
            RemovePage: |p0, p1| unsafe { LargeObjectSpace::RemovePage(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

impl SharedLargeObjectSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OldLargeObjectSpace::dtor(this as *mut OldLargeObjectSpace); }
}

/// Similar to the TrustedSpace, but for large objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedLargeObjectSpace_vtable {
    pub CommittedMemory: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub Size: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut TrustedLargeObjectSpace),
    pub delete: unsafe fn(*mut TrustedLargeObjectSpace),
    pub SizeOfObjects: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub Available: unsafe fn(*const TrustedLargeObjectSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut TrustedLargeObjectSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut TrustedLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut TrustedLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const TrustedLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const TrustedLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut TrustedLargeObjectSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut TrustedLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut TrustedLargeObjectSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut TrustedLargeObjectSpace, usize),
    pub AddPage: unsafe fn(*mut TrustedLargeObjectSpace, *mut LargePage, usize),
    pub RemovePage: unsafe fn(*mut TrustedLargeObjectSpace, *mut LargePage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

pub static TrustedLargeObjectSpace_VTABLE: rt::Const<(rt::VTable<TrustedLargeObjectSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TrustedLargeObjectSpace_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| unsafe {
                LargeObjectSpace::CommittedPhysicalMemory(p0 as *const LargeObjectSpace)
            },
            Size: |p0| unsafe { LargeObjectSpace::Size(p0 as *const LargeObjectSpace) },
            destroy: TrustedLargeObjectSpace::dtor,
            delete: |p0| unsafe {
                TrustedLargeObjectSpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: |p0| unsafe { LargeObjectSpace::SizeOfObjects(p0 as *const LargeObjectSpace) },
            Available: |p0| unsafe { LargeObjectSpace::Available(p0 as *const LargeObjectSpace) },
            GetObjectIterator: |p0, p1| unsafe { LargeObjectSpace::GetObjectIterator(p0 as *mut LargeObjectSpace, p1) },
            first_page: |p0| unsafe { LargeObjectSpace::first_page(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page_const(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page_const(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            AddPage: |p0, p1, p2| unsafe { LargeObjectSpace::AddPage(p0 as *mut LargeObjectSpace, p1, p2) },
            RemovePage: |p0, p1| unsafe { LargeObjectSpace::RemovePage(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

impl TrustedLargeObjectSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OldLargeObjectSpace::dtor(this as *mut OldLargeObjectSpace); }
}

/// Similar to the TrustedLargeObjectSpace, but for shared objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpace_vtable {
    pub CommittedMemory: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub Size: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut SharedTrustedLargeObjectSpace),
    pub delete: unsafe fn(*mut SharedTrustedLargeObjectSpace),
    pub SizeOfObjects: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub Available: unsafe fn(*const SharedTrustedLargeObjectSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut SharedTrustedLargeObjectSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut SharedTrustedLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut SharedTrustedLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const SharedTrustedLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const SharedTrustedLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut SharedTrustedLargeObjectSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut SharedTrustedLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut SharedTrustedLargeObjectSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut SharedTrustedLargeObjectSpace, usize),
    pub AddPage: unsafe fn(*mut SharedTrustedLargeObjectSpace, *mut LargePage, usize),
    pub RemovePage: unsafe fn(*mut SharedTrustedLargeObjectSpace, *mut LargePage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedTrustedLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

pub static SharedTrustedLargeObjectSpace_VTABLE: rt::Const<(rt::VTable<SharedTrustedLargeObjectSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SharedTrustedLargeObjectSpace_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| unsafe {
                LargeObjectSpace::CommittedPhysicalMemory(p0 as *const LargeObjectSpace)
            },
            Size: |p0| unsafe { LargeObjectSpace::Size(p0 as *const LargeObjectSpace) },
            destroy: SharedTrustedLargeObjectSpace::dtor,
            delete: |p0| unsafe {
                SharedTrustedLargeObjectSpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: |p0| unsafe { LargeObjectSpace::SizeOfObjects(p0 as *const LargeObjectSpace) },
            Available: |p0| unsafe { LargeObjectSpace::Available(p0 as *const LargeObjectSpace) },
            GetObjectIterator: |p0, p1| unsafe { LargeObjectSpace::GetObjectIterator(p0 as *mut LargeObjectSpace, p1) },
            first_page: |p0| unsafe { LargeObjectSpace::first_page(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page_const(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page_const(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            AddPage: |p0, p1, p2| unsafe { LargeObjectSpace::AddPage(p0 as *mut LargeObjectSpace, p1, p2) },
            RemovePage: |p0, p1| unsafe { LargeObjectSpace::RemovePage(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

impl SharedTrustedLargeObjectSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OldLargeObjectSpace::dtor(this as *mut OldLargeObjectSpace); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewLargeObjectSpace_vtable {
    pub CommittedMemory: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub Size: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut NewLargeObjectSpace),
    pub delete: unsafe fn(*mut NewLargeObjectSpace),
    pub SizeOfObjects: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub Available: unsafe fn(*const NewLargeObjectSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut NewLargeObjectSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut NewLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut NewLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const NewLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const NewLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut NewLargeObjectSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut NewLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut NewLargeObjectSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut NewLargeObjectSpace, usize),
    pub AddPage: unsafe fn(*mut NewLargeObjectSpace, *mut LargePage, usize),
    pub RemovePage: unsafe fn(*mut NewLargeObjectSpace, *mut LargePage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewLargeObjectSpace {
    pub base: LargeObjectSpace,
    pub capacity_: usize,
}

pub static NewLargeObjectSpace_VTABLE: rt::Const<(rt::VTable<NewLargeObjectSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: NewLargeObjectSpace_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| unsafe {
                LargeObjectSpace::CommittedPhysicalMemory(p0 as *const LargeObjectSpace)
            },
            Size: |p0| unsafe { LargeObjectSpace::Size(p0 as *const LargeObjectSpace) },
            destroy: NewLargeObjectSpace::dtor,
            delete: |p0| unsafe {
                NewLargeObjectSpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: |p0| unsafe { LargeObjectSpace::SizeOfObjects(p0 as *const LargeObjectSpace) },
            Available: NewLargeObjectSpace::Available,
            GetObjectIterator: |p0, p1| unsafe { LargeObjectSpace::GetObjectIterator(p0 as *mut LargeObjectSpace, p1) },
            first_page: |p0| unsafe { LargeObjectSpace::first_page(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page_const(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page_const(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            AddPage: |p0, p1, p2| unsafe { LargeObjectSpace::AddPage(p0 as *mut LargeObjectSpace, p1, p2) },
            RemovePage: |p0, p1| unsafe { LargeObjectSpace::RemovePage(p0 as *mut LargeObjectSpace, p1) },
        },
    },));

impl NewLargeObjectSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LargeObjectSpace::dtor(this as *mut LargeObjectSpace); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLargeObjectSpace_vtable {
    pub CommittedMemory: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub CommittedPhysicalMemory: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub Size: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub destroy: unsafe fn(*mut CodeLargeObjectSpace),
    pub delete: unsafe fn(*mut CodeLargeObjectSpace),
    pub SizeOfObjects: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub Available: unsafe fn(*const CodeLargeObjectSpace) -> usize,
    pub GetObjectIterator: unsafe fn(*mut CodeLargeObjectSpace, *mut Heap) -> unique_ptr_ObjectIterator,
    pub first_page: unsafe fn(*mut CodeLargeObjectSpace) -> *mut LargePage,
    pub last_page: unsafe fn(*mut CodeLargeObjectSpace) -> *mut MutablePage,
    pub first_page_2: unsafe fn(*const CodeLargeObjectSpace) -> *const LargePage,
    pub last_page_2: unsafe fn(*const CodeLargeObjectSpace) -> *const MutablePage,
    pub memory_chunk_list: unsafe fn(*mut CodeLargeObjectSpace) -> *mut List<MutablePage>,
    pub InitializePage: unsafe fn(*mut CodeLargeObjectSpace, *mut MutablePage) -> *mut NormalPage,
    pub NotifyBlackAreaCreated: unsafe fn(*mut CodeLargeObjectSpace, usize),
    pub NotifyBlackAreaDestroyed: unsafe fn(*mut CodeLargeObjectSpace, usize),
    pub AddPage: unsafe fn(*mut CodeLargeObjectSpace, *mut LargePage, usize),
    pub RemovePage: unsafe fn(*mut CodeLargeObjectSpace, *mut LargePage),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeLargeObjectSpace {
    pub base: OldLargeObjectSpace,
}

pub static CodeLargeObjectSpace_VTABLE: rt::Const<(rt::VTable<CodeLargeObjectSpace_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CodeLargeObjectSpace_vtable {
            CommittedMemory: |p0| unsafe { BaseSpace::CommittedMemory(p0 as *const BaseSpace) },
            CommittedPhysicalMemory: |p0| unsafe {
                LargeObjectSpace::CommittedPhysicalMemory(p0 as *const LargeObjectSpace)
            },
            Size: |p0| unsafe { LargeObjectSpace::Size(p0 as *const LargeObjectSpace) },
            destroy: CodeLargeObjectSpace::dtor,
            delete: |p0| unsafe {
                CodeLargeObjectSpace::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            SizeOfObjects: |p0| unsafe { LargeObjectSpace::SizeOfObjects(p0 as *const LargeObjectSpace) },
            Available: |p0| unsafe { LargeObjectSpace::Available(p0 as *const LargeObjectSpace) },
            GetObjectIterator: |p0, p1| unsafe { LargeObjectSpace::GetObjectIterator(p0 as *mut LargeObjectSpace, p1) },
            first_page: |p0| unsafe { LargeObjectSpace::first_page(p0 as *mut LargeObjectSpace) },
            last_page: |p0| unsafe { Space::last_page(p0 as *mut Space) },
            first_page_2: |p0| unsafe { LargeObjectSpace::first_page_const(p0 as *const LargeObjectSpace) },
            last_page_2: |p0| unsafe { Space::last_page_const(p0 as *const Space) },
            memory_chunk_list: |p0| unsafe { Space::memory_chunk_list(p0 as *mut Space) },
            InitializePage: |p0, p1| unsafe { Space::InitializePage(p0 as *mut Space, p1) },
            NotifyBlackAreaCreated: |p0, p1| unsafe { Space::NotifyBlackAreaCreated(p0 as *mut Space, p1) },
            NotifyBlackAreaDestroyed: |p0, p1| unsafe { Space::NotifyBlackAreaDestroyed(p0 as *mut Space, p1) },
            AddPage: CodeLargeObjectSpace::AddPage,
            RemovePage: CodeLargeObjectSpace::RemovePage,
        },
    },));

impl CodeLargeObjectSpace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { OldLargeObjectSpace::dtor(this as *mut OldLargeObjectSpace); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpaceObjectIterator {
    pub base: ObjectIterator,
    pub current_: *mut LargePage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LargeObjectSpaceObjectIterator_vtable {
    pub destroy: unsafe fn(*mut LargeObjectSpaceObjectIterator),
    pub delete: unsafe fn(*mut LargeObjectSpaceObjectIterator),
    pub Next: unsafe fn(*mut LargeObjectSpaceObjectIterator) -> Tagged_HeapObject,
}

impl rt::Destroy for LargeObjectSpaceObjectIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut LargeObjectSpaceObjectIterator) { LargeObjectSpaceObjectIterator::dtor(this) }
}

pub static LargeObjectSpaceObjectIterator_VTABLE: rt::Const<(rt::VTable<LargeObjectSpaceObjectIterator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LargeObjectSpaceObjectIterator_vtable {
            destroy: LargeObjectSpaceObjectIterator::dtor,
            delete: |p0| unsafe {
                LargeObjectSpaceObjectIterator::dtor(p0);
                Malloced::op_delete(p0 as *mut rt::c_void);
            },
            Next: LargeObjectSpaceObjectIterator::Next,
        },
    },));

impl LargeObjectSpaceObjectIterator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ObjectIterator::dtor(this as *mut ObjectIterator); }
}
