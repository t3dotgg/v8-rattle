// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/write-barrier-unittest.cc

use std::ptr;
use crate::include::v8_array_buffer::{ArrayBuffer, BackingStoreInitializationMode};
use crate::include::v8_persistent_handle::Global;
use crate::lib::memory::{
    UniquePtrHeapWriteBarrierTestWriteBarrierMarkingExtensionTest,
    UniquePtrHeapWriteBarrierTestWriteBarrierMarkingTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_array_buffer::{ArrayBufferExtension, JSArrayBuffer};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_heap_internals_and_context;
use crate::test_::unittests::heap::heap_utils::{ManualGCScope, TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{
    CountersMode, TestWithHeapInternalsAndContext, TestWithPlatform, WithInternalIsolateMixinWithCppHeap,
    WithIsolateMixin, WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTestWriteBarrierMarkingTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(HeapWriteBarrierTestWriteBarrierMarkingTest, base: TestWithHeapInternalsAndContext);

impl HeapWriteBarrierTestWriteBarrierMarkingTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let objects = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                3,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        let _global_objects = rt::scoped(Global::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Utils::to_local_object(DirectHandle::from_direct_handle_fixed_array(objects)),
        ));
        {
            // Make sure that these objects are not immediately reachable from
            // the roots to prevent them being marked grey at the start of marking.
            let _inner = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            let host = <DirectHandle<FixedArray>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                    1,
                    AllocationType::Young,
                    AllocationHint::new(),
                ),
            );
            let value1 = <DirectHandle<HeapNumber>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_heap_number_young(1.1),
            );
            let value2 = <DirectHandle<HeapNumber>>::from_handle(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_heap_number_young(1.2),
            );
            objects.set_value(0, TaggedObject::from_tagged_impl(host.deref().base.base), DEFAULT_MODE);
            objects.set_value(1, TaggedObject::from_tagged_impl(value1.deref().base.base), DEFAULT_MODE);
            objects.set_value(2, TaggedObject::from_tagged_impl(value2.deref().base.base), DEFAULT_MODE);
        }
        TestWithHeapInternals::simulate_incremental_marking(self, false);
        let host = cast::<FixedArray, Object, _, Tagged<FixedArray>>(objects.get(0));
        let value1 = cast::<HeapObject, Object, _, TaggedHeapObject>(objects.get(1));
        let value2 = cast::<HeapObject, Object, _, TaggedHeapObject>(objects.get(2));
        expect_true!(
            TestWithHeapInternals::heap(self).marking_state().is_unmarked(host.base),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsUnmarked(host)",
            99
        );
        expect_true!(
            TestWithHeapInternals::heap(self).marking_state().is_unmarked(value1),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsUnmarked(value1)",
            100
        );
        // Trigger the barrier for the unmarked host and expect the bail out.
        WriteBarrier::marking_for_testing(
            host.base,
            host.raw_field_of_element_at(0),
            TaggedObject::from_tagged_impl(value1.base),
        );
        expect_true!(
            TestWithHeapInternals::heap(self).marking_state().is_marked(value1),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsMarked(value1)",
            103
        );
        expect_true!(
            TestWithHeapInternals::heap(self).marking_state().is_unmarked(value2),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsUnmarked(value2)",
            105
        );
        WriteBarrier::marking_for_testing(
            host.base,
            host.raw_field_of_element_at(0),
            TaggedObject::from_tagged_impl(value2.base),
        );
        expect_true!(
            TestWithHeapInternals::heap(self).marking_state().is_marked(value2),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsMarked(value2)",
            107
        );
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        expect_true!(
            TestWithHeapInternals::heap(self).marking_state().is_marked(host.base),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsMarked(host)",
            109
        );
        expect_true!(
            TestWithHeapInternals::heap(self).marking_state().is_marked(value1),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsMarked(value1)",
            110
        );
        expect_true_2!(
            TestWithHeapInternals::heap(self).marking_state().is_marked(value2),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsMarked(value2)",
            111
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapWriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrier_Marking".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 79)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/write-barrier-unittest.cc".p(), 79), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/write-barrier-unittest.cc".p(), 79), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapWriteBarrierTestWriteBarrierMarkingTest>(TestFactoryImpl::<HeapWriteBarrierTestWriteBarrierMarkingTest>::new_heap_write_barrier_test_write_barrier_marking_test())).0).release().cast())
    };
}

impl HeapWriteBarrierTestWriteBarrierMarkingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTestWriteBarrierMarkingTestVtable {
    pub destroy: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingTest),
    pub delete: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingTest),
    pub set_up: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingTest),
    pub tear_down: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingTest),
    pub test_body: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingTest),
    pub setup: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapWriteBarrierTestWriteBarrierMarkingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapWriteBarrierTestWriteBarrierMarkingTestVtable {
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
pub struct HeapWriteBarrierTestWriteBarrierMarkingExtensionTest {
    pub base: TestWithHeapInternalsAndContext,
}

rt::derives!(HeapWriteBarrierTestWriteBarrierMarkingExtensionTest, base: TestWithHeapInternalsAndContext);

impl HeapWriteBarrierTestWriteBarrierMarkingExtensionTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self))
        );
        let objects = <DirectHandle<FixedArray>>::from_handle(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(self).new_fixed_array(
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ),
        );
        let extension: Ptr<ArrayBufferExtension>;
        {
            let _inner = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(self)));
            let ab = ArrayBuffer::make_usize(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                100,
                BackingStoreInitializationMode::ZeroInitialized,
            );
            let host = Utils::open_direct_handle_array_buffer(ab.deref());
            extension = host.extension();
            objects.set_value(0, TaggedObject::from_tagged_impl(host.deref().base.base), DEFAULT_MODE);
        }
        TestWithHeapInternals::simulate_incremental_marking(self, false);
        let host = cast::<JSArrayBuffer, Object, _, Tagged<JSArrayBuffer>>(objects.get(0));
        expect_true!(
            TestWithHeapInternals::heap(self).marking_state().is_unmarked(host.base),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsUnmarked(host)",
            128
        );
        expect_false!(
            extension.is_marked(),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"extension->IsMarked()",
            129
        );
        WriteBarrier::for_array_buffer_extension(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(self), host, extension);
        // Concurrent marking barrier should mark the value now.
        expect_true!(
            extension.is_marked(),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"extension->IsMarked()",
            132
        );
        // Keep object alive using the global handle.
        let _global_host = rt::scoped(Global::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Utils::to_local_js_array_buffer(direct_handle_tagged(
                host,
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(self),
            )),
        ));
        TestWithHeapInternals::simulate_incremental_marking(self, true);
        expect_true!(
            TestWithHeapInternals::heap(self).marking_state().is_marked(host.base),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"heap()->marking_state()->IsMarked(host)",
            137
        );
        expect_true_2!(
            extension.is_marked(),
            c"../../test/unittests/heap/write-barrier-unittest.cc",
            c"extension->IsMarked()",
            138
        );
    }
}

pub static HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_EXTENSION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_heap_write_barrier_test_write_barrier_marking_extension_test_test_info() {
    *HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_EXTENSION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"HeapWriteBarrierTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrier_MarkingExtension".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/write-barrier-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 114)).0), get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/write-barrier-unittest.cc".p(), 114), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/write-barrier-unittest.cc".p(), 114), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrHeapWriteBarrierTestWriteBarrierMarkingExtensionTest>(TestFactoryImpl::<HeapWriteBarrierTestWriteBarrierMarkingExtensionTest>::new_heap_write_barrier_test_write_barrier_marking_extension_test())).0).release().cast())
    };
}

impl HeapWriteBarrierTestWriteBarrierMarkingExtensionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_EXTENSION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTestWriteBarrierMarkingExtensionTestVtable {
    pub destroy: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingExtensionTest),
    pub delete: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingExtensionTest),
    pub set_up: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingExtensionTest),
    pub tear_down: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingExtensionTest),
    pub test_body: unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingExtensionTest),
    pub setup:
        unsafe fn(*mut HeapWriteBarrierTestWriteBarrierMarkingExtensionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_EXTENSION_TEST_VTABLE: rt::Const<(
    rt::VTable<HeapWriteBarrierTestWriteBarrierMarkingExtensionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: HeapWriteBarrierTestWriteBarrierMarkingExtensionTestVtable {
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
