// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/traced-reference-unittest.cc

use std::ptr;
use crate::include::cppgc::allocation::make_garbage_collected_allocation_handle;
use crate::include::cppgc::heap::HeapSweepingType;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_cppgc::{JSVisitor, TraceTraitTracedReference};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBaseFalse, AtomicBool, MEMORY_ORDER_RELAXED, __cxx_atomic_base_impl};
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
use crate::lib::vector::VectorObjectTracedReference;
use crate::src::api::api::Utils;
use crate::src::base::logging::check;
use crate::src::base::platform::platform::{Thread, ThreadOptions};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::heap::cppgc_internal::visitor::VisitorFactory;
use crate::src::heap::marking_state::MarkingState;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::js_objects::JSReceiver;
use crate::test_::unittests::copies::lib::memory::make_unique_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_test_with_heap_internals, get_type_id_unified_heap_test,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::UnifiedHeapTest;
use crate::test_::unittests::heap::heap_utils::{TestWithHeapInternals, WithCppHeap};
use crate::test_::unittests::test_utils::{CountersMode, TestWithPlatform, WithIsolateMixin, WithIsolateScopeMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, cmp_helper_ne_traced_reference,
    expect_eq, expect_eq_2, expect_false, expect_false_2, expect_ne, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestResetFromLocalTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestResetFromLocalTest, base: TestWithHeapInternals);

impl TracedReferenceTestResetFromLocalTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let ref_ = TracedReference::<Object>::new();
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        assert_true!(
            ref_.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref.IsEmpty()",
            37
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_object(c"ref".p(), c"local".p(), ref_.p(), local.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        38,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        ref_.reset(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            local.p(),
        );
        expect_false!(
            ref_.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref.IsEmpty()",
            40
        );
        expect_eq_2!(
            ref_.p(),
            local.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            41
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"ResetFromLocal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 29)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 29), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 29), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestResetFromLocalTest>(TestFactoryImpl::<TracedReferenceTestResetFromLocalTest>::new_traced_reference_test_reset_from_local_test())).0).release().cast())
    };
}

impl TracedReferenceTestResetFromLocalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_RESET_FROM_LOCAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestResetFromLocalTestVtable {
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
pub struct TracedReferenceTestConstructFromLocalTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestConstructFromLocalTest, base: TestWithHeapInternals);

impl TracedReferenceTestConstructFromLocalTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref_ = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        expect_false!(
            ref_.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref.IsEmpty()",
            53
        );
        expect_eq_2!(
            ref_,
            local.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            54
        );
    }
}

pub static TRACED_REFERENCE_TEST_CONSTRUCT_FROM_LOCAL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_construct_from_local_test_test_info() {
    *TRACED_REFERENCE_TEST_CONSTRUCT_FROM_LOCAL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"ConstructFromLocal".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 45)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 45), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 45), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestConstructFromLocalTest>(TestFactoryImpl::<TracedReferenceTestConstructFromLocalTest>::new_traced_reference_test_construct_from_local_test())).0).release().cast())
    };
}

impl TracedReferenceTestConstructFromLocalTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_CONSTRUCT_FROM_LOCAL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestConstructFromLocalTestVtable {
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
pub struct TracedReferenceTestResetTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestResetTest, base: TestWithHeapInternals);

impl TracedReferenceTestResetTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref_ = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        expect_false!(
            ref_.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref.IsEmpty()",
            66
        );
        expect_eq!(
            ref_,
            local.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            67
        );
        TracedReferenceBase::reset(&*ref_);
        expect_true!(
            ref_.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref.IsEmpty()",
            69
        );
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_object(c"ref".p(), c"local".p(), ref_, local.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                    70,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TRACED_REFERENCE_TEST_RESET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_reset_test_test_info() {
    *TRACED_REFERENCE_TEST_RESET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Reset".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    58,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                58,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                58,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestResetTest>(
                    TestFactoryImpl::<TracedReferenceTestResetTest>::new_traced_reference_test_reset_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedReferenceTestResetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_REFERENCE_TEST_RESET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: TracedReferenceTestResetTestVtable {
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
pub struct TracedReferenceTestCopyTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestCopyTest, base: TestWithHeapInternals);

impl TracedReferenceTestCopyTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref_ = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        rt::local!(ref_copy1 = TracedReference::<Object>::construct_copy(ref_));
        rt::local!(ref_copy2 = TracedReference::<Object>::construct_copy(ref_));
        expect_eq!(
            ref_,
            local.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            84
        );
        expect_eq!(
            ref_copy1,
            local.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref_copy1",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            85
        );
        expect_eq_2!(
            ref_copy2,
            local.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref_copy2",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            86
        );
    }
}

pub static TRACED_REFERENCE_TEST_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_copy_test_test_info() {
    *TRACED_REFERENCE_TEST_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Copy".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    74,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                74,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                74,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestCopyTest>(
                    TestFactoryImpl::<TracedReferenceTestCopyTest>::new_traced_reference_test_copy_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedReferenceTestCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_REFERENCE_TEST_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: TracedReferenceTestCopyTestVtable {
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
pub struct TracedReferenceTestCopyHeterogenousTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestCopyHeterogenousTest, base: TestWithHeapInternals);

impl TracedReferenceTestCopyHeterogenousTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref_ = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        rt::local!(ref_copy1 = TracedReference::<Value>::construct_from_copy(ref_));
        rt::local!(ref_copy2 = TracedReference::<Value>::construct_from_copy(ref_));
        expect_eq!(
            ref_,
            local.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            100
        );
        expect_eq!(
            ref_copy1,
            local.p(),
            TracedReference<Value>,
            Local<Object>,
            c"ref_copy1",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            101
        );
        expect_eq_2!(
            ref_copy2,
            local.p(),
            TracedReference<Value>,
            Local<Object>,
            c"ref_copy2",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            102
        );
    }
}

pub static TRACED_REFERENCE_TEST_COPY_HETEROGENOUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_copy_heterogenous_test_test_info() {
    *TRACED_REFERENCE_TEST_COPY_HETEROGENOUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"CopyHeterogenous".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 90)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 90), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 90), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestCopyHeterogenousTest>(TestFactoryImpl::<TracedReferenceTestCopyHeterogenousTest>::new_traced_reference_test_copy_heterogenous_test())).0).release().cast())
    };
}

impl TracedReferenceTestCopyHeterogenousTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_COPY_HETEROGENOUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestCopyHeterogenousTestVtable {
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
pub struct TracedReferenceTestMoveTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestMoveTest, base: TestWithHeapInternals);

impl TracedReferenceTestMoveTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref_ = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        rt::local!(ref_moved1 = TracedReference::<Object>::construct_move(ref_));
        rt::local!(ref_moved2 = TracedReference::<Object>::construct_move(ref_moved1));
        expect_true!(
            ref_.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref.IsEmpty()",
            116
        );
        expect_true!(
            ref_moved1.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref_moved1.IsEmpty()",
            117
        );
        expect_eq_2!(
            ref_moved2,
            local.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref_moved2",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            118
        );
    }
}

pub static TRACED_REFERENCE_TEST_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_move_test_test_info() {
    *TRACED_REFERENCE_TEST_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Move".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    106,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                106,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                106,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestMoveTest>(
                    TestFactoryImpl::<TracedReferenceTestMoveTest>::new_traced_reference_test_move_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedReferenceTestMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_REFERENCE_TEST_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: TracedReferenceTestMoveTestVtable {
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
pub struct TracedReferenceTestMoveHeterogenousTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestMoveHeterogenousTest, base: TestWithHeapInternals);

impl TracedReferenceTestMoveHeterogenousTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref1 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        rt::local!(ref_moved1 = TracedReference::<Value>::construct(ref1));
        rt::local!(
            ref2 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        rt::local!(ref_moved2 = TracedReference::<Object>::construct_move(ref2));
        expect_true!(
            ref1.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref1.IsEmpty()",
            133
        );
        expect_eq!(
            ref_moved1,
            local.p(),
            TracedReference<Value>,
            Local<Object>,
            c"ref_moved1",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            134
        );
        expect_true!(
            ref2.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref2.IsEmpty()",
            135
        );
        expect_eq_2!(
            ref_moved2,
            local.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref_moved2",
            c"local",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            136
        );
    }
}

pub static TRACED_REFERENCE_TEST_MOVE_HETEROGENOUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_move_heterogenous_test_test_info() {
    *TRACED_REFERENCE_TEST_MOVE_HETEROGENOUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveHeterogenous".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 122)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 122), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 122), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestMoveHeterogenousTest>(TestFactoryImpl::<TracedReferenceTestMoveHeterogenousTest>::new_traced_reference_test_move_heterogenous_test())).0).release().cast())
    };
}

impl TracedReferenceTestMoveHeterogenousTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_MOVE_HETEROGENOUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestMoveHeterogenousTestVtable {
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
pub struct TracedReferenceTestEqualityTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestEqualityTest, base: TestWithHeapInternals);

impl TracedReferenceTestEqualityTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local1 = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref1 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local1
            )
        );
        rt::local!(
            ref2 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local1
            )
        );
        expect_eq!(
            ref1,
            ref2,
            TracedReference<Object>,
            TracedReference<Object>,
            c"ref1",
            c"ref2",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            149
        );
        expect_eq!(
            ref2,
            ref1,
            TracedReference<Object>,
            TracedReference<Object>,
            c"ref2",
            c"ref1",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            150
        );
        let local2 = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref3 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local2
            )
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_traced_reference::<Object, Object>(c"ref2".p(), c"ref3".p(), ref2, ref3));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        154,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne!(ref3, ref2, Object, c"ref3", 155);
    }
}

pub static TRACED_REFERENCE_TEST_EQUALITY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_equality_test_test_info() {
    *TRACED_REFERENCE_TEST_EQUALITY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Equality".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    140,
                ))
                .0,
            ),
            get_type_id_test_with_heap_internals(),
            SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                140,
            ),
            SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                140,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestEqualityTest>(
                    TestFactoryImpl::<TracedReferenceTestEqualityTest>::new_traced_reference_test_equality_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl TracedReferenceTestEqualityTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(TRACED_REFERENCE_TEST_EQUALITY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
        type_info: ptr::null(),
        slots: TracedReferenceTestEqualityTestVtable {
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
pub struct TracedReferenceTestEqualityHeterogenousTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestEqualityHeterogenousTest, base: TestWithHeapInternals);

impl TracedReferenceTestEqualityHeterogenousTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local1 = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref1 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local1
            )
        );
        rt::local!(
            ref2 = TracedReference::<Value>::construct_with_isolate_object(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local1
            )
        );
        expect_eq!(
            ref1,
            ref2,
            TracedReference<Object>,
            TracedReference<Value>,
            c"ref1",
            c"ref2",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            168
        );
        expect_eq!(
            ref2,
            ref1,
            TracedReference<Value>,
            TracedReference<Object>,
            c"ref2",
            c"ref1",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            169
        );
        let local2 = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            ref3 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local2
            )
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_traced_reference::<Value, Object>(c"ref2".p(), c"ref3".p(), ref2, ref3));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        173,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_ne!(ref3, ref2, Value, c"ref3", 174);
    }
}

pub static TRACED_REFERENCE_TEST_EQUALITY_HETEROGENOUS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_equality_heterogenous_test_test_info() {
    *TRACED_REFERENCE_TEST_EQUALITY_HETEROGENOUS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"EqualityHeterogenous".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 159)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 159), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 159), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestEqualityHeterogenousTest>(TestFactoryImpl::<TracedReferenceTestEqualityHeterogenousTest>::new_traced_reference_test_equality_heterogenous_test())).0).release().cast())
    };
}

impl TracedReferenceTestEqualityHeterogenousTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_EQUALITY_HETEROGENOUS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestEqualityHeterogenousTestVtable {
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

/// Must be used on stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitorForTesting {
    pub base: JSVisitor,
    pub expected_object: Local<Object>,
    pub visit_count: usize,
}

rt::derives!(JSVisitorForTesting, base: JSVisitor);

impl JSVisitorForTesting {
    #[inline]
    pub unsafe fn destroy(&self) { JSVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(expected_object: Local<Object>) -> Self {
        let mut this = Self { base: JSVisitor::new(VisitorFactory::create_key()), expected_object, visit_count: 0 };
        this.vptr = Ptr::new(rt::table!(JS_VISITOR_FOR_TESTING_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit(&self, ref_: Ptr<TracedReferenceBase>) {
        expect_eq!(
            ref_,
            self.expected_object.p(),
            TracedReferenceBase,
            Local<Object>,
            c"ref",
            c"expected_object_",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            188
        );
        self.m().visit_count = self.visit_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit_count(&self) -> usize { self.visit_count }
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
    pub handle_movable_reference: unsafe fn(*mut JSVisitorForTesting, *mut Ptr<rt::c_void>),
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
        type_info: ptr::null(),
        slots: JSVisitorForTestingVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
            visit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Visitor).visit(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
            },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
            visit_2: |p0, p1| unsafe { (*p0).visit(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTestTracedReferenceTraceTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestTracedReferenceTraceTest, base: TestWithHeapInternals);

impl TracedReferenceTestTracedReferenceTraceTest {
    pub unsafe fn test_body(&self) {
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::local!(
            js_member = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        let visitor = JSVisitorForTesting::new(local);
        // Cast to cppgc::Visitor to ensure that we dispatch through the base
        // visitor and use traits.
        Visitor::trace_object::<TracedReference<Object>, TraceTraitTracedReference<TracedReference<Object>>>(
            &visitor, js_member,
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut visitor.visit_count()),
            u32,
            usize,
            c"1u",
            c"visitor.visit_count()",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            213
        );
    }
}

pub static TRACED_REFERENCE_TEST_TRACED_REFERENCE_TRACE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_traced_reference_trace_test_test_info() {
    *TRACED_REFERENCE_TEST_TRACED_REFERENCE_TRACE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"TracedReferenceTrace".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 201)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 201), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 201), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestTracedReferenceTraceTest>(TestFactoryImpl::<TracedReferenceTestTracedReferenceTraceTest>::new_traced_reference_test_traced_reference_trace_test())).0).release().cast())
    };
}

impl TracedReferenceTestTracedReferenceTraceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_TRACED_REFERENCE_TRACE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestTracedReferenceTraceTestVtable {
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
pub struct TracedReferenceTestNoWriteBarrierOnConstructionTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestNoWriteBarrierOnConstructionTest, base: TestWithHeapInternals);

impl TracedReferenceTestNoWriteBarrierOnConstructionTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            {
                rt::object!(t = Message::construct());
                let a =
                    t.shl_i8_array::<48>(Ptr::new(rt::literal(b"Write barrier tests require incremental marking\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::Skip,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        219,
                        Ptr::new(rt::EMPTY.as_ptr())
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        self.simulate_incremental_marking(true);
        let state = MarkingState::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
        assert_true!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            231
        );
        rt::scoped!(
            UniquePtrObjectTracedReference,
            ref_ = make_unique_object(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        expect_true_2!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            236
        );
    }
}

pub static TRACED_REFERENCE_TEST_NO_WRITE_BARRIER_ON_CONSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_no_write_barrier_on_construction_test_test_info() {
    *TRACED_REFERENCE_TEST_NO_WRITE_BARRIER_ON_CONSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"NoWriteBarrierOnConstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 217)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 217), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 217), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestNoWriteBarrierOnConstructionTest>(TestFactoryImpl::<TracedReferenceTestNoWriteBarrierOnConstructionTest>::new_traced_reference_test_no_write_barrier_on_construction_test())).0).release().cast())
    };
}

impl TracedReferenceTestNoWriteBarrierOnConstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_NO_WRITE_BARRIER_ON_CONSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestNoWriteBarrierOnConstructionTestVtable {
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
pub struct TracedReferenceTestWriteBarrierForOnHeapResetTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestWriteBarrierForOnHeapResetTest, base: TestWithHeapInternals);

impl TracedReferenceTestWriteBarrierForOnHeapResetTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            {
                rt::object!(t = Message::construct());
                let a =
                    t.shl_i8_array::<48>(Ptr::new(rt::literal(b"Write barrier tests require incremental marking\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::Skip,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        242,
                        Ptr::new(rt::EMPTY.as_ptr())
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::scoped!(
            UniquePtrObjectTracedReference,
            ref_ = make_unique::<_, UniquePtrObjectTracedReference>(TracedReference::<Object>::new())
        );
        self.simulate_incremental_marking(true);
        let state = MarkingState::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
        assert_true!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            255
        );
        ref_.arrow().reset(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            local.p(),
        );
        expect_false_2!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            258
        );
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_RESET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_heap_reset_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_RESET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierForOnHeapReset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 240)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 240), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 240), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestWriteBarrierForOnHeapResetTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnHeapResetTest>::new_traced_reference_test_write_barrier_for_on_heap_reset_test())).0).release().cast())
    };
}

impl TracedReferenceTestWriteBarrierForOnHeapResetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_RESET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnHeapResetTestVtable {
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
pub struct TracedReferenceTestWriteBarrierForOnStackResetTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestWriteBarrierForOnStackResetTest, base: TestWithHeapInternals);

impl TracedReferenceTestWriteBarrierForOnStackResetTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            {
                rt::object!(t = Message::construct());
                let a =
                    t.shl_i8_array::<48>(Ptr::new(rt::literal(b"Write barrier tests require incremental marking\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::Skip,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        264,
                        Ptr::new(rt::EMPTY.as_ptr())
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        let ref_ = TracedReference::<Object>::new();
        self.simulate_incremental_marking(true);
        let state = MarkingState::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
        assert_true!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            277
        );
        ref_.reset(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            local.p(),
        );
        expect_false_2!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            280
        );
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_RESET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_stack_reset_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_RESET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierForOnStackReset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 262)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 262), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 262), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestWriteBarrierForOnStackResetTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnStackResetTest>::new_traced_reference_test_write_barrier_for_on_stack_reset_test())).0).release().cast())
    };
}

impl TracedReferenceTestWriteBarrierForOnStackResetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_RESET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnStackResetTestVtable {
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
pub struct TracedReferenceTestWriteBarrierOnHeapCopyTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestWriteBarrierOnHeapCopyTest, base: TestWithHeapInternals);

impl TracedReferenceTestWriteBarrierOnHeapCopyTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            {
                rt::object!(t = Message::construct());
                let a =
                    t.shl_i8_array::<48>(Ptr::new(rt::literal(b"Write barrier tests require incremental marking\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::Skip,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        286,
                        Ptr::new(rt::EMPTY.as_ptr())
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::scoped!(
            UniquePtrObjectTracedReference,
            ref_from = make_unique_object(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        rt::scoped!(
            UniquePtrObjectTracedReference,
            ref_to = make_unique::<_, UniquePtrObjectTracedReference>(TracedReference::<Object>::new())
        );
        self.simulate_incremental_marking(true);
        let state = MarkingState::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
        assert_true!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            301
        );
        ref_to.deref().assign_rhs(ref_from.deref());
        expect_true!(
            !ref_from.arrow().base.base.base.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"!ref_from->IsEmpty()",
            303
        );
        expect_false_2!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            305
        );
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_ON_HEAP_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_on_heap_copy_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_ON_HEAP_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierOnHeapCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 284)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 284), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 284), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestWriteBarrierOnHeapCopyTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierOnHeapCopyTest>::new_traced_reference_test_write_barrier_on_heap_copy_test())).0).release().cast())
    };
}

impl TracedReferenceTestWriteBarrierOnHeapCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_ON_HEAP_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestWriteBarrierOnHeapCopyTestVtable {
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
pub struct TracedReferenceTestWriteBarrierForOnStackCopyTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestWriteBarrierForOnStackCopyTest, base: TestWithHeapInternals);

impl TracedReferenceTestWriteBarrierForOnStackCopyTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            {
                rt::object!(t = Message::construct());
                let a =
                    t.shl_i8_array::<48>(Ptr::new(rt::literal(b"Write barrier tests require incremental marking\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::Skip,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        311,
                        Ptr::new(rt::EMPTY.as_ptr())
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::scoped!(
            UniquePtrObjectTracedReference,
            ref_from = make_unique_object(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        let ref_to = TracedReference::<Object>::new();
        self.simulate_incremental_marking(true);
        let state = MarkingState::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
        assert_true!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            326
        );
        ref_to.assign_rhs(ref_from.deref());
        expect_true!(
            !ref_from.arrow().base.base.base.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"!ref_from->IsEmpty()",
            328
        );
        expect_false_2!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            330
        );
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_COPY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_stack_copy_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_COPY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierForOnStackCopy".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 309)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 309), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 309), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestWriteBarrierForOnStackCopyTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnStackCopyTest>::new_traced_reference_test_write_barrier_for_on_stack_copy_test())).0).release().cast())
    };
}

impl TracedReferenceTestWriteBarrierForOnStackCopyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_COPY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnStackCopyTestVtable {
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
pub struct TracedReferenceTestWriteBarrierForOnHeapMoveTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestWriteBarrierForOnHeapMoveTest, base: TestWithHeapInternals);

impl TracedReferenceTestWriteBarrierForOnHeapMoveTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            {
                rt::object!(t = Message::construct());
                let a =
                    t.shl_i8_array::<48>(Ptr::new(rt::literal(b"Write barrier tests require incremental marking\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::Skip,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        336,
                        Ptr::new(rt::EMPTY.as_ptr())
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::scoped!(
            UniquePtrObjectTracedReference,
            ref_from = make_unique_object(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        rt::scoped!(
            UniquePtrObjectTracedReference,
            ref_to = make_unique::<_, UniquePtrObjectTracedReference>(TracedReference::<Object>::new())
        );
        self.simulate_incremental_marking(true);
        let state = MarkingState::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
        assert_true!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            351
        );
        ref_to.deref().assign_move(ref_from.deref());
        assert_true!(
            ref_from.arrow().base.base.base.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref_from->IsEmpty()",
            353
        );
        expect_false_2!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            355
        );
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_heap_move_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierForOnHeapMove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 334)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 334), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 334), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestWriteBarrierForOnHeapMoveTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnHeapMoveTest>::new_traced_reference_test_write_barrier_for_on_heap_move_test())).0).release().cast())
    };
}

impl TracedReferenceTestWriteBarrierForOnHeapMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_HEAP_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnHeapMoveTestVtable {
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
pub struct TracedReferenceTestWriteBarrierForOnStackMoveTest {
    pub base: TestWithHeapInternals,
}

rt::derives!(TracedReferenceTestWriteBarrierForOnStackMoveTest, base: TestWithHeapInternals);

impl TracedReferenceTestWriteBarrierForOnStackMoveTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.incremental_marking.to_value() {
            {
                rt::object!(t = Message::construct());
                let a =
                    t.shl_i8_array::<48>(Ptr::new(rt::literal(b"Write barrier tests require incremental marking\0")));
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::Skip,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(),
                        361,
                        Ptr::new(rt::EMPTY.as_ptr())
                    )
                );
                t_2.assign(a);
            }
            return;
        }
        let context = Context::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Ptr::null(),
            MaybeLocal::new(),
            MaybeLocal::new(),
            DeserializeInternalFieldsCallback::new(None, Ptr::null()),
            Ptr::null(),
            DeserializeContextDataCallback::new(None, Ptr::null()),
            DeserializeAPIWrapperCallback::new(None, Ptr::null()),
        );
        rt::object!(context_scope = ContextScope::construct(context));
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let local = Local::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
            Object::make(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
            ),
        );
        rt::scoped!(
            UniquePtrObjectTracedReference,
            ref_from = make_unique_object(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                local
            )
        );
        let ref_to = TracedReference::<Object>::new();
        self.simulate_incremental_marking(true);
        let state = MarkingState::new(WithIsolateScopeMixin::<
            WithIsolateMixin<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>,
        >::i_isolate(self));
        assert_true!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            376
        );
        ref_to.assign_move(ref_from.deref());
        assert_true!(
            ref_from.arrow().base.base.base.is_empty(),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"ref_from->IsEmpty()",
            378
        );
        expect_false_2!(
            state.is_unmarked(cast::<HeapObject, JSReceiver, _, _>(
                Utils::open_direct_handle_object(local.deref()).deref()
            )),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))",
            380
        );
    }
}

pub static TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_test_write_barrier_for_on_stack_move_test_test_info() {
    *TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceTest".p(), rt::zeroed!(allocator<i8>))).0), c"WriteBarrierForOnStackMove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 359)).0), get_type_id_test_with_heap_internals(), SuiteApiResolver::<TestWithHeapInternals>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 359), SuiteApiResolver::<TestWithHeapInternals>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 359), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceTestWriteBarrierForOnStackMoveTest>(TestFactoryImpl::<TracedReferenceTestWriteBarrierForOnStackMoveTest>::new_traced_reference_test_write_barrier_for_on_stack_move_test())).0).release().cast())
    };
}

impl TracedReferenceTestWriteBarrierForOnStackMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithHeapInternals::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_TEST_WRITE_BARRIER_FOR_ON_STACK_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithHeapInternals::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceTestWriteBarrierForOnStackMoveTestVtable {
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
    pub unsafe fn invoke_pre_finalizer(liveness_broker: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) -> bool {
        let self_ = object.cast::<Self>();
        if liveness_broker.is_heap_object_alive(self_) {
            return false;
        }
        self_.dispose();
        true
    }

    pub unsafe fn invoke_pre_finalizer_plain(p0: *const LivenessBroker, p1: *mut rt::c_void) -> bool {
        Self::invoke_pre_finalizer(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, object: Local<Object>) {
        self.ref_
            .p()
            .cast::<PrefinalizerRegistration>()
            .construct(self.p().cast(), Some(Self::invoke_pre_finalizer_plain));
        self.ref_.construct_with_isolate(isolate, object);
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {
        visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(self.ref_.p());
    }

    #[inline]
    pub unsafe fn dispose(&self) { TracedReferenceBase::reset(&self.ref_); }
}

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

rt::derives!(TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest, base: UnifiedHeapTest);

impl TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest {
    pub unsafe fn test_body(&self) {
        // Settle the heap first so that the node allocated below is the only traced
        // node dying in the next GC, and hence would become the free list head.
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
                WithCppHeap<TestWithPlatform>,
                { CountersMode::NoCounters as u32 },
            >::v8_isolate(self)));
            // Deliberately not rooted: it must be dead by the next GC.
            make_garbage_collected_allocation_handle::<ResettingPreFinalizer, _, _, _, _>(self.allocation_handle(), Ptr::to(&mut WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self)), Ptr::to(&mut Object::make(WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self))));
        }
        self.collect_garbage_without_embedder_stack(HeapSweepingType::Atomic);
        let _handles = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let first = Object::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        let second = Object::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        assert_true!(
            first.ne(second.p()),
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            c"first != second",
            435
        );
        rt::local!(
            ref1 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                first
            )
        );
        rt::local!(
            ref2 = TracedReference::<Object>::construct_with_isolate(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self
                ),
                second
            )
        );
        // The two references must be backed by distinct TracedNodes. With the double
        // free, creating `ref2` reused `ref1`'s node and overwrote its object.
        expect_eq!(
            ref1,
            first.p(),
            TracedReference<Object>,
            Local<Object>,
            c"ref1",
            c"first",
            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc",
            442
        );
        expect_ne!(ref1, ref2, Object, c"ref1", 443);
    }
}

pub static TRACED_REFERENCE_PRE_FINALIZER_TEST_PRE_FINALIZER_RESET_DOES_NOT_DOUBLE_FREE_NODE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_traced_reference_pre_finalizer_test_pre_finalizer_reset_does_not_double_free_node_test_test_info() {
    *TRACED_REFERENCE_PRE_FINALIZER_TEST_PRE_FINALIZER_RESET_DOES_NOT_DOUBLE_FREE_NODE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferencePreFinalizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"PreFinalizerResetDoesNotDoubleFreeNode".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 418)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 418), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 418), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest>(TestFactoryImpl::<TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest>::new_traced_reference_pre_finalizer_test_pre_finalizer_reset_does_not_double_free_node_test())).0).release().cast())
    };
}

impl TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            TRACED_REFERENCE_PRE_FINALIZER_TEST_PRE_FINALIZER_RESET_DOES_NOT_DOUBLE_FREE_NODE_TEST_VTABLE
        ));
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
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferencePreFinalizerTestPreFinalizerResetDoesNotDoubleFreeNodeTestVtable {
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
pub struct ConcurrentMarkerThread {
    pub base: Thread,
    pub visitor: Ptr<Visitor>,
    pub refs: Ptr<VectorObjectTracedReference>,
    pub stop: Ptr<AtomicBool>,
}

rt::derives!(ConcurrentMarkerThread, base: Thread);

impl ConcurrentMarkerThread {
    #[inline]
    pub unsafe fn destroy(&self) { Thread::destroy(self); }

    #[inline]
    pub unsafe fn construct(
        &self,
        visitor: Ptr<Visitor>,
        refs: Ptr<VectorObjectTracedReference>,
        stop: Ptr<AtomicBool>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"ConcurrentMarkerThread".p(), 0)));
        self.m().vptr = Ptr::new(rt::table!(CONCURRENT_MARKER_THREAD_VTABLE));
        self.m().visitor = visitor;
        self.m().refs = refs;
        self.m().stop = stop;
    }

    #[inline]
    pub unsafe fn run(&self) {
        while !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&*self.stop, MEMORY_ORDER_RELAXED) {
            for ref_ in rt::each(self.refs.begin().__i, self.refs.end().__i) {
                self.visitor.trace_object::<_, TraceTraitTracedReference<TracedReference<Object>>>(ref_);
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
    unsafe fn destroy(this: *mut ConcurrentMarkerThread) { ConcurrentMarkerThread::destroy(&*this) }
}

pub static CONCURRENT_MARKER_THREAD_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkerThreadVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentMarkerThreadVtable {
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
pub struct TracedReferenceUnifiedHeapTestRegress40059554Test {
    pub base: UnifiedHeapTest,
}

rt::derives!(TracedReferenceUnifiedHeapTestRegress40059554Test, base: UnifiedHeapTest);

impl TracedReferenceUnifiedHeapTestRegress40059554Test {
    pub unsafe fn test_body(&self) {
        // Regression test: https://crbug.com/40059554
        if !V8_FLAGS.incremental_marking.to_value() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin::<
            WithCppHeap<TestWithPlatform>,
            { CountersMode::NoCounters as u32 },
        >::v8_isolate(self)));
        let obj = Object::make(
            WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(self),
        );
        rt::scoped!(VectorObjectTracedReference, refs = VectorObjectTracedReference::with_n(NUM_HANDLES));
        // Populate TracedNodeBlock free lists with zapped nodes.
        for ref_ in rt::each(refs.begin_mut().__i, refs.end_mut().__i) {
            ref_.reset(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                obj.p(),
            );
        }
        for ref_ in rt::each(refs.begin_mut().__i, refs.end_mut().__i) {
            TracedReferenceBase::reset(&*ref_);
        }
        TestWithHeapInternals::simulate_incremental_marking(self, false);
        let mut stop = AtomicBool::from_value(false);
        rt::object!(
            marker_thread =
                ConcurrentMarkerThread::construct(self.cpp_heap().as_base().marker().visitor(), refs.p(), stop.p())
        );
        check!(marker_thread.start(), c"marker_thread.Start()");
        // Create new references while the concurrent marker is already active. This
        // stress-tests the publication of the new traced handle's node.
        for ref_ in rt::each(refs.begin_mut().__i, refs.end_mut().__i) {
            ref_.reset(
                WithIsolateMixin::<WithCppHeap<TestWithPlatform>, { CountersMode::NoCounters as u32 }>::v8_isolate(
                    self,
                ),
                obj.p(),
            );
        }
        // Anything below this point is just cleanup. The crash would have already
        // ocurred before the concurrent thread is stopped.
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&stop, true, MEMORY_ORDER_RELAXED);
        marker_thread.join();
        for ref_ in rt::each(refs.begin_mut().__i, refs.end_mut().__i) {
            TracedReferenceBase::reset(&*ref_);
        }
    }
}

pub static TRACED_REFERENCE_UNIFIED_HEAP_TEST_REGRESS40059554_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_traced_reference_unified_heap_test_regress40059554_test_test_info() {
    *TRACED_REFERENCE_UNIFIED_HEAP_TEST_REGRESS40059554_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TracedReferenceUnifiedHeapTest".p(), rt::zeroed!(allocator<i8>))).0), c"Regress40059554".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 517)).0), get_type_id_unified_heap_test(), SuiteApiResolver::<UnifiedHeapTest>::get_set_up_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 517), SuiteApiResolver::<UnifiedHeapTest>::get_tear_down_case_or_suite(c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".p(), 517), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTracedReferenceUnifiedHeapTestRegress40059554Test>(TestFactoryImpl::<TracedReferenceUnifiedHeapTestRegress40059554Test>::new_traced_reference_unified_heap_test_regress40059554_test())).0).release().cast())
    };
}

pub const NUM_HANDLES: usize = 8192;

impl TracedReferenceUnifiedHeapTestRegress40059554Test {
    #[inline]
    pub unsafe fn construct(&self) {
        UnifiedHeapTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(TRACED_REFERENCE_UNIFIED_HEAP_TEST_REGRESS40059554_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: TracedReferenceUnifiedHeapTestRegress40059554TestVtable {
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
