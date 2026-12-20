// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-utils.cc, test/unittests/heap/heap-utils.h

use crate::instance_types;
use crate::include::v8_isolate;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Get, Global, PersistentBase};
use crate::lib::iterator::{__wrap_iter, ne_ptr___wrap_iter, reverse_iterator};
use crate::lib::optional::optional;
use crate::lib::vector::{
    VectorCustomSpaceBase, VectorFixedArrayHandleAllocator, VectorI32Allocator, VectorI32VectorAllocator,
};
use crate::opaque::{ClearFreedMemoryModeTag, PerformHeapLimitCheckTag, PerformIneffectiveMarkCompactCheckTag};
use crate::src::api::api::Utils;
use crate::src::base::flags::Flags;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_3, check_eq_2, check_ge};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::flags::flags::{FlagValue, FlagValues, V8_FLAGS};
use crate::src::handles::handles::Handle;
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::base_space::BaseSpace;
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::free_list::{Call, FreeListCategory};
use crate::src::heap::gc_tracer::GCTracer;
use crate::src::heap::heap::{
    CompleteSweepingReason, GCFlag, Heap, HeapObjectIterator, HeapObjectsFiltering, SweepingForcedFinalizationMode,
};
use crate::src::heap::heap_allocator::HeapAllocator;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::incremental_marking::IncrementalMarking;
use crate::src::heap::linear_allocation_area::LinearAllocationArea;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::memory_reducer::{MemoryReducer, MemoryReducerState};
use crate::src::heap::mutable_page::MutablePage;
use crate::src::heap::new_spaces::{NewSpace, NewSpaceVtable, PagedNewSpace, PagedSpaceForNewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, IsolateSafepointScope, SafepointScope};
use crate::src::heap::spaces::{PageIteratorImpl, Space, SpaceVtable};
use crate::src::init::v8::V8;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::{HeapObject, is_js_global_object_heap_object};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::cctest::heap::heap_utils;
use crate::test_::unittests::heap::heap_unittest::WithStressCompaction;
use crate::test_::unittests::heap::memory_reducer_unittest::WithMemoryReducerMockPlatformMixin;
use crate::test_::unittests::heap::spaces_unittest::WithSmallHeapFlagsMixin;
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWrapper, WithDefaultPlatformMixinVtable, WithInternalIsolateMixin, WithIsolateMixin,
    WithIsolateMixinTestJSSharedMemoryWithPlatform, WithIsolateMixinTestWithPlatformWithCppHeap,
    WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap,
    WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap,
    WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
    WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin,
    WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin,
    WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2, WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapInternalsBase {
    pub _empty: u8,
}

#[inline]
pub unsafe fn invoke_major_gc(isolate: *mut Isolate) {
    Heap::collect_garbage(
        Isolate::heap(isolate),
        AllocationSpace::OLD_SPACE,
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
        StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
    );
}

#[inline]
pub unsafe fn invoke_major_gc_with_gc_flag(isolate: *mut Isolate, gc_flag: GCFlag) {
    Heap::collect_all_garbage(
        Isolate::heap(isolate),
        <Flags<GCFlag, u8>>::from_flag_gc_flag(gc_flag),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
    );
}

#[inline]
pub unsafe fn invoke_minor_gc(isolate: *mut Isolate) {
    Heap::collect_garbage(
        Isolate::heap(isolate),
        AllocationSpace::NEW_SPACE,
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
        StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
    );
}

#[inline]
pub unsafe fn invoke_atomic_major_gc(isolate: *mut Isolate) {
    let heap = Isolate::heap(isolate);
    Heap::precise_collect_all_garbage(
        heap,
        <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
    );
    if Heap::sweeping_in_progress(heap) {
        Heap::ensure_sweeping_completed(
            heap,
            SweepingForcedFinalizationMode::UnifiedHeap,
            CompleteSweepingReason::Testing,
        );
    }
}

#[inline]
pub unsafe fn invoke_atomic_minor_gc(isolate: *mut Isolate) {
    invoke_minor_gc(isolate);
    let heap = Isolate::heap(isolate);
    if Heap::sweeping_in_progress(heap) {
        Heap::ensure_sweeping_completed(
            heap,
            SweepingForcedFinalizationMode::UnifiedHeap,
            CompleteSweepingReason::Testing,
        );
    }
}

#[inline]
pub unsafe fn invoke_memory_reducing_major_gcs(isolate: *mut Isolate) {
    Heap::collect_all_available_garbage(Isolate::heap(isolate), GarbageCollectionReason::Testing);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternalsVtable<TMixin> {
    pub base: TMixin,
}

pub type WithHeapInternalsTestJSSharedMemoryWithIsolate = WithHeapInternalsVtable<
    WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
>;

impl WithHeapInternalsTestJSSharedMemoryWithIsolate {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>);
        *(this as *mut *const rt::Table) =
            &raw const WITH_HEAP_INTERNALS_TEST_JS_SHARED_MEMORY_WITH_ISOLATE_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn set_force_gc_on_next_allocation(this: *mut Self, value: bool) {
        HeapInternalsBase::set_force_gc_on_next_allocation(this as *mut HeapInternalsBase, Self::heap(this), value);
    }
}

impl
    WithHeapInternalsVtable<
        WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>);
        *(this as *mut *const rt::Table) = &raw const WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub type WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin =
    WithHeapInternalsVtable<
        WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>,
    >;

impl WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn invoke_atomic_major_gc(this: *mut Self) {
        invoke_atomic_major_gc(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        ));
    }

    #[inline]
    pub unsafe fn invoke_atomic_minor_gc(this: *mut Self) {
        invoke_atomic_minor_gc(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
            this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
        ));
    }

    #[inline]
    pub unsafe fn invoke_memory_reducing_major_gcs(this: *mut Self) {
        invoke_memory_reducing_major_gcs(
            WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithCppHeap>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>,
            ),
        );
    }

    #[inline]
    pub unsafe fn old_generation_space_available(this: *mut Self) -> usize {
        HeapInternalsBase::old_generation_space_available(Self::heap(this))
    }

    #[inline]
    pub unsafe fn simulate_full_space_new_space(
        this: *mut Self,
        space: *mut NewSpace,
        out_handles: *mut VectorFixedArrayHandleAllocator,
    ) {
        HeapInternalsBase::simulate_full_space_new_space(this as *mut HeapInternalsBase, space, out_handles);
    }

    #[inline]
    pub unsafe fn fill_current_page(
        this: *mut Self,
        space: *mut NewSpace,
        out_handles: *mut VectorFixedArrayHandleAllocator,
    ) {
        HeapInternalsBase::fill_current_page(this as *mut HeapInternalsBase, space, out_handles);
    }

    #[inline]
    pub unsafe fn allocate_map_for_test(this: *mut Self, isolate: *mut Isolate) -> AllocationResult {
        HeapInternalsBase::allocate_map_for_test(this as *mut HeapInternalsBase, isolate)
    }

    #[inline]
    pub unsafe fn set_delay_sweeper_tasks_for_testing(this: *mut Self, value: bool) {
        HeapInternalsBase::set_delay_sweeper_tasks_for_testing(this as *mut HeapInternalsBase, Self::heap(this), value);
    }

    #[inline]
    pub unsafe fn memory_reducer_state_id(this: *mut Self) -> i32 {
        HeapInternalsBase::memory_reducer_state_id(this as *mut HeapInternalsBase, Self::heap(this))
    }

    #[inline]
    pub unsafe fn grow_new_space_to_maximum_capacity(this: *mut Self) {
        rt::object!(scope = IsolateSafepointScope::construct(Self::heap(this)));
        let new_space = Heap::new_space(Self::heap(this));
        ((**(new_space as *const *const NewSpaceVtable)).grow_to_maximum_capacity_for_testing)(new_space);
    }

    #[inline]
    pub unsafe fn seal_current_objects(this: *mut Self) {
        // If you see this check failing, disable the flag at the start of your
        // test: v8_flags.stress_concurrent_allocation.Set(false); Background
        // thread allocating concurrently interferes with this function.
        check!(!(*V8_FLAGS.p()).stress_concurrent_allocation.to_bool(), c"!v8_flags.stress_concurrent_allocation");
        Self::invoke_major_gc(this);
        Self::invoke_major_gc(this);
        Heap::ensure_sweeping_completed(
            Self::heap(this),
            SweepingForcedFinalizationMode::V8Only,
            CompleteSweepingReason::Testing,
        );
        Heap::free_main_thread_linear_allocation_areas(Self::heap(this));
        let range = Heap::old_space(Self::heap(this));
        let mut begin = PagedSpaceBase::begin(range as *mut PagedSpaceBase);
        let end = PagedSpaceBase::end(range as *mut PagedSpaceBase);
        while begin.ne(end) {
            let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
            NormalPage::mark_never_allocate_for_testing(page);
            PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
        }
    }

    #[inline]
    pub unsafe fn empty_new_space_using_gc(this: *mut Self) { Self::invoke_major_gc(this); }

    #[inline]
    pub unsafe fn number_of_global_objects(this: *mut Self) -> i32 {
        let mut count: i32 = 0;
        rt::object!(iterator = HeapObjectIterator::construct(Self::heap(this), HeapObjectsFiltering::NoFiltering));
        let mut obj = HeapObjectIterator::next(iterator);
        while !obj.is_null() {
            if is_js_global_object_heap_object(obj) {
                count = count.wrapping_add(1);
            }
            obj = HeapObjectIterator::next(iterator);
        }
        count
    }

    #[inline]
    pub unsafe fn create_padding(
        ret: *mut VectorFixedArrayHandleAllocator,
        this: *mut Self,
        padding_size: i32,
        allocation: AllocationType,
        object_size: i32,
    ) {
        HeapInternalsBase::create_padding(
            ret,
            this as *mut HeapInternalsBase,
            Self::heap(this),
            padding_size,
            allocation,
            object_size,
        );
    }
}

pub type WithHeapInternalsTest = WithHeapInternalsVtable<
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>,
    >,
>;

impl WithHeapInternalsTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<
                    WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap,
                >,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_HEAP_INTERNALS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub type WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin =
    WithHeapInternalsVtable<
        WithInternalIsolateMixin<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>,
        >,
    >;

impl WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>>);
        *(this as *mut *const rt::Table) = &raw const WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub type WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin =
    WithHeapInternalsVtable<
        WithInternalIsolateMixin<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>,
        >,
    >;

impl WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>>);
        *(this as *mut *const rt::Table) = &raw const WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl
    WithHeapInternalsVtable<
        WithInternalIsolateMixin<
            WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin,
            >,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl
    WithHeapInternalsVtable<
        WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>,
    >
{
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>::destroy(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>::construct(this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>);
        *(this as *mut *const rt::Table) = &raw const WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl<T: Copy>
    WithHeapInternalsVtable<
        WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>,
    >
{
    #[inline]
    pub unsafe fn invoke_major_gc(this: *mut Self) {
        invoke_major_gc(
            WithIsolateScopeMixinVtable::<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
            ),
        );
    }

    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap {
        Isolate::heap(
            WithIsolateScopeMixinVtable::<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>::i_isolate(
                this as *const WithIsolateScopeMixinVtable<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>,
            ),
        )
    }

    #[inline]
    pub unsafe fn simulate_full_space(space: *mut PagedSpace) { HeapInternalsBase::simulate_full_space(space); }
}

impl<T: Copy>
    WithHeapInternalsVtable<
        WithInternalIsolateMixin<
            WithIsolateScopeMixinVtable<WithIsolateMixin<WithCppHeapVtable<T>, { CountersMode::NoCounters as u32 }>>,
        >,
    >
{
    #[inline]
    pub unsafe fn invoke_minor_gc(this: *mut Self) {
        invoke_minor_gc(WithIsolateScopeMixinVtable::<
            WithIsolateMixin<WithCppHeapVtable<T>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixinVtable<
                WithIsolateMixin<WithCppHeapVtable<T>, { CountersMode::NoCounters as u32 }>,
            >,
        ));
    }

    #[inline]
    pub unsafe fn simulate_incremental_marking(this: *mut Self, force_completion: bool) {
        HeapInternalsBase::simulate_incremental_marking(
            this as *mut HeapInternalsBase,
            Self::heap(this),
            force_completion,
        );
    }

    #[inline]
    pub unsafe fn allocate_byte_array_for_test(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        HeapInternalsBase::allocate_byte_array_for_test(this as *mut HeapInternalsBase, heap, length, allocation_type)
    }

    #[inline]
    pub unsafe fn allocate_fixed_array_for_test(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation: AllocationType,
    ) -> AllocationResult {
        HeapInternalsBase::allocate_fixed_array_for_test(this as *mut HeapInternalsBase, heap, length, allocation)
    }

    #[inline]
    pub unsafe fn set_force_oom(this: *mut Self, value: bool) {
        HeapInternalsBase::set_force_oom(this as *mut HeapInternalsBase, Self::heap(this), value);
    }

    #[inline]
    pub unsafe fn force_evacuation_candidate(this: *mut Self, page: *mut NormalPage) {
        force_evacuation_candidate(page);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternalsVtableWithInternalIsolateMixin<TMixin> {
    pub destroy: unsafe fn(*mut WithHeapInternalsVtable<TMixin>),
    pub delete: unsafe fn(*mut WithHeapInternalsVtable<TMixin>),
    pub set_up: unsafe fn(*mut WithHeapInternalsVtable<TMixin>),
    pub tear_down: unsafe fn(*mut WithHeapInternalsVtable<TMixin>),
    pub test_body: unsafe fn(*mut WithHeapInternalsVtable<TMixin>),
    pub setup: unsafe fn(*mut WithHeapInternalsVtable<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub type WithHeapInternalsVtableTestJSSharedMemoryWithIsolate = WithHeapInternalsVtableWithInternalIsolateMixin<
    WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestJSSharedMemoryWithPlatform>>,
>;

pub static WITH_HEAP_INTERNALS_TEST_JS_SHARED_MEMORY_WITH_ISOLATE_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtableTestJSSharedMemoryWithIsolate>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternalsVtableTestJSSharedMemoryWithIsolate {
        destroy: WithHeapInternalsTestJSSharedMemoryWithIsolate::destroy,
        delete: |p0| unsafe {
            WithHeapInternalsTestJSSharedMemoryWithIsolate::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithHeapInternalsVtableWithInternalIsolateMixin<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithHeapInternalsVtableWithInternalIsolateMixin::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>> { destroy: WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>>::destroy, delete: |p0| unsafe {
        WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type WithHeapInternalsVtableTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin =
    WithHeapInternalsVtableWithInternalIsolateMixin<
        WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithCppHeap>>,
    >;

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithHeapInternalsVtableTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithHeapInternalsVtableTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin { destroy: WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy, delete: |p0| unsafe {
        WithHeapInternalsTestWithPlatformWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type WithHeapInternalsVtableTest = WithHeapInternalsVtableWithInternalIsolateMixin<
    WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithSmallHeapFlagsMixinWithDefaultPlatformMixinWithCppHeap>,
    >,
>;

pub static WITH_HEAP_INTERNALS_TEST_VTABLE: rt::Const<(rt::VTable<WithHeapInternalsVtableTest>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternalsVtableTest {
            destroy: WithHeapInternalsTest::destroy,
            delete: |p0| unsafe {
                WithHeapInternalsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub type WithHeapInternalsVtableTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin =
    WithHeapInternalsVtableWithInternalIsolateMixin<
        WithInternalIsolateMixin<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithStressCompactionWithCppHeap>,
        >,
    >;

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithHeapInternalsVtableTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithHeapInternalsVtableTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin { destroy: WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy, delete: |p0| unsafe {
        WithHeapInternalsTestWithPlatformWithStressCompactionWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub type WithHeapInternalsVtableTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin =
    WithHeapInternalsVtableWithInternalIsolateMixin<
        WithInternalIsolateMixin<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeap>,
        >,
    >;

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_WITH_CPP_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithHeapInternalsVtableTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithHeapInternalsVtableTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin { destroy: WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy, delete: |p0| unsafe {
        WithHeapInternalsTestWithPlatformWithMemoryReducerMockPlatformMixinWithCppHeapWithIsolateMixinWithIsolateScopeMixinWithInternalIsolateMixin::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_VTABLE: rt::Const<(rt::VTable<WithHeapInternalsVtableWithInternalIsolateMixin<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithHeapInternalsVtableWithInternalIsolateMixin::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>> { destroy: WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>>::destroy, delete: |p0| unsafe {
        WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithAllocationBeforeConfigureHeapWithIsolateMixin>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_WITH_ISOLATE_MIXIN_WITH_ISOLATE_SCOPE_MIXIN_WITH_INTERNAL_ISOLATE_MIXIN_2_VTABLE: rt::Const<(rt::VTable<WithHeapInternalsVtableWithInternalIsolateMixin<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: WithHeapInternalsVtableWithInternalIsolateMixin::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>> { destroy: WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>>::destroy, delete: |p0| unsafe {
        WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTestWithPlatformWithCppHeapWithCustomSpaceWithIsolateMixin_2>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) }, tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) }, test_body: |p0| rt::pure_virtual(), setup: |p0| unsafe { Test::setup(p0 as *mut Test) } } },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatformAndHeapInternals {
    pub base: WithDefaultPlatformMixinVtable<Test>,
}

impl TestWithPlatformAndHeapInternals {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr = &raw const TEST_WITH_PLATFORM_AND_HEAP_INTERNALS_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatformAndHeapInternalsVtable {
    pub destroy: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub delete: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub set_up: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub tear_down: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub test_body: unsafe fn(*mut TestWithPlatformAndHeapInternals),
    pub setup: unsafe fn(*mut TestWithPlatformAndHeapInternals) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEST_WITH_PLATFORM_AND_HEAP_INTERNALS_VTABLE: rt::Const<(
    rt::VTable<TestWithPlatformAndHeapInternalsVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithPlatformAndHeapInternalsVtable {
        destroy: TestWithPlatformAndHeapInternals::destroy,
        delete: |p0| unsafe {
            TestWithPlatformAndHeapInternals::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapVtable<TMixin> {
    pub base: TMixin,
}

impl WithCppHeapVtable<WithDefaultPlatformMixinVtable<Test>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::destroy(this as *mut WithDefaultPlatformMixinVtable<Test>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<Test>::construct(this as *mut WithDefaultPlatformMixinVtable<Test>);
        (*this).base.base.vptr =
            &raw const WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
        ));
    }
}

impl WithCppHeapVtable<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<WithSmallHeapFlagsMixin>::destroy(
            this as *mut WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixinVtable::<WithSmallHeapFlagsMixin>::construct(
            this as *mut WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>,
        );
        *(this as *mut *const rt::Table) = &raw const WITH_CPP_HEAP_TEST_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
        ));
    }
}

impl WithCppHeapVtable<WithStressCompaction> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithStressCompaction::destroy(this as *mut WithStressCompaction); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithStressCompaction::construct(this as *mut WithStressCompaction);
        *(this as *mut *const rt::Table) =
            &raw const WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE.0.0.slots as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
        ));
    }
}

impl WithCppHeapVtable<WithMemoryReducerMockPlatformMixin> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithMemoryReducerMockPlatformMixin::destroy(this as *mut WithMemoryReducerMockPlatformMixin);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithMemoryReducerMockPlatformMixin::construct(this as *mut WithMemoryReducerMockPlatformMixin);
        *(this as *mut *const rt::Table) =
            &raw const WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE.0.0.slots
                as *const rt::Table;
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapVtable_2<TMixin> {
    pub destroy: unsafe fn(*mut WithCppHeapVtable<TMixin>),
    pub delete: unsafe fn(*mut WithCppHeapVtable<TMixin>),
    pub set_up: unsafe fn(*mut WithCppHeapVtable<TMixin>),
    pub tear_down: unsafe fn(*mut WithCppHeapVtable<TMixin>),
    pub test_body: unsafe fn(*mut WithCppHeapVtable<TMixin>),
    pub setup: unsafe fn(*mut WithCppHeapVtable<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable_2<WithDefaultPlatformMixinVtable<Test>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapVtable_2::<WithDefaultPlatformMixinVtable<Test>> {
        destroy: WithCppHeapVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy,
        delete: |p0| unsafe {
            WithCppHeapVtable::<WithDefaultPlatformMixinVtable<Test>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CPP_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable_2<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapVtable_2::<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>> {
        destroy: WithCppHeapVtable::<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>::destroy,
        delete: |p0| unsafe {
            WithCppHeapVtable::<WithDefaultPlatformMixinVtable<WithSmallHeapFlagsMixin>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable_2<WithStressCompaction>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapVtable_2::<WithStressCompaction> {
        destroy: WithCppHeapVtable::<WithStressCompaction>::destroy,
        delete: |p0| unsafe {
            WithCppHeapVtable::<WithStressCompaction>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable_2<WithMemoryReducerMockPlatformMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapVtable_2::<WithMemoryReducerMockPlatformMixin> {
        destroy: WithCppHeapVtable::<WithMemoryReducerMockPlatformMixin>::destroy,
        delete: |p0| unsafe {
            WithCppHeapVtable::<WithMemoryReducerMockPlatformMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn in_young_generation(isolate: *mut v8_isolate::Isolate, global: *const Global<Object>) -> bool {
    check!(!FlagValues::SINGLE_GENERATION.to_bool(), c"!v8_flags.single_generation");
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = PersistentBase::<Object>::get(global as *const PersistentBase<Object>, isolate);
    HeapLayout::in_young_generation_heap_object(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const tmp)).deref().base,
    )
}

pub unsafe fn is_new_object_in_correct_generation_isolate<GlobalOrPersistent: Copy, T: Copy>(
    isolate: *mut v8_isolate::Isolate,
    global: *const GlobalOrPersistent,
) -> bool
where
    T: Get<Object>,
{
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = <T as Get<Object>>::get(global as *const T, isolate);
    is_new_object_in_correct_generation(
        Utils::open_direct_handle_object(Local::<Object>::deref(&raw const tmp)).deref().base,
    )
}

/// ManualGCScope allows for disabling GC heuristics. This is useful for tests
/// that want to check specific corner cases around GC.
///
/// The scope will finalize any ongoing GC on the provided Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualGCScope {
    pub isolate: *mut Isolate,
    pub flag_concurrent_marking: bool,
    pub flag_concurrent_sweeping: bool,
    pub flag_concurrent_minor_ms_marking: bool,
    pub flag_stress_concurrent_allocation: bool,
    pub flag_stress_incremental_marking: bool,
    pub flag_parallel_marking: bool,
    pub flag_detect_ineffective_gcs_near_heap_limit: bool,
    pub flag_cppheap_concurrent_marking: bool,
}

impl rt::Destroy for ManualGCScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManualGCScope) { ManualGCScope::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualEvacuationCandidatesSelectionScope {
    pub _empty: u8,
}

impl ManualEvacuationCandidatesSelectionScope {
    #[inline]
    pub unsafe fn new(p1: *mut ManualGCScope) -> Self {
        let this = Self { _empty: 0 };
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).manual_evacuation_candidates_selection, true);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).manual_evacuation_candidates_selection, false);
    }
}

impl rt::Destroy for ManualEvacuationCandidatesSelectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManualEvacuationCandidatesSelectionScope) {
        ManualEvacuationCandidatesSelectionScope::destroy(this)
    }
}

impl HeapInternalsBase {
    pub unsafe fn set_force_oom(this: *mut Self, heap: *mut Heap, value: bool) { Heap::set_force_oom(heap, value); }

    pub unsafe fn set_force_gc_on_next_allocation(this: *mut Self, heap: *mut Heap, value: bool) {
        Heap::set_force_gc_on_next_allocation(heap, value);
    }

    pub unsafe fn set_delay_sweeper_tasks_for_testing(this: *mut Self, heap: *mut Heap, value: bool) {
        (*heap).delay_sweeper_tasks_for_testing = value;
    }

    pub unsafe fn memory_reducer_state_id(this: *mut Self, heap: *mut Heap) -> i32 {
        MemoryReducerState::id(&raw const (*(Heap::memory_reducer(heap) as *mut MemoryReducer)).state) as i32
    }

    pub unsafe fn old_generation_space_available(heap: *mut Heap) -> usize {
        Heap::old_generation_space_available(heap)
    }

    pub unsafe fn simulate_incremental_marking(this: *mut Self, heap: *mut Heap, force_completion: bool) {
        check_3!((*V8_FLAGS.p()).incremental_marking, c"v8_flags.incremental_marking");
        let marking = Heap::incremental_marking(heap);
        if Heap::sweeping_in_progress(heap) {
            rt::object!(
                scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                    Heap::isolate(heap),
                    GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
                )
            );
            Heap::ensure_sweeping_completed(
                heap,
                SweepingForcedFinalizationMode::V8Only,
                CompleteSweepingReason::Testing,
            );
        }
        if IncrementalMarking::is_minor_marking(marking) {
            // If minor incremental marking is running, we need to finalize it first
            // because of the advance_for_testing call in this function which is currently
            // only possible for MajorMC.
            Heap::collect_garbage(
                heap,
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::FinalizeMinorMSForMajorGC,
                NO_GC_CALLBACK_FLAGS,
                StrongAlias::<PerformHeapLimitCheckTag, bool>::from_move(true),
                StrongAlias::<PerformIneffectiveMarkCompactCheckTag, bool>::from_move(true),
            );
        }
        if IncrementalMarking::is_stopped(marking) {
            Heap::start_incremental_marking(
                heap,
                <Flags<GCFlag, u8>>::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                GarbageCollector::MARK_COMPACTOR,
                c"missing reason".as_ptr(),
            );
        }
        check!(IncrementalMarking::is_major_marking(marking), c"marking->IsMajorMarking()");
        if !force_completion {
            return;
        }
        rt::object!(
            scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                Heap::isolate(heap),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        MarkingBarrier::publish_all(heap);
        IncrementalMarking::mark_roots_for_testing(marking);
        while !IncrementalMarking::is_major_marking_complete(marking) {
            IncrementalMarking::advance_for_testing(marking, STEP_SIZE, usize::MAX);
        }
    }
}

pub const STEP_SIZE: TimeDelta = TimeDelta { delta: 100000 };

pub unsafe fn fixed_array_len_from_size(size: i32) -> i32 {
    (size.wrapping_sub(FixedArray::offset_of_data_start_fixed_array()) / TAGGED_SIZE)
        .min(FixedArray::MAX_REGULAR_LENGTH)
}

pub unsafe fn fill_page_in_paged_space(page: *mut NormalPage, out_handles: *mut VectorFixedArrayHandleAllocator) {
    let heap = BasePage::heap(page as *const BasePage);
    rt::object!(manual_gc_scope = ManualGCScope::construct(Heap::isolate(heap)));
    let paged_space = MutablePage::owner(page as *const MutablePage) as *mut PagedSpaceBase;
    Heap::free_linear_allocation_areas(heap);
    rt::object!(no_observers_scope = PauseAllocationObserversScope::construct(heap));
    let epoch = GCTracer::current_epoch(Heap::tracer(heap));
    let mut begin = PagedSpaceBase::begin(paged_space);
    let end = PagedSpaceBase::end(paged_space);
    while begin.ne(end) {
        let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
        if p != page {
            PagedSpaceBase::unlink_free_list_categories(paged_space, p);
        }
        PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
    }
    // If min_block_size is larger than OFFSET_OF_DATA_START(FixedArray), all
    // blocks in the free list can be used to allocate a fixed array. This
    // guarantees that we can fill the whole page.
    rt::scoped!(VectorI32Allocator, available_sizes = VectorI32Allocator::new());
    // Collect all free list block sizes
    NormalPage::for_all_free_list_categories::<FillPageInPagedSpaceClosure>(
        page,
        FillPageInPagedSpaceClosure { available_sizes: &raw mut available_sizes },
    );
    let isolate = Heap::isolate(heap);
    // Allocate as many max size arrays as possible, while making sure not to
    // leave behind a block too small to fit a FixedArray.
    let max_array_length = fixed_array_len_from_size(MAX_REGULAR_HEAP_OBJECT_SIZE);
    let mut i: usize = 0;
    while i < VectorI32Allocator::size(&raw const available_sizes) {
        let mut available_size = *VectorI32Allocator::index(&raw mut available_sizes, i);
        while available_size > MAX_REGULAR_HEAP_OBJECT_SIZE {
            let fixed_array = FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                max_array_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            );
            if !out_handles.is_null() {
                VectorFixedArrayHandleAllocator::push_back(out_handles, fixed_array);
            }
            available_size -= MAX_REGULAR_HEAP_OBJECT_SIZE;
        }
        i += 1;
    }
    Heap::free_linear_allocation_areas(heap);
    // Allocate FixedArrays in remaining free list blocks, from largest
    // category to smallest.
    rt::scoped!(VectorI32VectorAllocator, remaining_sizes = VectorI32VectorAllocator::new());
    NormalPage::for_all_free_list_categories::<FillPageInPagedSpaceClosure_3>(
        page,
        FillPageInPagedSpaceClosure_3 { remaining_sizes: &raw mut remaining_sizes },
    );
    let range = reversed::<
        *mut VectorI32VectorAllocator,
        reverse_iterator<__wrap_iter<*mut VectorI32Allocator>>,
        VectorI32VectorAllocator,
    >(&raw mut remaining_sizes);
    let mut begin_2 = range.begin();
    let end_2 = range.end();
    while ne_ptr___wrap_iter::<*mut VectorI32Allocator>(begin_2, end_2) {
        let sizes_in_category = begin_2.deref_4() as *const VectorI32Allocator;
        for size in rt::values(
            VectorI32Allocator::begin_const(sizes_in_category).__i,
            VectorI32Allocator::end_const(sizes_in_category).__i,
        ) {
            let array_length = fixed_array_len_from_size(size);
            let fixed_array = FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                array_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            );
            if !out_handles.is_null() {
                VectorFixedArrayHandleAllocator::push_back(out_handles, fixed_array);
            }
        }
        reverse_iterator::<__wrap_iter<*mut VectorI32Allocator>>::inc(&raw mut begin_2);
    }
    let mut begin_3 = PagedSpaceBase::begin(paged_space);
    let end_3 = PagedSpaceBase::end(paged_space);
    while begin_3.ne(end_3) {
        let p = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin_3);
        if p != page {
            PagedSpaceBase::relink_free_list_categories(paged_space, p);
        }
        PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin_3);
    }
    // Allocations in this method should not require a GC.
    check_eq_2!(epoch, GCTracer::current_epoch(Heap::tracer(heap)), c"epoch == heap->tracer()->CurrentEpoch()");
    Heap::free_linear_allocation_areas(heap);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpaceClosure {
    pub available_sizes: *mut VectorI32Allocator,
}

impl FillPageInPagedSpaceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FreeListCategory::iterate_nodes_for_testing::<FillPageInPagedSpaceClosure_2>(
            category,
            FillPageInPagedSpaceClosure_2 { available_sizes: (*this).available_sizes },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpaceClosure_2 {
    pub available_sizes: *mut VectorI32Allocator,
}

impl FillPageInPagedSpaceClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: Tagged<FreeSpace>) {
        let node_size = FreeSpace::size(node.arrow());
        if node_size >= MAX_REGULAR_HEAP_OBJECT_SIZE {
            VectorI32Allocator::push_back((*this).available_sizes, node_size);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpaceClosure_3 {
    pub remaining_sizes: *mut VectorI32VectorAllocator,
}

impl FillPageInPagedSpaceClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        VectorI32VectorAllocator::push_back_move((*this).remaining_sizes, &mut rt::scoped(VectorI32Allocator::new()).0);
        let sizes_in_category = VectorI32VectorAllocator::index(
            (*this).remaining_sizes,
            VectorI32VectorAllocator::size((*this).remaining_sizes).wrapping_sub(1),
        );
        FreeListCategory::iterate_nodes_for_testing::<FillPageInPagedSpaceClosure_4>(
            category,
            FillPageInPagedSpaceClosure_4 { sizes_in_category },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FillPageInPagedSpaceClosure_4 {
    pub sizes_in_category: *mut VectorI32Allocator,
}

impl FillPageInPagedSpaceClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, node: Tagged<FreeSpace>) {
        let node_size = FreeSpace::size(node.arrow());
        VectorI32Allocator::push_back((*this).sizes_in_category, node_size);
    }
}

impl Call for FillPageInPagedSpaceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FillPageInPagedSpaceClosure::call(this, category)
    }
}

impl heap_utils::Call for FillPageInPagedSpaceClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: Tagged<FreeSpace>) { FillPageInPagedSpaceClosure_2::call(this, node) }
}

impl Call for FillPageInPagedSpaceClosure_3 {
    #[inline(always)]
    unsafe fn call(this: *const Self, category: *mut FreeListCategory) {
        FillPageInPagedSpaceClosure_3::call(this, category)
    }
}

impl heap_utils::Call for FillPageInPagedSpaceClosure_4 {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: Tagged<FreeSpace>) { FillPageInPagedSpaceClosure_4::call(this, node) }
}

impl HeapInternalsBase {
    pub unsafe fn simulate_full_space_new_space(
        this: *mut Self,
        new_space: *mut NewSpace,
        out_handles: *mut VectorFixedArrayHandleAllocator,
    ) {
        let heap = BaseSpace::heap(new_space as *const BaseSpace);
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                Heap::isolate(heap),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        Heap::free_linear_allocation_areas(heap);
        // If you see this check failing, disable the flag at the start of your test:
        // v8_flags.stress_concurrent_allocation.Set(false);
        // Background thread allocating concurrently interferes with this function.
        check!(!(*V8_FLAGS.p()).stress_concurrent_allocation.to_bool(), c"!v8_flags.stress_concurrent_allocation");
        Heap::ensure_sweeping_completed(
            BaseSpace::heap(new_space as *const BaseSpace),
            SweepingForcedFinalizationMode::UnifiedHeap,
            CompleteSweepingReason::Testing,
        );
        if (*V8_FLAGS.p()).minor_ms.to_bool() {
            let space = PagedNewSpace::paged_space(Heap::paged_new_space(heap));
            PagedSpaceForNewSpace::allocate_page_up_to_capacity_for_testing(space);
            let mut begin = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
            let end = PagedSpaceBase::end(space as *mut PagedSpaceBase);
            while begin.ne(end) {
                let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
                fill_page_in_paged_space(page, out_handles);
                PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
            }
        } else {
            let space = SemiSpaceNewSpace::from(Heap::new_space(heap));
            loop {
                Self::fill_current_page(this, space as *mut NewSpace, out_handles);
                if !SemiSpaceNewSpace::add_fresh_page(space) {
                    break;
                }
            }
        }
    }

    pub unsafe fn simulate_full_space(space: *mut PagedSpace) {
        let heap = BaseSpace::heap(space as *const BaseSpace);
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                Heap::isolate(heap),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        Heap::free_linear_allocation_areas(heap);
        // If you see this check failing, disable the flag at the start of your test:
        // v8_flags.stress_concurrent_allocation.Set(false);
        // Background thread allocating concurrently interferes with this function.
        check!(!(*V8_FLAGS.p()).stress_concurrent_allocation.to_bool(), c"!v8_flags.stress_concurrent_allocation");
        Heap::ensure_sweeping_completed(
            heap,
            SweepingForcedFinalizationMode::UnifiedHeap,
            CompleteSweepingReason::Testing,
        );
        PagedSpaceBase::reset_free_list(space as *mut PagedSpaceBase);
    }
}

pub unsafe fn create_padding(
    ret: *mut VectorFixedArrayHandleAllocator,
    heap: *mut Heap,
    padding_size: i32,
    allocation: AllocationType,
    object_size: i32,
) {
    *ret = VectorFixedArrayHandleAllocator::new();
    let _handles = rt::guard(ret);
    let isolate = Heap::isolate(heap);
    let mut allocate_memory: i32 = 0;
    let mut length: i32 = 0;
    let mut free_memory = padding_size;
    Heap::free_main_thread_linear_allocation_areas(heap);
    if matches!(allocation, AllocationType::Old) {
        let object = Heap::old_space(heap) as *const PagedSpaceBase;
        let overall_free_memory = PagedSpaceBase::available(object) as i32;
        check!(
            padding_size <= overall_free_memory || overall_free_memory == 0,
            c"padding_size <= overall_free_memory || overall_free_memory == 0"
        );
    } else {
        let object = Heap::new_space(heap) as *const Space;
        let overall_free_memory = ((**(object as *const *const SpaceVtable)).available)(object) as i32;
        check!(
            padding_size <= overall_free_memory || overall_free_memory == 0,
            c"padding_size <= overall_free_memory || overall_free_memory == 0"
        );
    }
    while free_memory > 0 {
        if free_memory > object_size {
            allocate_memory = object_size;
            length = fixed_array_len_from_size(allocate_memory);
        } else {
            allocate_memory = free_memory;
            length = fixed_array_len_from_size(allocate_memory);
            if length <= 0 {
                // Not enough room to create another FixedArray, so create a filler.
                if matches!(allocation, AllocationType::Old) {
                    let old_space = IsolateData::old_allocation_info(Isolate::isolate_data_mut(Heap::isolate(heap)));
                    Heap::create_filler_object_at(
                        heap,
                        LinearAllocationArea::top(old_space),
                        free_memory,
                        StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
                        optional::<AllocationType>::new_allocation_type(),
                    );
                } else {
                    let new_space = IsolateData::new_allocation_info(Isolate::isolate_data_mut(Heap::isolate(heap)));
                    Heap::create_filler_object_at(
                        heap,
                        LinearAllocationArea::top(new_space),
                        free_memory,
                        StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
                        optional::<AllocationType>::new_allocation_type(),
                    );
                }
                break;
            }
        }
        VectorFixedArrayHandleAllocator::push_back_move_move(
            ret,
            FactoryBase::<Factory>::new_fixed_array(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                length as u32,
                allocation,
                AllocationHint::new(),
            ),
        );
        check!((matches!(allocation, AllocationType::Young) && {
            let object = Heap::new_space(heap) as *const NewSpace;
            ((**(object as *const *const NewSpaceVtable)).contains)(object, rt::same_bytes((*VectorFixedArrayHandleAllocator::back(ret)).deref().base))
        }) || (matches!(allocation, AllocationType::Old) && Heap::in_old_space(heap, TaggedObject::from_tagged_impl((*VectorFixedArrayHandleAllocator::back(ret)).deref().base.base))) || FlagValues::SINGLE_GENERATION.to_bool(), c"(allocation == AllocationType::kYoung && heap->new_space()->Contains(*handles.back())) || (allocation == AllocationType::kOld && heap->InOldSpace(*handles.back())) || v8_flags.single_generation");
        free_memory = free_memory.wrapping_sub(HeapObject::size(
            (*VectorFixedArrayHandleAllocator::back(ret)).arrow().arrow() as *const HeapObject,
        ));
    }
    Heap::free_main_thread_linear_allocation_areas(heap);
    core::mem::forget(_handles);
}

pub unsafe fn fill_current_semi_space_page_but_n_bytes(
    space: *mut SemiSpaceNewSpace,
    extra_bytes: i32,
    out_handles: *mut VectorFixedArrayHandleAllocator,
) {
    // We cannot rely on `space->limit()` to point to the end of the current page
    // in the case where inline allocations are disabled, it actually points to
    // the current allocation pointer.
    let space_remaining = SemiSpaceNewSpace::get_space_remaining_on_current_page_for_testing(space);
    check_ge!(space_remaining, extra_bytes, c"space_remaining >= extra_bytes");
    let new_linear_size = space_remaining.wrapping_sub(extra_bytes);
    if new_linear_size == 0 {
        return;
    }
    rt::object!(
        VectorFixedArrayHandleAllocator,
        handles = create_padding(
            BaseSpace::heap(space as *const BaseSpace),
            new_linear_size,
            AllocationType::Young,
            MAX_REGULAR_HEAP_OBJECT_SIZE
        )
    );
    if !out_handles.is_null() {
        VectorFixedArrayHandleAllocator::insert_with_last(
            out_handles,
            __wrap_iter::<*const Handle<FixedArray>>::from_ptr(VectorFixedArrayHandleAllocator::end(out_handles)),
            VectorFixedArrayHandleAllocator::begin(handles),
            VectorFixedArrayHandleAllocator::end(handles),
        );
    }
}

pub unsafe fn fill_current_semi_space_page(
    space: *mut SemiSpaceNewSpace,
    out_handles: *mut VectorFixedArrayHandleAllocator,
) {
    fill_current_semi_space_page_but_n_bytes(space, 0, out_handles);
}

pub unsafe fn fill_current_paged_space_page(
    space: *mut NewSpace,
    top: usize,
    out_handles: *mut VectorFixedArrayHandleAllocator,
) {
    if top == NULL_ADDRESS {
        return;
    }
    let page = NormalPage::from_allocation_area_address(top);
    Heap::ensure_sweeping_completed(
        BaseSpace::heap(space as *const BaseSpace),
        SweepingForcedFinalizationMode::V8Only,
        CompleteSweepingReason::Testing,
    );
    rt::object!(manual_gc_scope = ManualGCScope::construct(Heap::isolate(BaseSpace::heap(space as *const BaseSpace))));
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            Heap::isolate(BaseSpace::heap(space as *const BaseSpace)),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    fill_page_in_paged_space(page, out_handles);
}

impl HeapInternalsBase {
    pub unsafe fn create_padding(
        ret: *mut VectorFixedArrayHandleAllocator,
        this: *mut Self,
        heap: *mut Heap,
        padding_size: i32,
        allocation: AllocationType,
        object_size: i32,
    ) {
        create_padding(ret, heap, padding_size, allocation, object_size);
    }

    pub unsafe fn fill_current_page(
        this: *mut Self,
        space: *mut NewSpace,
        out_handles: *mut VectorFixedArrayHandleAllocator,
    ) {
        let top = Heap::new_space_top(BaseSpace::heap(space as *const BaseSpace));
        Heap::free_main_thread_linear_allocation_areas(BaseSpace::heap(space as *const BaseSpace));
        rt::object!(
            pause_observers = PauseAllocationObserversScope::construct(BaseSpace::heap(space as *const BaseSpace))
        );
        if (*V8_FLAGS.p()).minor_ms.to_bool() {
            fill_current_paged_space_page(space, top, out_handles);
        } else {
            fill_current_semi_space_page(SemiSpaceNewSpace::from(space), out_handles);
        }
        Heap::free_main_thread_linear_allocation_areas(BaseSpace::heap(space as *const BaseSpace));
    }

    pub unsafe fn fill_current_page_but_n_bytes(
        this: *mut Self,
        space: *mut SemiSpaceNewSpace,
        extra_bytes: i32,
        out_handles: *mut VectorFixedArrayHandleAllocator,
    ) {
        Heap::free_main_thread_linear_allocation_areas(BaseSpace::heap(space as *const BaseSpace));
        rt::object!(
            pause_observers = PauseAllocationObserversScope::construct(BaseSpace::heap(space as *const BaseSpace))
        );
        fill_current_semi_space_page_but_n_bytes(space, extra_bytes, out_handles);
        Heap::free_main_thread_linear_allocation_areas(BaseSpace::heap(space as *const BaseSpace));
    }
}

pub unsafe fn is_new_object_in_correct_generation(object: TaggedHeapObject) -> bool {
    if FlagValues::SINGLE_GENERATION.to_bool() {
        !HeapLayout::in_young_generation_heap_object(object)
    } else {
        HeapLayout::in_young_generation_heap_object(object)
    }
}

impl ManualGCScope {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).flag_concurrent_marking = (*V8_FLAGS.p()).concurrent_marking.to_bool();
        (*this).flag_concurrent_sweeping = (*V8_FLAGS.p()).concurrent_sweeping.to_bool();
        (*this).flag_concurrent_minor_ms_marking = (*V8_FLAGS.p()).concurrent_minor_ms_marking.to_bool();
        (*this).flag_stress_concurrent_allocation = (*V8_FLAGS.p()).stress_concurrent_allocation.to_bool();
        (*this).flag_stress_incremental_marking = (*V8_FLAGS.p()).stress_incremental_marking.to_bool();
        (*this).flag_parallel_marking = (*V8_FLAGS.p()).parallel_marking.to_bool();
        (*this).flag_detect_ineffective_gcs_near_heap_limit =
            (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit.to_bool();
        (*this).flag_cppheap_concurrent_marking = (*V8_FLAGS.p()).cppheap_concurrent_marking.to_bool();
        // Some tests run threaded (back-to-back) and thus the GC may already be
        // running by the time a ManualGCScope is created. Finalizing existing marking
        // prevents any undefined/unexpected behavior.
        if !isolate.is_null() {
            let heap = Isolate::heap(isolate);
            if IncrementalMarking::is_marking(Heap::incremental_marking(heap)) {
                invoke_atomic_major_gc(isolate);
            }
        }
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_marking, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_sweeping, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_minor_ms_marking, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_incremental_marking, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).stress_concurrent_allocation, false);
        // Parallel marking has a dependency on concurrent marking.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).parallel_marking, false);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit, false);
        // CppHeap concurrent marking has a dependency on concurrent marking.
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).cppheap_concurrent_marking, false);
        if !(*this).isolate.is_null() {
            cpp_heap::CppHeap::update_gc_capabilities_from_flags_for_testing(cpp_heap::CppHeap::from(Heap::cpp_heap(
                Isolate::heap((*this).isolate),
            )));
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_marking, (*this).flag_concurrent_marking);
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).concurrent_sweeping, (*this).flag_concurrent_sweeping);
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).concurrent_minor_ms_marking,
            (*this).flag_concurrent_minor_ms_marking,
        );
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).stress_concurrent_allocation,
            (*this).flag_stress_concurrent_allocation,
        );
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).stress_incremental_marking,
            (*this).flag_stress_incremental_marking,
        );
        FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).parallel_marking, (*this).flag_parallel_marking);
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).detect_ineffective_gcs_near_heap_limit,
            (*this).flag_detect_ineffective_gcs_near_heap_limit,
        );
        FlagValue::<bool>::set(
            &raw mut (*V8_FLAGS.p()).cppheap_concurrent_marking,
            (*this).flag_cppheap_concurrent_marking,
        );
        if !(*this).isolate.is_null() {
            cpp_heap::CppHeap::update_gc_capabilities_from_flags_for_testing(cpp_heap::CppHeap::from(Heap::cpp_heap(
                Isolate::heap((*this).isolate),
            )));
        }
    }
}

pub unsafe fn abandon_currently_free_memory(space: *mut PagedSpace) {
    let heap = BaseSpace::heap(space as *const BaseSpace);
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            Heap::isolate(heap),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    Heap::free_linear_allocation_areas(heap);
    let mut begin = PagedSpaceBase::begin(space as *mut PagedSpaceBase);
    let end = PagedSpaceBase::end(space as *mut PagedSpaceBase);
    while begin.ne(end) {
        let page = PageIteratorImpl::<NormalPage, *mut NormalPage>::deref(&raw mut begin);
        NormalPage::mark_never_allocate_for_testing(page);
        PageIteratorImpl::<NormalPage, *mut NormalPage>::inc(&raw mut begin);
    }
}

pub unsafe fn allocate_aligned(
    heap: *mut Heap,
    allocator: *mut MainAllocator,
    size: i32,
    alignment: AllocationAlignment,
) -> TaggedHeapObject {
    let allocation =
        MainAllocator::allocate_raw_force_alignment_for_testing(allocator, size, alignment, AllocationOrigin::Runtime);
    let mut obj = TaggedHeapObject::new();
    allocation.to::<TaggedHeapObject, HeapObject>(&raw mut obj);
    Heap::create_filler_object_at(
        heap,
        obj.address(),
        size,
        StrongAlias::<ClearFreedMemoryModeTag, bool>::from_move(false),
        optional::<AllocationType>::new_allocation_type(),
    );
    obj
}

pub unsafe fn align_old_space(heap: *mut Heap, alignment: AllocationAlignment, offset: i32) -> usize {
    let old_space = IsolateData::old_allocation_info(Isolate::isolate_data_mut(Heap::isolate(heap)));
    let fill = MainAllocator::get_fill_to_align(LinearAllocationArea::top(old_space), alignment);
    let allocation = fill.wrapping_add(offset);
    if allocation != 0 {
        allocate_aligned(
            heap,
            HeapAllocator::old_space_allocator(Heap::allocator(heap)),
            allocation,
            AllocationAlignment::TaggedAligned,
        );
    }
    let top = LinearAllocationArea::top(old_space);
    // Now force the remaining allocation onto the free list.
    Heap::free_main_thread_linear_allocation_areas(heap);
    top
}

pub unsafe fn force_evacuation_candidate(page: *mut NormalPage) {
    let isolate = Heap::isolate(BaseSpace::heap(MutablePage::owner(page as *const MutablePage) as *const BaseSpace));
    rt::object!(
        safepoint = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            isolate,
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    check_3!(
        (*V8_FLAGS.p()).manual_evacuation_candidates_selection,
        c"v8_flags.manual_evacuation_candidates_selection"
    );
    BasePage::set_forced_evacuation_candidate_for_testing(page as *mut BasePage, true);
    Heap::free_linear_allocation_areas(BaseSpace::heap(
        MutablePage::owner(page as *const MutablePage) as *const BaseSpace
    ));
}

impl HeapInternalsBase {
    pub unsafe fn allocate_raw_for_test(
        heap: *mut Heap,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        Heap::allocate_raw(heap, size_in_bytes, type_, origin, AllocationAlignment::TaggedAligned)
    }

    /// This is the same as Factory::NewByteArray, except it doesn't retry on
    /// allocation failure.
    pub unsafe fn allocate_byte_array_for_test(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        let size = <PrimitiveArrayBase<ByteArray, u8>>::size_for(length as i32);
        let mut result = TaggedHeapObject::new();
        let allocation = Heap::allocate_raw(
            heap,
            size,
            allocation_type,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !allocation.to::<TaggedHeapObject, HeapObject>(&raw mut result) {
            return allocation;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            result.arrow(),
            Heap::isolate(heap),
            <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).byte_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        FixedArrayBase::set_length(
            cast::<TaggedHeapObject, Tagged<ByteArray>, ByteArray, HeapObject>(result).arrow() as *mut FixedArrayBase,
            length,
        );
        AllocationResult::from_object(result)
    }

    pub unsafe fn allocate_fixed_array_for_test(
        this: *mut Self,
        heap: *mut Heap,
        length: u32,
        allocation: AllocationType,
    ) -> AllocationResult {
        let size = <TaggedArrayBase<FixedArray, objects::Object>>::size_for(length as i32);
        let mut obj = TaggedHeapObject::new();
        let result =
            Heap::allocate_raw(heap, size, allocation, AllocationOrigin::Runtime, AllocationAlignment::TaggedAligned);
        if !result.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return result;
        }
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            Heap::isolate(heap),
            <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).fixed_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<TaggedHeapObject, Tagged<FixedArray>, FixedArray, HeapObject>(obj);
        FixedArrayBase::set_length(array.arrow() as *mut FixedArrayBase, length);
        memset_tagged_slot_base::<CompressedObjectSlot>(<TaggedArrayBase<FixedArray, objects::Object>>::raw_field_of_first_element::<CompressedObjectSlot, MainCage>(array.arrow() as *const TaggedArrayBase<FixedArray, objects::Object>).base, TaggedMaybeObject::from_tagged_read_only::<Undefined>(ReadOnlyRoots::from_heap(heap).undefined_value()), length as usize);
        AllocationResult::from_object(array.base)
    }

    /// This is the same as Factory::new_contextful_map_for_current_context, except it
    /// doesn't retry on allocation failure.
    pub unsafe fn allocate_map_for_test(this: *mut Self, isolate: *mut Isolate) -> AllocationResult {
        let heap = Isolate::heap(isolate);
        let mut obj = TaggedHeapObject::new();
        let alloc_ = Heap::allocate_raw(
            heap,
            Map::SIZE,
            AllocationType::Map,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<TaggedHeapObject, HeapObject>(&raw mut obj) {
            return alloc_;
        }
        let roots = ReadOnlyRoots::from_isolate(isolate);
        HeapObject::set_map_after_allocation::<Isolate>(
            obj.arrow(),
            isolate,
            Isolate::meta_map(isolate).deref(),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        AllocationResult::from_object(
            Factory::initialize_map(
                Isolate::factory(isolate),
                cast::<TaggedHeapObject, Tagged<Map>, Map, HeapObject>(obj),
                instance_types::JS_OBJECT_TYPE,
                JSObject::HEADER_SIZE,
                ElementsKind::TERMINAL_FAST_ELEMENTS_KIND,
                0,
                roots,
                false,
            )
            .base,
        )
    }
}
