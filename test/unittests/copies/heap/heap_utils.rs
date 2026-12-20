// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-utils.h

use crate::include::v8_isolate;
use crate::include::v8_cppgc::{CppHeap, CppHeapCreateParams};
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::lib::vector::{VectorCustomSpaceBase, VectorFixedArrayHandle};
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::common::globals::AllocationType;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::heap::allocation_result::AllocationResult;
use crate::src::heap::heap::{
    CompleteSweepingReason, Heap, HeapObjectIterator, HeapObjectsFiltering, SweepingForcedFinalizationMode,
};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::new_spaces::NewSpace;
use crate::src::heap::normal_page::NormalPage;
use crate::src::heap::paged_spaces::PagedSpaceBase;
use crate::src::heap::safepoint::IsolateSafepointScope;
use crate::src::heap::spaces::PageIterator;
use crate::src::init::v8::V8;
use crate::src::objects::heap_object::is_js_global_object_heap_object;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    WithCppHeapWithAllocationBeforeConfigureHeap, WithCppHeapWithCustomSpace,
};
use crate::test_::unittests::heap::heap_unittest::WithStressCompaction;
use crate::test_::unittests::heap::heap_utils::{
    HeapInternalsBase, TestWithHeapInternals, TestWithHeapInternalsVtable, WithCppHeap, WithCppHeapVtable,
    WithHeapInternals, WithHeapInternalsVtable, WithHeapInternalsVtableWithCppHeapWithAllocationBeforeConfigureHeap,
    WithHeapInternalsVtableWithCppHeapWithCustomSpace, WithHeapInternalsVtableWithCppHeapWithCustomSpace_2,
    WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap, WithHeapInternalsWithCppHeapWithCustomSpace,
    WithHeapInternalsWithCppHeapWithCustomSpace_2, invoke_atomic_major_gc, invoke_atomic_minor_gc,
    invoke_memory_reducing_major_gcs,
};
use crate::test_::unittests::heap::memory_reducer_unittest::WithMemoryReducerMockPlatformMixin;
use crate::test_::unittests::heap::spaces_unittest::WithSmallHeapFlagsMixin;
use crate::test_::unittests::test_utils::{
    CountersMode, IsolateWrapper, TestJSSharedMemoryWithIsolate, TestWithPlatform, WithDefaultPlatformMixin,
    WithInternalIsolateMixin, WithInternalIsolateMixinWithCppHeap,
    WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin, WithInternalIsolateMixinWithStressCompaction,
    WithIsolateMixin, WithIsolateScopeMixin, WithIsolateScopeMixinTest,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::Test;

impl WithHeapInternals<TestJSSharedMemoryWithIsolate> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::destroy_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestJSSharedMemoryWithIsolate::construct_test_js_shared_memory_with_platform(
            this as *mut TestJSSharedMemoryWithIsolate,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_HEAP_INTERNALS_TEST_JS_SHARED_MEMORY_WITH_ISOLATE_VTABLE);
    }

    #[inline]
    pub unsafe fn set_force_gc_on_next_allocation(this: *mut Self, value: bool) {
        HeapInternalsBase::set_force_gc_on_next_allocation(this as *mut HeapInternalsBase, Self::heap(this), value);
    }
}

impl WithHeapInternalsWithCppHeapWithCustomSpace {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>>,
        >::construct_test_with_platform_with_cpp_heap_with_custom_space(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithCustomSpace, { CountersMode::NoCounters as u32 }>,
                >,
            >,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE);
    }
}

impl TestWithHeapInternals {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinWithCppHeap::destroy_test_with_platform_with_cpp_heap(
            this as *mut WithInternalIsolateMixinWithCppHeap,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinWithCppHeap::construct_test_with_platform_with_cpp_heap(
            this as *mut WithInternalIsolateMixinWithCppHeap,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE);
    }

    #[inline]
    pub unsafe fn invoke_atomic_major_gc(this: *mut Self) {
        invoke_atomic_major_gc(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        ));
    }

    #[inline]
    pub unsafe fn invoke_atomic_minor_gc(this: *mut Self) {
        invoke_atomic_minor_gc(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        ));
    }

    #[inline]
    pub unsafe fn invoke_memory_reducing_major_gcs(this: *mut Self) {
        invoke_memory_reducing_major_gcs(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(
            this as *const WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >,
        ));
    }

    #[inline]
    pub unsafe fn old_generation_space_available(this: *mut Self) -> usize {
        HeapInternalsBase::old_generation_space_available(Self::heap(this))
    }

    #[inline]
    pub unsafe fn simulate_full_space_new_space(
        this: *mut Self,
        space: *mut NewSpace,
        out_handles: *mut VectorFixedArrayHandle,
    ) {
        HeapInternalsBase::simulate_full_space_new_space(this as *mut HeapInternalsBase, space, out_handles);
    }

    #[inline]
    pub unsafe fn fill_current_page(this: *mut Self, space: *mut NewSpace, out_handles: *mut VectorFixedArrayHandle) {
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
        NewSpace::grow_to_maximum_capacity_for_testing(new_space);
    }

    #[inline]
    pub unsafe fn seal_current_objects(this: *mut Self) {
        // If you see this check failing, disable the flag at the start of your
        // test: v8_flags.stress_concurrent_allocation.Set(false); Background
        // thread allocating concurrently interferes with this function.
        check!(!V8_FLAGS.stress_concurrent_allocation.to_bool(), c"!v8_flags.stress_concurrent_allocation");
        Self::invoke_major_gc(this);
        Self::invoke_major_gc(this);
        Heap::ensure_sweeping_completed(
            Self::heap(this),
            SweepingForcedFinalizationMode::V8Only,
            CompleteSweepingReason::Testing,
        );
        Heap::free_main_thread_linear_allocation_areas(Self::heap(this));
        let range = Heap::old_space(Self::heap(this));
        let mut begin = PagedSpaceBase::begin_mut(range as *mut PagedSpaceBase);
        let end = PagedSpaceBase::end_mut(range as *mut PagedSpaceBase);
        while begin.ne(end) {
            let page = PageIterator::deref(&raw mut begin);
            NormalPage::mark_never_allocate_for_testing(page);
            PageIterator::inc(&raw mut begin);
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
        ret: *mut VectorFixedArrayHandle,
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

impl WithHeapInternals<WithInternalIsolateMixin<WithIsolateScopeMixinTest>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTest>::destroy_test(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinTest>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<WithIsolateScopeMixinTest>::construct_test(
            this as *mut WithInternalIsolateMixin<WithIsolateScopeMixinTest>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_HEAP_INTERNALS_TEST_VTABLE);
    }
}

impl WithHeapInternals<WithInternalIsolateMixinWithStressCompaction> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinWithStressCompaction::destroy_test_with_platform_with_stress_compaction(
            this as *mut WithInternalIsolateMixinWithStressCompaction,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinWithStressCompaction::construct_test_with_platform_with_stress_compaction(
            this as *mut WithInternalIsolateMixinWithStressCompaction,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE);
    }
}

impl WithHeapInternals<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin::destroy_test_with_platform_with_memory_reducer_mock_platform_mixin(this as *mut WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin::construct_test_with_platform_with_memory_reducer_mock_platform_mixin(this as *mut WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE);
    }
}

impl WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        >::destroy_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<
                WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
            >,
        >::construct_test_with_platform_with_cpp_heap_with_allocation_before_configure_heap(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeapWithAllocationBeforeConfigureHeap, { CountersMode::NoCounters as u32 }>,
                >,
            >,
        );
        *(this as *mut *const rt::Table) = rt::table!(
            WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE
        );
    }
}

impl WithHeapInternalsWithCppHeapWithCustomSpace_2 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<
                WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        >::destroy_test_with_platform_with_cpp_heap_with_custom_space(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<
                        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                        { CountersMode::NoCounters as u32 },
                    >,
                >,
            >,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixin<
                WithIsolateMixin<
                    unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                    { CountersMode::NoCounters as u32 },
                >,
            >,
        >::construct_test_with_platform_with_cpp_heap_with_custom_space(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixin<
                    WithIsolateMixin<
                        unified_heap_snapshot_unittest::WithCppHeapWithCustomSpace,
                        { CountersMode::NoCounters as u32 },
                    >,
                >,
            >,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE);
    }
}

pub static WITH_HEAP_INTERNALS_TEST_JS_SHARED_MEMORY_WITH_ISOLATE_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtable<TestJSSharedMemoryWithIsolate>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternalsVtable::<TestJSSharedMemoryWithIsolate> {
        destroy: WithHeapInternals::<TestJSSharedMemoryWithIsolate>::destroy,
        delete: |p0| unsafe {
            WithHeapInternals::<TestJSSharedMemoryWithIsolate>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtableWithCppHeapWithCustomSpace>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternalsVtableWithCppHeapWithCustomSpace {
        destroy: WithHeapInternalsWithCppHeapWithCustomSpace::destroy,
        delete: |p0| unsafe {
            WithHeapInternalsWithCppHeapWithCustomSpace::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_VTABLE: rt::Const<(
    rt::VTable<TestWithHeapInternalsVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestWithHeapInternalsVtable {
        destroy: TestWithHeapInternals::destroy,
        delete: |p0| unsafe {
            TestWithHeapInternals::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtable<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternalsVtable::<WithInternalIsolateMixin<WithIsolateScopeMixinTest>> {
        destroy: WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>::destroy,
        delete: |p0| unsafe {
            WithHeapInternals::<WithInternalIsolateMixin<WithIsolateScopeMixinTest>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtable<WithInternalIsolateMixinWithStressCompaction>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternalsVtable::<WithInternalIsolateMixinWithStressCompaction> {
        destroy: WithHeapInternals::<WithInternalIsolateMixinWithStressCompaction>::destroy,
        delete: |p0| unsafe {
            WithHeapInternals::<WithInternalIsolateMixinWithStressCompaction>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtable<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternalsVtable::<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin> {
        destroy: WithHeapInternals::<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>::destroy,
        delete: |p0| unsafe {
            WithHeapInternals::<WithInternalIsolateMixinWithMemoryReducerMockPlatformMixin>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_ALLOCATION_BEFORE_CONFIGURE_HEAP_VTABLE:
    rt::Const<(rt::VTable<WithHeapInternalsVtableWithCppHeapWithAllocationBeforeConfigureHeap>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WithHeapInternalsVtableWithCppHeapWithAllocationBeforeConfigureHeap {
            destroy: WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap::destroy,
            delete: |p0| unsafe {
                WithHeapInternalsWithCppHeapWithAllocationBeforeConfigureHeap::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

pub static WITH_HEAP_INTERNALS_TEST_WITH_PLATFORM_WITH_CPP_HEAP_WITH_CUSTOM_SPACE_2_VTABLE: rt::Const<(
    rt::VTable<WithHeapInternalsVtableWithCppHeapWithCustomSpace_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithHeapInternalsVtableWithCppHeapWithCustomSpace_2 {
        destroy: WithHeapInternalsWithCppHeapWithCustomSpace_2::destroy,
        delete: |p0| unsafe {
            WithHeapInternalsWithCppHeapWithCustomSpace_2::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl WithCppHeap<TestWithPlatform> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
        ));
    }
}

impl WithCppHeap<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithDefaultPlatformMixin::<WithSmallHeapFlagsMixin>::destroy(
            this as *mut WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithDefaultPlatformMixin::<WithSmallHeapFlagsMixin>::construct(
            this as *mut WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>,
        );
        *(this as *mut *const rt::Table) = rt::table!(WITH_CPP_HEAP_TEST_VTABLE);
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
        ));
    }
}

impl WithCppHeap<WithStressCompaction> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WithStressCompaction::destroy(this as *mut WithStressCompaction); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithStressCompaction::construct(this as *mut WithStressCompaction);
        *(this as *mut *const rt::Table) = rt::table!(WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE);
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
        ));
    }
}

impl WithCppHeap<WithMemoryReducerMockPlatformMixin> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithMemoryReducerMockPlatformMixin::destroy(this as *mut WithMemoryReducerMockPlatformMixin);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithMemoryReducerMockPlatformMixin::construct(this as *mut WithMemoryReducerMockPlatformMixin);
        *(this as *mut *const rt::Table) =
            rt::table!(WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE);
        IsolateWrapper::set_cpp_heap_for_next_isolate(CppHeap::create(
            V8::get_current_platform(),
            &rt::scoped(CppHeapCreateParams::new(&mut rt::scoped(VectorCustomSpaceBase::new()).0)).0,
        ));
    }
}

pub static WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_DEFAULT_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable<TestWithPlatform>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapVtable::<TestWithPlatform> {
        destroy: WithCppHeap::<TestWithPlatform>::destroy,
        delete: |p0| unsafe {
            WithCppHeap::<TestWithPlatform>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CPP_HEAP_TEST_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapVtable::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>> {
        destroy: WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>::destroy,
        delete: |p0| unsafe {
            WithCppHeap::<WithDefaultPlatformMixin<WithSmallHeapFlagsMixin>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_STRESS_COMPACTION_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable<WithStressCompaction>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapVtable::<WithStressCompaction> {
        destroy: WithCppHeap::<WithStressCompaction>::destroy,
        delete: |p0| unsafe {
            WithCppHeap::<WithStressCompaction>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub static WITH_CPP_HEAP_TEST_WITH_PLATFORM_WITH_MEMORY_REDUCER_MOCK_PLATFORM_MIXIN_VTABLE: rt::Const<(
    rt::VTable<WithCppHeapVtable<WithMemoryReducerMockPlatformMixin>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WithCppHeapVtable::<WithMemoryReducerMockPlatformMixin> {
        destroy: WithCppHeap::<WithMemoryReducerMockPlatformMixin>::destroy,
        delete: |p0| unsafe {
            WithCppHeap::<WithMemoryReducerMockPlatformMixin>::destroy(p0);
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
