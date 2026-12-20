// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-utils.cc, test/unittests/heap/heap-utils.h

use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_cppgc::CppHeapCreateParams;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_local_handle::{HandleScope, Local_Object};
use crate::include::v8_persistent_handle::{Global_Object, PersistentBase_Object};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{BasicTracedReference_Object, TracedReference_Object};
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, NEW_SPACE, OLD_SPACE, allocation_type,
    garbage_collection_reason, garbage_collector, kMaxRegularHeapObjectSize, kTaggedAligned, kTaggedSize,
};
use crate::src::copies::base::flags::GCFlags;
use crate::src::copies::base::logging::{CmpEQImpl_u32_u32, CmpGEImpl_i32_i32};
use crate::src::copies::lib::__optional::optional::optional_AllocationType;
use crate::src::copies::lib::__vector::vector::{vector_i32, vector_unique_ptr_CustomSpaceBase};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue_bool, FlagValues, v8_flags};
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult, allocation_origin};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::free_list::FreeListCategory;
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{
    GCFlag, Heap, HeapObjectIterator, complete_sweeping_reason, gc_flag, heap_sweeping_forced_finalization_mode,
};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::memory_reducer::{MemoryReducer, MemoryReducer_State};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, NewSpace_vtable, PagedNewSpace, PagedSpaceForNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{OldSpace, PagedSpace, PagedSpaceBase};
use crate::src::heap::safepoint::{IsolateSafepointScope, SafepointScope, kGlobalSafepointForSharedSpaceIsolate};
use crate::src::heap::spaces::{PageIterator, Space, Space_vtable};
use crate::src::init::v8::V8;
use crate::src::objects::casting::{
    Cast_ByteArray_HeapObject_Tagged, Cast_FixedArray_HeapObject_Tagged, Cast_Map_HeapObject_Tagged,
};
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_ByteArray_u8;
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::{HeapObject, IsJSGlobalObject_Tagged_HeapObject};
use crate::src::objects::instance_type::JS_OBJECT_TYPE;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::tagged::{Tagged_FreeSpace, Tagged_HeapObject, Tagged_Map, Tagged_MaybeObject, Tagged_Object};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::shared::copies::lib::__iterator::reverse_iterator::{
    op_ne_3ef9, reverse_iterator___wrap_iter_vector_i32_ptr,
};
use crate::test_::shared::copies::lib::__vector::vector::vector_vector_i32;
use crate::test_::shared::copies::src::base::iterator::Reversed_vector_vector_i32;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::__wrap_iter_const_Handle_FixedArray_ptr;
use crate::test_::unittests::copies::lib::__vector::vector::vector_Handle_FixedArray;
use crate::test_::unittests::heap::heap_unittest::WithStressCompaction_TestWithPlatform;
use crate::test_::unittests::heap::memory_reducer_unittest::WithMemoryReducerMockPlatformMixin_TestWithPlatform;
use crate::test_::unittests::test_utils::{
    IsolateWrapper, TestJSSharedMemoryWithIsolate, TestWithPlatform,
    WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test, WithInternalIsolateMixin_091f,
    WithInternalIsolateMixin_4ce3, WithInternalIsolateMixin_9c7e, WithInternalIsolateMixin_aac1,
    WithInternalIsolateMixin_b23e, WithInternalIsolateMixin_bc1f, WithInternalIsolateMixin_d957,
    WithIsolateScopeMixin_0583, WithIsolateScopeMixin_2fbc, WithIsolateScopeMixin_7b75, WithIsolateScopeMixin_d3d0,
    WithIsolateScopeMixin_f9b2, WithIsolateScopeMixin_fc78,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, Test_Setup_should_be_spelled_SetUp};

impl HeapInternalsBase {
    pub unsafe fn SetForceOOM(this: *mut Self, heap: *mut Heap, value: bool) { Heap::set_force_oom(heap, value); }

    pub unsafe fn SetForceGCOnNextAllocation(this: *mut Self, heap: *mut Heap, value: bool) {
        Heap::set_force_gc_on_next_allocation(heap, value);
    }

    pub unsafe fn SetDelaySweeperTasksForTesting(this: *mut Self, heap: *mut Heap, value: bool) {
        (*heap).delay_sweeper_tasks_for_testing_ = value;
    }

    pub unsafe fn MemoryReducerStateId(this: *mut Self, heap: *mut Heap) -> i32 {
        MemoryReducer_State::id(&raw const (*(Heap::memory_reducer(heap) as *mut MemoryReducer)).state_) as i32
    }

    pub unsafe fn OldGenerationSpaceAvailable(heap: *mut Heap) -> usize { Heap::OldGenerationSpaceAvailable(heap) }

    pub unsafe fn SimulateIncrementalMarking(this: *mut Self, heap: *mut Heap, force_completion: bool) {
        rt::check!((*v8_flags.p()).incremental_marking.to_bool(), V8_Fatal, c"v8_flags.incremental_marking");
        let marking = Heap::incremental_marking(heap);
        if Heap::sweeping_in_progress(heap) {
            let mut scope = rt::room!(SafepointScope);
            SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
                &raw mut scope,
                Heap::isolate(heap),
                kGlobalSafepointForSharedSpaceIsolate,
            );
            let _scope = rt::guard(&raw mut scope);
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
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        }
        if IncrementalMarking::IsStopped(marking) {
            Heap::StartIncrementalMarking(
                heap,
                GCFlags::new_GCFlag(gc_flag::kNoFlags),
                garbage_collection_reason::kTesting,
                kNoGCCallbackFlags,
                garbage_collector::MARK_COMPACTOR,
                c"missing reason".as_ptr(),
            );
        }
        rt::check!(IncrementalMarking::IsMajorMarking(marking), V8_Fatal, c"marking->IsMajorMarking()");
        if !force_completion {
            return;
        }
        let mut scope = rt::room!(SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            &raw mut scope,
            Heap::isolate(heap),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _scope_2 = rt::guard(&raw mut scope);
        MarkingBarrier::PublishAll(heap);
        IncrementalMarking::MarkRootsForTesting(marking);
        while !IncrementalMarking::IsMajorMarkingComplete(marking) {
            IncrementalMarking::AdvanceForTesting(
                marking,
                HeapInternalsBase_SimulateIncrementalMarking_kStepSize,
                usize::MAX,
            );
        }
    }
}

pub const HeapInternalsBase_SimulateIncrementalMarking_kStepSize: TimeDelta = TimeDelta { delta_: 100000 };

pub unsafe fn FixedArrayLenFromSize(size: i32) -> i32 {
    (size.wrapping_sub(FixedArray::OffsetOfDataStart_FixedArray()) / kTaggedSize).min(FixedArray::kMaxRegularLength)
}

pub unsafe fn FillPageInPagedSpace(page: *mut NormalPage, out_handles: *mut vector_Handle_FixedArray) {
    let heap = BasePage::heap(page as *const BasePage);
    let mut manual_gc_scope = rt::room!(ManualGCScope);
    ManualGCScope::ctor(&raw mut manual_gc_scope, Heap::isolate(heap));
    let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
    let paged_space = MutablePage::owner(page as *const MutablePage) as *mut PagedSpaceBase;
    Heap::FreeLinearAllocationAreas(heap);
    let mut no_observers_scope = rt::room!(PauseAllocationObserversScope);
    PauseAllocationObserversScope::ctor(&raw mut no_observers_scope, heap);
    let _no_observers_scope = rt::guard(&raw mut no_observers_scope);
    let epoch = GCTracer::CurrentEpoch(Heap::tracer(heap));
    let range_1: *mut PagedSpaceBase = paged_space;
    let mut begin_1 = PagedSpaceBase::begin(range_1);
    let end_1 = PagedSpaceBase::end(range_1);
    while begin_1.op_ne(end_1) {
        let p = PageIterator::op_deref(&raw mut begin_1);
        if p != page {
            PagedSpaceBase::UnlinkFreeListCategories(paged_space, p);
        }
        PageIterator::op_inc(&raw mut begin_1);
    }
    let mut available_sizes = vector_i32::new();
    let _available_sizes = rt::guard(&raw mut available_sizes);
    // Collect all free list block sizes
    NormalPage::internal_ForAllFreeListCategories_Lambda_Lambda_38_42b5e(
        page,
        FillPageInPagedSpace_Lambda_119 { available_sizes: &raw mut available_sizes },
    );
    let isolate = Heap::isolate(heap);
    // Allocate as many max size arrays as possible, while making sure not to
    // leave behind a block too small to fit a FixedArray.
    let max_array_length = FixedArrayLenFromSize(kMaxRegularHeapObjectSize);
    let mut i: usize = 0;
    while i < vector_i32::size(&raw const available_sizes) {
        let mut available_size = *vector_i32::op_index(&raw mut available_sizes, i);
        while available_size > kMaxRegularHeapObjectSize {
            let fixed_array = FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                max_array_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            if !out_handles.is_null() {
                vector_Handle_FixedArray::__Cr_push_back_Handle_FixedArray_ref_ae60f(
                    out_handles,
                    &raw const fixed_array,
                );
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
    NormalPage::internal_ForAllFreeListCategories_Lambda_Lambda_38_7d00d(
        page,
        FillPageInPagedSpace_Lambda_150 { remaining_sizes: &raw mut remaining_sizes },
    );
    let range_2 = Reversed_vector_vector_i32(&raw mut remaining_sizes);
    let mut begin_2: reverse_iterator___wrap_iter_vector_i32_ptr = range_2.begin();
    let end_2: reverse_iterator___wrap_iter_vector_i32_ptr = range_2.end();
    while op_ne_3ef9(begin_2, end_2) {
        let sizes_in_category: *const vector_i32 = begin_2.op_deref();
        for size in
            rt::values(vector_i32::begin_const(sizes_in_category).__i_, vector_i32::end_const(sizes_in_category).__i_)
        {
            let array_length = FixedArrayLenFromSize(size);
            let fixed_array = FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                array_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            if !out_handles.is_null() {
                vector_Handle_FixedArray::__Cr_push_back_Handle_FixedArray_ref_ae60f(
                    out_handles,
                    &raw const fixed_array,
                );
            }
        }
        reverse_iterator___wrap_iter_vector_i32_ptr::op_inc(&raw mut begin_2);
    }
    let range_4: *mut PagedSpaceBase = paged_space;
    let mut begin_4 = PagedSpaceBase::begin(range_4);
    let end_4 = PagedSpaceBase::end(range_4);
    while begin_4.op_ne(end_4) {
        let p = PageIterator::op_deref(&raw mut begin_4);
        if p != page {
            PagedSpaceBase::RelinkFreeListCategories(paged_space, p);
        }
        PageIterator::op_inc(&raw mut begin_4);
    }
    let _cmp = CmpEQImpl_u32_u32(epoch, GCTracer::CurrentEpoch(Heap::tracer(heap)));
    rt::check!(_cmp, V8_Fatal, c"epoch == heap->tracer()->CurrentEpoch()");
    Heap::FreeLinearAllocationAreas(heap);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpace_Lambda_119 {
    pub available_sizes: *mut vector_i32,
}

impl FillPageInPagedSpace_Lambda_119 {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FreeListCategory::internal_IterateNodesForTesting_Lambda_Lambda_86_0d3aa(
            category,
            FillPageInPagedSpace_Lambda_call_Lambda_121 { available_sizes: (*this).available_sizes },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpace_Lambda_call_Lambda_121 {
    pub available_sizes: *mut vector_i32,
}

impl FillPageInPagedSpace_Lambda_call_Lambda_121 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: Tagged_FreeSpace) {
        let node_size = FreeSpace::Size(node.op_arrow());
        if node_size >= kMaxRegularHeapObjectSize {
            vector_i32::__Cr_push_back_i32_ref_d2721((*this).available_sizes, &raw const node_size);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpace_Lambda_150 {
    pub remaining_sizes: *mut vector_vector_i32,
}

impl FillPageInPagedSpace_Lambda_150 {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        vector_vector_i32::push_back((*this).remaining_sizes, &mut rt::scoped(vector_i32::new()).0);
        let sizes_in_category: *mut vector_i32 = vector_vector_i32::op_index(
            (*this).remaining_sizes,
            vector_vector_i32::size((*this).remaining_sizes).wrapping_sub(1),
        );
        FreeListCategory::internal_IterateNodesForTesting_Lambda_Lambda_86_e3c07(
            category,
            FillPageInPagedSpace_Lambda_call_Lambda_155 { sizes_in_category },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpace_Lambda_call_Lambda_155 {
    pub sizes_in_category: *mut vector_i32,
}

impl FillPageInPagedSpace_Lambda_call_Lambda_155 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: Tagged_FreeSpace) {
        let node_size = FreeSpace::Size(node.op_arrow());
        vector_i32::__Cr_push_back_i32_ref_d2721((*this).sizes_in_category, &raw const node_size);
    }
}

impl HeapInternalsBase {
    pub unsafe fn SimulateFullSpace_NewSpace_ptr(
        this: *mut Self,
        new_space: *mut NewSpace,
        out_handles: *mut vector_Handle_FixedArray,
    ) {
        let heap = BaseSpace::heap(new_space as *const BaseSpace);
        let mut safepoint_scope = rt::room!(SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            &raw mut safepoint_scope,
            Heap::isolate(heap),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(&raw mut safepoint_scope);
        Heap::FreeLinearAllocationAreas(heap);
        rt::check!(
            !(*v8_flags.p()).stress_concurrent_allocation.to_bool(),
            V8_Fatal,
            c"!v8_flags.stress_concurrent_allocation"
        );
        Heap::EnsureSweepingCompleted(
            BaseSpace::heap(new_space as *const BaseSpace),
            heap_sweeping_forced_finalization_mode::kUnifiedHeap,
            complete_sweeping_reason::kTesting,
        );
        if (*v8_flags.p()).minor_ms.to_bool() {
            let space = PagedNewSpace::paged_space(Heap::paged_new_space(heap));
            PagedSpaceForNewSpace::AllocatePageUpToCapacityForTesting(space);
            let range_1: *mut PagedSpaceForNewSpace = space;
            let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
            let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
            while begin_1.op_ne(end_1) {
                let page = PageIterator::op_deref(&raw mut begin_1);
                FillPageInPagedSpace(page, out_handles);
                PageIterator::op_inc(&raw mut begin_1);
            }
        } else {
            let space = SemiSpaceNewSpace::From(Heap::new_space(heap));
            loop {
                Self::FillCurrentPage(this, space as *mut NewSpace, out_handles);
                if !SemiSpaceNewSpace::AddFreshPage(space) {
                    break;
                }
            }
        }
    }

    pub unsafe fn SimulateFullSpace(space: *mut PagedSpace) {
        let heap = BaseSpace::heap(space as *const BaseSpace);
        let mut safepoint_scope = rt::room!(SafepointScope);
        SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
            &raw mut safepoint_scope,
            Heap::isolate(heap),
            kGlobalSafepointForSharedSpaceIsolate,
        );
        let _safepoint_scope = rt::guard(&raw mut safepoint_scope);
        Heap::FreeLinearAllocationAreas(heap);
        rt::check!(
            !(*v8_flags.p()).stress_concurrent_allocation.to_bool(),
            V8_Fatal,
            c"!v8_flags.stress_concurrent_allocation"
        );
        Heap::EnsureSweepingCompleted(
            heap,
            heap_sweeping_forced_finalization_mode::kUnifiedHeap,
            complete_sweeping_reason::kTesting,
        );
        PagedSpaceBase::ResetFreeList(space as *mut PagedSpaceBase);
    }
}

pub unsafe fn CreatePadding(
    ret: *mut vector_Handle_FixedArray,
    heap: *mut Heap,
    padding_size: i32,
    allocation: AllocationType,
    object_size: i32,
) {
    *ret = vector_Handle_FixedArray::new();
    let _handles = rt::guard(ret);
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
                        ClearFreedMemoryMode::new(false),
                        optional_AllocationType::new(),
                    );
                } else {
                    let new_space = IsolateData::new_allocation_info(Isolate::isolate_data(Heap::isolate(heap)));
                    Heap::CreateFillerObjectAt(
                        heap,
                        LinearAllocationArea::top(new_space),
                        free_memory,
                        ClearFreedMemoryMode::new(false),
                        optional_AllocationType::new(),
                    );
                }
                break;
            }
        }
        vector_Handle_FixedArray::__Cr_push_back_Handle_FixedArray_ref_718ee(
            ret,
            &mut FactoryBase_Factory::NewFixedArray(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                length as u32,
                allocation,
                AllocationHint::new(),
            ),
        );
        rt::check!((allocation == allocation_type::kYoung && {
            let this_3 = Heap::new_space(heap) as *const NewSpace;
            ((**(this_3 as *const *const NewSpace_vtable)).Contains)(this_3, rt::same_bytes((*vector_Handle_FixedArray::back(ret)).op_deref().base))
        }) || (allocation == allocation_type::kOld && Heap::InOldSpace(heap, Tagged_Object::new_TaggedImpl_1_usize((*vector_Handle_FixedArray::back(ret)).op_deref().base.base))) || FlagValues::single_generation.to_bool(), V8_Fatal, c"(allocation == AllocationType::kYoung && heap->new_space()->Contains(*handles.back())) || (allocation == AllocationType::kOld && heap->InOldSpace(*handles.back())) || v8_flags.single_generation");
        free_memory = free_memory.wrapping_sub(HeapObject::Size(
            &raw const (*(*vector_Handle_FixedArray::back(ret)).op_arrow().op_arrow()).base.base.base,
        ));
    }
    Heap::FreeMainThreadLinearAllocationAreas(heap);
    _handles.forget();
}

pub unsafe fn FillCurrentSemiSpacePageButNBytes(
    space: *mut SemiSpaceNewSpace,
    extra_bytes: i32,
    out_handles: *mut vector_Handle_FixedArray,
) {
    let space_remaining = SemiSpaceNewSpace::GetSpaceRemainingOnCurrentPageForTesting(space);
    let _cmp = CmpGEImpl_i32_i32(space_remaining, extra_bytes);
    rt::check!(_cmp, V8_Fatal, c"space_remaining >= extra_bytes");
    let new_linear_size: i32 = space_remaining.wrapping_sub(extra_bytes);
    if new_linear_size == 0 {
        return;
    }
    let mut handles = rt::room!(vector_Handle_FixedArray);
    CreatePadding(
        &raw mut handles,
        BaseSpace::heap(space as *const BaseSpace),
        new_linear_size,
        allocation_type::kYoung,
        kMaxRegularHeapObjectSize,
    );
    let _handles = rt::guard(&raw mut handles);
    if !out_handles.is_null() {
        vector_Handle_FixedArray::insert_db56(
            out_handles,
            __wrap_iter_const_Handle_FixedArray_ptr::new_Handle_FixedArray_ptr_0(vector_Handle_FixedArray::end(
                out_handles,
            )),
            vector_Handle_FixedArray::begin(&raw mut handles),
            vector_Handle_FixedArray::end(&raw mut handles),
        );
    }
}

pub unsafe fn FillCurrentSemiSpacePage(space: *mut SemiSpaceNewSpace, out_handles: *mut vector_Handle_FixedArray) {
    FillCurrentSemiSpacePageButNBytes(space, 0, out_handles);
}

pub unsafe fn FillCurrentPagedSpacePage(space: *mut NewSpace, top: usize, out_handles: *mut vector_Handle_FixedArray) {
    if top == kNullAddress {
        return;
    }
    let page = NormalPage::FromAllocationAreaAddress(top);
    Heap::EnsureSweepingCompleted(
        BaseSpace::heap(space as *const BaseSpace),
        heap_sweeping_forced_finalization_mode::kV8Only,
        complete_sweeping_reason::kTesting,
    );
    let mut manual_gc_scope = rt::room!(ManualGCScope);
    ManualGCScope::ctor(&raw mut manual_gc_scope, Heap::isolate(BaseSpace::heap(space as *const BaseSpace)));
    let _manual_gc_scope = rt::guard(&raw mut manual_gc_scope);
    let mut safepoint_scope = rt::room!(SafepointScope);
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
        &raw mut safepoint_scope,
        Heap::isolate(BaseSpace::heap(space as *const BaseSpace)),
        kGlobalSafepointForSharedSpaceIsolate,
    );
    let _safepoint_scope = rt::guard(&raw mut safepoint_scope);
    FillPageInPagedSpace(page, out_handles);
}

impl HeapInternalsBase {
    pub unsafe fn CreatePadding(
        ret: *mut vector_Handle_FixedArray,
        this: *mut Self,
        heap: *mut Heap,
        padding_size: i32,
        allocation: AllocationType,
        object_size: i32,
    ) {
        CreatePadding(ret, heap, padding_size, allocation, object_size);
    }

    pub unsafe fn FillCurrentPage(this: *mut Self, space: *mut NewSpace, out_handles: *mut vector_Handle_FixedArray) {
        let top = Heap::NewSpaceTop(BaseSpace::heap(space as *const BaseSpace));
        Heap::FreeMainThreadLinearAllocationAreas(BaseSpace::heap(space as *const BaseSpace));
        let mut pause_observers = rt::room!(PauseAllocationObserversScope);
        PauseAllocationObserversScope::ctor(&raw mut pause_observers, BaseSpace::heap(space as *const BaseSpace));
        let _pause_observers = rt::guard(&raw mut pause_observers);
        if (*v8_flags.p()).minor_ms.to_bool() {
            FillCurrentPagedSpacePage(space, top, out_handles);
        } else {
            FillCurrentSemiSpacePage(SemiSpaceNewSpace::From(space), out_handles);
        }
        Heap::FreeMainThreadLinearAllocationAreas(BaseSpace::heap(space as *const BaseSpace));
    }

    pub unsafe fn FillCurrentPageButNBytes(
        this: *mut Self,
        space: *mut SemiSpaceNewSpace,
        extra_bytes: i32,
        out_handles: *mut vector_Handle_FixedArray,
    ) {
        Heap::FreeMainThreadLinearAllocationAreas(BaseSpace::heap(space as *const BaseSpace));
        let mut pause_observers = rt::room!(PauseAllocationObserversScope);
        PauseAllocationObserversScope::ctor(&raw mut pause_observers, BaseSpace::heap(space as *const BaseSpace));
        let _pause_observers = rt::guard(&raw mut pause_observers);
        FillCurrentSemiSpacePageButNBytes(space, extra_bytes, out_handles);
        Heap::FreeMainThreadLinearAllocationAreas(BaseSpace::heap(space as *const BaseSpace));
    }
}

pub unsafe fn IsNewObjectInCorrectGeneration(object: Tagged_HeapObject) -> bool {
    if FlagValues::single_generation.to_bool() {
        !HeapLayout::InYoungGeneration_Tagged_HeapObject(object)
    } else {
        HeapLayout::InYoungGeneration_Tagged_HeapObject(object)
    }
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
                InvokeAtomicMajorGC(isolate);
            }
        }
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_marking, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_sweeping, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_minor_ms_marking, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).stress_incremental_marking, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).stress_concurrent_allocation, false);
        // Parallel marking has a dependency on concurrent marking.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).parallel_marking, false);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit, false);
        // CppHeap concurrent marking has a dependency on concurrent marking.
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).cppheap_concurrent_marking, false);
        if !(*this).isolate_.is_null() {
            CppHeap::UpdateGCCapabilitiesFromFlagsForTesting(CppHeap::From(Heap::cpp_heap(Isolate::heap(
                (*this).isolate_,
            ))));
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_marking, (*this).flag_concurrent_marking_);
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).concurrent_sweeping, (*this).flag_concurrent_sweeping_);
        FlagValue_bool::Set(
            &raw mut (*v8_flags.p()).concurrent_minor_ms_marking,
            (*this).flag_concurrent_minor_ms_marking_,
        );
        FlagValue_bool::Set(
            &raw mut (*v8_flags.p()).stress_concurrent_allocation,
            (*this).flag_stress_concurrent_allocation_,
        );
        FlagValue_bool::Set(
            &raw mut (*v8_flags.p()).stress_incremental_marking,
            (*this).flag_stress_incremental_marking_,
        );
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).parallel_marking, (*this).flag_parallel_marking_);
        FlagValue_bool::Set(
            &raw mut (*v8_flags.p()).detect_ineffective_gcs_near_heap_limit,
            (*this).flag_detect_ineffective_gcs_near_heap_limit_,
        );
        FlagValue_bool::Set(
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

pub unsafe fn AbandonCurrentlyFreeMemory(space: *mut PagedSpace) {
    let heap = BaseSpace::heap(space as *const BaseSpace);
    let mut safepoint_scope = rt::room!(SafepointScope);
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
        &raw mut safepoint_scope,
        Heap::isolate(heap),
        kGlobalSafepointForSharedSpaceIsolate,
    );
    let _safepoint_scope = rt::guard(&raw mut safepoint_scope);
    Heap::FreeLinearAllocationAreas(heap);
    let range_1: *mut PagedSpace = space;
    let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
    let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
    while begin_1.op_ne(end_1) {
        let page = PageIterator::op_deref(&raw mut begin_1);
        NormalPage::MarkNeverAllocateForTesting(page);
        PageIterator::op_inc(&raw mut begin_1);
    }
}

pub unsafe fn AllocateAligned(
    heap: *mut Heap,
    allocator: *mut MainAllocator,
    size: i32,
    alignment: AllocationAlignment,
) -> Tagged_HeapObject {
    let allocation =
        MainAllocator::AllocateRawForceAlignmentForTesting(allocator, size, alignment, allocation_origin::kRuntime);
    let mut obj = Tagged_HeapObject::new();
    allocation.To_HeapObject(&raw mut obj);
    Heap::CreateFillerObjectAt(
        heap,
        obj.address(),
        size,
        ClearFreedMemoryMode::new(false),
        optional_AllocationType::new(),
    );
    obj
}

pub unsafe fn AlignOldSpace(heap: *mut Heap, alignment: AllocationAlignment, offset: i32) -> usize {
    let old_space = IsolateData::old_allocation_info(Isolate::isolate_data(Heap::isolate(heap)));
    let fill = MainAllocator::GetFillToAlign(LinearAllocationArea::top(old_space), alignment);
    let allocation: i32 = fill.wrapping_add(offset);
    if allocation != 0 {
        AllocateAligned(heap, HeapAllocator::old_space_allocator(Heap::allocator(heap)), allocation, kTaggedAligned);
    }
    let top = LinearAllocationArea::top(old_space);
    // Now force the remaining allocation onto the free list.
    Heap::FreeMainThreadLinearAllocationAreas(heap);
    top
}

pub unsafe fn ForceEvacuationCandidate(page: *mut NormalPage) {
    let isolate = Heap::isolate(BaseSpace::heap(MutablePage::owner(page as *const MutablePage) as *const BaseSpace));
    let mut safepoint = rt::room!(SafepointScope);
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
        &raw mut safepoint,
        isolate,
        kGlobalSafepointForSharedSpaceIsolate,
    );
    let _safepoint = rt::guard(&raw mut safepoint);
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

impl HeapInternalsBase {
    pub unsafe fn AllocateRawForTest(
        heap: *mut Heap,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        Heap::AllocateRaw(heap, size_in_bytes, type_, origin, kTaggedAligned)
    }

    // This is the same as Factory::NewByteArray, except it doesn't retry on
    // allocation failure.
    pub unsafe fn AllocateByteArrayForTest(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        let size = PrimitiveArrayBase_ByteArray_u8::SizeFor(length as i32);
        let mut result = Tagged_HeapObject::new();
        let allocation = Heap::AllocateRaw(heap, size, allocation_type, allocation_origin::kRuntime, kTaggedAligned);
        if !allocation.To_HeapObject(&raw mut result) {
            return allocation;
        }
        HeapObject::set_map_after_allocation_Isolate(
            result.op_arrow(),
            Heap::isolate(heap),
            Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new(heap).byte_array_map()),
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            &raw mut (*Cast_ByteArray_HeapObject_Tagged(result, SourceLocation::CurrentIfDebug()).op_arrow()).base.base,
            length,
        );
        AllocationResult::FromObject(result)
    }

    pub unsafe fn AllocateFixedArrayForTest(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation: AllocationType,
    ) -> AllocationResult {
        let size = TaggedArrayBase_FixedArray_Object::SizeFor(length as i32);
        let mut obj = Tagged_HeapObject::new();
        let result = Heap::AllocateRaw(heap, size, allocation, allocation_origin::kRuntime, kTaggedAligned);
        if !result.To_HeapObject(&raw mut obj) {
            return result;
        }
        HeapObject::set_map_after_allocation_Isolate(
            obj.op_arrow(),
            Heap::isolate(heap),
            Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new(heap).fixed_array_map()),
            SKIP_WRITE_BARRIER,
        );
        let array = Cast_FixedArray_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug());
        FixedArrayBase::set_length(&raw mut (*array.op_arrow()).base.base, length);
        MemsetTagged_CompressedObjectSlot(
            TaggedArrayBase_FixedArray_Object::RawFieldOfFirstElement(
                array.op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::new_ReadOnly_Undefined(ReadOnlyRoots::new(heap).undefined_value()),
            length as usize,
        );
        AllocationResult::FromObject(array.base)
    }

    // This is the same as Factory::NewContextfulMapForCurrentContext, except it
    // doesn't retry on allocation failure.
    pub unsafe fn AllocateMapForTest(this: *mut Self, isolate: *mut Isolate) -> AllocationResult {
        let heap = Isolate::heap(isolate);
        let mut obj = Tagged_HeapObject::new();
        let alloc_ =
            Heap::AllocateRaw(heap, Map::kSize, allocation_type::kMap, allocation_origin::kRuntime, kTaggedAligned);
        if !alloc_.To_HeapObject(&raw mut obj) {
            return alloc_;
        }
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        HeapObject::set_map_after_allocation_Isolate(
            obj.op_arrow(),
            isolate,
            Isolate::meta_map(isolate).op_deref(),
            UPDATE_WRITE_BARRIER,
        );
        AllocationResult::FromObject(
            Factory::InitializeMap(
                Isolate::factory(isolate),
                Cast_Map_HeapObject_Tagged(obj, SourceLocation::CurrentIfDebug()),
                JS_OBJECT_TYPE,
                JSObject::kHeaderSize,
                TERMINAL_FAST_ELEMENTS_KIND,
                0,
                roots,
                false,
            )
            .base,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapInternalsBase {
    pub _empty: u8,
}

#[inline]
pub unsafe fn InvokeMajorGC(isolate: *mut Isolate) {
    Heap::CollectGarbage(
        Isolate::heap(isolate),
        OLD_SPACE,
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
}

#[inline]
pub unsafe fn InvokeMajorGC_GCFlag(isolate: *mut Isolate, gc_flag: GCFlag) {
    Heap::CollectAllGarbage(
        Isolate::heap(isolate),
        GCFlags::new_GCFlag(gc_flag),
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
        PerformHeapLimitCheck::new(true),
    );
}

#[inline]
pub unsafe fn InvokeMinorGC(isolate: *mut Isolate) {
    Heap::CollectGarbage(
        Isolate::heap(isolate),
        NEW_SPACE,
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
}

#[inline]
pub unsafe fn InvokeAtomicMajorGC(isolate: *mut Isolate) {
    let heap = Isolate::heap(isolate);
    Heap::PreciseCollectAllGarbage(
        heap,
        GCFlags::new_GCFlag(gc_flag::kNoFlags),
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

#[inline]
pub unsafe fn InvokeAtomicMinorGC(isolate: *mut Isolate) {
    InvokeMinorGC(isolate);
    let heap = Isolate::heap(isolate);
    if Heap::sweeping_in_progress(heap) {
        Heap::EnsureSweepingCompleted(
            heap,
            heap_sweeping_forced_finalization_mode::kUnifiedHeap,
            complete_sweeping_reason::kTesting,
        );
    }
}

#[inline]
pub unsafe fn InvokeMemoryReducingMajorGCs(isolate: *mut Isolate) {
    Heap::CollectAllAvailableGarbage(Isolate::heap(isolate), garbage_collection_reason::kTesting);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_TestJSSharedMemoryWithIsolate {
    pub base: TestJSSharedMemoryWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_TestJSSharedMemoryWithIsolate_vtable {
    pub destroy: unsafe fn(*mut WithHeapInternals_TestJSSharedMemoryWithIsolate),
    pub delete: unsafe fn(*mut WithHeapInternals_TestJSSharedMemoryWithIsolate),
    pub SetUp: unsafe fn(*mut WithHeapInternals_TestJSSharedMemoryWithIsolate),
    pub TearDown: unsafe fn(*mut WithHeapInternals_TestJSSharedMemoryWithIsolate),
    pub TestBody: unsafe fn(*mut WithHeapInternals_TestJSSharedMemoryWithIsolate),
    pub Setup:
        unsafe fn(*mut WithHeapInternals_TestJSSharedMemoryWithIsolate) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithHeapInternals_TestJSSharedMemoryWithIsolate_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternals_TestJSSharedMemoryWithIsolate_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternals_TestJSSharedMemoryWithIsolate_vtable {
        destroy: WithHeapInternals_TestJSSharedMemoryWithIsolate::dtor,
        delete: |p0| unsafe {
            WithHeapInternals_TestJSSharedMemoryWithIsolate::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithHeapInternals_TestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::dtor(this as *mut TestJSSharedMemoryWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_bd92 {
    pub base: WithInternalIsolateMixin_9c7e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_bd92_vtable {
    pub destroy: unsafe fn(*mut WithHeapInternals_bd92),
    pub delete: unsafe fn(*mut WithHeapInternals_bd92),
    pub SetUp: unsafe fn(*mut WithHeapInternals_bd92),
    pub TearDown: unsafe fn(*mut WithHeapInternals_bd92),
    pub TestBody: unsafe fn(*mut WithHeapInternals_bd92),
    pub Setup: unsafe fn(*mut WithHeapInternals_bd92) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithHeapInternals_bd92_VTABLE: rt::Const<(rt::VTable<WithHeapInternals_bd92_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternals_bd92_vtable {
            destroy: WithHeapInternals_bd92::dtor,
            delete: |p0| unsafe {
                WithHeapInternals_bd92::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithHeapInternals_bd92 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_9c7e::dtor(this as *mut WithInternalIsolateMixin_9c7e);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapInternals {
    pub base: WithInternalIsolateMixin_091f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithHeapInternals_vtable {
    pub destroy: unsafe fn(*mut TestWithHeapInternals),
    pub delete: unsafe fn(*mut TestWithHeapInternals),
    pub SetUp: unsafe fn(*mut TestWithHeapInternals),
    pub TearDown: unsafe fn(*mut TestWithHeapInternals),
    pub TestBody: unsafe fn(*mut TestWithHeapInternals),
    pub Setup: unsafe fn(*mut TestWithHeapInternals) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithHeapInternals_VTABLE: rt::Const<(rt::VTable<TestWithHeapInternals_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithHeapInternals_vtable {
            destroy: TestWithHeapInternals::dtor,
            delete: |p0| unsafe {
                TestWithHeapInternals::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_091f::dtor(this as *mut WithInternalIsolateMixin_091f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_c91d {
    pub base: WithInternalIsolateMixin_d957,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_c91d_vtable {
    pub destroy: unsafe fn(*mut WithHeapInternals_c91d),
    pub delete: unsafe fn(*mut WithHeapInternals_c91d),
    pub SetUp: unsafe fn(*mut WithHeapInternals_c91d),
    pub TearDown: unsafe fn(*mut WithHeapInternals_c91d),
    pub TestBody: unsafe fn(*mut WithHeapInternals_c91d),
    pub Setup: unsafe fn(*mut WithHeapInternals_c91d) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithHeapInternals_c91d_VTABLE: rt::Const<(rt::VTable<WithHeapInternals_c91d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternals_c91d_vtable {
            destroy: WithHeapInternals_c91d::dtor,
            delete: |p0| unsafe {
                WithHeapInternals_c91d::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithHeapInternals_c91d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_d957::dtor(this as *mut WithInternalIsolateMixin_d957);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_c6dd {
    pub base: WithInternalIsolateMixin_aac1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_c6dd_vtable {
    pub destroy: unsafe fn(*mut WithHeapInternals_c6dd),
    pub delete: unsafe fn(*mut WithHeapInternals_c6dd),
    pub SetUp: unsafe fn(*mut WithHeapInternals_c6dd),
    pub TearDown: unsafe fn(*mut WithHeapInternals_c6dd),
    pub TestBody: unsafe fn(*mut WithHeapInternals_c6dd),
    pub Setup: unsafe fn(*mut WithHeapInternals_c6dd) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithHeapInternals_c6dd_VTABLE: rt::Const<(rt::VTable<WithHeapInternals_c6dd_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternals_c6dd_vtable {
            destroy: WithHeapInternals_c6dd::dtor,
            delete: |p0| unsafe {
                WithHeapInternals_c6dd::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_aac1::dtor(this as *mut WithInternalIsolateMixin_aac1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_f0e5 {
    pub base: WithInternalIsolateMixin_bc1f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_f0e5_vtable {
    pub destroy: unsafe fn(*mut WithHeapInternals_f0e5),
    pub delete: unsafe fn(*mut WithHeapInternals_f0e5),
    pub SetUp: unsafe fn(*mut WithHeapInternals_f0e5),
    pub TearDown: unsafe fn(*mut WithHeapInternals_f0e5),
    pub TestBody: unsafe fn(*mut WithHeapInternals_f0e5),
    pub Setup: unsafe fn(*mut WithHeapInternals_f0e5) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithHeapInternals_f0e5_VTABLE: rt::Const<(rt::VTable<WithHeapInternals_f0e5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternals_f0e5_vtable {
            destroy: WithHeapInternals_f0e5::dtor,
            delete: |p0| unsafe {
                WithHeapInternals_f0e5::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithHeapInternals_f0e5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_bc1f::dtor(this as *mut WithInternalIsolateMixin_bc1f);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_e674 {
    pub base: WithInternalIsolateMixin_4ce3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_e674_vtable {
    pub destroy: unsafe fn(*mut WithHeapInternals_e674),
    pub delete: unsafe fn(*mut WithHeapInternals_e674),
    pub SetUp: unsafe fn(*mut WithHeapInternals_e674),
    pub TearDown: unsafe fn(*mut WithHeapInternals_e674),
    pub TestBody: unsafe fn(*mut WithHeapInternals_e674),
    pub Setup: unsafe fn(*mut WithHeapInternals_e674) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithHeapInternals_e674_VTABLE: rt::Const<(rt::VTable<WithHeapInternals_e674_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternals_e674_vtable {
            destroy: WithHeapInternals_e674::dtor,
            delete: |p0| unsafe {
                WithHeapInternals_e674::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithHeapInternals_e674 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_4ce3::dtor(this as *mut WithInternalIsolateMixin_4ce3);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_1c1e {
    pub base: WithInternalIsolateMixin_b23e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_1c1e_vtable {
    pub destroy: unsafe fn(*mut WithHeapInternals_1c1e),
    pub delete: unsafe fn(*mut WithHeapInternals_1c1e),
    pub SetUp: unsafe fn(*mut WithHeapInternals_1c1e),
    pub TearDown: unsafe fn(*mut WithHeapInternals_1c1e),
    pub TestBody: unsafe fn(*mut WithHeapInternals_1c1e),
    pub Setup: unsafe fn(*mut WithHeapInternals_1c1e) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithHeapInternals_1c1e_VTABLE: rt::Const<(rt::VTable<WithHeapInternals_1c1e_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternals_1c1e_vtable {
            destroy: WithHeapInternals_1c1e::dtor,
            delete: |p0| unsafe {
                WithHeapInternals_1c1e::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithHeapInternals_1c1e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithInternalIsolateMixin_b23e::dtor(this as *mut WithInternalIsolateMixin_b23e);
    }
}

impl WithHeapInternals_TestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::ctor(this as *mut TestJSSharedMemoryWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const WithHeapInternals_TestJSSharedMemoryWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithHeapInternals_bd92 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin_9c7e::ctor(this as *mut WithInternalIsolateMixin_9c7e);
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_bd92_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin_091f::ctor(this as *mut WithInternalIsolateMixin_091f);
        *(this as *mut *const rt::Table) = &raw const TestWithHeapInternals_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithHeapInternals_c91d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin_d957::ctor(this as *mut WithInternalIsolateMixin_d957);
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_c91d_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin_aac1::ctor(this as *mut WithInternalIsolateMixin_aac1);
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_c6dd_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithHeapInternals_f0e5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin_bc1f::ctor(this as *mut WithInternalIsolateMixin_bc1f);
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_f0e5_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithHeapInternals_e674 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin_4ce3::ctor(this as *mut WithInternalIsolateMixin_4ce3);
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_e674_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithHeapInternals_1c1e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithInternalIsolateMixin_b23e::ctor(this as *mut WithInternalIsolateMixin_b23e);
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_1c1e_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl WithHeapInternals_bd92 {
    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self) {
        InvokeMajorGC(WithIsolateScopeMixin_fc78::i_isolate(this as *const WithIsolateScopeMixin_fc78));
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self) {
        InvokeMajorGC(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
    }
}

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self) {
        InvokeMajorGC(WithIsolateScopeMixin_f9b2::i_isolate(this as *const WithIsolateScopeMixin_f9b2));
    }
}

impl WithHeapInternals_e674 {
    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self) {
        InvokeMajorGC(WithIsolateScopeMixin_2fbc::i_isolate(this as *const WithIsolateScopeMixin_2fbc));
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn InvokeMinorGC(this: *mut Self) {
        InvokeMinorGC(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
    }
}

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn InvokeMinorGC(this: *mut Self) {
        InvokeMinorGC(WithIsolateScopeMixin_f9b2::i_isolate(this as *const WithIsolateScopeMixin_f9b2));
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn InvokeAtomicMajorGC(this: *mut Self) {
        InvokeAtomicMajorGC(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
    }

    #[inline]
    pub unsafe fn InvokeAtomicMinorGC(this: *mut Self) {
        InvokeAtomicMinorGC(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
    }

    #[inline]
    pub unsafe fn InvokeMemoryReducingMajorGCs(this: *mut Self) {
        InvokeMemoryReducingMajorGCs(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
    }
}

impl WithHeapInternals_TestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap {
        Isolate::heap(WithIsolateScopeMixin_d3d0::i_isolate(this as *const WithIsolateScopeMixin_d3d0))
    }
}

impl WithHeapInternals_bd92 {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap {
        Isolate::heap(WithIsolateScopeMixin_fc78::i_isolate(this as *const WithIsolateScopeMixin_fc78))
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap {
        Isolate::heap(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583))
    }
}

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap {
        Isolate::heap(WithIsolateScopeMixin_f9b2::i_isolate(this as *const WithIsolateScopeMixin_f9b2))
    }
}

impl WithHeapInternals_f0e5 {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap {
        Isolate::heap(WithIsolateScopeMixin_7b75::i_isolate(this as *const WithIsolateScopeMixin_7b75))
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn OldGenerationSpaceAvailable(this: *mut Self) -> usize {
        HeapInternalsBase::OldGenerationSpaceAvailable(Self::heap(this))
    }

    #[inline]
    pub unsafe fn SimulateIncrementalMarking(this: *mut Self, force_completion: bool) {
        HeapInternalsBase::SimulateIncrementalMarking(
            this as *mut HeapInternalsBase,
            Self::heap(this),
            force_completion,
        );
    }
}

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn SimulateIncrementalMarking(this: *mut Self, force_completion: bool) {
        HeapInternalsBase::SimulateIncrementalMarking(
            this as *mut HeapInternalsBase,
            Self::heap(this),
            force_completion,
        );
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn SimulateFullSpace_NewSpace_ptr(
        this: *mut Self,
        space: *mut NewSpace,
        out_handles: *mut vector_Handle_FixedArray,
    ) {
        HeapInternalsBase::SimulateFullSpace_NewSpace_ptr(this as *mut HeapInternalsBase, space, out_handles);
    }
}

impl WithHeapInternals_TestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn SimulateFullSpace(space: *mut PagedSpace) { HeapInternalsBase::SimulateFullSpace(space); }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn SimulateFullSpace(space: *mut PagedSpace) { HeapInternalsBase::SimulateFullSpace(space); }
}

impl WithHeapInternals_f0e5 {
    #[inline]
    pub unsafe fn SimulateFullSpace(space: *mut PagedSpace) { HeapInternalsBase::SimulateFullSpace(space); }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn FillCurrentPage(this: *mut Self, space: *mut NewSpace, out_handles: *mut vector_Handle_FixedArray) {
        HeapInternalsBase::FillCurrentPage(this as *mut HeapInternalsBase, space, out_handles);
    }

    #[inline]
    pub unsafe fn AllocateByteArrayForTest(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        HeapInternalsBase::AllocateByteArrayForTest(this as *mut HeapInternalsBase, heap, length, allocation_type)
    }
}

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn AllocateByteArrayForTest(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        HeapInternalsBase::AllocateByteArrayForTest(this as *mut HeapInternalsBase, heap, length, allocation_type)
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn AllocateFixedArrayForTest(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation: AllocationType,
    ) -> AllocationResult {
        HeapInternalsBase::AllocateFixedArrayForTest(this as *mut HeapInternalsBase, heap, length, allocation)
    }
}

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn AllocateFixedArrayForTest(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation: AllocationType,
    ) -> AllocationResult {
        HeapInternalsBase::AllocateFixedArrayForTest(this as *mut HeapInternalsBase, heap, length, allocation)
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn AllocateMapForTest(this: *mut Self, isolate: *mut Isolate) -> AllocationResult {
        HeapInternalsBase::AllocateMapForTest(this as *mut HeapInternalsBase, isolate)
    }

    #[inline]
    pub unsafe fn SetForceOOM(this: *mut Self, value: bool) {
        HeapInternalsBase::SetForceOOM(this as *mut HeapInternalsBase, Self::heap(this), value);
    }
}

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn SetForceOOM(this: *mut Self, value: bool) {
        HeapInternalsBase::SetForceOOM(this as *mut HeapInternalsBase, Self::heap(this), value);
    }
}

impl WithHeapInternals_TestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn SetForceGCOnNextAllocation(this: *mut Self, value: bool) {
        HeapInternalsBase::SetForceGCOnNextAllocation(this as *mut HeapInternalsBase, Self::heap(this), value);
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn SetDelaySweeperTasksForTesting(this: *mut Self, value: bool) {
        HeapInternalsBase::SetDelaySweeperTasksForTesting(this as *mut HeapInternalsBase, Self::heap(this), value);
    }

    #[inline]
    pub unsafe fn MemoryReducerStateId(this: *mut Self) -> i32 {
        HeapInternalsBase::MemoryReducerStateId(this as *mut HeapInternalsBase, Self::heap(this))
    }

    #[inline]
    pub unsafe fn GrowNewSpaceToMaximumCapacity(this: *mut Self) {
        let mut scope = rt::room!(IsolateSafepointScope);
        IsolateSafepointScope::ctor(&raw mut scope, Self::heap(this));
        let _scope = rt::guard(&raw mut scope);
        let new_space = Heap::new_space(Self::heap(this));
        ((**(new_space as *const *const NewSpace_vtable)).GrowToMaximumCapacityForTesting)(new_space);
    }

    #[inline]
    pub unsafe fn SealCurrentObjects(this: *mut Self) {
        rt::check!(
            !(*v8_flags.p()).stress_concurrent_allocation.to_bool(),
            V8_Fatal,
            c"!v8_flags.stress_concurrent_allocation"
        );
        Self::InvokeMajorGC(this);
        Self::InvokeMajorGC(this);
        Heap::EnsureSweepingCompleted(
            Self::heap(this),
            heap_sweeping_forced_finalization_mode::kV8Only,
            complete_sweeping_reason::kTesting,
        );
        Heap::FreeMainThreadLinearAllocationAreas(Self::heap(this));
        let range_1: *mut OldSpace = Heap::old_space(Self::heap(this));
        let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
        while begin_1.op_ne(end_1) {
            let page = PageIterator::op_deref(&raw mut begin_1);
            NormalPage::MarkNeverAllocateForTesting(page);
            PageIterator::op_inc(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn ForceEvacuationCandidate(this: *mut Self, page: *mut NormalPage) { ForceEvacuationCandidate(page); }
}

impl WithHeapInternals_c6dd {
    #[inline]
    pub unsafe fn ForceEvacuationCandidate(this: *mut Self, page: *mut NormalPage) { ForceEvacuationCandidate(page); }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn EmptyNewSpaceUsingGC(this: *mut Self) { Self::InvokeMajorGC(this); }

    #[inline]
    pub unsafe fn NumberOfGlobalObjects(this: *mut Self) -> i32 {
        let mut count: i32 = 0;
        let mut iterator = rt::room!(HeapObjectIterator);
        HeapObjectIterator::ctor(&raw mut iterator, Self::heap(this), HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(&raw mut iterator);
        let mut obj = HeapObjectIterator::Next(&raw mut iterator);
        while !obj.is_null() {
            if IsJSGlobalObject_Tagged_HeapObject(obj) {
                count = count.wrapping_add(1);
            }
            obj = HeapObjectIterator::Next(&raw mut iterator);
        }
        count
    }

    #[inline]
    pub unsafe fn CreatePadding(
        ret: *mut vector_Handle_FixedArray,
        this: *mut Self,
        padding_size: i32,
        allocation: AllocationType,
        object_size: i32,
    ) {
        HeapInternalsBase::CreatePadding(
            ret,
            this as *mut HeapInternalsBase,
            Self::heap(this),
            padding_size,
            allocation,
            object_size,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatformAndHeapInternals {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatformAndHeapInternals_vtable {
    pub destroy: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub delete: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub SetUp: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub TearDown: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub TestBody: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub Setup: unsafe fn(*mut TestWithPlatformAndHeapInternals) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestWithPlatformAndHeapInternals_VTABLE: rt::Const<(rt::VTable<TestWithPlatformAndHeapInternals_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithPlatformAndHeapInternals_vtable {
            destroy: TestWithPlatformAndHeapInternals::dtor,
            delete: |p0| unsafe {
                TestWithPlatformAndHeapInternals::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TestWithPlatformAndHeapInternals {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const TestWithPlatformAndHeapInternals_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap_TestWithPlatform {
    pub base: TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap_TestWithPlatform_vtable {
    pub destroy: unsafe fn(*mut WithCppHeap_TestWithPlatform),
    pub delete: unsafe fn(*mut WithCppHeap_TestWithPlatform),
    pub SetUp: unsafe fn(*mut WithCppHeap_TestWithPlatform),
    pub TearDown: unsafe fn(*mut WithCppHeap_TestWithPlatform),
    pub TestBody: unsafe fn(*mut WithCppHeap_TestWithPlatform),
    pub Setup: unsafe fn(*mut WithCppHeap_TestWithPlatform) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithCppHeap_TestWithPlatform_VTABLE: rt::Const<(rt::VTable<WithCppHeap_TestWithPlatform_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithCppHeap_TestWithPlatform_vtable {
            destroy: WithCppHeap_TestWithPlatform::dtor,
            delete: |p0| unsafe {
                WithCppHeap_TestWithPlatform::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WithCppHeap_TestWithPlatform {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithPlatform::dtor(this as *mut TestWithPlatform); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap_c5ff {
    pub base: WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap_c5ff_vtable {
    pub destroy: unsafe fn(*mut WithCppHeap_c5ff),
    pub delete: unsafe fn(*mut WithCppHeap_c5ff),
    pub SetUp: unsafe fn(*mut WithCppHeap_c5ff),
    pub TearDown: unsafe fn(*mut WithCppHeap_c5ff),
    pub TestBody: unsafe fn(*mut WithCppHeap_c5ff),
    pub Setup: unsafe fn(*mut WithCppHeap_c5ff) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithCppHeap_c5ff_VTABLE: rt::Const<(rt::VTable<WithCppHeap_c5ff_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeap_c5ff_vtable {
        destroy: WithCppHeap_c5ff::dtor,
        delete: |p0| unsafe {
            WithCppHeap_c5ff::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeap_c5ff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test::dtor(
            this as *mut WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap_bc90 {
    pub base: WithStressCompaction_TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap_bc90_vtable {
    pub destroy: unsafe fn(*mut WithCppHeap_bc90),
    pub delete: unsafe fn(*mut WithCppHeap_bc90),
    pub SetUp: unsafe fn(*mut WithCppHeap_bc90),
    pub TearDown: unsafe fn(*mut WithCppHeap_bc90),
    pub TestBody: unsafe fn(*mut WithCppHeap_bc90),
    pub Setup: unsafe fn(*mut WithCppHeap_bc90) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithCppHeap_bc90_VTABLE: rt::Const<(rt::VTable<WithCppHeap_bc90_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeap_bc90_vtable {
        destroy: WithCppHeap_bc90::dtor,
        delete: |p0| unsafe {
            WithCppHeap_bc90::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeap_bc90 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithStressCompaction_TestWithPlatform::dtor(this as *mut WithStressCompaction_TestWithPlatform);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap_7f58 {
    pub base: WithMemoryReducerMockPlatformMixin_TestWithPlatform,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap_7f58_vtable {
    pub destroy: unsafe fn(*mut WithCppHeap_7f58),
    pub delete: unsafe fn(*mut WithCppHeap_7f58),
    pub SetUp: unsafe fn(*mut WithCppHeap_7f58),
    pub TearDown: unsafe fn(*mut WithCppHeap_7f58),
    pub TestBody: unsafe fn(*mut WithCppHeap_7f58),
    pub Setup: unsafe fn(*mut WithCppHeap_7f58) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithCppHeap_7f58_VTABLE: rt::Const<(rt::VTable<WithCppHeap_7f58_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeap_7f58_vtable {
        destroy: WithCppHeap_7f58::dtor,
        delete: |p0| unsafe {
            WithCppHeap_7f58::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeap_7f58 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithMemoryReducerMockPlatformMixin_TestWithPlatform::dtor(
            this as *mut WithMemoryReducerMockPlatformMixin_TestWithPlatform,
        );
    }
}

impl WithCppHeap_TestWithPlatform {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithPlatform::ctor(this as *mut TestWithPlatform);
        (*this).base.base.vptr = &raw const WithCppHeap_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(crate::include::v8_cppgc::CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        ));
    }
}

impl WithCppHeap_c5ff {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test::ctor(
            this as *mut WithDefaultPlatformMixin_WithSmallHeapFlagsMixin_Test,
        );
        *(this as *mut *const rt::Table) = &raw const WithCppHeap_c5ff_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(crate::include::v8_cppgc::CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        ));
    }
}

impl WithCppHeap_bc90 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithStressCompaction_TestWithPlatform::ctor(this as *mut WithStressCompaction_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const WithCppHeap_bc90_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(crate::include::v8_cppgc::CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        ));
    }
}

impl WithCppHeap_7f58 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithMemoryReducerMockPlatformMixin_TestWithPlatform::ctor(
            this as *mut WithMemoryReducerMockPlatformMixin_TestWithPlatform,
        );
        *(this as *mut *const rt::Table) = &raw const WithCppHeap_7f58_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(crate::include::v8_cppgc::CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        ));
    }
}

pub unsafe fn InYoungGeneration_Global_Object(
    isolate: *mut crate::include::v8_isolate::Isolate,
    global: *const Global_Object,
) -> bool {
    rt::check!(!FlagValues::single_generation.to_bool(), V8_Fatal, c"!v8_flags.single_generation");
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = PersistentBase_Object::Get(global as *const PersistentBase_Object, isolate);
    HeapLayout::InYoungGeneration_Tagged_HeapObject(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const tmp), false).op_deref().base,
    )
}

pub unsafe fn IsNewObjectInCorrectGeneration_Global_Object(
    isolate: *mut crate::include::v8_isolate::Isolate,
    global: *const Global_Object,
) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = PersistentBase_Object::Get(global as *const PersistentBase_Object, isolate);
    IsNewObjectInCorrectGeneration(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const tmp), false).op_deref().base,
    )
}

pub unsafe fn IsNewObjectInCorrectGeneration_TracedReference_Object(
    isolate: *mut crate::include::v8_isolate::Isolate,
    global: *const TracedReference_Object,
) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = BasicTracedReference_Object::Get(global as *const BasicTracedReference_Object, isolate);
    IsNewObjectInCorrectGeneration(
        Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const tmp), false).op_deref().base,
    )
}

// ManualGCScope allows for disabling GC heuristics. This is useful for tests
// that want to check specific corner cases around GC.
//
// The scope will finalize any ongoing GC on the provided Isolate.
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
    #[inline]
    pub unsafe fn new(p1: *mut ManualGCScope) -> Self {
        let this = Self { _empty: 0 };
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).manual_evacuation_candidates_selection, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue_bool::Set(&raw mut (*v8_flags.p()).manual_evacuation_candidates_selection, false);
    }
}
