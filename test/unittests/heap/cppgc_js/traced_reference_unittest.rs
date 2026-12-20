// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/traced-reference-unittest.cc

use crate::include::cppgc::allocation::{ConstructWithIsolate, make_garbage_collected_5};
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_cppgc::{JSVisitor, TraceTraitTracedReference};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBool, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl};
use crate::lib::memory::{
    UniquePtrObjectTracedReference, UniquePtrTracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest,
    UniquePtrTracedReferenceTestConstructFromLocalTest, UniquePtrTracedReferenceTestCopyHeterogenousTest,
    UniquePtrTracedReferenceTestCopyTest, UniquePtrTracedReferenceTestEqualityHeterogenousTest,
    UniquePtrTracedReferenceTestEqualityTest, UniquePtrTracedReferenceTestMoveHeterogenousTest,
    UniquePtrTracedReferenceTestMoveTest, UniquePtrTracedReferenceTestNoWriteBarrierOnConstructionTest,
    UniquePtrTracedReferenceTestResetFromLocalTest, UniquePtrTracedReferenceTestResetTest,
    UniquePtrTracedReferenceTestTracedReferenceTraceTest, UniquePtrTracedReferenceTestWriteBarrierForOnHeapMoveTest,
    UniquePtrTracedReferenceTestWriteBarrierForOnHeapResetTest,
    UniquePtrTracedReferenceTestWriteBarrierForOnStackCopyTest,
    UniquePtrTracedReferenceTestWriteBarrierForOnStackMoveTest,
    UniquePtrTracedReferenceTestWriteBarrierForOnStackResetTest,
    UniquePtrTracedReferenceTestWriteBarrierOnHeapCopyTest, UniquePtrTracedReferenceUnifiedHeapTestRegress40059554Test,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::VectorObjectTracedReference;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::visitor::VisitorFactory;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::marking_state::MarkingState;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject};
use crate::test_::unittests::copies::lib::memory::make_unique_0_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_heap_internals, get_type_id_unified_heap_test,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::UnifiedHeapTest;
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{CountersMode, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_traced_reference,
    expect_true_2,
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
pub struct TracedReferenceTestResetFromLocalTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestResetFromLocalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let mut ref_ = TracedReference::<Object>::new();
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ref_.base.base.base.is_empty()),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            37,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_object(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            38,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            TracedReference::<Object>::reset(
                &raw mut ref_,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const local,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ref_.base.base.base.is_empty()),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            40,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            41,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ResetFromLocal".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 29)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 29), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 29), UniquePtrTracedReferenceTestResetFromLocalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestResetFromLocalTest>, UniquePtrTracedReferenceTestResetFromLocalTest>(TestFactoryImpl::<TracedReferenceTestResetFromLocalTest>::new_traced_reference_test_reset_from_local_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestResetFromLocalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_RESET_FROM_LOCAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestResetFromLocalTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestResetFromLocalTest),
    pub delete: unsafe fn(*mut TracedReferenceTestResetFromLocalTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestResetFromLocalTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestResetFromLocalTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestResetFromLocalTest),
    pub setup: unsafe fn(*mut TracedReferenceTestResetFromLocalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_RESET_FROM_LOCAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestResetFromLocalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestResetFromLocalTestVtable {
        destroy: TracedReferenceTestResetFromLocalTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestResetFromLocalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestResetFromLocalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestConstructFromLocalTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestConstructFromLocalTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref_ = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*ref_).base.base.base.is_empty()),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            53,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            54,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_TEST_CONSTRUCT_FROM_LOCAL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_construct_from_local_test_test_info() {
    *TRACED_REFERENCE_TEST_CONSTRUCT_FROM_LOCAL_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ConstructFromLocal".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 45)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 45), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 45), UniquePtrTracedReferenceTestConstructFromLocalTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestConstructFromLocalTest>, UniquePtrTracedReferenceTestConstructFromLocalTest>(TestFactoryImpl::<TracedReferenceTestConstructFromLocalTest>::new_traced_reference_test_construct_from_local_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestConstructFromLocalTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_CONSTRUCT_FROM_LOCAL_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestConstructFromLocalTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestConstructFromLocalTest),
    pub delete: unsafe fn(*mut TracedReferenceTestConstructFromLocalTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestConstructFromLocalTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestConstructFromLocalTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestConstructFromLocalTest),
    pub setup: unsafe fn(*mut TracedReferenceTestConstructFromLocalTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_CONSTRUCT_FROM_LOCAL_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestConstructFromLocalTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestConstructFromLocalTestVtable {
        destroy: TracedReferenceTestConstructFromLocalTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestConstructFromLocalTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestConstructFromLocalTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestResetTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestResetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref_ = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*ref_).base.base.base.is_empty()),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            66,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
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
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            67,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            TracedReferenceBase::reset(&raw mut (*ref_).base.base);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*ref_).base.base.base.is_empty()),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            69,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_object(&raw mut gtest_ar, c"ref".as_ptr(), c"local".as_ptr(), ref_, &raw const local);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            70,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_TEST_RESET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_reset_test_test_info() {
    *TRACED_REFERENCE_TEST_RESET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Reset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                58,
            ))
            .0,
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                58,
            ),
            UniquePtrTracedReferenceTestResetTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedReferenceTestResetTest>,
                    UniquePtrTracedReferenceTestResetTest,
                >(
                    TestFactoryImpl::<TracedReferenceTestResetTest>::new_traced_reference_test_reset_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTestResetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_RESET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestResetTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestResetTest),
    pub delete: unsafe fn(*mut TracedReferenceTestResetTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestResetTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestResetTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestResetTest),
    pub setup: unsafe fn(*mut TracedReferenceTestResetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_RESET_TEST_VTABLE: rt::Const<(rt::VTable<TracedReferenceTestResetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedReferenceTestResetTestVtable {
            destroy: TracedReferenceTestResetTest::destroy,
            delete: |p0| unsafe {
                TracedReferenceTestResetTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TracedReferenceTestResetTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestCopyTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref_ = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            rt::local!(ref_copy1 = TracedReference::<Object>::construct_copy(ref_));
            rt::local!(ref_copy2 = TracedReference::<Object>::construct_copy(ref_));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            84,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref_copy1".as_ptr(),
                    c"local".as_ptr(),
                    ref_copy1,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            85,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref_copy2".as_ptr(),
                    c"local".as_ptr(),
                    ref_copy2,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            86,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_TEST_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_copy_test_test_info() {
    *TRACED_REFERENCE_TEST_COPY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Copy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                74,
            ))
            .0,
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                74,
            ),
            UniquePtrTracedReferenceTestCopyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedReferenceTestCopyTest>,
                    UniquePtrTracedReferenceTestCopyTest,
                >(
                    TestFactoryImpl::<TracedReferenceTestCopyTest>::new_traced_reference_test_copy_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTestCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_COPY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestCopyTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestCopyTest),
    pub delete: unsafe fn(*mut TracedReferenceTestCopyTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestCopyTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestCopyTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestCopyTest),
    pub setup: unsafe fn(*mut TracedReferenceTestCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_COPY_TEST_VTABLE: rt::Const<(rt::VTable<TracedReferenceTestCopyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedReferenceTestCopyTestVtable {
            destroy: TracedReferenceTestCopyTest::destroy,
            delete: |p0| unsafe {
                TracedReferenceTestCopyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TracedReferenceTestCopyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestCopyHeterogenousTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestCopyHeterogenousTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref_ = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            rt::local!(ref_copy1 = TracedReference::<Value>::construct_from_copy(ref_));
            rt::local!(ref_copy2 = TracedReference::<Value>::construct_from_copy(ref_));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            100,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Value>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref_copy1".as_ptr(),
                    c"local".as_ptr(),
                    ref_copy1,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            101,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Value>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref_copy2".as_ptr(),
                    c"local".as_ptr(),
                    ref_copy2,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            102,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_TEST_COPY_HETEROGENOUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_copy_heterogenous_test_test_info() {
    *TRACED_REFERENCE_TEST_COPY_HETEROGENOUS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CopyHeterogenous".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 90)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 90), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 90), UniquePtrTracedReferenceTestCopyHeterogenousTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestCopyHeterogenousTest>, UniquePtrTracedReferenceTestCopyHeterogenousTest>(TestFactoryImpl::<TracedReferenceTestCopyHeterogenousTest>::new_traced_reference_test_copy_heterogenous_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestCopyHeterogenousTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_COPY_HETEROGENOUS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestCopyHeterogenousTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestCopyHeterogenousTest),
    pub delete: unsafe fn(*mut TracedReferenceTestCopyHeterogenousTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestCopyHeterogenousTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestCopyHeterogenousTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestCopyHeterogenousTest),
    pub setup: unsafe fn(*mut TracedReferenceTestCopyHeterogenousTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_COPY_HETEROGENOUS_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestCopyHeterogenousTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestCopyHeterogenousTestVtable {
        destroy: TracedReferenceTestCopyHeterogenousTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestCopyHeterogenousTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestCopyHeterogenousTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestMoveTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref_ = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            rt::local!(ref_moved1 = TracedReference::<Object>::construct_move(ref_));
            rt::local!(ref_moved2 = TracedReference::<Object>::construct_move(ref_moved1));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*ref_).base.base.base.is_empty()),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            116,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool((*ref_moved1).base.base.base.is_empty()),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            117,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref_moved1.IsEmpty()".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref_moved2".as_ptr(),
                    c"local".as_ptr(),
                    ref_moved2,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            118,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_TEST_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_move_test_test_info() {
    *TRACED_REFERENCE_TEST_MOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Move".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                106,
            ))
            .0,
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                106,
            ),
            UniquePtrTracedReferenceTestMoveTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedReferenceTestMoveTest>,
                    UniquePtrTracedReferenceTestMoveTest,
                >(
                    TestFactoryImpl::<TracedReferenceTestMoveTest>::new_traced_reference_test_move_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTestMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_MOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestMoveTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestMoveTest),
    pub delete: unsafe fn(*mut TracedReferenceTestMoveTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestMoveTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestMoveTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestMoveTest),
    pub setup: unsafe fn(*mut TracedReferenceTestMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_MOVE_TEST_VTABLE: rt::Const<(rt::VTable<TracedReferenceTestMoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedReferenceTestMoveTestVtable {
            destroy: TracedReferenceTestMoveTest::destroy,
            delete: |p0| unsafe {
                TracedReferenceTestMoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TracedReferenceTestMoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestMoveHeterogenousTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestMoveHeterogenousTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref1 = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            rt::local!(ref_moved1 = TracedReference::<Value>::construct(ref1));
            rt::local!(
                ref2 = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            rt::local!(ref_moved2 = TracedReference::<Object>::construct_move(ref2));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*ref1).base.base.base.is_empty()),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            133,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref1.IsEmpty()".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Value>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref_moved1".as_ptr(),
                    c"local".as_ptr(),
                    ref_moved1,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            134,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            expect_true_2!(
                (*ref2).base.base.base.is_empty(),
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
                c"ref2.IsEmpty()"
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                    &raw mut gtest_ar,
                    c"ref_moved2".as_ptr(),
                    c"local".as_ptr(),
                    ref_moved2,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            136,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_TEST_MOVE_HETEROGENOUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_move_heterogenous_test_test_info() {
    *TRACED_REFERENCE_TEST_MOVE_HETEROGENOUS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MoveHeterogenous".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 122)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 122), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 122), UniquePtrTracedReferenceTestMoveHeterogenousTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestMoveHeterogenousTest>, UniquePtrTracedReferenceTestMoveHeterogenousTest>(TestFactoryImpl::<TracedReferenceTestMoveHeterogenousTest>::new_traced_reference_test_move_heterogenous_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestMoveHeterogenousTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_MOVE_HETEROGENOUS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestMoveHeterogenousTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestMoveHeterogenousTest),
    pub delete: unsafe fn(*mut TracedReferenceTestMoveHeterogenousTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestMoveHeterogenousTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestMoveHeterogenousTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestMoveHeterogenousTest),
    pub setup: unsafe fn(*mut TracedReferenceTestMoveHeterogenousTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_MOVE_HETEROGENOUS_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestMoveHeterogenousTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestMoveHeterogenousTestVtable {
        destroy: TracedReferenceTestMoveHeterogenousTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestMoveHeterogenousTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestMoveHeterogenousTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestEqualityTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestEqualityTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local1 = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref1 = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local1
                )
            );
            rt::local!(
                ref2 = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local1
                )
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, TracedReference<Object>>(
                    &raw mut gtest_ar,
                    c"ref1".as_ptr(),
                    c"ref2".as_ptr(),
                    ref1,
                    ref2,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            149,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, TracedReference<Object>>(
                    &raw mut gtest_ar,
                    c"ref2".as_ptr(),
                    c"ref1".as_ptr(),
                    ref2,
                    ref1,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            150,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let local2 = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref3 = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local2
                )
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_traced_reference::<Object, Object>(
                    &raw mut gtest_ar,
                    c"ref2".as_ptr(),
                    c"ref3".as_ptr(),
                    ref2,
                    ref3,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            154,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_traced_reference::<Object, Object>(
                    &raw mut gtest_ar,
                    c"ref3".as_ptr(),
                    c"ref2".as_ptr(),
                    ref3,
                    ref2,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_TEST_EQUALITY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_equality_test_test_info() {
    *TRACED_REFERENCE_TEST_EQUALITY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Equality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                140,
            ))
            .0,
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                140,
            ),
            UniquePtrTracedReferenceTestEqualityTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedReferenceTestEqualityTest>,
                    UniquePtrTracedReferenceTestEqualityTest,
                >(
                    TestFactoryImpl::<TracedReferenceTestEqualityTest>::new_traced_reference_test_equality_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTestEqualityTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_EQUALITY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestEqualityTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestEqualityTest),
    pub delete: unsafe fn(*mut TracedReferenceTestEqualityTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestEqualityTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestEqualityTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestEqualityTest),
    pub setup: unsafe fn(*mut TracedReferenceTestEqualityTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_EQUALITY_TEST_VTABLE: rt::Const<(rt::VTable<TracedReferenceTestEqualityTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedReferenceTestEqualityTestVtable {
            destroy: TracedReferenceTestEqualityTest::destroy,
            delete: |p0| unsafe {
                TracedReferenceTestEqualityTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TracedReferenceTestEqualityTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestEqualityHeterogenousTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestEqualityHeterogenousTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local1 = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref1 = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local1
                )
            );
            rt::local!(
                ref2 = TracedReference::<Value>::construct_with_isolate_object(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local1
                )
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Object>, TracedReference<Value>>(
                    &raw mut gtest_ar,
                    c"ref1".as_ptr(),
                    c"ref2".as_ptr(),
                    ref1,
                    ref2,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            168,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<TracedReference<Value>, TracedReference<Object>>(
                    &raw mut gtest_ar,
                    c"ref2".as_ptr(),
                    c"ref1".as_ptr(),
                    ref2,
                    ref1,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            169,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let local2 = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                ref3 = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local2
                )
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_traced_reference::<Value, Object>(
                    &raw mut gtest_ar,
                    c"ref2".as_ptr(),
                    c"ref3".as_ptr(),
                    ref2,
                    ref3,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            173,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ne_traced_reference::<Object, Value>(
                    &raw mut gtest_ar,
                    c"ref3".as_ptr(),
                    c"ref2".as_ptr(),
                    ref3,
                    ref2,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            174,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_TEST_EQUALITY_HETEROGENOUS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_equality_heterogenous_test_test_info() {
    *TRACED_REFERENCE_TEST_EQUALITY_HETEROGENOUS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EqualityHeterogenous".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 159)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 159), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 159), UniquePtrTracedReferenceTestEqualityHeterogenousTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestEqualityHeterogenousTest>, UniquePtrTracedReferenceTestEqualityHeterogenousTest>(TestFactoryImpl::<TracedReferenceTestEqualityHeterogenousTest>::new_traced_reference_test_equality_heterogenous_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestEqualityHeterogenousTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_EQUALITY_HETEROGENOUS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestEqualityHeterogenousTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestEqualityHeterogenousTest),
    pub delete: unsafe fn(*mut TracedReferenceTestEqualityHeterogenousTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestEqualityHeterogenousTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestEqualityHeterogenousTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestEqualityHeterogenousTest),
    pub setup: unsafe fn(*mut TracedReferenceTestEqualityHeterogenousTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_EQUALITY_HETEROGENOUS_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestEqualityHeterogenousTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestEqualityHeterogenousTestVtable {
        destroy: TracedReferenceTestEqualityHeterogenousTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestEqualityHeterogenousTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestEqualityHeterogenousTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Must be used on stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitorForTesting {
    pub base: JSVisitor,
    pub expected_object: Local<Object>,
    pub visit_count: usize,
}

impl JSVisitorForTesting {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSVisitor::destroy(this as *mut JSVisitor); }

    #[inline]
    pub unsafe fn new(expected_object: Local<Object>) -> Self {
        let mut this = Self { base: JSVisitor::new(VisitorFactory::create_key()), expected_object, visit_count: 0 };
        this.base.base.vptr = rt::table!(JS_VISITOR_FOR_TESTING_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, ref_: *const TracedReferenceBase) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TracedReferenceBase, Local<Object>>(
                &raw mut gtest_ar,
                c"ref".as_ptr(),
                c"expected_object_".as_ptr(),
                ref_,
                &raw const (*this).expected_object,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        (*this).visit_count = (*this).visit_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit_count(this: *const Self) -> usize { (*this).visit_count }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitorForTestingVtable {
    pub destroy: unsafe fn(*mut JSVisitorForTesting),
    pub delete: unsafe fn(*mut JSVisitorForTesting),
    pub register_weak_callback: unsafe fn(
        *mut JSVisitorForTesting,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const JSVisitorForTesting) -> bool,
    pub visit: unsafe fn(*mut JSVisitorForTesting, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut JSVisitorForTesting, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut JSVisitorForTesting, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe fn(*mut JSVisitorForTesting, *const TracedReferenceBase),
}

pub static JS_VISITOR_FOR_TESTING_VTABLE: rt::Const<(rt::VTable<JSVisitorForTestingVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSVisitorForTestingVtable {
            destroy: JSVisitorForTesting::destroy,
            delete: |p0| unsafe {
                JSVisitorForTesting::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: |p0, p1, p2| unsafe { Visitor::register_weak_callback(p0 as *mut Visitor, p1, p2) },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
            visit: |p0, p1, p2| unsafe { Visitor::visit(p0 as *mut Visitor, p1, p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe { Visitor::visit_weak(p0 as *mut Visitor, p1, p2, p3, p4) },
            visit_ephemeron: |p0, p1, p2, p3| unsafe { Visitor::visit_ephemeron(p0 as *mut Visitor, p1, p2, p3) },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Visitor::visit_weak_container(p0 as *mut Visitor, p1, p2, p3, p4, p5)
            },
            handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0 as *mut Visitor, p1) },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
            },
            visit_2: JSVisitorForTesting::visit,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestTracedReferenceTraceTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestTracedReferenceTraceTest {
    pub unsafe fn test_body(this: *mut Self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::local!(
                js_member = TracedReference::<Object>::construct_with_isolate(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            let mut visitor = JSVisitorForTesting::new(local);
            // Cast to cppgc::Visitor to ensure that we dispatch through the base
            // visitor and use traits.
            Visitor::trace_object::<TracedReference<Object>, TraceTraitTracedReference<TracedReference<Object>>>(
                &raw mut visitor.base.base,
                js_member,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"visitor.visit_count()".as_ptr(),
                    &1,
                    &JSVisitorForTesting::visit_count(&raw const visitor),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            213,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_TEST_TRACED_REFERENCE_TRACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_traced_reference_trace_test_test_info() {
    *TRACED_REFERENCE_TEST_TRACED_REFERENCE_TRACE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"TracedReferenceTrace".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 201)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 201), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 201), UniquePtrTracedReferenceTestTracedReferenceTraceTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestTracedReferenceTraceTest>, UniquePtrTracedReferenceTestTracedReferenceTraceTest>(TestFactoryImpl::<TracedReferenceTestTracedReferenceTraceTest>::new_traced_reference_test_traced_reference_trace_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestTracedReferenceTraceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_TRACED_REFERENCE_TRACE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestTracedReferenceTraceTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestTracedReferenceTraceTest),
    pub delete: unsafe fn(*mut TracedReferenceTestTracedReferenceTraceTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestTracedReferenceTraceTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestTracedReferenceTraceTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestTracedReferenceTraceTest),
    pub setup: unsafe fn(*mut TracedReferenceTestTracedReferenceTraceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_TRACED_REFERENCE_TRACE_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestTracedReferenceTraceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestTracedReferenceTraceTestVtable {
        destroy: TracedReferenceTestTracedReferenceTraceTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestTracedReferenceTraceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestTracedReferenceTraceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestNoWriteBarrierOnConstructionTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestNoWriteBarrierOnConstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<48>(
                    t.live(),
                    rt::literal(b"Write barrier tests require incremental marking\0"),
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    219,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            let state = MarkingState::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            231,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            rt::scoped!(
                UniquePtrObjectTracedReference,
                ref_ = make_unique_0_object(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            236,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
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
}

pub static TRACED_REFERENCE_TEST_NO_WRITE_BARRIER_ON_CONSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_no_write_barrier_on_construction_test_test_info() {
    *TRACED_REFERENCE_TEST_NO_WRITE_BARRIER_ON_CONSTRUCTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NoWriteBarrierOnConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                217,
            ))
            .0,
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                217,
            ),
            UniquePtrTracedReferenceTestNoWriteBarrierOnConstructionTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<TracedReferenceTestNoWriteBarrierOnConstructionTest>,
                    UniquePtrTracedReferenceTestNoWriteBarrierOnConstructionTest,
                >(TestFactoryImpl::<
                    TracedReferenceTestNoWriteBarrierOnConstructionTest,
                >::new_traced_reference_test_no_write_barrier_on_construction_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTestNoWriteBarrierOnConstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            rt::table!(TRACED_REFERENCE_TEST_NO_WRITE_BARRIER_ON_CONSTRUCTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestNoWriteBarrierOnConstructionTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestNoWriteBarrierOnConstructionTest),
    pub delete: unsafe fn(*mut TracedReferenceTestNoWriteBarrierOnConstructionTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestNoWriteBarrierOnConstructionTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestNoWriteBarrierOnConstructionTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestNoWriteBarrierOnConstructionTest),
    pub setup:
        unsafe fn(*mut TracedReferenceTestNoWriteBarrierOnConstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_NO_WRITE_BARRIER_ON_CONSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestNoWriteBarrierOnConstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestNoWriteBarrierOnConstructionTestVtable {
        destroy: TracedReferenceTestNoWriteBarrierOnConstructionTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestNoWriteBarrierOnConstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestNoWriteBarrierOnConstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnHeapResetTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestWriteBarrierForOnHeapResetTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<48>(
                    t.live(),
                    rt::literal(b"Write barrier tests require incremental marking\0"),
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    242,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::scoped!(
                UniquePtrObjectTracedReference,
                ref_ = make_unique::<TracedReference<Object>, UniquePtrObjectTracedReference>(
                    TracedReference::<Object>::new()
                )
            );
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            let state = MarkingState::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            255,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            TracedReference::<Object>::reset(
                ref_.arrow(),
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const local,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            258,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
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
        }
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_RESET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_heap_reset_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_RESET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierForOnHeapReset".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 240)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 240), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 240), UniquePtrTracedReferenceTestWriteBarrierForOnHeapResetTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestWriteBarrierForOnHeapResetTest>, UniquePtrTracedReferenceTestWriteBarrierForOnHeapResetTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnHeapResetTest>::new_traced_reference_test_write_barrier_for_on_heap_reset_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestWriteBarrierForOnHeapResetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_RESET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnHeapResetTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapResetTest),
    pub delete: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapResetTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapResetTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapResetTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapResetTest),
    pub setup: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapResetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_RESET_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestWriteBarrierForOnHeapResetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnHeapResetTestVtable {
        destroy: TracedReferenceTestWriteBarrierForOnHeapResetTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestWriteBarrierForOnHeapResetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestWriteBarrierForOnHeapResetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnStackResetTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestWriteBarrierForOnStackResetTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<48>(
                    t.live(),
                    rt::literal(b"Write barrier tests require incremental marking\0"),
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    264,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            let mut ref_ = TracedReference::<Object>::new();
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            let state = MarkingState::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            277,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            TracedReference::<Object>::reset(
                &raw mut ref_,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const local,
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            280,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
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
        }
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_RESET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_stack_reset_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_RESET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierForOnStackReset".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 262)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 262), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 262), UniquePtrTracedReferenceTestWriteBarrierForOnStackResetTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestWriteBarrierForOnStackResetTest>, UniquePtrTracedReferenceTestWriteBarrierForOnStackResetTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnStackResetTest>::new_traced_reference_test_write_barrier_for_on_stack_reset_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestWriteBarrierForOnStackResetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_RESET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnStackResetTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackResetTest),
    pub delete: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackResetTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackResetTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackResetTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackResetTest),
    pub setup: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackResetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_RESET_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestWriteBarrierForOnStackResetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnStackResetTestVtable {
        destroy: TracedReferenceTestWriteBarrierForOnStackResetTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestWriteBarrierForOnStackResetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestWriteBarrierForOnStackResetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierOnHeapCopyTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestWriteBarrierOnHeapCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<48>(
                    t.live(),
                    rt::literal(b"Write barrier tests require incremental marking\0"),
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    286,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::scoped!(
                UniquePtrObjectTracedReference,
                ref_from = make_unique_0_object(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            rt::scoped!(
                UniquePtrObjectTracedReference,
                ref_to = make_unique::<TracedReference<Object>, UniquePtrObjectTracedReference>(TracedReference::<
                    Object,
                >::new(
                ))
            );
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            let state = MarkingState::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            301,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            TracedReference::<Object>::assign_rhs(ref_to.deref(), ref_from.deref());
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!(*ref_from.arrow()).base.base.base.is_empty()),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            303,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!ref_from->IsEmpty()".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            305,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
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
        }
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_ON_HEAP_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_on_heap_copy_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_ON_HEAP_COPY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierOnHeapCopy".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 284)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 284), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 284), UniquePtrTracedReferenceTestWriteBarrierOnHeapCopyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestWriteBarrierOnHeapCopyTest>, UniquePtrTracedReferenceTestWriteBarrierOnHeapCopyTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierOnHeapCopyTest>::new_traced_reference_test_write_barrier_on_heap_copy_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestWriteBarrierOnHeapCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_ON_HEAP_COPY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierOnHeapCopyTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestWriteBarrierOnHeapCopyTest),
    pub delete: unsafe fn(*mut TracedReferenceTestWriteBarrierOnHeapCopyTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestWriteBarrierOnHeapCopyTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestWriteBarrierOnHeapCopyTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestWriteBarrierOnHeapCopyTest),
    pub setup: unsafe fn(*mut TracedReferenceTestWriteBarrierOnHeapCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_ON_HEAP_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestWriteBarrierOnHeapCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestWriteBarrierOnHeapCopyTestVtable {
        destroy: TracedReferenceTestWriteBarrierOnHeapCopyTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestWriteBarrierOnHeapCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestWriteBarrierOnHeapCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnStackCopyTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestWriteBarrierForOnStackCopyTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<48>(
                    t.live(),
                    rt::literal(b"Write barrier tests require incremental marking\0"),
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    311,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::scoped!(
                UniquePtrObjectTracedReference,
                ref_from = make_unique_0_object(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            let mut ref_to = TracedReference::<Object>::new();
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            let state = MarkingState::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            326,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            TracedReference::<Object>::assign_rhs(&raw mut ref_to, ref_from.deref());
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!(*ref_from.arrow()).base.base.base.is_empty()),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            328,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!ref_from->IsEmpty()".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            330,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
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
        }
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_COPY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_stack_copy_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_COPY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierForOnStackCopy".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 309)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 309), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 309), UniquePtrTracedReferenceTestWriteBarrierForOnStackCopyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestWriteBarrierForOnStackCopyTest>, UniquePtrTracedReferenceTestWriteBarrierForOnStackCopyTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnStackCopyTest>::new_traced_reference_test_write_barrier_for_on_stack_copy_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestWriteBarrierForOnStackCopyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_COPY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnStackCopyTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackCopyTest),
    pub delete: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackCopyTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackCopyTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackCopyTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackCopyTest),
    pub setup: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackCopyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_COPY_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestWriteBarrierForOnStackCopyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnStackCopyTestVtable {
        destroy: TracedReferenceTestWriteBarrierForOnStackCopyTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestWriteBarrierForOnStackCopyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestWriteBarrierForOnStackCopyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnHeapMoveTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestWriteBarrierForOnHeapMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<48>(
                    t.live(),
                    rt::literal(b"Write barrier tests require incremental marking\0"),
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    336,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::scoped!(
                UniquePtrObjectTracedReference,
                ref_from = make_unique_0_object(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            rt::scoped!(
                UniquePtrObjectTracedReference,
                ref_to = make_unique::<TracedReference<Object>, UniquePtrObjectTracedReference>(TracedReference::<
                    Object,
                >::new(
                ))
            );
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            let state = MarkingState::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            351,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            TracedReference::<Object>::assign_move(ref_to.deref(), ref_from.deref());
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*ref_from.arrow()).base.base.base.is_empty()),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            353,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref_from->IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            355,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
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
        }
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_heap_move_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_MOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierForOnHeapMove".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 334)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 334), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 334), UniquePtrTracedReferenceTestWriteBarrierForOnHeapMoveTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestWriteBarrierForOnHeapMoveTest>, UniquePtrTracedReferenceTestWriteBarrierForOnHeapMoveTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnHeapMoveTest>::new_traced_reference_test_write_barrier_for_on_heap_move_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestWriteBarrierForOnHeapMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_MOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnHeapMoveTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapMoveTest),
    pub delete: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapMoveTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapMoveTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapMoveTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapMoveTest),
    pub setup: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnHeapMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestWriteBarrierForOnHeapMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnHeapMoveTestVtable {
        destroy: TracedReferenceTestWriteBarrierForOnHeapMoveTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestWriteBarrierForOnHeapMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestWriteBarrierForOnHeapMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnStackMoveTest {
    pub base: TestWithHeapInternals,
}

impl TracedReferenceTestWriteBarrierForOnStackMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !V8_FLAGS.incremental_marking.to_bool() {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = Message::shl_i8_array::<48>(
                    t.live(),
                    rt::literal(b"Write barrier tests require incremental marking\0"),
                ) as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::Skip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    361,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal::<ObjectTemplate>::new(),
            MaybeLocal::<Value>::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            let local = Local::<Object>::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
            rt::scoped!(
                UniquePtrObjectTracedReference,
                ref_from = make_unique_0_object(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >
                    ),
                    local
                )
            );
            let mut ref_to = TracedReference::<Object>::new();
            TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, true);
            let state = MarkingState::new(WithIsolateScopeMixin::<
                WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            >::i_isolate(
                this as *const WithIsolateScopeMixin<
                    WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                >,
            ));
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            376,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            TracedReference::<Object>::assign_move(&raw mut ref_to, ref_from.deref());
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool((*ref_from.arrow()).base.base.base.is_empty()),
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
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            378,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref_from->IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(state.base.is_unmarked(cast::<
                            Tagged<JSReceiver>,
                            TaggedHeapObject,
                            HeapObject,
                            JSReceiver,
                        >(
                            Utils::open_direct_handle_object(Local::<Object>::deref(&raw const local)).deref()
                        ))),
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
                            string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                            380,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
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
        }
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_stack_move_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_MOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WriteBarrierForOnStackMove".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 359)).0, get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 359), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 359), UniquePtrTracedReferenceTestWriteBarrierForOnStackMoveTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceTestWriteBarrierForOnStackMoveTest>, UniquePtrTracedReferenceTestWriteBarrierForOnStackMoveTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnStackMoveTest>::new_traced_reference_test_write_barrier_for_on_stack_move_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferenceTestWriteBarrierForOnStackMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithHeapInternals::construct(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_MOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithHeapInternals::destroy(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestWriteBarrierForOnStackMoveTestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackMoveTest),
    pub delete: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackMoveTest),
    pub set_up: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackMoveTest),
    pub tear_down: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackMoveTest),
    pub test_body: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackMoveTest),
    pub setup: unsafe fn(*mut TracedReferenceTestWriteBarrierForOnStackMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTestWriteBarrierForOnStackMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnStackMoveTestVtable {
        destroy: TracedReferenceTestWriteBarrierForOnStackMoveTest::destroy,
        delete: |p0| unsafe {
            TracedReferenceTestWriteBarrierForOnStackMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceTestWriteBarrierForOnStackMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// A garbage-collected object that resets its own TracedReference from a
/// pre-finalizer. Blink reaches the same shape via
/// DOMTimer::Dispose() -> ScheduledAction::Dispose().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResettingPreFinalizer {
    pub ref_: TracedReference<Object>,
}

impl ResettingPreFinalizer {
    #[inline]
    pub unsafe fn invoke_pre_finalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::is_heap_object_alive_resetting_pre_finalizer(liveness_broker, self_) {
            return false;
        }
        Self::dispose(self_);
        true
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, object: Local<Object>) {
        PrefinalizerRegistration::construct(
            &raw mut (*this).ref_ as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::invoke_pre_finalizer),
        );
        TracedReference::<Object>::construct_with_isolate(&raw mut (*this).ref_, isolate, object);
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::trace_object::<TracedReference<Object>, TraceTraitTracedReference<TracedReference<Object>>>(
            visitor,
            &raw const (*this).ref_,
        );
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) { TracedReferenceBase::reset(&raw mut (*this).ref_.base.base); }
}

rt::forward!(ResettingPreFinalizer as ConstructWithIsolate<Isolate, Local<Object>>: construct(this: *mut Self, isolate: *mut Isolate, object: Local<Object>) = Self::construct);

/// A pre-finalizer only runs on an object the collector already found to be
/// dead, so that object was never traced, and `reset_dead_nodes()` released its
/// TracedNode earlier in the same atomic pause. If the object's pre-finalizer
/// resets the TracedReference, it would release its TracedNode a second time.
///
/// Note that the pre-finalizer here does not misuse the API: cppgc documents
/// that a pre-finalizer "may access the whole object graph, irrespective of
/// whether objects are considered dead or alive".
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest {
    pub base: UnifiedHeapTest,
}

impl TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Settle the heap first so that the node allocated below is the only traced
        // node dying in the next GC, and hence would become the free list head.
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            )));
            // Deliberately not rooted: it must be dead by the next GC.
            make_garbage_collected_5::<
                *mut *mut Isolate,
                *mut Local<Object>,
                ResettingPreFinalizer,
                *mut Isolate,
                Local<Object>,
            >(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
                &mut WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &mut Object::make(
                    WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                        this as *const WithIsolateMixin<
                            WithCppHeap<TestWithPlatform>,
                            { CountersMode::NoCounters as u32 },
                        >,
                    ),
                ),
            );
        }
        UnifiedHeapTest::collect_garbage_without_embedder_stack(this as *mut UnifiedHeapTest, HeapSweepingType::Atomic);
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        )));
        let first = Object::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
        );
        let second = Object::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Local::<Object>::ne(
                        &raw const first,
                        &raw const second
                    )),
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
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc"),
                        435,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"first != second".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::local!(
            ref1 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>
                ),
                first
            )
        );
        rt::local!(
            ref2 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>
                ),
                second
            )
        );
        // The two references must be backed by distinct TracedNodes. With the double
        // free, creating `ref2` reused `ref1`'s node and overwrote its object.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TracedReference<Object>, Local<Object>>(
                &raw mut gtest_ar,
                c"ref1".as_ptr(),
                c"first".as_ptr(),
                ref1,
                &raw const first,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_traced_reference::<Object, Object>(
                &raw mut gtest_ar,
                c"ref1".as_ptr(),
                c"ref2".as_ptr(),
                ref1,
                ref2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TRACED_REFERENCE_PRE_FINALIZER_TEST_PRE_FINALIZER_RESET_DOES_NOT_DOUBLE_FREE_NODE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_pre_finalizer_test_pre_finalizer_reset_does_not_double_free_node_test_test_info() {
    *TRACED_REFERENCE_PRE_FINALIZER_TEST_PRE_FINALIZER_RESET_DOES_NOT_DOUBLE_FREE_NODE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferencePreFinalizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PreFinalizerResetDoesNotDoubleFreeNode".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 418)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 418), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 418), UniquePtrTracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest>, UniquePtrTracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest>(TestFactoryImpl::<TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest>::new_traced_reference_pre_finalizer_test_pre_finalizer_reset_does_not_double_free_node_test())).0) as *mut TestFactoryBase)
    };
}

impl TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            rt::table!(TRACED_REFERENCE_PRE_FINALIZER_TEST_PRE_FINALIZER_RESET_DOES_NOT_DOUBLE_FREE_NODE_TEST_VTABLE);
        // A pre-finalizer only runs on an object the collector already found to be
        // dead, so that object was never traced, and `reset_dead_nodes()` released its
        // TracedNode earlier in the same atomic pause. If the object's pre-finalizer
        // resets the TracedReference, it would release its TracedNode a second time.
        //
        // Note that the pre-finalizer here does not misuse the API: cppgc documents
        // that a pre-finalizer "may access the whole object graph, irrespective of
        // whether objects are considered dead or alive".
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTestVtable {
    pub destroy: unsafe fn(*mut TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest),
    pub delete: unsafe fn(*mut TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest),
    pub set_up: unsafe fn(*mut TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest),
    pub tear_down: unsafe fn(*mut TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest),
    pub test_body: unsafe fn(*mut TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest),
    pub setup: unsafe fn(
        *mut TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_PRE_FINALIZER_TEST_PRE_FINALIZER_RESET_DOES_NOT_DOUBLE_FREE_NODE_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTestVtable {
        destroy: TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest::destroy,
        delete: |p0| unsafe {
            TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerThread {
    pub base: Thread,
    pub visitor: *mut Visitor,
    pub refs: *const VectorObjectTracedReference,
    pub stop: *mut AtomicBool,
}

impl ConcurrentMarkerThread {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Thread::destroy(this as *mut Thread); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        visitor: *mut Visitor,
        refs: *const VectorObjectTracedReference,
        stop: *mut AtomicBool,
    ) {
        Thread::construct(this as *mut Thread, &ThreadOptions::with_name(c"ConcurrentMarkerThread".as_ptr(), 0));
        (*this).base.vptr = rt::table!(CONCURRENT_MARKER_THREAD_VTABLE);
        (*this).visitor = visitor;
        (*this).refs = refs;
        (*this).stop = stop;
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        while !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            (*this).stop as *const __atomic_base<bool, __cxx_atomic_base_impl<bool>>,
            MEMORY_ORDER_RELAXED,
        ) {
            for ref_ in rt::each(
                VectorObjectTracedReference::begin((*this).refs).__i,
                VectorObjectTracedReference::end((*this).refs).__i,
            ) {
                Visitor::trace_object::<TracedReference<Object>, TraceTraitTracedReference<TracedReference<Object>>>(
                    (*this).visitor,
                    ref_,
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerThreadVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkerThread),
    pub delete: unsafe fn(*mut ConcurrentMarkerThread),
    pub run: unsafe fn(*mut ConcurrentMarkerThread),
    pub notify_started_and_dispatch: unsafe fn(*mut ConcurrentMarkerThread),
    pub dispatch: unsafe fn(*mut ConcurrentMarkerThread),
}

impl rt::Destroy for ConcurrentMarkerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConcurrentMarkerThread) { ConcurrentMarkerThread::destroy(this) }
}

pub static CONCURRENT_MARKER_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkerThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkerThreadVtable {
            destroy: ConcurrentMarkerThread::destroy,
            delete: |p0| unsafe {
                ConcurrentMarkerThread::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: ConcurrentMarkerThread::run,
            notify_started_and_dispatch: |p0| unsafe { Thread::notify_started_and_dispatch(p0 as *mut Thread) },
            dispatch: |p0| unsafe { Thread::dispatch(p0 as *mut Thread) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceUnifiedHeapTestRegress40059554Test {
    pub base: UnifiedHeapTest,
}

impl TracedReferenceUnifiedHeapTestRegress40059554Test {
    pub unsafe fn test_body(this: *mut Self) {
        // Regression test: https://crbug.com/40059554
        if !V8_FLAGS.incremental_marking.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(
            this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        )));
        let obj = Object::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
            ),
        );
        rt::scoped!(VectorObjectTracedReference, refs = VectorObjectTracedReference::with_n(NUM_HANDLES));
        // Populate TracedNodeBlock free lists with zapped nodes.
        for ref_ in rt::each(
            VectorObjectTracedReference::begin_mut(&raw mut refs).__i,
            VectorObjectTracedReference::end_mut(&raw mut refs).__i,
        ) {
            TracedReference::<Object>::reset(
                ref_,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const obj,
            );
        }
        for ref_ in rt::each(
            VectorObjectTracedReference::begin_mut(&raw mut refs).__i,
            VectorObjectTracedReference::end_mut(&raw mut refs).__i,
        ) {
            TracedReferenceBase::reset(&raw mut (*ref_).base.base);
        }
        TestWithHeapInternals::simulate_incremental_marking(this as *mut TestWithHeapInternals, false);
        let mut stop = AtomicBool::from_d(false);
        rt::object!(
            marker_thread = ConcurrentMarkerThread::construct(
                MarkerBase::visitor(HeapBase::marker(CppHeap::as_base(UnifiedHeapTest::cpp_heap(
                    this as *const UnifiedHeapTest
                )))),
                &raw const refs,
                &raw mut stop
            )
        );
        check!(Thread::start(marker_thread as *mut Thread), c"marker_thread.Start()");
        // Create new references while the concurrent marker is already active. This
        // stress-tests the publication of the new traced handle's node.
        for ref_ in rt::each(
            VectorObjectTracedReference::begin_mut(&raw mut refs).__i,
            VectorObjectTracedReference::end_mut(&raw mut refs).__i,
        ) {
            TracedReference::<Object>::reset(
                ref_,
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    this as *const WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
                ),
                &raw const obj,
            );
        }
        // Anything below this point is just cleanup. The crash would have already
        // ocurred before the concurrent thread is stopped.
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(&raw mut stop.base, true, MEMORY_ORDER_RELAXED);
        Thread::join(marker_thread as *mut Thread);
        for ref_ in rt::each(
            VectorObjectTracedReference::begin_mut(&raw mut refs).__i,
            VectorObjectTracedReference::end_mut(&raw mut refs).__i,
        ) {
            TracedReferenceBase::reset(&raw mut (*ref_).base.base);
        }
    }
}

pub static TRACED_REFERENCE_UNIFIED_HEAP_TEST_REGRESS40059554_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_unified_heap_test_regress40059554_test_test_info() {
    *TRACED_REFERENCE_UNIFIED_HEAP_TEST_REGRESS40059554_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"TracedReferenceUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Regress40059554".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 517)).0, get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 517), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(), 517), UniquePtrTracedReferenceUnifiedHeapTestRegress40059554Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<TracedReferenceUnifiedHeapTestRegress40059554Test>, UniquePtrTracedReferenceUnifiedHeapTestRegress40059554Test>(TestFactoryImpl::<TracedReferenceUnifiedHeapTestRegress40059554Test>::new_traced_reference_unified_heap_test_regress40059554_test())).0) as *mut TestFactoryBase)
    };
}

pub const NUM_HANDLES: usize = 8192;

impl TracedReferenceUnifiedHeapTestRegress40059554Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        UnifiedHeapTest::construct(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) = rt::table!(TRACED_REFERENCE_UNIFIED_HEAP_TEST_REGRESS40059554_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnifiedHeapTest::destroy(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceUnifiedHeapTestRegress40059554TestVtable {
    pub destroy: unsafe fn(*mut TracedReferenceUnifiedHeapTestRegress40059554Test),
    pub delete: unsafe fn(*mut TracedReferenceUnifiedHeapTestRegress40059554Test),
    pub set_up: unsafe fn(*mut TracedReferenceUnifiedHeapTestRegress40059554Test),
    pub tear_down: unsafe fn(*mut TracedReferenceUnifiedHeapTestRegress40059554Test),
    pub test_body: unsafe fn(*mut TracedReferenceUnifiedHeapTestRegress40059554Test),
    pub setup: unsafe fn(*mut TracedReferenceUnifiedHeapTestRegress40059554Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TRACED_REFERENCE_UNIFIED_HEAP_TEST_REGRESS40059554_TEST_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceUnifiedHeapTestRegress40059554TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceUnifiedHeapTestRegress40059554TestVtable {
        destroy: TracedReferenceUnifiedHeapTestRegress40059554Test::destroy,
        delete: |p0| unsafe {
            TracedReferenceUnifiedHeapTestRegress40059554Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TracedReferenceUnifiedHeapTestRegress40059554Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
