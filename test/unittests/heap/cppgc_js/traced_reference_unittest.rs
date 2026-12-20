// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc-js/traced-reference-unittest.cc

use crate::include::cppgc::heap::heap_sweeping_type;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_cppgc::JSVisitor;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local_Object, MaybeLocal_ObjectTemplate, MaybeLocal_Value};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::Object;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::{TracedReferenceBase, TracedReference_Object, TracedReference_Value};
use crate::lib::__atomic::atomic::{__atomic_base_bool_0, atomic_bool};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::api::api::Utils;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::flags::flags::v8_flags;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::visitor::VisitorFactory;
use crate::src::heap::cppgc_js::cpp_heap::CppHeap;
use crate::src::heap::marking_state::MarkingState;
use crate::src::objects::casting::Cast_HeapObject_JSReceiver_Tagged;
use crate::test_::unittests::copies::include::cppgc::allocation::MakeGarbageCollected_c17e;
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_make_unique_0a69_712_40a69, __Cr_unique_ptr_6777_16777, __Cr_unique_ptr_9b6b_89b6b, make_unique_0345,
    make_unique_0767, make_unique_0b17, make_unique_0f29, make_unique_2c42, make_unique_39c9, make_unique_4b04,
    make_unique_4c53, make_unique_4d0f, make_unique_5439, make_unique_TracedReference_Object_0, make_unique_b4f3,
    make_unique_beb6, make_unique_d07e, make_unique_d58b, make_unique_e337, make_unique_f873, make_unique_fc55,
    make_unique_fcc4, make_unique_fdda, unique_ptr_0640, unique_ptr_6e60, unique_ptr_7a24, unique_ptr_7e51,
    unique_ptr_8dd4, unique_ptr_9c04, unique_ptr_9f8a, unique_ptr_a25f, unique_ptr_a28b, unique_ptr_a33b,
    unique_ptr_b807, unique_ptr_c69c, unique_ptr_d3d9, unique_ptr_dfb7, unique_ptr_e388, unique_ptr_f09e,
    unique_ptr_f1bc,
};
use crate::test_::unittests::copies::lib::__vector::vector::vector_TracedReference_Object;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperNE_1485, CmpHelperNE_3244, CmpHelperNE_6b3b, CmpHelperNE_ce8c,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_TestWithHeapInternals, GetTypeId_UnifiedHeapTest, SuiteApiResolver_TestWithHeapInternals,
    SuiteApiResolver_UnifiedHeapTest,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_utils::UnifiedHeapTest;
use crate::test_::unittests::heap::heap_utils::TestWithHeapInternals;
use crate::test_::unittests::test_utils::{WithIsolateMixin_WithCppHeap_TestWithPlatform, WithIsolateScopeMixin_0583};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_ResetFromLocal_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_ResetFromLocal_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_ResetFromLocal_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_ResetFromLocal_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_ResetFromLocal_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_ResetFromLocal_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_ResetFromLocal_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_ResetFromLocal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_ResetFromLocal_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_ResetFromLocal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_ResetFromLocal_Test_vtable {
        destroy: TracedReferenceTest_ResetFromLocal_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_ResetFromLocal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_ResetFromLocal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_ResetFromLocal_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        let mut ref_ = TracedReference_Object::new();
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ref_.base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            37,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_3244(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            38,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            TracedReference_Object::Reset_Object(
                &raw mut ref_,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const local,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ref_.base.base.base.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            40,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_56f6(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_,
                    &raw const local,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            41,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_ResetFromLocal_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_ResetFromLocal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_ResetFromLocal_Test_test_info_() {
    *TracedReferenceTest_ResetFromLocal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6777_16777);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ResetFromLocal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    29,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                29,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                29,
            ),
            __Cr_unique_ptr_6777_16777::release({
                *t_4.p() = make_unique_0767();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_ResetFromLocal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_ConstructFromLocal_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_ConstructFromLocal_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_ConstructFromLocal_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_ConstructFromLocal_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_ConstructFromLocal_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_ConstructFromLocal_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_ConstructFromLocal_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_ConstructFromLocal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_ConstructFromLocal_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_ConstructFromLocal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_ConstructFromLocal_Test_vtable {
        destroy: TracedReferenceTest_ConstructFromLocal_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_ConstructFromLocal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_ConstructFromLocal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_ConstructFromLocal_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_ = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref_,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ref_.base.base.base.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            53,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_56f6(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            54,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_ConstructFromLocal_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_ConstructFromLocal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_ConstructFromLocal_Test_test_info_() {
    *TracedReferenceTest_ConstructFromLocal_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f1bc);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstructFromLocal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                45,
            ),
            unique_ptr_f1bc::release({
                *t_4.p() = make_unique_d58b();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_ConstructFromLocal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_Reset_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_Reset_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_Reset_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_Reset_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_Reset_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_Reset_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_Reset_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_Reset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_Reset_Test_VTABLE: rt::Const<(rt::VTable<TracedReferenceTest_Reset_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedReferenceTest_Reset_Test_vtable {
            destroy: TracedReferenceTest_Reset_Test::dtor,
            delete: |p0| unsafe {
                TracedReferenceTest_Reset_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TracedReferenceTest_Reset_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TracedReferenceTest_Reset_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_ = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref_,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ref_.base.base.base.IsEmpty()),
                    expected_result: false,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            66,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_56f6(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            67,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            TracedReferenceBase::Reset(&raw mut ref_.base.base);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ref_.base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            69,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_3244(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_,
                    &raw const local,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            70,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_Reset_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_Reset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_Reset_Test_test_info_() {
    *TracedReferenceTest_Reset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a28b);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Reset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                58,
            ),
            unique_ptr_a28b::release({
                *t_4.p() = make_unique_4b04();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_Reset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_Copy_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_Copy_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_Copy_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_Copy_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_Copy_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_Copy_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_Copy_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_Copy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_Copy_Test_VTABLE: rt::Const<(rt::VTable<TracedReferenceTest_Copy_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedReferenceTest_Copy_Test_vtable {
            destroy: TracedReferenceTest_Copy_Test::dtor,
            delete: |p0| unsafe {
                TracedReferenceTest_Copy_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TracedReferenceTest_Copy_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TracedReferenceTest_Copy_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_ = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref_,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let mut ref_copy1 = rt::room!(TracedReference_Object);
            TracedReference_Object::v8_ctor_TracedReference_Object_ref_44ebd(&raw mut ref_copy1, &raw const ref_);
            let mut ref_copy2 = rt::room!(TracedReference_Object);
            TracedReference_Object::v8_ctor_TracedReference_Object_ref_44ebd(&raw mut ref_copy2, &raw const ref_);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_56f6(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            84,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_56f6(
                    &raw mut gtest_ar,
                    c"ref_copy1".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_copy1,
                    &raw const local,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            85,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_56f6(
                    &raw mut gtest_ar,
                    c"ref_copy2".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_copy2,
                    &raw const local,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            86,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_Copy_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_Copy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_Copy_Test_test_info_() {
    *TracedReferenceTest_Copy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d3d9);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Copy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                74,
            ),
            unique_ptr_d3d9::release({
                *t_4.p() = make_unique_f873();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_Copy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_CopyHeterogenous_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_CopyHeterogenous_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_CopyHeterogenous_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_CopyHeterogenous_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_CopyHeterogenous_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_CopyHeterogenous_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_CopyHeterogenous_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_CopyHeterogenous_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_CopyHeterogenous_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_CopyHeterogenous_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_CopyHeterogenous_Test_vtable {
        destroy: TracedReferenceTest_CopyHeterogenous_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_CopyHeterogenous_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_CopyHeterogenous_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_CopyHeterogenous_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_ = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref_,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let mut ref_copy1 = rt::room!(TracedReference_Value);
            TracedReference_Value::ctor_Object_253(&raw mut ref_copy1, &raw const ref_);
            let mut ref_copy2 = rt::room!(TracedReference_Value);
            TracedReference_Value::ctor_Object_253(&raw mut ref_copy2, &raw const ref_);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_56f6(
                    &raw mut gtest_ar,
                    c"ref".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            100,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_8550(
                    &raw mut gtest_ar,
                    c"ref_copy1".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_copy1,
                    &raw const local,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            101,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_8550(
                    &raw mut gtest_ar,
                    c"ref_copy2".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_copy2,
                    &raw const local,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            102,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_CopyHeterogenous_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_CopyHeterogenous_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_CopyHeterogenous_Test_test_info_() {
    *TracedReferenceTest_CopyHeterogenous_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9b6b_89b6b);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CopyHeterogenous".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                90,
            ),
            __Cr_unique_ptr_9b6b_89b6b::release({
                *t_4.p() = make_unique_fcc4();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_CopyHeterogenous_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_Move_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_Move_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_Move_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_Move_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_Move_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_Move_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_Move_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_Move_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_Move_Test_VTABLE: rt::Const<(rt::VTable<TracedReferenceTest_Move_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracedReferenceTest_Move_Test_vtable {
            destroy: TracedReferenceTest_Move_Test::dtor,
            delete: |p0| unsafe {
                TracedReferenceTest_Move_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: TracedReferenceTest_Move_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl TracedReferenceTest_Move_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_ = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref_,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let mut ref_moved1 = rt::room!(TracedReference_Object);
            TracedReference_Object::v8_ctor_TracedReference_Object_ref_266b2(&raw mut ref_moved1, &raw mut ref_);
            let mut ref_moved2 = rt::room!(TracedReference_Object);
            TracedReference_Object::v8_ctor_TracedReference_Object_ref_266b2(&raw mut ref_moved2, &raw mut ref_moved1);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ref_.base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            116,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ref_moved1.base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, string);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            117,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref_moved1.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_56f6(
                    &raw mut gtest_ar,
                    c"ref_moved2".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_moved2,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            118,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_Move_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_Move_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_Move_Test_test_info_() {
    *TracedReferenceTest_Move_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8dd4);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Move".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_8dd4::release({
                *t_4.p() = make_unique_0b17();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_Move_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_MoveHeterogenous_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_MoveHeterogenous_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_MoveHeterogenous_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_MoveHeterogenous_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_MoveHeterogenous_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_MoveHeterogenous_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_MoveHeterogenous_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_MoveHeterogenous_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_MoveHeterogenous_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_MoveHeterogenous_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_MoveHeterogenous_Test_vtable {
        destroy: TracedReferenceTest_MoveHeterogenous_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_MoveHeterogenous_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_MoveHeterogenous_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_MoveHeterogenous_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref1 = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref1,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let mut ref_moved1 = rt::room!(TracedReference_Value);
            TracedReference_Value::ctor_Object(&raw mut ref_moved1, &raw mut ref1);
            let mut ref2 = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref2,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let mut ref_moved2 = rt::room!(TracedReference_Object);
            TracedReference_Object::v8_ctor_TracedReference_Object_ref_266b2(&raw mut ref_moved2, &raw mut ref2);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ref1.base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            133,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref1.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_8550(
                    &raw mut gtest_ar,
                    c"ref_moved1".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_moved1,
                    &raw const local,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            134,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ref2.base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            135,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref2.IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_56f6(
                    &raw mut gtest_ar,
                    c"ref_moved2".as_ptr(),
                    c"local".as_ptr(),
                    &raw const ref_moved2,
                    &raw const local,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            136,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_MoveHeterogenous_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_MoveHeterogenous_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_MoveHeterogenous_Test_test_info_() {
    *TracedReferenceTest_MoveHeterogenous_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7a24);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveHeterogenous".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    122,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                122,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                122,
            ),
            unique_ptr_7a24::release({
                *t_4.p() = make_unique_fc55();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_MoveHeterogenous_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_Equality_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_Equality_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_Equality_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_Equality_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_Equality_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_Equality_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_Equality_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_Equality_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_Equality_Test_VTABLE: rt::Const<
    (rt::VTable<TracedReferenceTest_Equality_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_Equality_Test_vtable {
        destroy: TracedReferenceTest_Equality_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_Equality_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_Equality_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_Equality_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local1 = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref1 = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref1,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local1,
            );
            let mut ref2 = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref2,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local1,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_2fc3(
                    &raw mut gtest_ar,
                    c"ref1".as_ptr(),
                    c"ref2".as_ptr(),
                    &raw const ref1,
                    &raw const ref2,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            149,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_2fc3(
                    &raw mut gtest_ar,
                    c"ref2".as_ptr(),
                    c"ref1".as_ptr(),
                    &raw const ref2,
                    &raw const ref1,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            150,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            let local2 = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref3 = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref3,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local2,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_6b3b(
                    &raw mut gtest_ar,
                    c"ref2".as_ptr(),
                    c"ref3".as_ptr(),
                    &raw const ref2,
                    &raw const ref3,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            154,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_6b3b(
                    &raw mut gtest_ar,
                    c"ref3".as_ptr(),
                    c"ref2".as_ptr(),
                    &raw const ref3,
                    &raw const ref2,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_Equality_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_Equality_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_Equality_Test_test_info_() {
    *TracedReferenceTest_Equality_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e60);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Equality".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    140,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                140,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                140,
            ),
            unique_ptr_6e60::release({
                *t_4.p() = make_unique_d07e();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_Equality_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_EqualityHeterogenous_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_EqualityHeterogenous_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_EqualityHeterogenous_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_EqualityHeterogenous_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_EqualityHeterogenous_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_EqualityHeterogenous_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_EqualityHeterogenous_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_EqualityHeterogenous_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_EqualityHeterogenous_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_EqualityHeterogenous_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_EqualityHeterogenous_Test_vtable {
        destroy: TracedReferenceTest_EqualityHeterogenous_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_EqualityHeterogenous_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_EqualityHeterogenous_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_EqualityHeterogenous_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local1 = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref1 = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref1,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local1,
            );
            let mut ref2 = rt::room!(TracedReference_Value);
            TracedReference_Value::ctor_Object_Isolate_ptr(
                &raw mut ref2,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local1,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_fae2(
                    &raw mut gtest_ar,
                    c"ref1".as_ptr(),
                    c"ref2".as_ptr(),
                    &raw const ref1,
                    &raw const ref2,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            168,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_4524(
                    &raw mut gtest_ar,
                    c"ref2".as_ptr(),
                    c"ref1".as_ptr(),
                    &raw const ref2,
                    &raw const ref1,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            169,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            let local2 = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref3 = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut ref3,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local2,
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_1485(
                    &raw mut gtest_ar,
                    c"ref2".as_ptr(),
                    c"ref3".as_ptr(),
                    &raw const ref2,
                    &raw const ref3,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_7, Message);
                        rt::temp!(t_9, AssertHelper);
                        Message::ctor(t_7.p());
                        let a_8 = t_7.live() as *const Message;
                        AssertHelper::ctor(
                            t_9.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            173,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperNE_ce8c(
                    &raw mut gtest_ar,
                    c"ref3".as_ptr(),
                    c"ref2".as_ptr(),
                    &raw const ref3,
                    &raw const ref2,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_10, Message);
                        rt::temp!(t_12, AssertHelper);
                        Message::ctor(t_10.p());
                        let a_11 = t_10.live() as *const Message;
                        AssertHelper::ctor(
                            t_12.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            174,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_EqualityHeterogenous_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_EqualityHeterogenous_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_EqualityHeterogenous_Test_test_info_() {
    *TracedReferenceTest_EqualityHeterogenous_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e388);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EqualityHeterogenous".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                159,
            ),
            unique_ptr_e388::release({
                *t_4.p() = make_unique_0f29();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_EqualityHeterogenous_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

// Must be used on stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitorForTesting {
    pub base: JSVisitor,
    pub expected_object_: Local_Object,
    pub visit_count_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitorForTesting_vtable {
    pub destroy: unsafe fn(*mut JSVisitorForTesting),
    pub delete: unsafe fn(*mut JSVisitorForTesting),
    pub RegisterWeakCallback: unsafe fn(
        *mut JSVisitorForTesting,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const JSVisitorForTesting) -> bool,
    pub Visit: unsafe fn(*mut JSVisitorForTesting, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut JSVisitorForTesting, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut JSVisitorForTesting, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut JSVisitorForTesting,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub Visit_2: unsafe fn(*mut JSVisitorForTesting, *const TracedReferenceBase),
}

pub static JSVisitorForTesting_VTABLE: rt::Const<(rt::VTable<JSVisitorForTesting_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSVisitorForTesting_vtable {
            destroy: JSVisitorForTesting::dtor,
            delete: |p0| unsafe {
                JSVisitorForTesting::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0 as *mut Visitor, p1, p2) },
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: |p0, p1, p2| unsafe { Visitor::Visit(p0 as *mut Visitor, p1, p2) },
            VisitWeak: |p0, p1, p2, p3, p4| unsafe { Visitor::VisitWeak(p0 as *mut Visitor, p1, p2, p3, p4) },
            VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0 as *mut Visitor, p1, p2, p3) },
            VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
                Visitor::VisitWeakContainer(p0 as *mut Visitor, p1, p2, p3, p4, p5)
            },
            HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
            Visit_2: JSVisitorForTesting::Visit,
        },
    },));

impl JSVisitorForTesting {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSVisitor::dtor(this as *mut JSVisitor); }

    #[inline]
    pub unsafe fn new(expected_object: Local_Object) -> Self {
        let mut this = Self {
            base: JSVisitor::new(VisitorFactory::CreateKey()),
            expected_object_: expected_object,
            visit_count_: 0,
        };
        this.base.base.vptr = &raw const JSVisitorForTesting_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, ref_: *const TracedReferenceBase) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_TracedReferenceBase_Local_Object(
                &raw mut gtest_ar,
                c"ref".as_ptr(),
                c"expected_object_".as_ptr(),
                ref_,
                &raw const (*this).expected_object_,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        (*this).visit_count_ = (*this).visit_count_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn visit_count(this: *const Self) -> usize { (*this).visit_count_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_TracedReferenceTrace_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_TracedReferenceTrace_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_TracedReferenceTrace_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_TracedReferenceTrace_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_TracedReferenceTrace_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_TracedReferenceTrace_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_TracedReferenceTrace_Test),
    pub Setup: unsafe fn(*mut TracedReferenceTest_TracedReferenceTrace_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_TracedReferenceTrace_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_TracedReferenceTrace_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_TracedReferenceTrace_Test_vtable {
        destroy: TracedReferenceTest_TracedReferenceTrace_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_TracedReferenceTrace_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_TracedReferenceTrace_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_TracedReferenceTrace_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut js_member = rt::room!(TracedReference_Object);
            TracedReference_Object::ctor_Object(
                &raw mut js_member,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let mut visitor = JSVisitorForTesting::new(local);
            // Cast to cppgc::Visitor to ensure that we dispatch through the base
            // visitor and use traits.
            Visitor::Trace_TracedReference_Object(&raw mut visitor.base.base, &raw const js_member);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"visitor.visit_count()".as_ptr(),
                    &1,
                    &JSVisitorForTesting::visit_count(&raw const visitor),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            213,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_TracedReferenceTrace_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_TracedReferenceTrace_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_TracedReferenceTrace_Test_test_info_() {
    *TracedReferenceTest_TracedReferenceTrace_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0640);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TracedReferenceTrace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    201,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                201,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                201,
            ),
            unique_ptr_0640::release({
                *t_4.p() = make_unique_beb6();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_TracedReferenceTrace_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_NoWriteBarrierOnConstruction_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_NoWriteBarrierOnConstruction_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_NoWriteBarrierOnConstruction_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_NoWriteBarrierOnConstruction_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_NoWriteBarrierOnConstruction_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_NoWriteBarrierOnConstruction_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_NoWriteBarrierOnConstruction_Test),
    pub Setup: unsafe fn(
        *mut TracedReferenceTest_NoWriteBarrierOnConstruction_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_NoWriteBarrierOnConstruction_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_NoWriteBarrierOnConstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_NoWriteBarrierOnConstruction_Test_vtable {
        destroy: TracedReferenceTest_NoWriteBarrierOnConstruction_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_NoWriteBarrierOnConstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_NoWriteBarrierOnConstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_NoWriteBarrierOnConstruction_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::testing_op_shl_i8_array_i8_array_ref_132_642cf(
                    t_1.live(),
                    c"Write barrier tests require incremental marking".as_ptr() as *const [i8; 48],
                ) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    219,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            let state =
                MarkingState::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            231,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            let mut ref_ = make_unique_e337(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let _ref = rt::guard(&raw mut ref_);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            236,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_NoWriteBarrierOnConstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_NoWriteBarrierOnConstruction_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_NoWriteBarrierOnConstruction_Test_test_info_() {
    *TracedReferenceTest_NoWriteBarrierOnConstruction_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a33b);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoWriteBarrierOnConstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    217,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                217,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                217,
            ),
            unique_ptr_a33b::release({
                *t_4.p() = make_unique_4c53();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_NoWriteBarrierOnConstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnHeapReset_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnHeapReset_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapReset_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapReset_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapReset_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapReset_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapReset_Test),
    pub Setup:
        unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapReset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_WriteBarrierForOnHeapReset_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_WriteBarrierForOnHeapReset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_WriteBarrierForOnHeapReset_Test_vtable {
        destroy: TracedReferenceTest_WriteBarrierForOnHeapReset_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_WriteBarrierForOnHeapReset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_WriteBarrierForOnHeapReset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_WriteBarrierForOnHeapReset_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::testing_op_shl_i8_array_i8_array_ref_132_642cf(
                    t_1.live(),
                    c"Write barrier tests require incremental marking".as_ptr() as *const [i8; 48],
                ) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    242,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_ = make_unique_TracedReference_Object_0();
            let _ref = rt::guard(&raw mut ref_);
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            let state =
                MarkingState::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            255,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            TracedReference_Object::Reset_Object(
                ref_.op_arrow(),
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const local,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            258,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_WriteBarrierForOnHeapReset_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_WriteBarrierForOnHeapReset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_WriteBarrierForOnHeapReset_Test_test_info_() {
    *TracedReferenceTest_WriteBarrierForOnHeapReset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9c04);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierForOnHeapReset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    240,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                240,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                240,
            ),
            unique_ptr_9c04::release({
                *t_4.p() = make_unique_fdda();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_WriteBarrierForOnHeapReset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnStackReset_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnStackReset_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackReset_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackReset_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackReset_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackReset_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackReset_Test),
    pub Setup:
        unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackReset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_WriteBarrierForOnStackReset_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_WriteBarrierForOnStackReset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_WriteBarrierForOnStackReset_Test_vtable {
        destroy: TracedReferenceTest_WriteBarrierForOnStackReset_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_WriteBarrierForOnStackReset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_WriteBarrierForOnStackReset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_WriteBarrierForOnStackReset_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::testing_op_shl_i8_array_i8_array_ref_132_642cf(
                    t_1.live(),
                    c"Write barrier tests require incremental marking".as_ptr() as *const [i8; 48],
                ) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    264,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_ = TracedReference_Object::new();
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            let state =
                MarkingState::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            277,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            TracedReference_Object::Reset_Object(
                &raw mut ref_,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const local,
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            280,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_WriteBarrierForOnStackReset_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_WriteBarrierForOnStackReset_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_WriteBarrierForOnStackReset_Test_test_info_() {
    *TracedReferenceTest_WriteBarrierForOnStackReset_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b807);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierForOnStackReset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    262,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                262,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                262,
            ),
            unique_ptr_b807::release({
                *t_4.p() = make_unique_b4f3();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_WriteBarrierForOnStackReset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierOnHeapCopy_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierOnHeapCopy_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_WriteBarrierOnHeapCopy_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_WriteBarrierOnHeapCopy_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_WriteBarrierOnHeapCopy_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_WriteBarrierOnHeapCopy_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_WriteBarrierOnHeapCopy_Test),
    pub Setup:
        unsafe fn(*mut TracedReferenceTest_WriteBarrierOnHeapCopy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_WriteBarrierOnHeapCopy_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_WriteBarrierOnHeapCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_WriteBarrierOnHeapCopy_Test_vtable {
        destroy: TracedReferenceTest_WriteBarrierOnHeapCopy_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_WriteBarrierOnHeapCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_WriteBarrierOnHeapCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_WriteBarrierOnHeapCopy_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::testing_op_shl_i8_array_i8_array_ref_132_642cf(
                    t_1.live(),
                    c"Write barrier tests require incremental marking".as_ptr() as *const [i8; 48],
                ) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    286,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_from = make_unique_e337(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let _ref_from = rt::guard(&raw mut ref_from);
            let mut ref_to = make_unique_TracedReference_Object_0();
            let _ref_to = rt::guard(&raw mut ref_to);
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            let state =
                MarkingState::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            301,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            TracedReference_Object::v8_op_assign_TracedReference_Object_ref_4a270(
                ref_to.op_deref_TracedReference_Object_ptr_0(),
                ref_from.op_deref_TracedReference_Object_ptr_0(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!(*ref_from.op_arrow()).base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            303,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!ref_from->IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, string);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            305,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_WriteBarrierOnHeapCopy_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_WriteBarrierOnHeapCopy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_WriteBarrierOnHeapCopy_Test_test_info_() {
    *TracedReferenceTest_WriteBarrierOnHeapCopy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dfb7);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierOnHeapCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_dfb7::release({
                *t_4.p() = make_unique_39c9();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_WriteBarrierOnHeapCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnStackCopy_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnStackCopy_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackCopy_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackCopy_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackCopy_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackCopy_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackCopy_Test),
    pub Setup:
        unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackCopy_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_WriteBarrierForOnStackCopy_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_WriteBarrierForOnStackCopy_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_WriteBarrierForOnStackCopy_Test_vtable {
        destroy: TracedReferenceTest_WriteBarrierForOnStackCopy_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_WriteBarrierForOnStackCopy_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_WriteBarrierForOnStackCopy_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_WriteBarrierForOnStackCopy_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::testing_op_shl_i8_array_i8_array_ref_132_642cf(
                    t_1.live(),
                    c"Write barrier tests require incremental marking".as_ptr() as *const [i8; 48],
                ) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    311,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_from = make_unique_e337(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let _ref_from = rt::guard(&raw mut ref_from);
            let mut ref_to = TracedReference_Object::new();
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            let state =
                MarkingState::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            326,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            TracedReference_Object::v8_op_assign_TracedReference_Object_ref_4a270(
                &raw mut ref_to,
                ref_from.op_deref_TracedReference_Object_ptr_0(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!(*ref_from.op_arrow()).base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            328,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"!ref_from->IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, string);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            330,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_WriteBarrierForOnStackCopy_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_WriteBarrierForOnStackCopy_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_WriteBarrierForOnStackCopy_Test_test_info_() {
    *TracedReferenceTest_WriteBarrierForOnStackCopy_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c69c);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierForOnStackCopy".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                309,
            ),
            unique_ptr_c69c::release({
                *t_4.p() = make_unique_2c42();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_WriteBarrierForOnStackCopy_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnHeapMove_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnHeapMove_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapMove_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapMove_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapMove_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapMove_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapMove_Test),
    pub Setup:
        unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnHeapMove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_WriteBarrierForOnHeapMove_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_WriteBarrierForOnHeapMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_WriteBarrierForOnHeapMove_Test_vtable {
        destroy: TracedReferenceTest_WriteBarrierForOnHeapMove_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_WriteBarrierForOnHeapMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_WriteBarrierForOnHeapMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_WriteBarrierForOnHeapMove_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::testing_op_shl_i8_array_i8_array_ref_132_642cf(
                    t_1.live(),
                    c"Write barrier tests require incremental marking".as_ptr() as *const [i8; 48],
                ) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    336,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_from = make_unique_e337(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let _ref_from = rt::guard(&raw mut ref_from);
            let mut ref_to = make_unique_TracedReference_Object_0();
            let _ref_to = rt::guard(&raw mut ref_to);
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            let state =
                MarkingState::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            351,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            TracedReference_Object::v8_op_assign_TracedReference_Object_ref_21268(
                ref_to.op_deref_TracedReference_Object_ptr_0(),
                ref_from.op_deref_TracedReference_Object_ptr_0(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0((*ref_from.op_arrow()).base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            353,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref_from->IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, string);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            355,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_WriteBarrierForOnHeapMove_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_WriteBarrierForOnHeapMove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_WriteBarrierForOnHeapMove_Test_test_info_() {
    *TracedReferenceTest_WriteBarrierForOnHeapMove_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f09e);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierForOnHeapMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    334,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                334,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                334,
            ),
            unique_ptr_f09e::release({
                *t_4.p() = __Cr_make_unique_0a69_712_40a69();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_WriteBarrierForOnHeapMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnStackMove_Test {
    pub base: TestWithHeapInternals,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceTest_WriteBarrierForOnStackMove_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackMove_Test),
    pub delete: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackMove_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackMove_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackMove_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackMove_Test),
    pub Setup:
        unsafe fn(*mut TracedReferenceTest_WriteBarrierForOnStackMove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceTest_WriteBarrierForOnStackMove_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceTest_WriteBarrierForOnStackMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceTest_WriteBarrierForOnStackMove_Test_vtable {
        destroy: TracedReferenceTest_WriteBarrierForOnStackMove_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceTest_WriteBarrierForOnStackMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceTest_WriteBarrierForOnStackMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceTest_WriteBarrierForOnStackMove_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = Message::testing_op_shl_i8_array_i8_array_ref_132_642cf(
                    t_1.live(),
                    c"Write barrier tests require incremental marking".as_ptr() as *const [i8; 48],
                ) as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kSkip,
                    c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                    361,
                    rt::EMPTY.as_ptr(),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
        let context = Context::New(
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            std::ptr::null_mut::<ExtensionConfiguration>(),
            MaybeLocal_ObjectTemplate::new(),
            MaybeLocal_Value::new(),
            DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<MicrotaskQueue>(),
            DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
        );
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(&raw mut context_scope, context);
        let _context_scope = rt::guard(&raw mut context_scope);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            let local = Local_Object::New_Local_Object(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
            let mut ref_from = make_unique_e337(
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                local,
            );
            let _ref_from = rt::guard(&raw mut ref_from);
            let mut ref_to = TracedReference_Object::new();
            TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, true);
            let state =
                MarkingState::new(WithIsolateScopeMixin_0583::i_isolate(this as *const WithIsolateScopeMixin_0583));
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, string);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            376,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                    return;
                }
            }
            TracedReference_Object::v8_op_assign_TracedReference_Object_ref_21268(
                &raw mut ref_to,
                ref_from.op_deref_TracedReference_Object_ptr_0(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0((*ref_from.op_arrow()).base.base.base.IsEmpty()),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_11, string);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_10.p(),
                            TestPartResult::kFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            378,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_11.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ref_from->IsEmpty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_11.live()
                            }),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                    return;
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        state.base.IsUnmarked(Cast_HeapObject_JSReceiver_Tagged(
                            Utils::OpenDirectHandle_Object_ptr(Local_Object::op_deref(&raw const local), false)
                                .op_deref(),
                            SourceLocation::CurrentIfDebug(),
                        )),
                    ),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_15, string);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            string_view {
                                __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                                __size_: 63,
                            },
                            380,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_15.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"state.IsUnmarked(Cast<HeapObject>(*Utils::OpenDirectHandle(*local)))".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_15.live()
                            }),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeapInternals::ctor(this as *mut TestWithHeapInternals);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceTest_WriteBarrierForOnStackMove_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceTest_WriteBarrierForOnStackMove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceTest_WriteBarrierForOnStackMove_Test_test_info_() {
    *TracedReferenceTest_WriteBarrierForOnStackMove_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7e51);
        string::ctor_0(t_1.p(), c"TracedReferenceTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteBarrierForOnStackMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    359,
                );
                t_2.live()
            },
            GetTypeId_TestWithHeapInternals(),
            SuiteApiResolver_TestWithHeapInternals::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                359,
            ),
            SuiteApiResolver_TestWithHeapInternals::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                359,
            ),
            unique_ptr_7e51::release({
                *t_4.p() = make_unique_4d0f();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceTest_WriteBarrierForOnStackMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeapInternals::dtor(this as *mut TestWithHeapInternals); }
}

// A garbage-collected object that resets its own TracedReference from a
// pre-finalizer. Blink reaches the same shape via
// DOMTimer::Dispose() -> ScheduledAction::Dispose().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResettingPreFinalizer {
    pub ref_: TracedReference_Object,
}

impl ResettingPreFinalizer {
    #[inline]
    pub unsafe fn InvokePreFinalizer(liveness_broker: *const LivenessBroker, object: *mut rt::c_void) -> bool {
        let self_ = object as *mut Self;
        if LivenessBroker::IsHeapObjectAlive_ResettingPreFinalizer(liveness_broker, self_) {
            return false;
        }
        Self::Dispose(self_);
        true
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, object: Local_Object) {
        PrefinalizerRegistration::ctor(
            this as *mut PrefinalizerRegistration,
            this as *mut rt::c_void,
            Some(Self::InvokePreFinalizer),
        );
        TracedReference_Object::ctor_Object(&raw mut (*this).ref_, isolate, object);
    }

    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {
        Visitor::Trace_TracedReference_Object(visitor, &raw const (*this).ref_);
    }

    #[inline]
    pub unsafe fn Dispose(this: *mut Self) { TracedReferenceBase::Reset(&raw mut (*this).ref_.base.base); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test {
    pub base: UnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test),
    pub delete: unsafe fn(*mut TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test),
    pub SetUp: unsafe fn(*mut TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test),
    pub TearDown: unsafe fn(*mut TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test),
    pub TestBody: unsafe fn(*mut TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test),
    pub Setup: unsafe fn(
        *mut TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test_vtable {
        destroy: TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test::dtor,
        delete: |p0| unsafe {
            TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Settle the heap first so that the node allocated below is the only traced
        // node dying in the next GC, and hence would become the free list head.
        UnifiedHeapTest::CollectGarbageWithoutEmbedderStack(this as *mut UnifiedHeapTest, heap_sweeping_type::kAtomic);
        {
            let _handles = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            )));
            // Deliberately not rooted: it must be dead by the next GC.
            MakeGarbageCollected_c17e(
                UnifiedHeapTest::allocation_handle(this as *mut UnifiedHeapTest),
                &mut WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &mut Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                )),
            );
        }
        UnifiedHeapTest::CollectGarbageWithoutEmbedderStack(this as *mut UnifiedHeapTest, heap_sweeping_type::kAtomic);
        let _handles_2 = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let first = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        let second = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Local_Object::op_ne_Object(
                    &raw const first,
                    &raw const second,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        string_view {
                            __data_: c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            __size_: 63,
                        },
                        435,
                        string::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"first != second".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let mut ref1 = rt::room!(TracedReference_Object);
        TracedReference_Object::ctor_Object(
            &raw mut ref1,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            first,
        );
        let mut ref2 = rt::room!(TracedReference_Object);
        TracedReference_Object::ctor_Object(
            &raw mut ref2,
            WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
            ),
            second,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_56f6(
                &raw mut gtest_ar,
                c"ref1".as_ptr(),
                c"first".as_ptr(),
                &raw const ref1,
                &raw const first,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_6b3b(&raw mut gtest_ar, c"ref1".as_ptr(), c"ref2".as_ptr(), &raw const ref1, &raw const ref2);
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                        443,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapTest::ctor(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test_test_info_() {
    *TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f8a);
        string::ctor_0(t_1.p(), c"TracedReferencePreFinalizerTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PreFinalizerResetDoesNotDoubleFreeNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    418,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                418,
            ),
            SuiteApiResolver_UnifiedHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                418,
            ),
            unique_ptr_9f8a::release({
                *t_4.p() = make_unique_5439();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferencePreFinalizerTest_PreFinalizerResetDoesNotDoubleFreeNode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapTest::dtor(this as *mut UnifiedHeapTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerThread {
    pub base: Thread,
    pub visitor_: *mut Visitor,
    pub refs_: *const vector_TracedReference_Object,
    pub stop_: *mut atomic_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkerThread_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkerThread),
    pub delete: unsafe fn(*mut ConcurrentMarkerThread),
    pub Run: unsafe fn(*mut ConcurrentMarkerThread),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ConcurrentMarkerThread),
    pub Dispatch: unsafe fn(*mut ConcurrentMarkerThread),
}

impl rt::Destroy for ConcurrentMarkerThread {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConcurrentMarkerThread) { ConcurrentMarkerThread::dtor(this) }
}

pub static ConcurrentMarkerThread_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkerThread_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkerThread_vtable {
            destroy: ConcurrentMarkerThread::dtor,
            delete: |p0| unsafe {
                ConcurrentMarkerThread::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: ConcurrentMarkerThread::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
        },
    },));

impl ConcurrentMarkerThread {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Thread::dtor(this as *mut Thread); }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        visitor: *mut Visitor,
        refs: *const vector_TracedReference_Object,
        stop: *mut atomic_bool,
    ) {
        Thread::ctor(this as *mut Thread, &Thread_Options::new_i8_ptr_i32(c"ConcurrentMarkerThread".as_ptr(), 0));
        (*this).base.vptr = &raw const ConcurrentMarkerThread_VTABLE.0.0.slots as *const rt::Table;
        (*this).visitor_ = visitor;
        (*this).refs_ = refs;
        (*this).stop_ = stop;
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        while !__atomic_base_bool_0::load((*this).stop_ as *const __atomic_base_bool_0, memory_order_relaxed) {
            let range_1: *const vector_TracedReference_Object = (*this).refs_;
            for ref_ in rt::each(
                vector_TracedReference_Object::begin_const(range_1).__i_,
                vector_TracedReference_Object::end_const(range_1).__i_,
            ) {
                Visitor::Trace_TracedReference_Object((*this).visitor_, ref_);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceUnifiedHeapTest_Regress40059554_Test {
    pub base: UnifiedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReferenceUnifiedHeapTest_Regress40059554_Test_vtable {
    pub destroy: unsafe fn(*mut TracedReferenceUnifiedHeapTest_Regress40059554_Test),
    pub delete: unsafe fn(*mut TracedReferenceUnifiedHeapTest_Regress40059554_Test),
    pub SetUp: unsafe fn(*mut TracedReferenceUnifiedHeapTest_Regress40059554_Test),
    pub TearDown: unsafe fn(*mut TracedReferenceUnifiedHeapTest_Regress40059554_Test),
    pub TestBody: unsafe fn(*mut TracedReferenceUnifiedHeapTest_Regress40059554_Test),
    pub Setup:
        unsafe fn(*mut TracedReferenceUnifiedHeapTest_Regress40059554_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TracedReferenceUnifiedHeapTest_Regress40059554_Test_VTABLE: rt::Const<(
    rt::VTable<TracedReferenceUnifiedHeapTest_Regress40059554_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TracedReferenceUnifiedHeapTest_Regress40059554_Test_vtable {
        destroy: TracedReferenceUnifiedHeapTest_Regress40059554_Test::dtor,
        delete: |p0| unsafe {
            TracedReferenceUnifiedHeapTest_Regress40059554_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TracedReferenceUnifiedHeapTest_Regress40059554_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TracedReferenceUnifiedHeapTest_Regress40059554_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test: https://crbug.com/40059554
        if !(*v8_flags.p()).incremental_marking.to_bool() {
            return;
        }
        let _scope = rt::scoped(HandleScope::new(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        )));
        let obj = Object::New(WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
            this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
        ));
        let mut refs = rt::room!(vector_TracedReference_Object);
        vector_TracedReference_Object::ctor(
            &raw mut refs,
            TracedReferenceUnifiedHeapTest_Regress40059554_Test_TestBody_kNumHandles,
        );
        let _refs = rt::guard(&raw mut refs);
        // Populate TracedNodeBlock free lists with zapped nodes.
        for ref_ in rt::each(
            vector_TracedReference_Object::begin(&raw mut refs).__i_,
            vector_TracedReference_Object::end(&raw mut refs).__i_,
        ) {
            TracedReference_Object::Reset_Object(
                ref_,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const obj,
            );
        }
        for ref_ in rt::each(
            vector_TracedReference_Object::begin(&raw mut refs).__i_,
            vector_TracedReference_Object::end(&raw mut refs).__i_,
        ) {
            TracedReferenceBase::Reset(&raw mut (*ref_).base.base);
        }
        TestWithHeapInternals::SimulateIncrementalMarking(this as *mut TestWithHeapInternals, false);
        let mut stop = atomic_bool::new_bool(false);
        rt::large!(marker_thread, ConcurrentMarkerThread);
        ConcurrentMarkerThread::ctor(
            marker_thread,
            MarkerBase::Visitor(HeapBase::marker(CppHeap::AsBase(UnifiedHeapTest::cpp_heap(
                this as *const UnifiedHeapTest,
            )))),
            &raw const refs,
            &raw mut stop,
        );
        let _marker_thread = rt::guard(marker_thread);
        rt::check!(Thread::Start(marker_thread as *mut Thread), V8_Fatal, c"marker_thread.Start()");
        // Create new references while the concurrent marker is already active. This
        // stress-tests the publication of the new traced handle's node.
        for ref_ in rt::each(
            vector_TracedReference_Object::begin(&raw mut refs).__i_,
            vector_TracedReference_Object::end(&raw mut refs).__i_,
        ) {
            TracedReference_Object::Reset_Object(
                ref_,
                WithIsolateMixin_WithCppHeap_TestWithPlatform::v8_isolate(
                    this as *const WithIsolateMixin_WithCppHeap_TestWithPlatform,
                ),
                &raw const obj,
            );
        }
        // Anything below this point is just cleanup. The crash would have already
        // ocurred before the concurrent thread is stopped.
        __atomic_base_bool_0::store(&raw mut stop.base, true, memory_order_relaxed);
        Thread::Join(marker_thread as *mut Thread);
        for ref_ in rt::each(
            vector_TracedReference_Object::begin(&raw mut refs).__i_,
            vector_TracedReference_Object::end(&raw mut refs).__i_,
        ) {
            TracedReferenceBase::Reset(&raw mut (*ref_).base.base);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        UnifiedHeapTest::ctor(this as *mut UnifiedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const TracedReferenceUnifiedHeapTest_Regress40059554_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TracedReferenceUnifiedHeapTest_Regress40059554_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TracedReferenceUnifiedHeapTest_Regress40059554_Test_test_info_() {
    *TracedReferenceUnifiedHeapTest_Regress40059554_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a25f);
        string::ctor_0(t_1.p(), c"TracedReferenceUnifiedHeapTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Regress40059554".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    517,
                );
                t_2.live()
            },
            GetTypeId_UnifiedHeapTest(),
            SuiteApiResolver_UnifiedHeapTest::GetSetUpCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                517,
            ),
            SuiteApiResolver_UnifiedHeapTest::GetTearDownCaseOrSuite(
                c"../../test/unittests/heap/cppgc-js/traced-reference-unittest.cc".as_ptr(),
                517,
            ),
            unique_ptr_a25f::release({
                *t_4.p() = make_unique_0345();
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TracedReferenceUnifiedHeapTest_Regress40059554_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { UnifiedHeapTest::dtor(this as *mut UnifiedHeapTest); }
}

pub const TracedReferenceUnifiedHeapTest_Regress40059554_Test_TestBody_kNumHandles: usize = 8192;
