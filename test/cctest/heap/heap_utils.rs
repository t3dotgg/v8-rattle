// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/heap/heap-utils.cc, test/cctest/heap/heap-utils.h

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_platform::{
    BlockingType, HighAllocationThroughputObserver, PageAllocator, Platform, Task, TaskPriority, TaskRunner,
    Task_vtable, ThreadIsolatedAllocator, TracingController, task_priority,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, __Cr_unique_ptr_Task_abff1, op_eq, unique_ptr_IdleTask, unique_ptr_JobHandle,
    unique_ptr_ScopedBlockingCall, unique_ptr_ScopedBoostablePriority,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{vector_i32, vector_unique_ptr_Task, vector_vector_i32};
use crate::lib::source_location::source_location;
use crate::opaque::{ClearFreedMemoryModeTag, PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::base::flags::Flags;
use crate::src::base::iterator::base_Reversed_T_104_3096f;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationHint, AllocationType, NEW_SPACE, OLD_SPACE, allocation_type, garbage_collection_reason,
    garbage_collector, kMaxRegularHeapObjectSize, kTaggedSize,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::{DirectHandle, DirectHandleVector};
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::free_list::FreeListCategory;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{GCFlag, Heap, complete_sweeping_reason, gc_flag, heap_sweeping_forced_finalization_mode};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::heap::safepoint::{IsolateSafepointScope, SafepointScope, kGlobalSafepointForSharedSpaceIsolate};
use crate::src::heap::spaces::{PageIteratorImpl, Space, Space_vtable};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Object, internal_Tagged_c3d49};
use crate::test_::cctest::cctest::{CcTest, TestPlatform};
use crate::test_::cctest::copies::lib::source_location::{
    __Cr_source_location___impl_value_9762d, __Cr_source_location___impl_value_9f61b,
    __Cr_source_location___impl_value_ba148,
};

pub unsafe fn SealCurrentObjects(heap: *mut Heap) {
    // If you see this check failing, disable the flag at the start of your test:
    // v8_flags.stress_concurrent_allocation.Set(false);
    // Background thread allocating concurrently interferes with this function.
    rt::check!(
        !(*v8_flags.p()).stress_concurrent_allocation.to_bool(),
        V8_Fatal,
        c"!v8_flags.stress_concurrent_allocation"
    );
    InvokeMajorGC(heap);
    InvokeMajorGC(heap);
    Heap::EnsureSweepingCompleted(
        heap,
        heap_sweeping_forced_finalization_mode::kV8Only,
        complete_sweeping_reason::kTesting,
    );
    Heap::FreeMainThreadLinearAllocationAreas(heap);
    let range_1 = Heap::old_space(heap);
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.internal_op_ne_T_const_55b61(end_1) {
        let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
        NormalPage::MarkNeverAllocateForTesting(page);
        PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
    }
}

pub unsafe fn FixedArrayLenFromSize(size: i32) -> i32 {
    (size.wrapping_sub(FixedArray::OffsetOfDataStart_FixedArray()) / kTaggedSize).min(FixedArray::kMaxRegularLength)
}

pub unsafe fn CreatePadding(
    heap: *mut Heap,
    padding_size: i32,
    allocation: AllocationType,
    out_handles: *mut DirectHandleVector<FixedArray>,
    object_size: i32,
) {
    let isolate = Heap::isolate(heap);
    let mut allocate_memory: i32 = 0;
    let mut length: i32 = 0;
    let mut free_memory = padding_size;
    Heap::FreeMainThreadLinearAllocationAreas(heap);
    if allocation == allocation_type::kOld {
        let this_1 = Heap::old_space(heap) as *const PagedSpaceBase;
        let overall_free_memory = PagedSpaceBase::Available(this_1) as i32;
        rt::check!(
            padding_size <= overall_free_memory || overall_free_memory == 0,
            V8_Fatal,
            c"padding_size <= overall_free_memory || overall_free_memory == 0"
        );
    } else {
        let this_2 = Heap::new_space(heap) as *const Space;
        let overall_free_memory = ((**(this_2 as *const *const Space_vtable)).Available)(this_2) as i32;
        rt::check!(
            padding_size <= overall_free_memory || overall_free_memory == 0,
            V8_Fatal,
            c"padding_size <= overall_free_memory || overall_free_memory == 0"
        );
    }
    while free_memory > 0 {
        if free_memory > object_size {
            allocate_memory = object_size;
            length = FixedArrayLenFromSize(allocate_memory);
        } else {
            allocate_memory = free_memory;
            length = FixedArrayLenFromSize(allocate_memory);
            if length <= 0 {
                // Not enough room to create another FixedArray, so create a filler.
                if allocation == allocation_type::kOld {
                    let old_space = IsolateData::old_allocation_info(Isolate::isolate_data(Heap::isolate(heap)));
                    Heap::CreateFillerObjectAt(
                        heap,
                        LinearAllocationArea::top(old_space),
                        free_memory,
                        StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                        __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
                    );
                } else {
                    let new_space = IsolateData::new_allocation_info(Isolate::isolate_data(Heap::isolate(heap)));
                    Heap::CreateFillerObjectAt(
                        heap,
                        LinearAllocationArea::top(new_space),
                        free_memory,
                        StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
                        __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
                    );
                }
                break;
            }
        }
        let array = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            length as u32,
            allocation,
            AllocationHint::new(),
        );
        if !out_handles.is_null() {
            DirectHandleVector::<FixedArray>::push_back(
                out_handles,
                DirectHandle::<FixedArray>::internal_new_T_674_f08ef(array),
            );
        }
        rt::check!((allocation == allocation_type::kYoung && {
            let this_3 = Heap::new_space(heap) as *const NewSpace;
            ((**(this_3 as *const *const NewSpace_vtable)).Contains)(this_3, rt::same_bytes(array.internal_op_deref_const_a21ff().base))
        }) || (allocation == allocation_type::kOld && Heap::InOldSpace(heap, Tagged_Object::new_TaggedImpl_1_usize(array.internal_op_deref_const_a21ff().base.base))) || FlagValues::single_generation.to_bool(), V8_Fatal, c"(allocation == AllocationType::kYoung && heap->new_space()->Contains(*array)) || (allocation == AllocationType::kOld && heap->InOldSpace(*array)) || v8_flags.single_generation");
        free_memory = free_memory
            .wrapping_sub(HeapObject::Size(array.internal_op_arrow_const_e867b().op_arrow() as *const HeapObject));
    }
    Heap::FreeMainThreadLinearAllocationAreas(heap);
}

pub unsafe fn FillPageInPagedSpace(page: *mut NormalPage, out_handles: *mut DirectHandleVector<FixedArray>) {
    let heap = BasePage::heap(page as *const BasePage);
    let isolate = Heap::isolate(heap);
    rt::local!(safepoint_scope, SafepointScope);
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
        safepoint_scope,
        isolate,
        kGlobalSafepointForSharedSpaceIsolate,
    );
    let _safepoint_scope = rt::guard(safepoint_scope);
    let paged_space = MutablePage::owner(page as *const MutablePage) as *mut PagedSpaceBase;
    Heap::FreeLinearAllocationAreas(heap);
    rt::local!(no_observers_scope, PauseAllocationObserversScope);
    PauseAllocationObserversScope::ctor(no_observers_scope, heap);
    let _no_observers_scope = rt::guard(no_observers_scope);
    let epoch = GCTracer::CurrentEpoch(Heap::tracer(heap));
    let mut begin_1 = PagedSpaceBase::begin(paged_space);
    let end_1 = PagedSpaceBase::end(paged_space);
    while begin_1.internal_op_ne_T_const_55b61(end_1) {
        let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
        if p != page {
            PagedSpaceBase::UnlinkFreeListCategories(paged_space, p);
        }
        PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
    }
    // If min_block_size is larger than OFFSET_OF_DATA_START(FixedArray), all
    // blocks in the free list can be used to allocate a fixed array. This
    // guarantees that we can fill the whole page.
    let mut available_sizes = vector_i32::new();
    let _available_sizes = rt::guard(&raw mut available_sizes);
    // Collect all free list block sizes
    NormalPage::internal_ForAllFreeListCategories_Lambda_Lambda_38_35181(
        page,
        FillPageInPagedSpace_Lambda_128 { available_sizes: &raw mut available_sizes },
    );
    // Allocate as many max size arrays as possible, while making sure not to
    // leave behind a block too small to fit a FixedArray.
    let max_array_length = FixedArrayLenFromSize(kMaxRegularHeapObjectSize);
    let mut i: usize = 0;
    while i < vector_i32::size(&raw const available_sizes) {
        let mut available_size = *vector_i32::op_index(&raw mut available_sizes, i);
        while available_size > kMaxRegularHeapObjectSize {
            let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    max_array_length as u32,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            if !out_handles.is_null() {
                DirectHandleVector::<FixedArray>::push_back(out_handles, fixed_array);
            }
            available_size = available_size.wrapping_sub(kMaxRegularHeapObjectSize);
        }
        i = i.wrapping_add(1);
    }
    Heap::FreeLinearAllocationAreas(heap);
    // Allocate FixedArrays in remaining free list blocks, from largest
    // category to smallest.
    let mut remaining_sizes = vector_vector_i32::new();
    let _remaining_sizes = rt::guard(&raw mut remaining_sizes);
    NormalPage::internal_ForAllFreeListCategories_Lambda_Lambda_38_9c1e7(
        page,
        FillPageInPagedSpace_Lambda_157 { remaining_sizes: &raw mut remaining_sizes },
    );
    let range_2 = base_Reversed_T_104_3096f::<vector_i32>(&raw mut remaining_sizes);
    let mut begin_2 = range_2.base_begin_const_9c209();
    let end_2 = range_2.base_end_const_3780d();
    while __Cr_op_ne_T_T_222_5f9c1::<vector_i32>(begin_2, end_2) {
        let sizes_in_category = begin_2.__Cr_op_deref_const_390b9() as *const vector_i32;
        for size in
            rt::values(vector_i32::begin_const(sizes_in_category).__i_, vector_i32::end_const(sizes_in_category).__i_)
        {
            let array_length = FixedArrayLenFromSize(size);
            let fixed_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    array_length as u32,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                ),
            );
            if !out_handles.is_null() {
                DirectHandleVector::<FixedArray>::push_back(out_handles, fixed_array);
            }
        }
        reverse_iterator::<__wrap_iter<*mut vector_i32>>::__Cr_op_inc_993af(&raw mut begin_2);
    }
    let mut begin_4 = PagedSpaceBase::begin(paged_space);
    let end_4 = PagedSpaceBase::end(paged_space);
    while begin_4.internal_op_ne_T_const_55b61(end_4) {
        let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_4);
        if p != page {
            PagedSpaceBase::RelinkFreeListCategories(paged_space, p);
        }
        PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_4);
    }
    // Allocations in this method should not require a GC.
    let _cmp = base_CmpEQImpl_T_T_424_88ed3(epoch, GCTracer::CurrentEpoch(Heap::tracer(heap)));
    rt::check!(_cmp, V8_Fatal, c"epoch == heap->tracer()->CurrentEpoch()");
    Heap::FreeLinearAllocationAreas(heap);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpace_Lambda_128 {
    pub available_sizes: *mut vector_i32,
}

impl FillPageInPagedSpace_Lambda_128 {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FreeListCategory::internal_IterateNodesForTesting_Lambda_Lambda_86_a4ff3(
            category,
            FillPageInPagedSpace_Lambda_call_Lambda_130 { available_sizes: (*this).available_sizes },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpace_Lambda_call_Lambda_130 {
    pub available_sizes: *mut vector_i32,
}

impl FillPageInPagedSpace_Lambda_call_Lambda_130 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject>) {
        let node_size = FreeSpace::Size(node.op_arrow());
        if node_size >= kMaxRegularHeapObjectSize {
            vector_i32::__Cr_push_back_T_7444b((*this).available_sizes, node_size);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpace_Lambda_157 {
    pub remaining_sizes: *mut vector_vector_i32,
}

impl FillPageInPagedSpace_Lambda_157 {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        vector_vector_i32::__Cr_push_back_T_5c91b((*this).remaining_sizes, &mut rt::scoped(vector_i32::new()).0);
        let sizes_in_category = vector_vector_i32::op_index(
            (*this).remaining_sizes,
            vector_vector_i32::size((*this).remaining_sizes).wrapping_sub(1),
        );
        FreeListCategory::internal_IterateNodesForTesting_Lambda_Lambda_86_b650e(
            category,
            FillPageInPagedSpace_Lambda_call_Lambda_162 { sizes_in_category },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpace_Lambda_call_Lambda_162 {
    pub sizes_in_category: *mut vector_i32,
}

impl FillPageInPagedSpace_Lambda_call_Lambda_162 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject>) {
        let node_size = FreeSpace::Size(node.op_arrow());
        vector_i32::__Cr_push_back_T_7444b((*this).sizes_in_category, node_size);
    }
}

pub unsafe fn FillCurrentPageButNBytes(
    space: *mut SemiSpaceNewSpace,
    extra_bytes: i32,
    out_handles: *mut DirectHandleVector<FixedArray>,
) {
    Heap::FreeMainThreadLinearAllocationAreas(BaseSpace::heap(space as *const BaseSpace));
    rt::local!(pause_observers, PauseAllocationObserversScope);
    PauseAllocationObserversScope::ctor(pause_observers, BaseSpace::heap(space as *const BaseSpace));
    let _pause_observers = rt::guard(pause_observers);
    // We cannot rely on `space->limit()` to point to the end of the current page
    // in the case where inline allocations are disabled, it actually points to
    // the current allocation pointer.
    let space_remaining = SemiSpaceNewSpace::GetSpaceRemainingOnCurrentPageForTesting(space);
    rt::check!(space_remaining >= extra_bytes, V8_Fatal, c"space_remaining >= extra_bytes");
    let new_linear_size = space_remaining.wrapping_sub(extra_bytes);
    if new_linear_size == 0 {
        return;
    }
    CreatePadding(
        BaseSpace::heap(space as *const BaseSpace),
        space_remaining,
        allocation_type::kYoung,
        out_handles,
        kMaxRegularHeapObjectSize,
    );
    Heap::FreeMainThreadLinearAllocationAreas(BaseSpace::heap(space as *const BaseSpace));
}

pub unsafe fn FillCurrentPage(space: *mut NewSpace, out_handles: *mut DirectHandleVector<FixedArray>) {
    if (*v8_flags.p()).minor_ms.to_bool() {
        let top = Heap::NewSpaceTop(BaseSpace::heap(space as *const BaseSpace));
        Heap::FreeMainThreadLinearAllocationAreas(BaseSpace::heap(space as *const BaseSpace));
        rt::local!(pause_observers, PauseAllocationObserversScope);
        PauseAllocationObserversScope::ctor(pause_observers, BaseSpace::heap(space as *const BaseSpace));
        let _pause_observers = rt::guard(pause_observers);
        if top == kNullAddress {
            return;
        }
        let page = NormalPage::FromAllocationAreaAddress(top);
        Heap::EnsureSweepingCompleted(
            BaseSpace::heap(space as *const BaseSpace),
            heap_sweeping_forced_finalization_mode::kV8Only,
            complete_sweeping_reason::kTesting,
        );
        FillPageInPagedSpace(page, out_handles);
        Heap::FreeMainThreadLinearAllocationAreas(BaseSpace::heap(space as *const BaseSpace));
    } else {
        FillCurrentPageButNBytes(SemiSpaceNewSpace::From(space), 0, out_handles);
    }
}

/// Helper function that simulates many incremental marking steps until
/// marking is completed.
pub unsafe fn SimulateIncrementalMarking(heap: *mut Heap, force_completion: bool) {
    rt::check!((*v8_flags.p()).incremental_marking.to_bool(), V8_Fatal, c"v8_flags.incremental_marking");
    let marking = Heap::incremental_marking(heap);
    if Heap::sweeping_in_progress(heap) {
        rt::local!(scope, IsolateSafepointScope);
        IsolateSafepointScope::ctor(scope, heap);
        let _scope = rt::guard(scope);
        Heap::EnsureSweepingCompleted(
            heap,
            heap_sweeping_forced_finalization_mode::kV8Only,
            complete_sweeping_reason::kTesting,
        );
    }
    if IncrementalMarking::IsMinorMarking(marking) {
        // If minor incremental marking is running, we need to finalize it first
        // because of the AdvanceForTesting call in this function which is currently
        // only possible for MajorMC.
        Heap::CollectGarbage(
            heap,
            NEW_SPACE,
            garbage_collection_reason::kFinalizeMinorMSForMajorGC,
            kNoGCCallbackFlags,
            StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
            StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
        );
    }
    if IncrementalMarking::IsStopped(marking) {
        Heap::StartIncrementalMarking(
            heap,
            Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags),
            garbage_collection_reason::kTesting,
            kNoGCCallbackFlags,
            garbage_collector::MARK_COMPACTOR,
            c"missing reason".as_ptr(),
        );
    }
    rt::check!(IncrementalMarking::IsMarking(marking), V8_Fatal, c"marking->IsMarking()");
    if !force_completion {
        return;
    }
    rt::local!(scope, SafepointScope);
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
        scope,
        Heap::isolate(heap),
        kGlobalSafepointForSharedSpaceIsolate,
    );
    let _scope_2 = rt::guard(scope);
    MarkingBarrier::PublishAll(heap);
    IncrementalMarking::MarkRootsForTesting(marking);
    while !IncrementalMarking::IsMajorMarkingComplete(marking) {
        IncrementalMarking::AdvanceForTesting(marking, SimulateIncrementalMarking_kStepSize, usize::MAX);
    }
}

pub const SimulateIncrementalMarking_kStepSize: TimeDelta = TimeDelta { delta_: 100000 };

/// Helper function that simulates a full old-space in the heap.
pub unsafe fn SimulateFullSpace(space: *mut PagedSpace) {
    let heap = BaseSpace::heap(space as *const BaseSpace);
    rt::local!(safepoint_scope, SafepointScope);
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
        safepoint_scope,
        Heap::isolate(heap),
        kGlobalSafepointForSharedSpaceIsolate,
    );
    let _safepoint_scope = rt::guard(safepoint_scope);
    Heap::FreeLinearAllocationAreas(heap);
    // If you see this check failing, disable the flag at the start of your test:
    // v8_flags.stress_concurrent_allocation.Set(false);
    // Background thread allocating concurrently interferes with this function.
    rt::check!(
        !(*v8_flags.p()).stress_concurrent_allocation.to_bool(),
        V8_Fatal,
        c"!v8_flags.stress_concurrent_allocation"
    );
    if Heap::sweeping_in_progress(BaseSpace::heap(space as *const BaseSpace)) {
        Heap::EnsureSweepingCompleted(
            BaseSpace::heap(space as *const BaseSpace),
            heap_sweeping_forced_finalization_mode::kV8Only,
            complete_sweeping_reason::kTesting,
        );
    }
    PagedSpaceBase::ResetFreeList(space as *mut PagedSpaceBase);
}

pub unsafe fn AbandonCurrentlyFreeMemory(space: *mut PagedSpace) {
    let heap = BaseSpace::heap(space as *const BaseSpace);
    rt::local!(safepoint_scope, SafepointScope);
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
        safepoint_scope,
        Heap::isolate(heap),
        kGlobalSafepointForSharedSpaceIsolate,
    );
    let _safepoint_scope = rt::guard(safepoint_scope);
    Heap::FreeLinearAllocationAreas(heap);
    let mut begin_1 = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(space as *mut PagedSpaceBase);
    while begin_1.internal_op_ne_T_const_55b61(end_1) {
        let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
        NormalPage::MarkNeverAllocateForTesting(page);
        PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
    }
}

pub unsafe fn InvokeMajorGC(heap: *mut Heap) {
    Heap::CollectGarbage(
        heap,
        OLD_SPACE,
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
        StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
        StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
    );
}

pub unsafe fn InvokeMajorGC_GCFlag(heap: *mut Heap, gc_flag: GCFlag) {
    Heap::CollectAllGarbage(
        heap,
        Flags::<u8, u8>::base_new_T_a7beb(gc_flag),
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
        StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
    );
}

pub unsafe fn InvokeMinorGC(heap: *mut Heap) {
    Heap::CollectGarbage(
        heap,
        NEW_SPACE,
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
        StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
        StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
    );
}

pub unsafe fn InvokeAtomicMajorGC(heap: *mut Heap) {
    Heap::PreciseCollectAllGarbage(
        heap,
        Flags::<u8, u8>::base_new_T_a7beb(gc_flag::kNoFlags),
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
    );
    if Heap::sweeping_in_progress(heap) {
        Heap::EnsureSweepingCompleted(
            heap,
            heap_sweeping_forced_finalization_mode::kUnifiedHeap,
            complete_sweeping_reason::kTesting,
        );
    }
}

pub unsafe fn InvokeAtomicMinorGC(heap: *mut Heap) {
    InvokeMinorGC(heap);
    if Heap::sweeping_in_progress(heap) {
        Heap::EnsureSweepingCompleted(
            heap,
            heap_sweeping_forced_finalization_mode::kUnifiedHeap,
            complete_sweeping_reason::kTesting,
        );
    }
}

pub unsafe fn InvokeMemoryReducingMajorGCs(heap: *mut Heap) {
    Heap::CollectAllAvailableGarbage(heap, garbage_collection_reason::kTesting);
}

pub unsafe fn CollectSharedGarbage(heap: *mut Heap) {
    Heap::CollectGarbageShared(heap, Heap::main_thread_local_heap(heap), garbage_collection_reason::kTesting);
}

pub unsafe fn EmptyNewSpaceUsingGC(heap: *mut Heap) { InvokeMajorGC(heap); }

pub unsafe fn ForceEvacuationCandidate(page: *mut NormalPage) {
    let isolate = Heap::isolate(BaseSpace::heap(MutablePage::owner(page as *const MutablePage) as *const BaseSpace));
    rt::local!(safepoint, SafepointScope);
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
        safepoint,
        isolate,
        kGlobalSafepointForSharedSpaceIsolate,
    );
    let _safepoint = rt::guard(safepoint);
    rt::check!(
        (*v8_flags.p()).manual_evacuation_candidates_selection.to_bool(),
        V8_Fatal,
        c"v8_flags.manual_evacuation_candidates_selection"
    );
    BasePage::set_forced_evacuation_candidate_for_testing(page as *mut BasePage, true);
    Heap::FreeLinearAllocationAreas(
        BaseSpace::heap(MutablePage::owner(page as *const MutablePage) as *const BaseSpace),
    );
}

pub unsafe fn InCorrectGeneration(object: Tagged_HeapObject) -> bool {
    if FlagValues::single_generation.to_bool() {
        !HeapLayout::InYoungGeneration_Tagged_HeapObject(object)
    } else {
        HeapLayout::InYoungGeneration_Tagged_HeapObject(object)
    }
}

pub unsafe fn GrowNewSpaceToMaximumCapacity(heap: *mut Heap) {
    rt::local!(scope, IsolateSafepointScope);
    IsolateSafepointScope::ctor(scope, heap);
    let _scope = rt::guard(scope);
    let this_1 = Heap::new_space(heap);
    ((**(this_1 as *const *const NewSpace_vtable)).GrowToMaximumCapacityForTesting)(this_1);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner_vtable {
    pub IdleTasksEnabled: unsafe fn(*mut MockTaskRunner) -> bool,
    pub NonNestableTasksEnabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub NonNestableDelayedTasksEnabled: unsafe fn(*const MockTaskRunner) -> bool,
    pub destroy: unsafe fn(*mut MockTaskRunner),
    pub delete: unsafe fn(*mut MockTaskRunner),
    pub PostTaskImpl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub PostNonNestableTaskImpl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
    pub PostDelayedTaskImpl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostNonNestableDelayedTaskImpl: unsafe fn(*mut MockTaskRunner, usize, f64, *const SourceLocation),
    pub PostIdleTaskImpl: unsafe fn(*mut MockTaskRunner, usize, *const SourceLocation),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockTaskRunner {
    pub base: TaskRunner,
    pub delay_: f64,
    pub task_: __Cr_unique_ptr_Task_abff1,
}

pub static MockTaskRunner_VTABLE: rt::Const<(rt::VTable<MockTaskRunner_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockTaskRunner_vtable {
        IdleTasksEnabled: MockTaskRunner::IdleTasksEnabled,
        NonNestableTasksEnabled: MockTaskRunner::NonNestableTasksEnabled,
        NonNestableDelayedTasksEnabled: MockTaskRunner::NonNestableDelayedTasksEnabled,
        destroy: MockTaskRunner::dtor,
        delete: |p0| unsafe {
            MockTaskRunner::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        PostTaskImpl: |p0, p1, p2| unsafe { MockTaskRunner::PostTaskImpl(p0, rt::same_bytes(p1), p2) },
        PostNonNestableTaskImpl: |p0, p1, p2| unsafe {
            MockTaskRunner::PostNonNestableTaskImpl(p0, rt::same_bytes(p1), p2)
        },
        PostDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::PostDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostNonNestableDelayedTaskImpl: |p0, p1, p2, p3| unsafe {
            MockTaskRunner::PostNonNestableDelayedTaskImpl(p0, rt::same_bytes(p1), p2, p3)
        },
        PostIdleTaskImpl: |p0, p1, p2| unsafe { MockTaskRunner::PostIdleTaskImpl(p0, rt::same_bytes(p1), p2) },
    },
},));

impl MockTaskRunner {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TaskRunner::new(), delay_: -1.0, task_: __Cr_unique_ptr_Task_abff1::new_157() };
        this.base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const MockTaskRunner_VTABLE.0.0.slots as *const rt::Table;
        __Cr_unique_ptr_Task_abff1::__Cr_dtor_82e25(&raw mut (*this).task_);
        TaskRunner::dtor(this as *mut TaskRunner);
    }

    #[inline]
    pub unsafe fn PostTaskImpl(this: *mut Self, mut task: __Cr_unique_ptr_Task_abff1, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        __Cr_unique_ptr_Task_abff1::__Cr_op_assign_unique_ptr_Task_ref_7f4da(&raw mut (*this).task_, &raw mut task);
    }

    #[inline]
    pub unsafe fn PostNonNestableTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        TaskRunner::PostTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ba148.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        (*this).delay_ = delay_in_seconds;
        TaskRunner::PostTask(
            this as *mut TaskRunner,
            __Cr_unique_ptr_Task_abff1::new(&raw mut task),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9762d.p() }),
        );
    }

    #[inline]
    pub unsafe fn PostNonNestableDelayedTaskImpl(
        this: *mut Self,
        mut task: __Cr_unique_ptr_Task_abff1,
        delay_in_seconds: f64,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        Self::PostDelayedTaskImpl(this, __Cr_unique_ptr_Task_abff1::new(&raw mut task), delay_in_seconds, location);
    }

    #[inline]
    pub unsafe fn PostIdleTaskImpl(this: *mut Self, mut task: unique_ptr_IdleTask, location: *const SourceLocation) {
        let _task = rt::guard(&raw mut task);
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn NonNestableTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn NonNestableDelayedTasksEnabled(this: *const Self) -> bool { true }

    #[inline]
    pub unsafe fn PendingTask(this: *mut Self) -> bool {
        !op_eq::<Task, __Cr_default_delete_b7b17<Task>>((*this).task_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn Delay(this: *mut Self) -> f64 { (*this).delay_ }

    #[inline]
    pub unsafe fn PerformTask(this: *mut Self) {
        let mut task = __Cr_unique_ptr_Task_abff1::new(&raw mut (*this).task_);
        let _task = rt::guard(&raw mut task);
        let this_1 = task.op_arrow();
        ((**(this_1 as *const *const Task_vtable)).Run)(this_1);
    }
}

impl MockPlatform {
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut TestPlatform) = TestPlatform::new();
        (*this).base.base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        (*this).taskrunner_ =
            shared_ptr::<MockTaskRunner, *mut MockTaskRunner>::__Cr_new_MockTaskRunner_0_MockTaskRunner_ptr_300_9d622(
                rt::new_at(rt::operator_new(size_of::<MockTaskRunner>()) as *mut MockTaskRunner, MockTaskRunner::new()),
            );
        (*this).worker_tasks_ = vector_unique_ptr_Task::new();
    }

    pub unsafe fn GetForegroundTaskRunner(
        this: *mut Self,
        isolate: *mut crate::include::v8_isolate::Isolate,
        p2: TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner> {
        shared_ptr::<TaskRunner, *mut TaskRunner>::__Cr_new_T_407_d4e4d::<MockTaskRunner>((*this).taskrunner_)
    }

    pub unsafe fn PendingTask(this: *mut Self) -> bool { MockTaskRunner::PendingTask((*this).taskrunner_.op_arrow()) }

    pub unsafe fn PerformTask(this: *mut Self) { MockTaskRunner::PerformTask((*this).taskrunner_.op_arrow()); }

    pub unsafe fn Delay(this: *mut Self) -> f64 { MockTaskRunner::Delay((*this).taskrunner_.op_arrow()) }
}

impl ManualGCScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).flag_concurrent_marking_ = (*v8_flags.p()).concurrent_marking.to_bool();
        (*this).flag_concurrent_sweeping_ = (*v8_flags.p()).concurrent_sweeping.to_bool();
        (*this).flag_concurrent_minor_ms_marking_ = (*v8_flags.p()).concurrent_minor_ms_marking.to_bool();
        (*this).flag_stress_concurrent_allocation_ = (*v8_flags.p()).stress_concurrent_allocation.to_bool();
        (*this).flag_stress_incremental_marking_ = (*v8_flags.p()).stress_incremental_marking.to_bool();
        (*this).flag_parallel_marking_ = (*v8_flags.p()).parallel_marking.to_bool();
        (*this).flag_detect_ineffective_gcs_near_heap_limit_ =
            (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit.to_bool();
        (*this).flag_cppheap_concurrent_marking_ = (*v8_flags.p()).cppheap_concurrent_marking.to_bool();
        // Some tests run threaded (back-to-back) and thus the GC may already be
        // running by the time a ManualGCScope is created. Finalizing existing marking
        // prevents any undefined/unexpected behavior.
        if !isolate.is_null() {
            let heap = Isolate::heap(isolate);
            if IncrementalMarking::IsMarking(Heap::incremental_marking(heap)) {
                InvokeAtomicMajorGC(heap);
            }
        }
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).concurrent_marking, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).concurrent_sweeping, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).concurrent_minor_ms_marking, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_incremental_marking, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        // Parallel marking has a dependency on concurrent marking.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).parallel_marking, false);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit, false);
        // CppHeap concurrent marking has a dependency on concurrent marking.
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).cppheap_concurrent_marking, false);
        if !(*this).isolate_.is_null() {
            CppHeap::UpdateGCCapabilitiesFromFlagsForTesting(CppHeap::From(Heap::cpp_heap(Isolate::heap(
                (*this).isolate_,
            ))));
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).concurrent_marking, (*this).flag_concurrent_marking_);
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).concurrent_sweeping, (*this).flag_concurrent_sweeping_);
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).concurrent_minor_ms_marking,
            (*this).flag_concurrent_minor_ms_marking_,
        );
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).stress_concurrent_allocation,
            (*this).flag_stress_concurrent_allocation_,
        );
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).stress_incremental_marking,
            (*this).flag_stress_incremental_marking_,
        );
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).parallel_marking, (*this).flag_parallel_marking_);
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit,
            (*this).flag_detect_ineffective_gcs_near_heap_limit_,
        );
        FlagValue::<bool>::Set_bool(
            &raw mut (*v8_flags.p()).cppheap_concurrent_marking,
            (*this).flag_cppheap_concurrent_marking_,
        );
        if !(*this).isolate_.is_null() {
            CppHeap::UpdateGCCapabilitiesFromFlagsForTesting(CppHeap::From(Heap::cpp_heap(Isolate::heap(
                (*this).isolate_,
            ))));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualEvacuationCandidatesSelectionScope {
    pub _empty: u8,
}

impl rt::Destroy for ManualEvacuationCandidatesSelectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManualEvacuationCandidatesSelectionScope) {
        ManualEvacuationCandidatesSelectionScope::dtor(this)
    }
}

impl ManualEvacuationCandidatesSelectionScope {
    /// Marking a page as an evacuation candidate update the page flags which may
    /// race with reading the page flag during concurrent marking.
    #[inline]
    pub unsafe fn new(p1: *mut ManualGCScope) -> Self {
        let this = Self { _empty: 0 };
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).manual_evacuation_candidates_selection, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).manual_evacuation_candidates_selection, false);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform {
    pub base: TestPlatform,
    pub taskrunner_: shared_ptr<MockTaskRunner, *mut MockTaskRunner>,
    pub worker_tasks_: vector_unique_ptr_Task,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MockPlatform_vtable {
    pub destroy: unsafe fn(*mut MockPlatform),
    pub delete: unsafe fn(*mut MockPlatform),
    pub GetPageAllocator: unsafe fn(*mut MockPlatform) -> *mut PageAllocator,
    pub GetThreadIsolatedAllocator: unsafe fn(*mut MockPlatform) -> *mut ThreadIsolatedAllocator,
    pub GetZeroSegmentSize: unsafe fn(*mut MockPlatform) -> usize,
    pub OnCriticalMemoryPressure: unsafe fn(*mut MockPlatform),
    pub NumberOfWorkerThreads: unsafe fn(*mut MockPlatform) -> i32,
    pub GetForegroundTaskRunner: unsafe fn(
        *mut MockPlatform,
        *mut crate::include::v8_isolate::Isolate,
        TaskPriority,
    ) -> shared_ptr<TaskRunner, *mut TaskRunner>,
    pub IdleTasksEnabled: unsafe fn(*mut MockPlatform, *mut crate::include::v8_isolate::Isolate) -> bool,
    pub CreateBoostablePriorityScope: unsafe fn(*mut MockPlatform) -> unique_ptr_ScopedBoostablePriority,
    pub CreateBlockingScope: unsafe fn(*mut MockPlatform, BlockingType) -> unique_ptr_ScopedBlockingCall,
    pub MonotonicallyIncreasingTime: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMilliseconds: unsafe fn(*mut MockPlatform) -> isize,
    pub CurrentClockTimeMillis: unsafe fn(*mut MockPlatform) -> f64,
    pub CurrentClockTimeMillisecondsHighResolution: unsafe fn(*mut MockPlatform) -> f64,
    pub GetStackTracePrinter: unsafe fn(*mut MockPlatform) -> Option<unsafe fn()>,
    pub GetTracingController: unsafe fn(*mut MockPlatform) -> *mut TracingController,
    pub DumpWithoutCrashing: unsafe fn(*mut MockPlatform),
    pub GetHighAllocationThroughputObserver: unsafe fn(*mut MockPlatform) -> *mut HighAllocationThroughputObserver,
    pub CreateJobImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation) -> unique_ptr_JobHandle,
    pub PostTaskOnWorkerThreadImpl: unsafe fn(*mut MockPlatform, TaskPriority, usize, *const SourceLocation),
    pub PostDelayedTaskOnWorkerThreadImpl:
        unsafe fn(*mut MockPlatform, TaskPriority, usize, f64, *const SourceLocation),
}

pub static MockPlatform_VTABLE: rt::Const<(rt::VTable<MockPlatform_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MockPlatform_vtable {
        destroy: MockPlatform::dtor,
        delete: |p0| unsafe {
            MockPlatform::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        GetPageAllocator: |p0| unsafe { TestPlatform::GetPageAllocator(p0 as *mut TestPlatform) },
        GetThreadIsolatedAllocator: |p0| unsafe { TestPlatform::GetThreadIsolatedAllocator(p0 as *mut TestPlatform) },
        GetZeroSegmentSize: |p0| unsafe { Platform::GetZeroSegmentSize(p0 as *mut Platform) },
        OnCriticalMemoryPressure: |p0| unsafe { TestPlatform::OnCriticalMemoryPressure(p0 as *mut TestPlatform) },
        NumberOfWorkerThreads: |p0| unsafe { TestPlatform::NumberOfWorkerThreads(p0 as *mut TestPlatform) },
        GetForegroundTaskRunner: MockPlatform::GetForegroundTaskRunner,
        IdleTasksEnabled: MockPlatform::IdleTasksEnabled,
        CreateBoostablePriorityScope: |p0| unsafe { Platform::CreateBoostablePriorityScope(p0 as *mut Platform) },
        CreateBlockingScope: |p0, p1| unsafe { Platform::CreateBlockingScope(p0 as *mut Platform, p1) },
        MonotonicallyIncreasingTime: |p0| unsafe { TestPlatform::MonotonicallyIncreasingTime(p0 as *mut TestPlatform) },
        CurrentClockTimeMilliseconds: |p0| unsafe { Platform::CurrentClockTimeMilliseconds(p0 as *mut Platform) },
        CurrentClockTimeMillis: |p0| unsafe { TestPlatform::CurrentClockTimeMillis(p0 as *mut TestPlatform) },
        CurrentClockTimeMillisecondsHighResolution: |p0| unsafe {
            Platform::CurrentClockTimeMillisecondsHighResolution(p0 as *mut Platform)
        },
        GetStackTracePrinter: |p0| unsafe { Platform::GetStackTracePrinter(p0 as *mut Platform) },
        GetTracingController: |p0| unsafe { TestPlatform::GetTracingController(p0 as *mut TestPlatform) },
        DumpWithoutCrashing: |p0| unsafe { Platform::DumpWithoutCrashing(p0 as *mut Platform) },
        GetHighAllocationThroughputObserver: |p0| unsafe {
            Platform::GetHighAllocationThroughputObserver(p0 as *mut Platform)
        },
        CreateJobImpl: |p0, p1, p2, p3| unsafe {
            TestPlatform::CreateJobImpl(p0 as *mut TestPlatform, p1, rt::same_bytes(p2), p3)
        },
        PostTaskOnWorkerThreadImpl: |p0, p1, p2, p3| unsafe {
            MockPlatform::PostTaskOnWorkerThreadImpl(p0, p1, rt::same_bytes(p2), p3)
        },
        PostDelayedTaskOnWorkerThreadImpl: |p0, p1, p2, p3, p4| unsafe {
            TestPlatform::PostDelayedTaskOnWorkerThreadImpl(p0 as *mut TestPlatform, p1, rt::same_bytes(p2), p3, p4)
        },
    },
},));

impl MockPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const MockPlatform_VTABLE.0.0.slots as *const rt::Table;
        for task in rt::each(
            vector_unique_ptr_Task::begin(&raw mut (*this).worker_tasks_).__i_,
            vector_unique_ptr_Task::end(&raw mut (*this).worker_tasks_).__i_,
        ) {
            Platform::PostTaskOnWorkerThread(
                CcTest::default_platform(),
                task_priority::kUserVisible,
                __Cr_unique_ptr_Task_abff1::new(task),
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9f61b.p() }),
            );
        }
        vector_unique_ptr_Task::__Cr_clear_b990c(&raw mut (*this).worker_tasks_);
        vector_unique_ptr_Task::__Cr_dtor_e2099(&raw mut (*this).worker_tasks_);
        shared_ptr::<MockTaskRunner, *mut MockTaskRunner>::dtor(&raw mut (*this).taskrunner_);
        TestPlatform::dtor(this as *mut TestPlatform);
    }

    #[inline]
    pub unsafe fn PostTaskOnWorkerThreadImpl(
        this: *mut Self,
        priority: TaskPriority,
        mut task: __Cr_unique_ptr_Task_abff1,
        location: *const SourceLocation,
    ) {
        let _task = rt::guard(&raw mut task);
        vector_unique_ptr_Task::__Cr_push_back_T_73067(&raw mut (*this).worker_tasks_, &raw mut task);
    }

    #[inline]
    pub unsafe fn IdleTasksEnabled(this: *mut Self, isolate: *mut crate::include::v8_isolate::Isolate) -> bool { false }
}

/// ManualGCScope allows for disabling GC heuristics. This is useful for tests
/// that want to check specific corner cases around GC.
///
/// The scope will finalize any ongoing GC on the provided Isolate. If no Isolate
/// is manually provided, it is assumed that a CcTest setup (e.g.
/// CcTest::InitializeVM()) is used.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualGCScope {
    pub isolate_: *mut Isolate,
    pub flag_concurrent_marking_: bool,
    pub flag_concurrent_sweeping_: bool,
    pub flag_concurrent_minor_ms_marking_: bool,
    pub flag_stress_concurrent_allocation_: bool,
    pub flag_stress_incremental_marking_: bool,
    pub flag_parallel_marking_: bool,
    pub flag_detect_ineffective_gcs_near_heap_limit_: bool,
    pub flag_cppheap_concurrent_marking_: bool,
}

impl rt::Destroy for ManualGCScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManualGCScope) { ManualGCScope::dtor(this) }
}
