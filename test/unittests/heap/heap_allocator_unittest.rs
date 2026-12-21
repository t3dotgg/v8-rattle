// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/heap-allocator-unittest.cc

use std::ptr;
use crate::include::v8_internal::KB;
use crate::include::v8_isolate::IsolateScope;
use crate::lib::memory::{
    UniquePtrHeapAllocatorTestBackgroundLightRetryAtHeapLimitTest, UniquePtrHeapAllocatorTestTryResizeLargeObjectTest,
    allocator, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, v8_fatal};
use crate::src::base::platform::platform::{
    PreventNonDefaultParameters, Stack, Thread, ThreadOptions, default_current_frame_address,
};
use crate::src::common::globals::{
    AllocationAlignment, AllocationHint, AllocationType, MAX_REGULAR_HEAP_OBJECT_SIZE, ThreadKind,
};
use crate::src::handles::handles::HandleScope;
use crate::src::heap::allocation_result::AllocationOrigin;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_allocator::AllocationRetryMode;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::parked_scope::UnparkedScope;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
use crate::src::objects::objects::Object;
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::tagged::TaggedUnion;
use crate::src::roots::roots::ReadOnlyRoots;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_object_undefined;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_with_internal_isolate_mixin;
use crate::test_::unittests::test_utils::{
    CountersMode, InternalTestWithIsolate, TestWithIsolate, TestWithPlatform, WithIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LightRetryBackgroundThread {
    pub base: Thread,
    pub heap: Ptr<Heap>,
}

rt::derives!(LightRetryBackgroundThread, base: Thread);

impl LightRetryBackgroundThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, heap: Ptr<Heap>) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"LightRetryBackgroundThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(LIGHT_RETRY_BACKGROUND_THREAD_VTABLE));
        self.m().heap = heap;
    }

    #[inline]
    pub unsafe fn run(&self) {
        rt::object!(
            local_heap = LocalHeap::construct(
                self.heap,
                ThreadKind::Background,
                unique_ptr::from_ptrrtcvoid(Ptr::null()),
                Stack::get_current_frame_address(
                    rt::zeroed!(PreventNonDefaultParameters),
                    default_current_frame_address!()
                )
            )
        );
        let _unparked_scope = rt::scoped(UnparkedScope::from_local_heap(local_heap));
        let result = local_heap.allocate_raw_with::<{ AllocationRetryMode::LightRetry as u32 }>(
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
    unsafe fn destroy(this: *mut LightRetryBackgroundThread) { LightRetryBackgroundThread::destroy(&*this) }
}

pub static LIGHT_RETRY_BACKGROUND_THREAD_VTABLE: rt::Const<(rt::VTable<LightRetryBackgroundThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LightRetryBackgroundThreadVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
            notify_started_and_dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).notify_started_and_dispatch() },
            dispatch: |p0| unsafe { Ptr::new(p0 as *mut Thread).dispatch() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest, base: InternalTestWithIsolate);

impl HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest {
    pub unsafe fn test_body(&self) {
        let i_isolate = TestWithIsolate::i_isolate(self);
        let heap = i_isolate.heap_mut();
        let _isolate_scope = rt::scoped(IsolateScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let initial_max_old_generation_size = heap.limits().max_old_generation_size();
        heap.limits().set_maximum_sizes(0, 0);
        check!(!heap.can_expand_old_generation(0), c"!heap->CanExpandOldGeneration(0)");
        i_isolate.main_thread_local_isolate().execute_main_thread_while_parked(
            HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure {
                heap,
                initial_max_old_generation_size,
            },
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"BackgroundLightRetryAtHeapLimit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/heap-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 44)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/heap-allocator-unittest.cc".p(), 44), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/heap-allocator-unittest.cc".p(), 44), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapAllocatorTestBackgroundLightRetryAtHeapLimitTest>(TestFactoryImpl::<HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest>::new_heap_allocator_test_background_light_retry_at_heap_limit_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure {
    pub heap: Ptr<Heap>,
    pub initial_max_old_generation_size: usize,
}

impl HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self) {
        rt::object!(thread = LightRetryBackgroundThread::construct(self.heap));
        check!(thread.start(), c"thread.Start()");
        thread.join();
        self.heap.limits().set_maximum_sizes(self.initial_max_old_generation_size, 0);
    }
}

impl HeapAllocatorTestBackgroundLightRetryAtHeapLimitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_ALLOCATOR_TEST_BACKGROUND_LIGHT_RETRY_AT_HEAP_LIMIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapAllocatorTestBackgroundLightRetryAtHeapLimitTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAllocatorTestTryResizeLargeObjectTest {
    pub base: InternalTestWithIsolate,
}

rt::derives!(HeapAllocatorTestTryResizeLargeObjectTest, base: InternalTestWithIsolate);

impl HeapAllocatorTestTryResizeLargeObjectTest {
    pub unsafe fn test_body(&self) {
        if !true {
            return;
        }
        let i_isolate = TestWithIsolate::i_isolate(self);
        let allocator = i_isolate.main_thread_local_heap().allocator();
        let _isolate_scope = rt::scoped(IsolateScope::new(WithIsolateMixin::<
            TestWithPlatform,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let _scope = rt::scoped(HandleScope::new(i_isolate));
        let initial_elements = (64 * KB) as u32;
        let resized_elements: u32 = 2 * (64 * KB) as u32;
        let array = i_isolate.factory().new_fixed_array(
            initial_elements,
            AllocationType::Young,
            AllocationHint::new().with_may_grow(),
        );
        let roots = ReadOnlyRoots::from_isolate(i_isolate);
        for i in initial_elements..resized_elements {
            check!(allocator.try_resize_large_object(array.deref().base, <TaggedArrayBase<FixedArray, Object>>::size_for(i as i32) as usize, <TaggedArrayBase<FixedArray, Object>>::size_for((i + 1) as i32) as usize), c"allocator->TryResizeLargeObject( *array, FixedArray::SizeFor(static_cast<int>(i)), FixedArray::SizeFor(static_cast<int>(i + 1)))");
            array.set_capacity(i + 1);
            memset_tagged_slot_base(
                array.deref().raw_field_of_element_at(i).base,
                TaggedUnion::from_tagged_read_only(roots.undefined_value()),
                1,
            );
            if i % 20_000 == 0 {
                TestWithIsolate::invoke_minor_gc(self, Ptr::null());
            }
        }
        let _cmp = cmp_eq_impl_object_undefined(roots.undefined_value(), array.get(0));
        rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == array->get(0)");
        let _cmp = cmp_eq_impl_object_undefined(roots.undefined_value(), array.get((64 * KB) as u32 - 1));
        rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == array->get(kInitialElements - 1)");
        let _cmp = cmp_eq_impl_object_undefined(roots.undefined_value(), array.get(initial_elements));
        rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == array->get(kInitialElements)");
        let _cmp = cmp_eq_impl_object_undefined(roots.undefined_value(), array.get(2 * (64 * KB) as u32 - 1));
        rt::check!(_cmp, v8_fatal, c"roots.undefined_value() == array->get(kResizedElements - 1)");
        TestWithIsolate::invoke_major_gc(self, Ptr::null());
    }
}

pub static HEAP_ALLOCATOR_TEST_TRY_RESIZE_LARGE_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_heap_allocator_test_try_resize_large_object_test_test_info() {
    *HEAP_ALLOCATOR_TEST_TRY_RESIZE_LARGE_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TryResizeLargeObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/heap-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 63)).0), get_type_id_test_with_isolate_with_internal_isolate_mixin(), SuiteApiResolver::<InternalTestWithIsolate>::get_set_up_case_or_suite(c"../../test/unittests/heap/heap-allocator-unittest.cc".p(), 63), SuiteApiResolver::<InternalTestWithIsolate>::get_tear_down_case_or_suite(c"../../test/unittests/heap/heap-allocator-unittest.cc".p(), 63), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapAllocatorTestTryResizeLargeObjectTest>(TestFactoryImpl::<HeapAllocatorTestTryResizeLargeObjectTest>::new_heap_allocator_test_try_resize_large_object_test())).0).release().cast())
    };
}

impl HeapAllocatorTestTryResizeLargeObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InternalTestWithIsolate::construct_test_with_isolate_with_isolate_scope_mixin(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_ALLOCATOR_TEST_TRY_RESIZE_LARGE_OBJECT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InternalTestWithIsolate::destroy(self); }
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
    type_info: ptr::null(),
    slots: HeapAllocatorTestTryResizeLargeObjectTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
