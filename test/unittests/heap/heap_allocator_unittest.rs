// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-allocator-unittest.cc

use crate::include::v8_internal::KB;
use crate::include::v8_isolate::IsolateScope;
use crate::lib::memory::{
    UniquePtrHeapAllocatorTestBackgroundLightRetryAtHeapLimitTest, UniquePtrHeapAllocatorTestTryResizeLargeObjectTest,
    UniquePtrPersistentHandles, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{PreventNonDefaultParameters, Stack, Thread, ThreadOptions};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, MAX_REGULAR_HEAP_OBJECT_SIZE, ThreadKind,
};
use crate::src::common::ptr_compr::MainCage;
use crate::src::compiler_dispatcher::optimizing_compile_dispatcher::Call_2;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::HandleScope;
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::{AllocationRetryMode, HeapAllocator};
use crate::src::heap::heap_controller::HeapLimits;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::TaggedMaybeObject;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_object_undefined;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithIsolate, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LightRetryBackgroundThread {
    pub base: Thread,
    pub heap: *mut Heap,
}

impl LightRetryBackgroundThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, heap: *mut Heap) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"LightRetryBackgroundThread".as_ptr(), 0));
        (*this).base.vptr = &raw const LIGHT_RETRY_BACKGROUND_THREAD_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                (*this).heap,
                ThreadKind::Background,
                UniquePtrPersistentHandles::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
                Stack::get_current_frame_address(rt::zeroed!(PreventNonDefaultParameters), rt::frame_address())
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        let result = LocalHeap::allocate_raw_with::<{ AllocationRetryMode::LightRetry as u32 }>(
            local_heap,
            MAX_REGULAR_HEAP_OBJECT_SIZE * 2,
            AllocationType::Old,
            AllocationOrigin::Runtime,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        check!(result.is_null(), c"result.is_null()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LightRetryBackgroundThreadVtable {
    pub destroy: unsafe fn(*mut LightRetryBackgroundThread),
    pub delete: unsafe fn(*mut LightRetryBackgroundThread),
    pub run: unsafe fn(*mut LightRetryBackgroundThread),
    pub notify_started_and_dispatch: unsafe fn(*mut LightRetryBackgroundThread),
    pub dispatch: unsafe fn(*mut LightRetryBackgroundThread),
}

impl rt::Destroy for LightRetryBackgroundThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut LightRetryBackgroundThread) { LightRetryBackgroundThread::destroy(this) }
}

pub static LIGHT_RETRY_BACKGROUND_THREAD_VTABLE: rt::Const<(rt::VTable<LightRetryBackgroundThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LightRetryBackgroundThreadVtable {
            destroy: LightRetryBackgroundThread::destroy,
            delete: |p0| unsafe {
                LightRetryBackgroundThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: LightRetryBackgroundThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let i_isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let heap = Isolate::heap(i_isolate);
        let _isolate_scope = rt::scoped(IsolateScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let initial_max_old_generation_size = HeapLimits::max_old_generation_size(Heap::limits(heap));
        HeapLimits::set_maximum_sizes(Heap::limits(heap), 0, 0);
        check!(!Heap::can_expand_old_generation(heap, 0), c"!heap->CanExpandOldGeneration(0)");
        LocalIsolate::execute_main_thread_while_parked::<
            HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure,
        >(
            Isolate::main_thread_local_isolate(i_isolate),
            HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure {
                heap,
                initial_max_old_generation_size,
            },
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapAllocatorTestBackgroundLightRetryAtHeapLimitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BackgroundLightRetryAtHeapLimit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                44,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                44,
            ),
            UniquePtrHeapAllocatorTestBackgroundLightRetryAtHeapLimitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest>>(TestFactoryImplVtable::<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest>::new_heap_allocator_test_background_light_retry_at_heap_limit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure {
    pub heap: *mut Heap,
    pub initial_max_old_generation_size: usize,
}

impl HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::object!(thread = LightRetryBackgroundThread::construct((*this).heap));
        check!(Thread::start(thread as *mut Thread), c"thread.Start()");
        Thread::join(thread as *mut Thread);
        HeapLimits::set_maximum_sizes(Heap::limits((*this).heap), (*this).initial_max_old_generation_size, 0);
    }
}

impl HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const HEAP_ALLOCATOR_TEST_BACKGROUND_LIGHT_RETRY_AT_HEAP_LIMIT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestVtable {
    pub destroy: unsafe fn(*mut HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest),
    pub delete: unsafe fn(*mut HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest),
    pub set_up: unsafe fn(*mut HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest),
    pub tear_down: unsafe fn(*mut HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest),
    pub test_body: unsafe fn(*mut HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest),
    pub setup:
        unsafe fn(*mut HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_ALLOCATOR_TEST_BACKGROUND_LIGHT_RETRY_AT_HEAP_LIMIT_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestVtable {
        destroy: HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest::destroy,
        delete: |p0| unsafe {
            HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

impl Call_2 for HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure::call(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTestTryResizeLargeObjectTest {
    pub base: WithInternalIsolateMixin<
        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
    >,
}

impl HeapAllocatorTestTryResizeLargeObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !true {
            return;
        }
        let i_isolate = WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>);
        let allocator = LocalHeap::allocator(Isolate::main_thread_local_heap(i_isolate));
        let _isolate_scope = rt::scoped(IsolateScope::new(
            WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters::v8_isolate(
                this as *const WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
            ),
        ));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let initial_elements = (64 * KB) as u32;
        let resized_elements: u32 = 2 * (64 * KB) as u32;
        let array = FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(i_isolate) as *mut FactoryBase<Factory>,
            initial_elements,
            AllocationType::Young,
            AllocationHint::new().with_may_grow(),
        );
        let roots = ReadOnlyRoots::from_isolate(i_isolate);
        for i in initial_elements..resized_elements {
            check!(HeapAllocator::try_resize_large_object(allocator, array.deref().base, <TaggedArrayBase<FixedArray, Object>>::size_for(i as i32) as usize, <TaggedArrayBase<FixedArray, Object>>::size_for((i + 1) as i32) as usize), c"allocator->TryResizeLargeObject( *array, FixedArray::SizeFor(static_cast<int>(i)), FixedArray::SizeFor(static_cast<int>(i + 1)))");
            <TaggedArrayBase<FixedArray, Object>>::set_capacity(
                array.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i + 1,
            );
            memset_tagged_slot_base::<CompressedObjectSlot>(
                <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                    array.deref().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                )
                .base,
                TaggedMaybeObject::from_tagged_read_only::<Undefined>(roots.undefined_value()),
                1,
            );
            if i % 20_000 == 0 {
                WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_minor_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
            }
        }
        let _cmp = cmp_eq_impl_object_undefined(
            roots.undefined_value(),
            <TaggedArrayBase<FixedArray, Object>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == array->get(0)");
        let _cmp = cmp_eq_impl_object_undefined(
            roots.undefined_value(),
            <TaggedArrayBase<FixedArray, Object>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                (64 * KB) as u32 - 1,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == array->get(kInitialElements - 1)");
        let _cmp = cmp_eq_impl_object_undefined(
            roots.undefined_value(),
            <TaggedArrayBase<FixedArray, Object>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                initial_elements,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == array->get(kInitialElements)");
        let _cmp = cmp_eq_impl_object_undefined(
            roots.undefined_value(),
            <TaggedArrayBase<FixedArray, Object>>::get(
                array.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                2 * (64 * KB) as u32 - 1,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == array->get(kResizedElements - 1)");
        WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::invoke_major_gc(this as *mut WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>, std::ptr::null_mut::<Isolate>());
    }
}

pub static HEAP_ALLOCATOR_TEST_TRY_RESIZE_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_heap_allocator_test_try_resize_large_object_test_test_info() {
    *HEAP_ALLOCATOR_TEST_TRY_RESIZE_LARGE_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrHeapAllocatorTestTryResizeLargeObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"HeapAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TryResizeLargeObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    63,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_with_internal_isolate_mixin(),
            SuiteApiResolverTestWithIsolate::get_set_up_case_or_suite(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                63,
            ),
            SuiteApiResolverTestWithIsolate::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/heap-allocator-unittest.cc".as_ptr(),
                63,
            ),
            UniquePtrHeapAllocatorTestTryResizeLargeObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<HeapAllocatorTestTryResizeLargeObjectTest>>(TestFactoryImplVtable::<HeapAllocatorTestTryResizeLargeObjectTest>::new_heap_allocator_test_try_resize_large_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl HeapAllocatorTestTryResizeLargeObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::construct(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
        *(this as *mut *const rt::Table) =
            &raw const HEAP_ALLOCATOR_TEST_TRY_RESIZE_LARGE_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithInternalIsolateMixin::<
            WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
        >::destroy(
            this as *mut WithInternalIsolateMixin<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTestTryResizeLargeObjectTestVtable {
    pub destroy: unsafe fn(*mut HeapAllocatorTestTryResizeLargeObjectTest),
    pub delete: unsafe fn(*mut HeapAllocatorTestTryResizeLargeObjectTest),
    pub set_up: unsafe fn(*mut HeapAllocatorTestTryResizeLargeObjectTest),
    pub tear_down: unsafe fn(*mut HeapAllocatorTestTryResizeLargeObjectTest),
    pub test_body: unsafe fn(*mut HeapAllocatorTestTryResizeLargeObjectTest),
    pub setup: unsafe fn(*mut HeapAllocatorTestTryResizeLargeObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_ALLOCATOR_TEST_TRY_RESIZE_LARGE_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapAllocatorTestTryResizeLargeObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HeapAllocatorTestTryResizeLargeObjectTestVtable {
        destroy: HeapAllocatorTestTryResizeLargeObjectTest::destroy,
        delete: |p0| unsafe {
            HeapAllocatorTestTryResizeLargeObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapAllocatorTestTryResizeLargeObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
