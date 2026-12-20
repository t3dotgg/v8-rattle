// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-utils.cc, test/unittests/heap/heap-utils.h

use crate::instance_types;
use crate::include::v8_callbacks::kNoGCCallbackFlags;
use crate::include::v8_cppgc::CppHeapCreateParams;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{BasicTracedReference, TracedReference};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{
    vector_Handle_FixedArray, vector_i32, vector_unique_ptr_CustomSpaceBase, vector_vector_i32,
};
use crate::opaque::{ClearFreedMemoryModeTag, PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::base_Reversed_T_104_3096f;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_88ed3};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, NEW_SPACE, OLD_SPACE, allocation_type,
    garbage_collection_reason, garbage_collector, kMaxRegularHeapObjectSize, kTaggedAligned, kTaggedSize,
};
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue, FlagValues, v8_flags};
use crate::src::handles::handles::Handle;
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult, allocation_origin};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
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
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::heap::safepoint::{IsolateSafepointScope, SafepointScope, kGlobalSafepointForSharedSpaceIsolate};
use crate::src::heap::spaces::{PageIteratorImpl, Space, Space_vtable};
use crate::src::init::v8::V8;
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::elements_kind::TERMINAL_FAST_ELEMENTS_KIND;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase_ByteArray_u8};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::{HeapObject, IsJSGlobalObject_Tagged_HeapObject};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::{SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::heap::heap_unittest::WithStressCompaction_TestWithPlatform;
use crate::test_::unittests::heap::memory_reducer_unittest::WithMemoryReducerMockPlatformMixin_TestWithPlatform;
use crate::test_::unittests::heap::spaces_unittest::WithSmallHeapFlagsMixin_Test;
use crate::test_::unittests::test_utils::{
    IsolateWrapper, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin, WithIsolateMixin_42f9,
    WithIsolateMixin_9c72, WithIsolateMixin_TestJSSharedMemoryWithPlatform,
    WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateMixin_d51d, WithIsolateScopeMixin,
    WithIsolateScopeMixin_2df2, WithIsolateScopeMixin_2fbc, WithIsolateScopeMixin_fc78,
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
            rt::local!(scope, SafepointScope);
            SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
                scope,
                Heap::isolate(heap),
                kGlobalSafepointForSharedSpaceIsolate,
            );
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
        rt::check!(IncrementalMarking::IsMajorMarking(marking), V8_Fatal, c"marking->IsMajorMarking()");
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
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, Heap::isolate(heap));
    let _manual_gc_scope = rt::guard(manual_gc_scope);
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
            let fixed_array = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                max_array_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            if !out_handles.is_null() {
                vector_Handle_FixedArray::__Cr_push_back_T_7444b(out_handles, fixed_array);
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
    let range_2 = base_Reversed_T_104_3096f::<vector_i32>(&raw mut remaining_sizes);
    let mut begin_2 = range_2.base_begin_const_9c209();
    let end_2 = range_2.base_end_const_3780d();
    while __Cr_op_ne_T_T_222_5f9c1::<vector_i32>(begin_2, end_2) {
        let sizes_in_category = begin_2.__Cr_op_deref_const_390b9() as *const vector_i32;
        for size in
            rt::values(vector_i32::begin_const(sizes_in_category).__i_, vector_i32::end_const(sizes_in_category).__i_)
        {
            let array_length = FixedArrayLenFromSize(size);
            let fixed_array = FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                array_length as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            );
            if !out_handles.is_null() {
                vector_Handle_FixedArray::__Cr_push_back_T_7444b(out_handles, fixed_array);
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
    pub unsafe fn call(this: *const Self, node: internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject>) {
        let node_size = FreeSpace::Size(node.op_arrow());
        if node_size >= kMaxRegularHeapObjectSize {
            vector_i32::__Cr_push_back_T_7444b((*this).available_sizes, node_size);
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
        vector_vector_i32::__Cr_push_back_T_5c91b((*this).remaining_sizes, &mut rt::scoped(vector_i32::new()).0);
        let sizes_in_category = vector_vector_i32::op_index(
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
    pub unsafe fn call(this: *const Self, node: internal_Tagged_c3d49<FreeSpace, Tagged_HeapObject>) {
        let node_size = FreeSpace::Size(node.op_arrow());
        vector_i32::__Cr_push_back_T_7444b((*this).sizes_in_category, node_size);
    }
}

impl HeapInternalsBase {
    pub unsafe fn SimulateFullSpace_NewSpace_ptr(
        this: *mut Self,
        new_space: *mut NewSpace,
        out_handles: *mut vector_Handle_FixedArray,
    ) {
        let heap = BaseSpace::heap(new_space as *const BaseSpace);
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
        Heap::EnsureSweepingCompleted(
            BaseSpace::heap(new_space as *const BaseSpace),
            heap_sweeping_forced_finalization_mode::kUnifiedHeap,
            complete_sweeping_reason::kTesting,
        );
        if (*v8_flags.p()).minor_ms.to_bool() {
            let space = PagedNewSpace::paged_space(Heap::paged_new_space(heap));
            PagedSpaceForNewSpace::AllocatePageUpToCapacityForTesting(space);
            let mut begin_1 = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
            let end_1 = PagedSpaceBase::end(space as *mut PagedSpaceBase);
            while begin_1.internal_op_ne_T_const_55b61(end_1) {
                let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
                FillPageInPagedSpace(page, out_handles);
                PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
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
        vector_Handle_FixedArray::__Cr_push_back_T_780bf(
            ret,
            FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length as u32,
                allocation,
                AllocationHint::new(),
            ),
        );
        rt::check!((allocation == allocation_type::kYoung && {
            let this_3 = Heap::new_space(heap) as *const NewSpace;
            ((**(this_3 as *const *const NewSpace_vtable)).Contains)(this_3, rt::same_bytes((*vector_Handle_FixedArray::back(ret)).internal_op_deref_const_a21ff().base))
        }) || (allocation == allocation_type::kOld && Heap::InOldSpace(heap, Tagged_Object::new_TaggedImpl_1_usize((*vector_Handle_FixedArray::back(ret)).internal_op_deref_const_a21ff().base.base))) || FlagValues::single_generation.to_bool(), V8_Fatal, c"(allocation == AllocationType::kYoung && heap->new_space()->Contains(*handles.back())) || (allocation == AllocationType::kOld && heap->InOldSpace(*handles.back())) || v8_flags.single_generation");
        free_memory = free_memory.wrapping_sub(HeapObject::Size(
            (*vector_Handle_FixedArray::back(ret)).internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
        ));
    }
    Heap::FreeMainThreadLinearAllocationAreas(heap);
    core::mem::forget(_handles);
}

pub unsafe fn FillCurrentSemiSpacePageButNBytes(
    space: *mut SemiSpaceNewSpace,
    extra_bytes: i32,
    out_handles: *mut vector_Handle_FixedArray,
) {
    // We cannot rely on `space->limit()` to point to the end of the current page
    // in the case where inline allocations are disabled, it actually points to
    // the current allocation pointer.
    let space_remaining = SemiSpaceNewSpace::GetSpaceRemainingOnCurrentPageForTesting(space);
    let _cmp = CmpGEImpl_i32_i32(space_remaining, extra_bytes);
    rt::check!(_cmp, V8_Fatal, c"space_remaining >= extra_bytes");
    let new_linear_size = space_remaining.wrapping_sub(extra_bytes);
    if new_linear_size == 0 {
        return;
    }
    rt::local!(handles, vector_Handle_FixedArray);
    CreatePadding(
        handles,
        BaseSpace::heap(space as *const BaseSpace),
        new_linear_size,
        allocation_type::kYoung,
        kMaxRegularHeapObjectSize,
    );
    let _handles = rt::guard(handles);
    if !out_handles.is_null() {
        vector_Handle_FixedArray::__Cr_insert_T_T_T_542_c4e87(
            out_handles,
            __wrap_iter::<*const Handle<FixedArray>>::new_T_56(vector_Handle_FixedArray::end(out_handles)),
            vector_Handle_FixedArray::begin(handles),
            vector_Handle_FixedArray::end(handles),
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
    rt::local!(manual_gc_scope, ManualGCScope);
    ManualGCScope::ctor(manual_gc_scope, Heap::isolate(BaseSpace::heap(space as *const BaseSpace)));
    let _manual_gc_scope = rt::guard(manual_gc_scope);
    rt::local!(safepoint_scope, SafepointScope);
    SafepointScope::ctor_GlobalSafepointForSharedSpaceIsolateTag(
        safepoint_scope,
        Heap::isolate(BaseSpace::heap(space as *const BaseSpace)),
        kGlobalSafepointForSharedSpaceIsolate,
    );
    let _safepoint_scope = rt::guard(safepoint_scope);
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
        rt::local!(pause_observers, PauseAllocationObserversScope);
        PauseAllocationObserversScope::ctor(pause_observers, BaseSpace::heap(space as *const BaseSpace));
        let _pause_observers = rt::guard(pause_observers);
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
        rt::local!(pause_observers, PauseAllocationObserversScope);
        PauseAllocationObserversScope::ctor(pause_observers, BaseSpace::heap(space as *const BaseSpace));
        let _pause_observers = rt::guard(pause_observers);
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
        StrongAlias::<ClearFreedMemoryModeTag, bool>::base_new_T_68e01(false),
        __Cr_optional_15d95::<u8>::__Cr_new_7944d(),
    );
    obj
}

pub unsafe fn AlignOldSpace(heap: *mut Heap, alignment: AllocationAlignment, offset: i32) -> usize {
    let old_space = IsolateData::old_allocation_info(Isolate::isolate_data(Heap::isolate(heap)));
    let fill = MainAllocator::GetFillToAlign(LinearAllocationArea::top(old_space), alignment);
    let allocation = fill.wrapping_add(offset);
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

impl HeapInternalsBase {
    pub unsafe fn AllocateRawForTest(
        heap: *mut Heap,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        Heap::AllocateRaw(heap, size_in_bytes, type_, origin, kTaggedAligned)
    }

    /// This is the same as Factory::NewByteArray, except it doesn't retry on
    /// allocation failure.
    pub unsafe fn AllocateByteArrayForTest(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        let size = PrimitiveArrayBase_ByteArray_u8::internal_SizeFor_i32_899b3(length as i32);
        let mut result = Tagged_HeapObject::new();
        let allocation = Heap::AllocateRaw(heap, size, allocation_type, allocation_origin::kRuntime, kTaggedAligned);
        if !allocation.To_HeapObject(&raw mut result) {
            return allocation;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            result.op_arrow(),
            Heap::isolate(heap),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                ReadOnlyRoots::new(heap).byte_array_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<ByteArray>(
                result,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut FixedArrayBase,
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
        let size = TaggedArrayBase_FixedArray_Object::internal_SizeFor_i32_c090c(length as i32);
        let mut obj = Tagged_HeapObject::new();
        let result = Heap::AllocateRaw(heap, size, allocation, allocation_origin::kRuntime, kTaggedAligned);
        if !result.To_HeapObject(&raw mut obj) {
            return result;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            Heap::isolate(heap),
            internal_Tagged_c3d49::<Map, Tagged_HeapObject>::internal_new_T_768_ad19d::<Map>(
                ReadOnlyRoots::new(heap).fixed_array_map(),
            ),
            SKIP_WRITE_BARRIER,
        );
        let array = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<FixedArray>(
            obj,
            SourceLocation::CurrentIfDebug(),
        );
        FixedArrayBase::set_length(array.op_arrow() as *mut FixedArrayBase, length);
        MemsetTagged_T::<CompressedObjectSlot>(
            TaggedArrayBase_FixedArray_Object::internal_RawFieldOfFirstElement_const_04709(
                array.op_arrow() as *const TaggedArrayBase_FixedArray_Object
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<Undefined>(ReadOnlyRoots::new(heap).undefined_value()),
            length as usize,
        );
        AllocationResult::FromObject(array.base)
    }

    /// This is the same as Factory::NewContextfulMapForCurrentContext, except it
    /// doesn't retry on allocation failure.
    pub unsafe fn AllocateMapForTest(this: *mut Self, isolate: *mut Isolate) -> AllocationResult {
        let heap = Isolate::heap(isolate);
        let mut obj = Tagged_HeapObject::new();
        let alloc_ =
            Heap::AllocateRaw(heap, Map::kSize, allocation_type::kMap, allocation_origin::kRuntime, kTaggedAligned);
        if !alloc_.To_HeapObject(&raw mut obj) {
            return alloc_;
        }
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.op_arrow(),
            isolate,
            Isolate::meta_map(isolate).internal_op_deref_const_a21ff(),
            UPDATE_WRITE_BARRIER,
        );
        AllocationResult::FromObject(
            Factory::InitializeMap(
                Isolate::factory(isolate),
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Map>(obj, SourceLocation::CurrentIfDebug()),
                instance_types::JS_OBJECT_TYPE,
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
        StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
        StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
    );
}

#[inline]
pub unsafe fn InvokeMajorGC_GCFlag(isolate: *mut Isolate, gc_flag: GCFlag) {
    Heap::CollectAllGarbage(
        Isolate::heap(isolate),
        Flags::<u8, u8>::base_new_T_a7beb(gc_flag),
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
        StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
    );
}

#[inline]
pub unsafe fn InvokeMinorGC(isolate: *mut Isolate) {
    Heap::CollectGarbage(
        Isolate::heap(isolate),
        NEW_SPACE,
        garbage_collection_reason::kTesting,
        kNoGCCallbackFlags,
        StrongAlias::<PerformHeapLimitCheckTag, bool>::base_new_T_68e01(true),
        StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::base_new_T_68e01(true),
    );
}

#[inline]
pub unsafe fn InvokeAtomicMajorGC(isolate: *mut Isolate) {
    let heap = Isolate::heap(isolate);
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
pub struct WithHeapInternals<TMixin> {
    pub base: TMixin,
}

pub type WithHeapInternals_TestJSSharedMemoryWithIsolate =
    WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals_vtable<TMixin> {
    pub destroy: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub delete: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub SetUp: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub TearDown: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub TestBody: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub Setup: unsafe fn(*mut WithHeapInternals<TMixin>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub type WithHeapInternals_TestJSSharedMemoryWithIsolate_vtable = WithHeapInternals_vtable<
    WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>,
>;

pub static WithHeapInternals_TestJSSharedMemoryWithIsolate_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternals_TestJSSharedMemoryWithIsolate_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternals_TestJSSharedMemoryWithIsolate_vtable {
        destroy: WithHeapInternals_TestJSSharedMemoryWithIsolate::internal_dtor_61e9f,
        delete: |p0| unsafe {
            WithHeapInternals_TestJSSharedMemoryWithIsolate::internal_dtor_61e9f(p0);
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
    pub unsafe fn internal_dtor_61e9f(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_dtor_526f5(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
    }

    #[inline]
    pub unsafe fn internal_ctor_447a8(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>::internal_ctor_10ddf(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const WithHeapInternals_TestJSSharedMemoryWithIsolate_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn SetForceGCOnNextAllocation(this: *mut Self, value: bool) {
        HeapInternalsBase::SetForceGCOnNextAllocation(this as *mut HeapInternalsBase, Self::heap(this), value);
    }
}

pub static WithHeapInternals_bd92_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternals_vtable<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternals_vtable::<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>> {
        destroy: WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>>::internal_dtor_5a7c3,
        delete: |p0| unsafe {
            WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>>::internal_dtor_5a7c3(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>> {
    #[inline]
    pub unsafe fn internal_dtor_5a7c3(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin_fc78>::internal_dtor_89a99(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_7895f(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin_fc78>::internal_ctor_c66c3(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin_fc78>,
        );
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_bd92_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub type TestWithHeapInternals =
    WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>>;

pub type TestWithHeapInternals_vtable = WithHeapInternals_vtable<
    WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>,
>;

pub static TestWithHeapInternals_VTABLE: rt::Const<(rt::VTable<TestWithHeapInternals_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TestWithHeapInternals_vtable {
            destroy: TestWithHeapInternals::internal_dtor_21f86,
            delete: |p0| unsafe {
                TestWithHeapInternals::internal_dtor_21f86(p0);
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
    pub unsafe fn internal_dtor_21f86(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::internal_dtor_e3049(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>);
    }

    #[inline]
    pub unsafe fn internal_ctor_86710(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>::internal_ctor_b9744(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>>);
        *(this as *mut *const rt::Table) = &raw const TestWithHeapInternals_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn InvokeAtomicMajorGC(this: *mut Self) {
        InvokeAtomicMajorGC(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ));
    }

    #[inline]
    pub unsafe fn InvokeAtomicMinorGC(this: *mut Self) {
        InvokeAtomicMinorGC(WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
        ));
    }

    #[inline]
    pub unsafe fn InvokeMemoryReducingMajorGCs(this: *mut Self) {
        InvokeMemoryReducingMajorGCs(
            WithIsolateScopeMixin::<WithIsolateMixin_WithCppHeap_TestWithPlatform>::i_isolate(
                this as *const WithIsolateScopeMixin<WithIsolateMixin_WithCppHeap_TestWithPlatform>,
            ),
        );
    }

    #[inline]
    pub unsafe fn OldGenerationSpaceAvailable(this: *mut Self) -> usize {
        HeapInternalsBase::OldGenerationSpaceAvailable(Self::heap(this))
    }

    #[inline]
    pub unsafe fn SimulateFullSpace_NewSpace_ptr(
        this: *mut Self,
        space: *mut NewSpace,
        out_handles: *mut vector_Handle_FixedArray,
    ) {
        HeapInternalsBase::SimulateFullSpace_NewSpace_ptr(this as *mut HeapInternalsBase, space, out_handles);
    }

    #[inline]
    pub unsafe fn FillCurrentPage(this: *mut Self, space: *mut NewSpace, out_handles: *mut vector_Handle_FixedArray) {
        HeapInternalsBase::FillCurrentPage(this as *mut HeapInternalsBase, space, out_handles);
    }

    #[inline]
    pub unsafe fn AllocateMapForTest(this: *mut Self, isolate: *mut Isolate) -> AllocationResult {
        HeapInternalsBase::AllocateMapForTest(this as *mut HeapInternalsBase, isolate)
    }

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
        rt::local!(scope, IsolateSafepointScope);
        IsolateSafepointScope::ctor(scope, Self::heap(this));
        let _scope = rt::guard(scope);
        let new_space = Heap::new_space(Self::heap(this));
        ((**(new_space as *const *const NewSpace_vtable)).GrowToMaximumCapacityForTesting)(new_space);
    }

    #[inline]
    pub unsafe fn SealCurrentObjects(this: *mut Self) {
        // If you see this check failing, disable the flag at the start of your
        // test: v8_flags.stress_concurrent_allocation.Set(false); Background
        // thread allocating concurrently interferes with this function.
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
        let range_1 = Heap::old_space(Self::heap(this));
        let mut begin_1 = PagedSpaceBase::begin(range_1 as *mut PagedSpaceBase);
        let end_1 = PagedSpaceBase::end(range_1 as *mut PagedSpaceBase);
        while begin_1.internal_op_ne_T_const_55b61(end_1) {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::op_deref(&raw mut begin_1);
            NormalPage::MarkNeverAllocateForTesting(page);
            PageIteratorImpl::<NormalPage, *mut NormalPage>::internal_op_inc_eee87(&raw mut begin_1);
        }
    }

    #[inline]
    pub unsafe fn EmptyNewSpaceUsingGC(this: *mut Self) { Self::InvokeMajorGC(this); }

    #[inline]
    pub unsafe fn NumberOfGlobalObjects(this: *mut Self) -> i32 {
        let mut count: i32 = 0;
        rt::local!(iterator, HeapObjectIterator);
        HeapObjectIterator::ctor(iterator, Self::heap(this), HeapObjectIterator::kNoFiltering);
        let _iterator = rt::guard(iterator);
        let mut obj = HeapObjectIterator::Next(iterator);
        while !obj.is_null() {
            if IsJSGlobalObject_Tagged_HeapObject(obj) {
                count = count.wrapping_add(1);
            }
            obj = HeapObjectIterator::Next(iterator);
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

pub type WithHeapInternals_c91d =
    WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_42f9>>>;

pub type WithHeapInternals_c91d_vtable =
    WithHeapInternals_vtable<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_42f9>>>;

pub static WithHeapInternals_c91d_VTABLE: rt::Const<(rt::VTable<WithHeapInternals_c91d_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternals_c91d_vtable {
            destroy: WithHeapInternals_c91d::internal_dtor_65b96,
            delete: |p0| unsafe {
                WithHeapInternals_c91d::internal_dtor_65b96(p0);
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
    pub unsafe fn internal_dtor_65b96(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_42f9>>::internal_dtor_5bed1(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_42f9>>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_beb99(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_42f9>>::internal_ctor_c0c5e(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_42f9>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_c91d_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub type WithHeapInternals_c6dd =
    WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_d51d>>>;

pub type WithHeapInternals_c6dd_vtable =
    WithHeapInternals_vtable<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_d51d>>>;

pub static WithHeapInternals_c6dd_VTABLE: rt::Const<(rt::VTable<WithHeapInternals_c6dd_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternals_c6dd_vtable {
            destroy: WithHeapInternals_c6dd::internal_dtor_bdd07,
            delete: |p0| unsafe {
                WithHeapInternals_c6dd::internal_dtor_bdd07(p0);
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
    pub unsafe fn internal_dtor_bdd07(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_d51d>>::internal_dtor_77d02(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_d51d>>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_90930(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_d51d>>::internal_ctor_c44e9(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_d51d>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_c6dd_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub type WithHeapInternals_f0e5 =
    WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_9c72>>>;

pub type WithHeapInternals_f0e5_vtable =
    WithHeapInternals_vtable<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_9c72>>>;

pub static WithHeapInternals_f0e5_VTABLE: rt::Const<(rt::VTable<WithHeapInternals_f0e5_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternals_f0e5_vtable {
            destroy: WithHeapInternals_f0e5::internal_dtor_0ad82,
            delete: |p0| unsafe {
                WithHeapInternals_f0e5::internal_dtor_0ad82(p0);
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
    pub unsafe fn internal_dtor_0ad82(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_9c72>>::internal_dtor_1643d(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_9c72>>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_f8174(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_9c72>>::internal_ctor_ac255(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_9c72>>,
        );
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_f0e5_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithHeapInternals_e674_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternals_vtable<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternals_vtable::<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>> {
        destroy: WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>>::internal_dtor_a1d9e,
        delete: |p0| unsafe {
            WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>>::internal_dtor_a1d9e(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>> {
    #[inline]
    pub unsafe fn internal_dtor_a1d9e(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin_2fbc>::internal_dtor_ef304(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_4644a(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin_2fbc>::internal_ctor_33caa(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin_2fbc>,
        );
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_e674_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WithHeapInternals_1c1e_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternals_vtable<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternals_vtable::<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>> {
        destroy: WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>>::internal_dtor_d6668,
        delete: |p0| unsafe {
            WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>>::internal_dtor_d6668(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>> {
    #[inline]
    pub unsafe fn internal_dtor_d6668(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin_2df2>::internal_dtor_7ee10(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_72107(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixin_2df2>::internal_ctor_917dc(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixin_2df2>,
        );
        *(this as *mut *const rt::Table) = &raw const WithHeapInternals_1c1e_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl<T: Copy> WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T, 0>>>> {
    #[inline]
    pub unsafe fn InvokeMajorGC(this: *mut Self) {
        InvokeMajorGC(WithIsolateScopeMixin::<WithIsolateMixin<T, 0>>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin<T, 0>>,
        ));
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap {
        Isolate::heap(WithIsolateScopeMixin::<WithIsolateMixin<T, 0>>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin<T, 0>>,
        ))
    }

    #[inline]
    pub unsafe fn SimulateFullSpace(space: *mut PagedSpace) { HeapInternalsBase::SimulateFullSpace(space); }
}

impl<T: Copy> WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<T>, 0>>>> {
    #[inline]
    pub unsafe fn InvokeMinorGC(this: *mut Self) {
        InvokeMinorGC(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<T>, 0>>::i_isolate(
            this as *const WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<T>, 0>>,
        ));
    }

    #[inline]
    pub unsafe fn SimulateIncrementalMarking(this: *mut Self, force_completion: bool) {
        HeapInternalsBase::SimulateIncrementalMarking(
            this as *mut HeapInternalsBase,
            Self::heap(this),
            force_completion,
        );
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

    #[inline]
    pub unsafe fn AllocateFixedArrayForTest(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation: AllocationType,
    ) -> AllocationResult {
        HeapInternalsBase::AllocateFixedArrayForTest(this as *mut HeapInternalsBase, heap, length, allocation)
    }

    #[inline]
    pub unsafe fn SetForceOOM(this: *mut Self, value: bool) {
        HeapInternalsBase::SetForceOOM(this as *mut HeapInternalsBase, Self::heap(this), value);
    }

    #[inline]
    pub unsafe fn ForceEvacuationCandidate(this: *mut Self, page: *mut NormalPage) { ForceEvacuationCandidate(page); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatformAndHeapInternals {
    pub base: WithDefaultPlatformMixin<Test>,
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
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const TestWithPlatformAndHeapInternals_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap<TMixin> {
    pub base: TMixin,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap_vtable<TMixin> {
    pub destroy: unsafe fn(*mut WithCppHeap<TMixin>),
    pub delete: unsafe fn(*mut WithCppHeap<TMixin>),
    pub SetUp: unsafe fn(*mut WithCppHeap<TMixin>),
    pub TearDown: unsafe fn(*mut WithCppHeap<TMixin>),
    pub TestBody: unsafe fn(*mut WithCppHeap<TMixin>),
    pub Setup: unsafe fn(*mut WithCppHeap<TMixin>) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WithCppHeap_TestWithPlatform_VTABLE: rt::Const<(
    rt::VTable<WithCppHeap_vtable<WithDefaultPlatformMixin<Test>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeap_vtable::<WithDefaultPlatformMixin<Test>> {
        destroy: WithCppHeap::<WithDefaultPlatformMixin<Test>>::internal_dtor_e3239,
        delete: |p0| unsafe {
            WithCppHeap::<WithDefaultPlatformMixin<Test>>::internal_dtor_e3239(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeap<WithDefaultPlatformMixin<Test>> {
    #[inline]
    pub unsafe fn internal_dtor_e3239(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_dtor_f9578(this as *mut WithDefaultPlatformMixin<Test>);
    }

    #[inline]
    pub unsafe fn internal_ctor_c1a02(this: *mut Self) {
        WithDefaultPlatformMixin::<Test>::v8_ctor_5a2f3(this as *mut WithDefaultPlatformMixin<Test>);
        (*this).base.base.vptr = &raw const WithCppHeap_TestWithPlatform_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(crate::include::v8_cppgc::CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        ));
    }
}

pub static WithCppHeap_c5ff_VTABLE: rt::Const<(
    rt::VTable<WithCppHeap_vtable<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeap_vtable::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>> {
        destroy: WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>>::internal_dtor_90870,
        delete: |p0| unsafe {
            WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>>::internal_dtor_90870(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>> {
    #[inline]
    pub unsafe fn internal_dtor_90870(this: *mut Self) {
        WithDefaultPlatformMixin::<WithSmallHeapFlagsMixin_Test>::v8_dtor_9bd77(
            this as *mut WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_0151c(this: *mut Self) {
        WithDefaultPlatformMixin::<WithSmallHeapFlagsMixin_Test>::v8_ctor_56a7c(
            this as *mut WithDefaultPlatformMixin<WithSmallHeapFlagsMixin_Test>,
        );
        *(this as *mut *const rt::Table) = &raw const WithCppHeap_c5ff_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(crate::include::v8_cppgc::CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        ));
    }
}

pub static WithCppHeap_bc90_VTABLE: rt::Const<
    (rt::VTable<WithCppHeap_vtable<WithStressCompaction_TestWithPlatform>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeap_vtable::<WithStressCompaction_TestWithPlatform> {
        destroy: WithCppHeap::<WithStressCompaction_TestWithPlatform>::internal_dtor_f1d21,
        delete: |p0| unsafe {
            WithCppHeap::<WithStressCompaction_TestWithPlatform>::internal_dtor_f1d21(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeap<WithStressCompaction_TestWithPlatform> {
    #[inline]
    pub unsafe fn internal_dtor_f1d21(this: *mut Self) {
        WithStressCompaction_TestWithPlatform::dtor(this as *mut WithStressCompaction_TestWithPlatform);
    }

    #[inline]
    pub unsafe fn internal_ctor_db357(this: *mut Self) {
        WithStressCompaction_TestWithPlatform::ctor(this as *mut WithStressCompaction_TestWithPlatform);
        *(this as *mut *const rt::Table) = &raw const WithCppHeap_bc90_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(crate::include::v8_cppgc::CppHeap::Create(
            V8::GetCurrentPlatform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(vector_unique_ptr_CustomSpaceBase::new()).0)).0,
        ));
    }
}

pub static WithCppHeap_7f58_VTABLE: rt::Const<(
    rt::VTable<WithCppHeap_vtable<WithMemoryReducerMockPlatformMixin_TestWithPlatform>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeap_vtable::<WithMemoryReducerMockPlatformMixin_TestWithPlatform> {
        destroy: WithCppHeap::<WithMemoryReducerMockPlatformMixin_TestWithPlatform>::internal_dtor_50743,
        delete: |p0| unsafe {
            WithCppHeap::<WithMemoryReducerMockPlatformMixin_TestWithPlatform>::internal_dtor_50743(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WithCppHeap<WithMemoryReducerMockPlatformMixin_TestWithPlatform> {
    #[inline]
    pub unsafe fn internal_dtor_50743(this: *mut Self) {
        WithMemoryReducerMockPlatformMixin_TestWithPlatform::dtor(
            this as *mut WithMemoryReducerMockPlatformMixin_TestWithPlatform,
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_3fe6f(this: *mut Self) {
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
    global: *const Global<Object>,
) -> bool {
    rt::check!(!FlagValues::single_generation.to_bool(), V8_Fatal, c"!v8_flags.single_generation");
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = PersistentBase::<Object>::Get(global as *const PersistentBase<Object>, isolate);
    HeapLayout::InYoungGeneration_Tagged_HeapObject(
        Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const tmp), false)
            .internal_op_deref_const_6bcd5()
            .base,
    )
}

pub unsafe fn IsNewObjectInCorrectGeneration_Global_Object(
    isolate: *mut crate::include::v8_isolate::Isolate,
    global: *const Global<Object>,
) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = PersistentBase::<Object>::Get(global as *const PersistentBase<Object>, isolate);
    IsNewObjectInCorrectGeneration(
        Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const tmp), false)
            .internal_op_deref_const_6bcd5()
            .base,
    )
}

pub unsafe fn IsNewObjectInCorrectGeneration_TracedReference_Object(
    isolate: *mut crate::include::v8_isolate::Isolate,
    global: *const TracedReference<Object>,
) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = BasicTracedReference::<Object>::Get(global as *const BasicTracedReference<Object>, isolate);
    IsNewObjectInCorrectGeneration(
        Utils::OpenDirectHandle_Object_ptr(Local::<Object>::op_deref(&raw const tmp), false)
            .internal_op_deref_const_6bcd5()
            .base,
    )
}

/// ManualGCScope allows for disabling GC heuristics. This is useful for tests
/// that want to check specific corner cases around GC.
///
/// The scope will finalize any ongoing GC on the provided Isolate.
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
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).manual_evacuation_candidates_selection, true);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).manual_evacuation_candidates_selection, false);
    }
}
