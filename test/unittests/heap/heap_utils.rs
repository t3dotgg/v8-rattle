// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-utils.cc, test/unittests/heap/heap-utils.h

use std::ptr;
use crate::instance_types;
use crate::include::v8_isolate;
use crate::include::v8_callbacks::NO_GC_CALLBACK_FLAGS;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_local_handle::HandleScope;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_traced_handle::TracedReference;
use crate::lib::iterator::{__wrap_iter, ne_ptr___wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::vector::{VectorCustomSpaceBase, VectorFixedArrayHandle, VectorI32Vector, vector};
use crate::src::api::api::Utils;
use crate::src::base::flags::GCFlags;
use crate::src::base::iterator::reversed;
use crate::src::base::logging::{check, check_3, check_eq, check_ge};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::{ClearFreedMemoryMode, PerformHeapLimitCheck, PerformIneffectiveMarkCompactCheck};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationSpace, AllocationType, GarbageCollectionReason, GarbageCollector,
    MAX_REGULAR_HEAP_OBJECT_SIZE, TAGGED_SIZE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_observer::PauseAllocationObserversScope;
use crate::src::heap::allocation_result::{AllocationOrigin, AllocationResult};
use crate::src::heap::cppgc_js::cpp_heap;
use crate::src::heap::free_list::FreeListCategory;
use crate::src::heap::heap::{
    CompleteSweepingReason, GCFlag, Heap, HeapObjectIterator, HeapObjectsFiltering, SweepingForcedFinalizationMode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::main_allocator::MainAllocator;
use crate::src::heap::marking_barrier::MarkingBarrier;
use crate::src::heap::memory_reducer::MemoryReducer;
use crate::src::heap::new_spaces::{NewSpace, SemiSpaceNewSpace};
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::{PagedSpace, PagedSpaceBase};
use crate::src::heap::safepoint::{GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE, IsolateSafepointScope, SafepointScope};
use crate::src::init::v8::V8;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase};
use crate::src::objects::free_space::FreeSpace;
use crate::src::objects::heap_object::{HeapObject, is_js_global_object_heap_object};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::test_utils;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    WithCppHeapWithAllocationBeforeConfigureHeap, WithCppHeapWithCustomSpace,
};
use crate::test_::unittests::heap::heap_unittest::WithStressCompaction;
use crate::test_::unittests::heap::memory_reducer_unittest::WithMemoryReducerMockPlatformMixin;
use crate::test_::unittests::heap::spaces_unittest::WithSmallHeapFlagsMixin;
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWrapper, TestJSSharedMemoryWithIsolate, TestWithPlatform, WithDefaultPlatformMixin,
    WithInternalIsolateMixin, WithInternalIsolateMixinWithCppHeap,
    WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin, WithInternalIsolateMixinWithStressCompaction,
    WithIsolateMixin, WithIsolateScopeMixin, WithIsolateScopeMixinTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{Test, TestSetupShouldBeSpelledSetUp};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::heap::base_space::BaseSpace, src::heap::mutable_page::MutablePage, src::heap::spaces::Space,
    src::objects::fixed_primitive_array::MAX_LENGTH,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapInternalsBase {
    pub _empty: u8,
}

#[inline]
pub unsafe fn invoke_major_gc(isolate: Ptr<Isolate>) {
    isolate.heap_mut().collect_garbage(
        AllocationSpace::OLD_SPACE,
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
}

#[inline]
pub unsafe fn invoke_major_gc_with_gc_flag(isolate: Ptr<Isolate>, gc_flag: GCFlag) {
    isolate.heap_mut().collect_all_garbage(
        GCFlags::from_flag_gc_flag(gc_flag),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
    );
}

#[inline]
pub unsafe fn invoke_minor_gc(isolate: Ptr<Isolate>) {
    isolate.heap_mut().collect_garbage(
        AllocationSpace::NEW_SPACE,
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
        PerformHeapLimitCheck::new(true),
        PerformIneffectiveMarkCompactCheck::new(true),
    );
}

#[inline]
pub unsafe fn invoke_atomic_major_gc(isolate: Ptr<Isolate>) {
    let heap = isolate.heap_mut();
    heap.precise_collect_all_garbage(
        GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
        GarbageCollectionReason::Testing,
        NO_GC_CALLBACK_FLAGS,
    );
    if heap.sweeping_in_progress() {
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::UnifiedHeap, CompleteSweepingReason::Testing);
    }
}

#[inline]
pub unsafe fn invoke_atomic_minor_gc(isolate: Ptr<Isolate>) {
    invoke_minor_gc(isolate);
    let heap = isolate.heap_mut();
    if heap.sweeping_in_progress() {
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::UnifiedHeap, CompleteSweepingReason::Testing);
    }
}

#[inline]
pub unsafe fn invoke_memory_reducing_major_gcs(isolate: Ptr<Isolate>) {
    isolate.heap_mut().collect_all_available_garbage(GarbageCollectionReason::Testing);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternals<TMixin> {
    pub base: TMixin,
}

rt::derives!([TMixin: Copy] WithHeapInternals<TMixin>, base: TMixin);

impl<T: Copy>
    WithHeapInternals<
        WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>,
    >
{
    #[inline]
    pub unsafe fn destroy(&self)
    where
        WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>: test_utils::Destroy,
    {
        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin<T, { CountersMode::NoCounters as u32 }>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn invoke_major_gc(&self) { invoke_major_gc(self.i_isolate()); }

    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.i_isolate().heap_mut() }

    #[inline]
    pub unsafe fn simulate_full_space(space: Ptr<PagedSpace>) { HeapInternalsBase::simulate_full_space(space); }
}

pub type WithHeapInternalsWithCppHeapWithCustomSpace = WithHeapInternals<
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
    >,
>;

pub type TestWithHeapInternals = WithHeapInternals<WithInternalIsolateMixinWithCppHeap>;

pub type WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap = WithHeapInternals<
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >,
    >,
>;

pub type WithHeapInternalsWithCppHeapWithCustomSpace_2 = WithHeapInternals<
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >,
    >,
>;

impl WithHeapInternals<TestJSSharedMemoryWithIsolate> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_HEAP_INTERNALS_TEST_JS_SHARED_MEMORY_WITH_ISOLATE_VTABLE));
    }

    #[inline]
    pub unsafe fn set_force_gc_on_next_allocation(&self, value: bool) {
        self.p().cast::<HeapInternalsBase>().set_force_gc_on_next_allocation(self.heap(), value);
    }
}

impl WithHeapInternalsWithCppHeapWithCustomSpace {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
        >::construct_test_with_platform_with_cpp_heap_with_custom_space(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE));
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixinWithCppHeap::construct_test_with_platform_with_cpp_heap(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE));
    }

    #[inline]
    pub unsafe fn invoke_atomic_major_gc(&self) {
        invoke_atomic_major_gc(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
    }

    #[inline]
    pub unsafe fn invoke_atomic_minor_gc(&self) {
        invoke_atomic_minor_gc(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
    }

    #[inline]
    pub unsafe fn invoke_memory_reducing_major_gcs(&self) {
        invoke_memory_reducing_major_gcs(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
    }

    #[inline]
    pub unsafe fn old_generation_space_available(&self) -> usize {
        HeapInternalsBase::old_generation_space_available(self.heap())
    }

    #[inline]
    pub unsafe fn simulate_full_space_new_space(&self, space: Ptr<NewSpace>, out_handles: Ptr<VectorFixedArrayHandle>) {
        self.p().cast::<HeapInternalsBase>().simulate_full_space_new_space(space, out_handles);
    }

    #[inline]
    pub unsafe fn fill_current_page(&self, space: Ptr<NewSpace>, out_handles: Ptr<VectorFixedArrayHandle>) {
        self.p().cast::<HeapInternalsBase>().fill_current_page(space, out_handles);
    }

    #[inline]
    pub unsafe fn allocate_map_for_test(&self, isolate: Ptr<Isolate>) -> AllocationResult {
        self.p().cast::<HeapInternalsBase>().allocate_map_for_test(isolate)
    }

    #[inline]
    pub unsafe fn set_delay_sweeper_tasks_for_testing(&self, value: bool) {
        self.p().cast::<HeapInternalsBase>().set_delay_sweeper_tasks_for_testing(self.heap(), value);
    }

    #[inline]
    pub unsafe fn memory_reducer_state_id(&self) -> i32 {
        self.p().cast::<HeapInternalsBase>().memory_reducer_state_id(self.heap())
    }

    #[inline]
    pub unsafe fn grow_new_space_to_maximum_capacity(&self) {
        rt::object!(scope = IsolateSafepointScope::construct(self.heap()));
        let new_space = self.heap().new_space();
        new_space.grow_to_maximum_capacity_for_testing();
    }

    #[inline]
    pub unsafe fn seal_current_objects(&self) {
        // If you see this check failing, disable the flag at the start of your
        // test: v8_flags.stress_concurrent_allocation.Set(false); Background
        // thread allocating concurrently interferes with this function.
        check!(!V8_FLAGS.stress_concurrent_allocation.to_value(), c"!v8_flags.stress_concurrent_allocation");
        self.invoke_major_gc();
        self.invoke_major_gc();
        self.heap().ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        self.heap().free_main_thread_linear_allocation_areas();
        let range = self.heap().old_space();
        let begin = range.begin_mut();
        let end = range.end_mut();
        while begin.ne(end) {
            let page = begin.deref();
            page.mark_never_allocate_for_testing();
            begin.inc_normal_page();
        }
    }

    #[inline]
    pub unsafe fn empty_new_space_using_gc(&self) { self.invoke_major_gc(); }

    #[inline]
    pub unsafe fn number_of_global_objects(&self) -> i32 {
        let mut count: i32 = 0;
        rt::object!(iterator = HeapObjectIterator::construct(self.heap(), HeapObjectsFiltering::NoFiltering));
        let mut obj = iterator.next();
        while !obj.is_null() {
            if is_js_global_object_heap_object(obj) {
                count = count.wrapping_add(1);
            }
            obj = iterator.next();
        }
        count
    }

    #[inline]
    pub unsafe fn create_padding(
        &self,
        ret: Ptr<VectorFixedArrayHandle>,
        padding_size: i32,
        allocation: AllocationType,
        object_size: i32,
    ) {
        self.p().cast::<HeapInternalsBase>().create_padding(ret, self.heap(), padding_size, allocation, object_size);
    }
}

impl WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTest>::construct_test(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_HEAP_INTERNALS_TEST_VTABLE));
    }
}

impl WithHeapInternals<WithInternalIsolateMixinWithStressCompaction> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixinWithStressCompaction::construct_test_with_platform_with_stress_compaction(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE));
    }
}

impl WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin::construct_test_with_platform_with_memory_reducer_mock_platform_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE));
    }
}

impl WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        >::construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        ));
    }
}

impl WithHeapInternalsWithCppHeapWithCustomSpace_2 {
    #[inline]
    pub unsafe fn construct(&self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<
                WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        >::construct_test_with_platform_with_cpp_heap_with_custom_space(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE));
    }
}

impl<T: Copy>
    WithHeapInternals<
        WithInternalIsolateMixin<
            WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<T>, { CountersMode::NoCounters as u32 }>>,
        >,
    >
{
    #[inline]
    pub unsafe fn invoke_minor_gc(&self) { invoke_minor_gc(self.i_isolate()); }

    #[inline]
    pub unsafe fn simulate_incremental_marking(&self, force_completion: bool) {
        self.p().cast::<HeapInternalsBase>().simulate_incremental_marking(self.heap(), force_completion);
    }

    #[inline]
    pub unsafe fn allocate_byte_array_for_test(
        &self,
        heap: Ptr<Heap>,
        length: u32,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        self.p().cast::<HeapInternalsBase>().allocate_byte_array_for_test(heap, length, allocation_type)
    }

    #[inline]
    pub unsafe fn allocate_fixed_array_for_test(
        &self,
        heap: Ptr<Heap>,
        length: u32,
        allocation: AllocationType,
    ) -> AllocationResult {
        self.p().cast::<HeapInternalsBase>().allocate_fixed_array_for_test(heap, length, allocation)
    }

    #[inline]
    pub unsafe fn set_force_oom(&self, value: bool) {
        self.p().cast::<HeapInternalsBase>().set_force_oom(self.heap(), value);
    }

    #[inline]
    pub unsafe fn force_evacuation_candidate(&self, page: Ptr<NormalPage>) { force_evacuation_candidate(page); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithHeapInternalsVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub delete: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub set_up: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub tear_down: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub test_body: unsafe fn(*mut WithHeapInternals<TMixin>),
    pub setup: unsafe fn(*mut WithHeapInternals<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_HEAP_INTERNALS_TEST_JS_SHARED_MEMORY_WITH_ISOLATE_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtable<TestJSSharedMemoryWithIsolate>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithHeapInternalsVtable::<TestJSSharedMemoryWithIsolate> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub type WithHeapInternalsVtableWithCppHeapWithCustomSpace = WithHeapInternalsVtable<
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
    >,
>;

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtableWithCppHeapWithCustomSpace>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithHeapInternalsVtableWithCppHeapWithCustomSpace {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub type TestWithHeapInternalsVtable = WithHeapInternalsVtable<WithInternalIsolateMixinWithCppHeap>;

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapInternalsVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestWithHeapInternalsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtable<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTest>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtable<WithInternalIsolateMixinWithStressCompaction>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithHeapInternalsVtable::<WithInternalIsolateMixinWithStressCompaction> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtable<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithHeapInternalsVtable::<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub type WithHeapInternalsVtableWithCppHeapWithAllocationBeforeConfigureHeap = WithHeapInternalsVtable<
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<
            WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
        >,
    >,
>;

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE:
    rt::Const<(rt::VTable<WithHeapInternalsVtableWithCppHeapWithAllocationBeforeConfigureHeap>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: WithHeapInternalsVtableWithCppHeapWithAllocationBeforeConfigureHeap {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

pub type WithHeapInternalsVtableWithCppHeapWithCustomSpace_2 = WithHeapInternalsVtable<
    WithInternalIsolateMixin<
        WithIsolateScopeMixin<
            WithIsolateMixin<
                unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                { CountersMode::NoCounters as u32 },
            >,
        >,
    >,
>;

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtableWithCppHeapWithCustomSpace_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithHeapInternalsVtableWithCppHeapWithCustomSpace_2 {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestWithPlatformAndHeapInternals {
    pub base: TestWithPlatform,
}

rt::derives!(TestWithPlatformAndHeapInternals, base: TestWithPlatform);

impl TestWithPlatformAndHeapInternals {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TEST_WITH_PLATFORM_AND_HEAP_INTERNALS_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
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
    type_info: ptr::null(),
    slots: TestWithPlatformAndHeapInternalsVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeap<TMixin> {
    pub base: TMixin,
}

rt::derives!([TMixin: Copy] WithCppHeap<TMixin>, base: TMixin);

impl<T: Copy> WithCppHeap<WithDefaultPlatformMixin<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        WithDefaultPlatformMixin<T>: Destroy,
    {
        <WithDefaultPlatformMixin<T> as Destroy>::destroy(self);
    }
}

impl WithCppHeap<WithStressCompaction> {
    #[inline]
    pub unsafe fn destroy(&self) { WithStressCompaction::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        WithStressCompaction::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE));
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            Ptr::to(
                &mut rt::scoped(CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))).0,
            ),
        ));
    }
}

impl WithCppHeap<WithMemoryReducerMockPlatformMixin> {
    #[inline]
    pub unsafe fn destroy(&self) { WithMemoryReducerMockPlatformMixin::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        WithMemoryReducerMockPlatformMixin::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE));
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            Ptr::to(
                &mut rt::scoped(CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))).0,
            ),
        ));
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

impl WithCppHeap<TestWithPlatform> {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE));
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            Ptr::to(
                &mut rt::scoped(CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))).0,
            ),
        ));
    }
}

impl WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>> {
    #[inline]
    pub unsafe fn construct(&self) {
        WithDefaultPlatformMixin::<WithSmallHeapFlagsMixin>::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(WITH_CPP_HEAP_TEST_VTABLE));
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            Ptr::to(
                &mut rt::scoped(CppHeapCreateParams::new(Ptr::to(&mut rt::scoped(VectorCustomSpaceBase::new()).0))).0,
            ),
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithCppHeapVtable<TMixin> {
    pub destroy: unsafe fn(*mut WithCppHeap<TMixin>),
    pub delete: unsafe fn(*mut WithCppHeap<TMixin>),
    pub set_up: unsafe fn(*mut WithCppHeap<TMixin>),
    pub tear_down: unsafe fn(*mut WithCppHeap<TMixin>),
    pub test_body: unsafe fn(*mut WithCppHeap<TMixin>),
    pub setup: unsafe fn(*mut WithCppHeap<TMixin>) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable<TestWithPlatform>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithCppHeapVtable::<TestWithPlatform> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_CPP_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithCppHeapVtable::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable<WithStressCompaction>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithCppHeapVtable::<WithStressCompaction> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub static WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable<WithMemoryReducerMockPlatformMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: WithCppHeapVtable::<WithMemoryReducerMockPlatformMixin> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

pub unsafe fn in_young_generation(isolate: Ptr<v8_isolate::Isolate>, global: Ptr<Global<Object>>) -> bool {
    check!(!FlagValues::SINGLE_GENERATION.to_value(), c"!v8_flags.single_generation");
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = global.get(isolate);
    HeapLayout::in_young_generation_heap_object(Utils::open_direct_handle_object(tmp.deref()).deref().base)
}

pub unsafe fn is_new_object_in_correct_generation_isolate_global(
    isolate: Ptr<v8_isolate::Isolate>,
    global: Ptr<Global<Object>>,
) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = global.get(isolate);
    is_new_object_in_correct_generation(Utils::open_direct_handle_object(tmp.deref()).deref().base)
}

pub unsafe fn is_new_object_in_correct_generation_isolate_traced_reference(
    isolate: Ptr<v8_isolate::Isolate>,
    global: Ptr<TracedReference<Object>>,
) -> bool {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let tmp = global.get(isolate);
    is_new_object_in_correct_generation(Utils::open_direct_handle_object(tmp.deref()).deref().base)
}

/// ManualGCScope allows for disabling GC heuristics. This is useful for tests
/// that want to check specific corner cases around GC.
///
/// The scope will finalize any ongoing GC on the provided Isolate.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualGCScope {
    pub isolate: Ptr<Isolate>,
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
    unsafe fn destroy(this: *mut ManualGCScope) { ManualGCScope::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ManualEvacuationCandidatesSelectionScope {
    pub _empty: u8,
}

impl ManualEvacuationCandidatesSelectionScope {
    #[inline]
    pub unsafe fn new(p1: Ptr<ManualGCScope>) -> Self {
        let this = Self { _empty: 0 };
        // DCHECK(!v8_flags.manual_evacuation_candidates_selection);
        V8_FLAGS.manual_evacuation_candidates_selection.set(true);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK(v8_flags.manual_evacuation_candidates_selection);
        V8_FLAGS.manual_evacuation_candidates_selection.set(false);
    }
}

impl rt::Destroy for ManualEvacuationCandidatesSelectionScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ManualEvacuationCandidatesSelectionScope) {
        ManualEvacuationCandidatesSelectionScope::destroy(&*this)
    }
}

impl HeapInternalsBase {
    pub unsafe fn set_force_oom(&self, heap: Ptr<Heap>, value: bool) { heap.set_force_oom(value); }

    pub unsafe fn set_force_gc_on_next_allocation(&self, heap: Ptr<Heap>, value: bool) {
        heap.set_force_gc_on_next_allocation(value);
    }

    pub unsafe fn set_delay_sweeper_tasks_for_testing(&self, heap: Ptr<Heap>, value: bool) {
        heap.m().delay_sweeper_tasks_for_testing = value;
    }

    pub unsafe fn memory_reducer_state_id(&self, heap: Ptr<Heap>) -> i32 {
        heap.memory_reducer().cast::<MemoryReducer>().state.id() as i32
    }

    pub unsafe fn old_generation_space_available(heap: Ptr<Heap>) -> usize { heap.old_generation_space_available() }

    pub unsafe fn simulate_incremental_marking(&self, heap: Ptr<Heap>, force_completion: bool) {
        check_3!(V8_FLAGS.incremental_marking, c"v8_flags.incremental_marking");
        let marking = heap.incremental_marking();
        if heap.sweeping_in_progress() {
            rt::object!(
                scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                    heap.isolate(),
                    GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
                )
            );
            heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
        }
        if marking.is_minor_marking() {
            // If minor incremental marking is running, we need to finalize it first
            // because of the advance_for_testing call in this function which is currently
            // only possible for MajorMC.
            heap.collect_garbage(
                AllocationSpace::NEW_SPACE,
                GarbageCollectionReason::FinalizeMinorMSForMajorGC,
                NO_GC_CALLBACK_FLAGS,
                PerformHeapLimitCheck::new(true),
                PerformIneffectiveMarkCompactCheck::new(true),
            );
        }
        if marking.is_stopped() {
            heap.start_incremental_marking(
                GCFlags::from_flag_gc_flag(GCFlag::NoFlags),
                GarbageCollectionReason::Testing,
                NO_GC_CALLBACK_FLAGS,
                GarbageCollector::MARK_COMPACTOR,
                c"missing reason".p(),
            );
        }
        check!(marking.is_major_marking(), c"marking->IsMajorMarking()");
        if !force_completion {
            return;
        }
        rt::object!(
            scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                heap.isolate(),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        MarkingBarrier::publish_all(heap);
        marking.mark_roots_for_testing();
        while !marking.is_major_marking_complete() {
            marking.advance_for_testing(STEP_SIZE, usize::MAX);
        }
    }
}

pub const STEP_SIZE: TimeDelta = TimeDelta { delta: 100000 };

pub unsafe fn fixed_array_len_from_size(size: i32) -> i32 {
    (size.wrapping_sub(FixedArray::offset_of_data_start_fixed_array()) / TAGGED_SIZE)
        .min(FixedArray::MAX_REGULAR_LENGTH)
}

pub unsafe fn fill_page_in_paged_space(page: Ptr<NormalPage>, out_handles: Ptr<VectorFixedArrayHandle>) {
    let heap = page.heap();
    rt::object!(manual_gc_scope = ManualGCScope::construct(heap.isolate()));
    rt::dcheck!(MutablePage::sweeping_done(&*page));
    let paged_space = page.owner().cast::<PagedSpaceBase>();
    heap.free_linear_allocation_areas();
    rt::object!(no_observers_scope = PauseAllocationObserversScope::construct(heap));
    let epoch = heap.tracer().current_epoch();
    let begin = paged_space.begin_mut();
    let end = paged_space.end_mut();
    while begin.ne(end) {
        let p = begin.deref();
        if p != page {
            paged_space.unlink_free_list_categories(p);
        }
        begin.inc_normal_page();
    }
    // If min_block_size is larger than OFFSET_OF_DATA_START(FixedArray), all
    // blocks in the free list can be used to allocate a fixed array. This
    // guarantees that we can fill the whole page.
    // DCHECK_LT(OFFSET_OF_DATA_START(FixedArray), paged_space->free_list()->min_block_size());
    rt::scoped!(vector<i32, allocator<i32>>, available_sizes = vector::<i32, allocator<i32>>::new());
    // Collect all free list block sizes
    page.for_all_free_list_categories({
        let available_sizes = available_sizes.p();
        move |category: Ptr<FreeListCategory>| {
            category.iterate_nodes_for_testing(move |node: Tagged<FreeSpace>| {
                let node_size = node.size();
                if node_size >= MAX_REGULAR_HEAP_OBJECT_SIZE {
                    available_sizes.push_back_copy(node_size);
                }
            });
        }
    });
    let isolate = heap.isolate();
    // Allocate as many max size arrays as possible, while making sure not to
    // leave behind a block too small to fit a FixedArray.
    let max_array_length = fixed_array_len_from_size(MAX_REGULAR_HEAP_OBJECT_SIZE);
    let mut i: usize = 0;
    while i < available_sizes.size() {
        let mut available_size = *available_sizes.index_mut(i);
        while available_size > MAX_REGULAR_HEAP_OBJECT_SIZE {
            let fixed_array = isolate.factory().new_fixed_array(
                max_array_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            );
            if !out_handles.is_null() {
                out_handles.push_back_copy(fixed_array);
            }
            available_size -= MAX_REGULAR_HEAP_OBJECT_SIZE;
        }
        i += 1;
    }
    heap.free_linear_allocation_areas();
    // Allocate FixedArrays in remaining free list blocks, from largest
    // category to smallest.
    rt::scoped!(VectorI32Vector, remaining_sizes = VectorI32Vector::new());
    page.for_all_free_list_categories({
        let remaining_sizes = remaining_sizes.p();
        move |category: Ptr<FreeListCategory>| {
            remaining_sizes.push_back(Ptr::to(&mut rt::scoped(vector::<i32, allocator<i32>>::new()).0));
            let sizes_in_category = remaining_sizes.index_mut(remaining_sizes.size().wrapping_sub(1));
            category.iterate_nodes_for_testing(move |node: Tagged<FreeSpace>| {
                let node_size = node.size();
                rt::dcheck!(0 < fixed_array_len_from_size(node_size));
                sizes_in_category.push_back_copy(node_size);
            });
        }
    });
    let range = reversed(remaining_sizes.p());
    let begin_2 = range.begin_2();
    let end_2 = range.end_2();
    while ne_ptr___wrap_iter(begin_2, end_2) {
        let sizes_in_category = begin_2.deref();
        for size in rt::values(sizes_in_category.begin().__i, sizes_in_category.end().__i) {
            rt::dcheck!(size <= MAX_REGULAR_HEAP_OBJECT_SIZE);
            let array_length = fixed_array_len_from_size(size);
            rt::dcheck!(0 < array_length);
            let fixed_array =
                isolate.factory().new_fixed_array(array_length as u32, AllocationType::Young, AllocationHint::new());
            if !out_handles.is_null() {
                out_handles.push_back_copy(fixed_array);
            }
        }
        begin_2.inc();
    }
    rt::dcheck!(0 == page.available_in_free_list());
    // DCHECK_EQ(0, page->AvailableInFreeListFromAllocatedBytes());
    let begin_3 = paged_space.begin_mut();
    let end_3 = paged_space.end_mut();
    while begin_3.ne(end_3) {
        let p = begin_3.deref();
        if p != page {
            paged_space.relink_free_list_categories(p);
        }
        begin_3.inc_normal_page();
    }
    // Allocations in this method should not require a GC.
    check_eq!(epoch, heap.tracer().current_epoch(), c"epoch == heap->tracer()->CurrentEpoch()");
    heap.free_linear_allocation_areas();
}

impl HeapInternalsBase {
    pub unsafe fn simulate_full_space_new_space(
        &self,
        new_space: Ptr<NewSpace>,
        out_handles: Ptr<VectorFixedArrayHandle>,
    ) {
        let heap = new_space.heap();
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                heap.isolate(),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        heap.free_linear_allocation_areas();
        // If you see this check failing, disable the flag at the start of your test:
        // v8_flags.stress_concurrent_allocation.Set(false);
        // Background thread allocating concurrently interferes with this function.
        check!(!V8_FLAGS.stress_concurrent_allocation.to_value(), c"!v8_flags.stress_concurrent_allocation");
        new_space
            .heap()
            .ensure_sweeping_completed(SweepingForcedFinalizationMode::UnifiedHeap, CompleteSweepingReason::Testing);
        if V8_FLAGS.minor_ms.to_value() {
            let space = heap.paged_new_space().paged_space_mut();
            space.allocate_page_up_to_capacity_for_testing();
            let begin = space.begin_mut();
            let end = space.end_mut();
            while begin.ne(end) {
                let page = begin.deref();
                fill_page_in_paged_space(page, out_handles);
                begin.inc_normal_page();
            }
            rt::dcheck!(Space::free_list(&*space).is_null() || Space::free_list(&*space).available() == 0);
        } else {
            let space = SemiSpaceNewSpace::from(heap.new_space());
            loop {
                self.fill_current_page(space.cast(), out_handles);
                if !space.add_fresh_page() {
                    break;
                }
            }
        }
    }

    pub unsafe fn simulate_full_space(space: Ptr<PagedSpace>) {
        let heap = space.heap();
        rt::object!(
            safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
                heap.isolate(),
                GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
            )
        );
        heap.free_linear_allocation_areas();
        // If you see this check failing, disable the flag at the start of your test:
        // v8_flags.stress_concurrent_allocation.Set(false);
        // Background thread allocating concurrently interferes with this function.
        check!(!V8_FLAGS.stress_concurrent_allocation.to_value(), c"!v8_flags.stress_concurrent_allocation");
        heap.ensure_sweeping_completed(SweepingForcedFinalizationMode::UnifiedHeap, CompleteSweepingReason::Testing);
        space.reset_free_list();
    }
}

pub unsafe fn create_padding(
    ret: Ptr<VectorFixedArrayHandle>,
    heap: Ptr<Heap>,
    padding_size: i32,
    allocation: AllocationType,
    object_size: i32,
) {
    *ret.m() = VectorFixedArrayHandle::new();
    let _handles = rt::guard(ret);
    let isolate = heap.isolate();
    let mut allocate_memory: i32 = 0;
    let mut length: i32 = 0;
    let mut free_memory = padding_size;
    heap.free_main_thread_linear_allocation_areas();
    if matches!(allocation, AllocationType::Old) {
        let overall_free_memory = heap.old_space().available() as i32;
        check!(
            padding_size <= overall_free_memory || overall_free_memory == 0,
            c"padding_size <= overall_free_memory || overall_free_memory == 0"
        );
    } else {
        let overall_free_memory = heap.new_space().available() as i32;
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
                    let old_space = heap.isolate().isolate_data_mut().old_allocation_info();
                    heap.create_filler_object_at(
                        old_space.top(),
                        free_memory,
                        ClearFreedMemoryMode::new(false),
                        optional_2::new(),
                    );
                } else {
                    let new_space = heap.isolate().isolate_data_mut().new_allocation_info();
                    heap.create_filler_object_at(
                        new_space.top(),
                        free_memory,
                        ClearFreedMemoryMode::new(false),
                        optional_2::new(),
                    );
                }
                break;
            }
        }
        ret.push_back_move(isolate.factory().new_fixed_array(length as u32, allocation, AllocationHint::new()));
        check!((matches!(allocation, AllocationType::Young) && heap.new_space().contains((*ret.back_mut()).deref().base)) || (matches!(allocation, AllocationType::Old) && heap.in_old_space(TaggedObject::from_tagged_impl((*ret.back_mut()).deref().base.base))) || FlagValues::SINGLE_GENERATION.to_value(), c"(allocation == AllocationType::kYoung && heap->new_space()->Contains(*handles.back())) || (allocation == AllocationType::kOld && heap->InOldSpace(*handles.back())) || v8_flags.single_generation");
        free_memory = free_memory.wrapping_sub(ret.back_mut().size());
    }
    heap.free_main_thread_linear_allocation_areas();
    core::mem::forget(_handles);
}

pub unsafe fn fill_current_semi_space_page_but_n_bytes(
    space: Ptr<SemiSpaceNewSpace>,
    extra_bytes: i32,
    out_handles: Ptr<VectorFixedArrayHandle>,
) {
    // We cannot rely on `space->limit()` to point to the end of the current page
    // in the case where inline allocations are disabled, it actually points to
    // the current allocation pointer.
    rt::dcheck!(
        !!BaseSpace::heap(&*space).is_inline_allocation_enabled()
            || BaseSpace::heap(&*space).new_space_top() == BaseSpace::heap(&*space).new_space_limit()
    );
    let space_remaining = space.get_space_remaining_on_current_page_for_testing();
    check_ge!(space_remaining, extra_bytes, c"space_remaining >= extra_bytes");
    let new_linear_size = space_remaining.wrapping_sub(extra_bytes);
    if new_linear_size == 0 {
        return;
    }
    rt::object!(
        VectorFixedArrayHandle,
        handles = create_padding(space.heap(), new_linear_size, AllocationType::Young, MAX_REGULAR_HEAP_OBJECT_SIZE)
    );
    if !out_handles.is_null() {
        out_handles.insert_copy_with_last(
            __wrap_iter::from_ptr(out_handles.end_mut()),
            handles.begin_mut(),
            handles.end_mut(),
        );
    }
}

pub unsafe fn fill_current_semi_space_page(space: Ptr<SemiSpaceNewSpace>, out_handles: Ptr<VectorFixedArrayHandle>) {
    fill_current_semi_space_page_but_n_bytes(space, 0, out_handles);
}

pub unsafe fn fill_current_paged_space_page(
    space: Ptr<NewSpace>,
    top: usize,
    out_handles: Ptr<VectorFixedArrayHandle>,
) {
    if top == NULL_ADDRESS {
        return;
    }
    let page = NormalPage::from_allocation_area_address(top);
    space.heap().ensure_sweeping_completed(SweepingForcedFinalizationMode::V8Only, CompleteSweepingReason::Testing);
    rt::object!(manual_gc_scope = ManualGCScope::construct(space.heap().isolate()));
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            space.heap().isolate(),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    fill_page_in_paged_space(page, out_handles);
}

impl HeapInternalsBase {
    pub unsafe fn create_padding(
        &self,
        ret: Ptr<VectorFixedArrayHandle>,
        heap: Ptr<Heap>,
        padding_size: i32,
        allocation: AllocationType,
        object_size: i32,
    ) {
        create_padding(ret, heap, padding_size, allocation, object_size);
    }

    pub unsafe fn fill_current_page(&self, space: Ptr<NewSpace>, out_handles: Ptr<VectorFixedArrayHandle>) {
        let top = space.heap().new_space_top();
        space.heap().free_main_thread_linear_allocation_areas();
        rt::object!(pause_observers = PauseAllocationObserversScope::construct(space.heap()));
        if V8_FLAGS.minor_ms.to_value() {
            fill_current_paged_space_page(space, top, out_handles);
        } else {
            fill_current_semi_space_page(SemiSpaceNewSpace::from(space), out_handles);
        }
        space.heap().free_main_thread_linear_allocation_areas();
    }

    pub unsafe fn fill_current_page_but_n_bytes(
        &self,
        space: Ptr<SemiSpaceNewSpace>,
        extra_bytes: i32,
        out_handles: Ptr<VectorFixedArrayHandle>,
    ) {
        space.heap().free_main_thread_linear_allocation_areas();
        rt::object!(pause_observers = PauseAllocationObserversScope::construct(space.heap()));
        fill_current_semi_space_page_but_n_bytes(space, extra_bytes, out_handles);
        space.heap().free_main_thread_linear_allocation_areas();
    }
}

pub unsafe fn is_new_object_in_correct_generation(object: TaggedHeapObject) -> bool {
    if FlagValues::SINGLE_GENERATION.to_value() {
        !HeapLayout::in_young_generation_heap_object(object)
    } else {
        HeapLayout::in_young_generation_heap_object(object)
    }
}

impl ManualGCScope {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().flag_concurrent_marking = V8_FLAGS.concurrent_marking.to_value();
        self.m().flag_concurrent_sweeping = V8_FLAGS.concurrent_sweeping.to_value();
        self.m().flag_concurrent_minor_ms_marking = V8_FLAGS.concurrent_minor_ms_marking.to_value();
        self.m().flag_stress_concurrent_allocation = V8_FLAGS.stress_concurrent_allocation.to_value();
        self.m().flag_stress_incremental_marking = V8_FLAGS.stress_incremental_marking.to_value();
        self.m().flag_parallel_marking = V8_FLAGS.parallel_marking.to_value();
        self.m().flag_detect_ineffective_gcs_near_heap_limit =
            V8_FLAGS.detect_ineffective_gcs_near_heap_limit.to_value();
        self.m().flag_cppheap_concurrent_marking = V8_FLAGS.cppheap_concurrent_marking.to_value();
        // Some tests run threaded (back-to-back) and thus the GC may already be
        // running by the time a ManualGCScope is created. Finalizing existing marking
        // prevents any undefined/unexpected behavior.
        if !isolate.is_null() {
            let heap = isolate.heap_mut();
            if heap.incremental_marking().is_marking() {
                invoke_atomic_major_gc(isolate);
            }
        }
        V8_FLAGS.concurrent_marking.set(false);
        V8_FLAGS.concurrent_sweeping.set(false);
        V8_FLAGS.concurrent_minor_ms_marking.set(false);
        V8_FLAGS.stress_incremental_marking.set(false);
        V8_FLAGS.stress_concurrent_allocation.set(false);
        // Parallel marking has a dependency on concurrent marking.
        V8_FLAGS.parallel_marking.set(false);
        V8_FLAGS.detect_ineffective_gcs_near_heap_limit.set(false);
        // CppHeap concurrent marking has a dependency on concurrent marking.
        V8_FLAGS.cppheap_concurrent_marking.set(false);
        if !self.isolate.is_null() {
            cpp_heap::CppHeap::from(self.isolate.heap_mut().cpp_heap()).update_gc_capabilities_from_flags_for_testing();
        }
    }

    pub unsafe fn destroy(&self) {
        V8_FLAGS.concurrent_marking.set(self.flag_concurrent_marking);
        V8_FLAGS.concurrent_sweeping.set(self.flag_concurrent_sweeping);
        V8_FLAGS.concurrent_minor_ms_marking.set(self.flag_concurrent_minor_ms_marking);
        V8_FLAGS.stress_concurrent_allocation.set(self.flag_stress_concurrent_allocation);
        V8_FLAGS.stress_incremental_marking.set(self.flag_stress_incremental_marking);
        V8_FLAGS.parallel_marking.set(self.flag_parallel_marking);
        V8_FLAGS.detect_ineffective_gcs_near_heap_limit.set(self.flag_detect_ineffective_gcs_near_heap_limit);
        V8_FLAGS.cppheap_concurrent_marking.set(self.flag_cppheap_concurrent_marking);
        if !self.isolate.is_null() {
            cpp_heap::CppHeap::from(self.isolate.heap_mut().cpp_heap()).update_gc_capabilities_from_flags_for_testing();
        }
    }
}

pub unsafe fn abandon_currently_free_memory(space: Ptr<PagedSpace>) {
    let heap = space.heap();
    rt::object!(
        safepoint_scope = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            heap.isolate(),
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    heap.free_linear_allocation_areas();
    let begin = space.begin_mut();
    let end = space.end_mut();
    while begin.ne(end) {
        let page = begin.deref();
        page.mark_never_allocate_for_testing();
        begin.inc_normal_page();
    }
}

pub unsafe fn allocate_aligned(
    heap: Ptr<Heap>,
    allocator: Ptr<MainAllocator>,
    size: i32,
    alignment: AllocationAlignment,
) -> TaggedHeapObject {
    let allocation = allocator.allocate_raw_force_alignment_for_testing(size, alignment, AllocationOrigin::Runtime);
    let mut obj = TaggedHeapObject::new();
    allocation.to::<HeapObject, _>(obj.p());
    heap.create_filler_object_at(obj.address(), size, ClearFreedMemoryMode::new(false), optional_2::new());
    obj
}

pub unsafe fn align_old_space(heap: Ptr<Heap>, alignment: AllocationAlignment, offset: i32) -> usize {
    let old_space = heap.isolate().isolate_data_mut().old_allocation_info();
    let fill = MainAllocator::get_fill_to_align(old_space.top(), alignment);
    let allocation = fill.wrapping_add(offset);
    if allocation != 0 {
        allocate_aligned(heap, heap.allocator().old_space_allocator(), allocation, AllocationAlignment::TaggedAligned);
    }
    let top = old_space.top();
    // Now force the remaining allocation onto the free list.
    heap.free_main_thread_linear_allocation_areas();
    top
}

pub unsafe fn force_evacuation_candidate(page: Ptr<NormalPage>) {
    let isolate = page.owner().heap().isolate();
    rt::object!(
        safepoint = SafepointScope::construct_global_safepoint_for_shared_space_isolate_tag(
            isolate,
            GLOBAL_SAFEPOINT_FOR_SHARED_SPACE_ISOLATE
        )
    );
    check_3!(V8_FLAGS.manual_evacuation_candidates_selection, c"v8_flags.manual_evacuation_candidates_selection");
    page.set_forced_evacuation_candidate_for_testing(true);
    page.owner().heap().free_linear_allocation_areas();
}

impl HeapInternalsBase {
    pub unsafe fn allocate_raw_for_test(
        heap: Ptr<Heap>,
        size_in_bytes: i32,
        type_: AllocationType,
        origin: AllocationOrigin,
    ) -> AllocationResult {
        heap.allocate_raw(size_in_bytes, type_, origin, AllocationAlignment::TaggedAligned)
    }

    /// This is the same as Factory::NewByteArray, except it doesn't retry on
    /// allocation failure.
    pub unsafe fn allocate_byte_array_for_test(
        &self,
        heap: Ptr<Heap>,
        length: u32,
        allocation_type: AllocationType,
    ) -> AllocationResult {
        rt::dcheck!(length <= MAX_LENGTH);
        let size = <PrimitiveArrayBase<ByteArray, u8>>::size_for(length as i32);
        let mut result = TaggedHeapObject::new();
        let allocation =
            heap.allocate_raw(size, allocation_type, AllocationOrigin::Runtime, AllocationAlignment::TaggedAligned);
        if !allocation.to::<HeapObject, _>(result.p()) {
            return allocation;
        }
        result.set_map_after_allocation(
            heap.isolate(),
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).byte_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        cast::<ByteArray, HeapObject, _, Tagged<ByteArray>>(result).set_length(length);
        AllocationResult::from_object(result)
    }

    pub unsafe fn allocate_fixed_array_for_test(
        &self,
        heap: Ptr<Heap>,
        length: u32,
        allocation: AllocationType,
    ) -> AllocationResult {
        rt::dcheck!(length <= FixedArray::MAX_LENGTH);
        let size = <TaggedArrayBase<FixedArray, objects::Object>>::size_for(length as i32);
        let mut obj = TaggedHeapObject::new();
        let result = heap.allocate_raw(size, allocation, AllocationOrigin::Runtime, AllocationAlignment::TaggedAligned);
        if !result.to::<HeapObject, _>(obj.p()) {
            return result;
        }
        obj.set_map_after_allocation(
            heap.isolate(),
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).fixed_array_map()),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
        let array = cast::<FixedArray, HeapObject, _, Tagged<FixedArray>>(obj);
        array.set_length(length);
        memset_tagged_slot_base(
            array.raw_field_of_first_element().base,
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_heap(heap).undefined_value()),
            length as usize,
        );
        AllocationResult::from_object(array.base)
    }

    /// This is the same as Factory::new_contextful_map_for_current_context, except it
    /// doesn't retry on allocation failure.
    pub unsafe fn allocate_map_for_test(&self, isolate: Ptr<Isolate>) -> AllocationResult {
        let heap = isolate.heap_mut();
        let mut obj = TaggedHeapObject::new();
        let alloc_ = heap.allocate_raw(
            Map::SIZE,
            AllocationType::Map,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
        );
        if !alloc_.to::<HeapObject, _>(obj.p()) {
            return alloc_;
        }
        let roots = ReadOnlyRoots::from_isolate(isolate);
        obj.set_map_after_allocation(isolate, isolate.meta_map().deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        AllocationResult::from_object(
            isolate
                .factory()
                .initialize_map(
                    cast::<Map, HeapObject, _, _>(obj),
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
