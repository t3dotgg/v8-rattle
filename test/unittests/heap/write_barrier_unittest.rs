// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/write-barrier-unittest.cc

use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, BackingStoreInitializationMode};
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_value::Value;
use crate::lib::memory::{
    UniquePtrHeapWriteBarrierTestWriteBarrierMarkingExtensionTest,
    UniquePtrHeapWriteBarrierTestWriteBarrierMarkingTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::common::ptr_compr::MainCage;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, HandleScope, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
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
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTestWriteBarrierMarkingTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl HeapWriteBarrierTestWriteBarrierMarkingTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let objects = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            3,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let _global_objects = rt::scoped(Global::<Value>::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Utils::to_local_object(DirectHandle::<Object>::from_direct_handle_fixed_array(objects)),
        ));
        {
            // Make sure that these objects are not immediately reachable from
            // the roots to prevent them being marked grey at the start of marking.
            let _inner = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            )));
            let host = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1,
                AllocationType::Young,
                AllocationHint::new(),
            ));
            let value1 = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1.1,
            ));
            let value2 = DirectHandle::<HeapNumber>::from_handle(FactoryBase::<Factory>::new_heap_number_young(
                WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                    this as *const WithInternalIsolateMixinWithCppHeap,
                ) as *mut FactoryBase<Factory>,
                1.2,
            ));
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                objects.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                TaggedObject::from_tagged_impl(host.deref().base.base),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                objects.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                1,
                TaggedObject::from_tagged_impl(value1.deref().base.base),
                DEFAULT_MODE,
            );
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                objects.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                2,
                TaggedObject::from_tagged_impl(value2.deref().base.base),
                DEFAULT_MODE,
            );
        }
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, false);
        let host =
            cast::<TaggedObject, Tagged<FixedArray>, FixedArray, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                objects.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ));
        let value1 =
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                objects.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                1,
            ));
        let value2 =
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
                objects.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                2,
            ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_unmarked(host.base)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        99,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsUnmarked(host)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_unmarked(value1)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        100,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsUnmarked(value1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Trigger the barrier for the unmarked host and expect the bail out.
        WriteBarrier::marking_for_testing(
            host.base,
            <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                host.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            TaggedObject::from_tagged_impl(value1.base),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_marked(value1)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        103,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(value1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_unmarked(value2)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        105,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsUnmarked(value2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        WriteBarrier::marking_for_testing(
            host.base,
            <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
                host.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                0,
            ),
            TaggedObject::from_tagged_impl(value2.base),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_marked(value2)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        107,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(value2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_marked(host.base)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        109,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(host)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_marked(value1)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        110,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(value1)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_marked(value2)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        111,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(value2)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"HeapWriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrier_Marking".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 79)).0, get_type_id_test_with_heap_internals_and_context(), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(), 79), SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(), 79), UniquePtrHeapWriteBarrierTestWriteBarrierMarkingTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<HeapWriteBarrierTestWriteBarrierMarkingTest>, UniquePtrHeapWriteBarrierTestWriteBarrierMarkingTest>(TestFactoryImpl::<HeapWriteBarrierTestWriteBarrierMarkingTest>::new_heap_write_barrier_test_write_barrier_marking_test())).0) as *mut TestFactoryBase)
    };
}

impl HeapWriteBarrierTestWriteBarrierMarkingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) = rt::table!(HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: HeapWriteBarrierTestWriteBarrierMarkingTestVtable {
        destroy: HeapWriteBarrierTestWriteBarrierMarkingTest::destroy,
        delete: |p0| unsafe {
            HeapWriteBarrierTestWriteBarrierMarkingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapWriteBarrierTestWriteBarrierMarkingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapWriteBarrierTestWriteBarrierMarkingExtensionTest {
    pub base: TestWithHeapInternalsAndContext,
}

impl HeapWriteBarrierTestWriteBarrierMarkingExtensionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        rt::object!(
            manual_gc_scope = ManualGCScope::construct(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >
            ))
        );
        let objects = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            WithInternalIsolateMixinWithCppHeap::factory_test_with_platform(
                this as *const WithInternalIsolateMixinWithCppHeap,
            ) as *mut FactoryBase<Factory>,
            1,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        let extension: *mut ArrayBufferExtension;
        {
            let _inner = rt::scoped(HandleScope::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            )));
            let ab = ArrayBuffer::make_usize(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                100,
                BackingStoreInitializationMode::ZeroInitialized,
            );
            let host = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab));
            extension = JSArrayBuffer::extension(host.arrow().arrow().arrow());
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                objects.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                0,
                TaggedObject::from_tagged_impl(host.deref().base.base),
                DEFAULT_MODE,
            );
        }
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, false);
        let host = cast::<TaggedObject, Tagged<JSArrayBuffer>, JSArrayBuffer, Object>(<TaggedArrayBase<
            FixedArray,
            Object,
        >>::get(
            objects.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
            0,
        ));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_unmarked(host.base)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        128,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsUnmarked(host)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ArrayBufferExtension::is_marked(extension)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        129,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"extension->IsMarked()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        WriteBarrier::for_array_buffer_extension(WithIsolateScopeMixin::<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>::i_isolate(this as *const WithIsolateScopeMixin<WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>>), host, extension);
        // Concurrent marking barrier should mark the value now.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ArrayBufferExtension::is_marked(extension)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        132,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"extension->IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Keep object alive using the global handle.
        let _global_host = rt::scoped(Global::<ArrayBufferBase>::with_isolate(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            Utils::to_local_js_array_buffer(direct_handle_tagged::<Tagged<JSArrayBuffer>, JSArrayBuffer>(
                host,
                WithIsolateScopeMixin::<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >::i_isolate(
                    this as *const WithIsolateScopeMixin<
                        WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                    >,
                ),
            )),
        ));
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Heap::marking_state(TestWithHeapInternals::heap(this as *const TestWithHeapInternals)))
                            .base
                            .is_marked(host.base)
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        137,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"heap()->marking_state()->IsMarked(host)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ArrayBufferExtension::is_marked(extension)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/write-barrier-unittest.cc"),
                        138,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"extension->IsMarked()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_EXTENSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_heap_write_barrier_test_write_barrier_marking_extension_test_test_info() {
    *HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_EXTENSION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"HeapWriteBarrierTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"WriteBarrier_MarkingExtension".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                114,
            ))
            .0,
            get_type_id_test_with_heap_internals_and_context(),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<TestWithHeapInternalsAndContext>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/write-barrier-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrHeapWriteBarrierTestWriteBarrierMarkingExtensionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<HeapWriteBarrierTestWriteBarrierMarkingExtensionTest>,
                    UniquePtrHeapWriteBarrierTestWriteBarrierMarkingExtensionTest,
                >(TestFactoryImpl::<
                    HeapWriteBarrierTestWriteBarrierMarkingExtensionTest,
                >::new_heap_write_barrier_test_write_barrier_marking_extension_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl HeapWriteBarrierTestWriteBarrierMarkingExtensionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternalsAndContext::construct_test_with_heap_internals(
            this as *mut TestWithHeapInternalsAndContext,
        );
        *(this as *mut *const rt::Table) =
            rt::table!(HEAP_WRITE_BARRIER_TEST_WRITE_BARRIER_MARKING_EXTENSION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithHeapInternalsAndContext::destroy_test_with_heap_internals(this as *mut TestWithHeapInternalsAndContext);
    }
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
    type_info: std::ptr::null(),
    slots: HeapWriteBarrierTestWriteBarrierMarkingExtensionTestVtable {
        destroy: HeapWriteBarrierTestWriteBarrierMarkingExtensionTest::destroy,
        delete: |p0| unsafe {
            HeapWriteBarrierTestWriteBarrierMarkingExtensionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: HeapWriteBarrierTestWriteBarrierMarkingExtensionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
