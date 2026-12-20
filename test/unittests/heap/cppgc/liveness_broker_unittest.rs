// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/liveness-broker-unittest.cc

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_0bf6, unique_ptr_cd31};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::test_::unittests::copies::include::cppgc::allocation::cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_43c5a;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestSupportingAllocationOnly;
use crate::test_::unittests::heap::cppgc::tests::{TestSupportingAllocationOnly, TestWithHeap};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test {
    pub base: TestSupportingAllocationOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test_vtable {
    pub destroy: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test),
    pub delete: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test),
    pub SetUp: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test),
    pub TearDown: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test),
    pub TestBody: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test),
    pub Setup: unsafe fn(
        *mut LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test_VTABLE: rt::Const<(
    rt::VTable<LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test_vtable {
        destroy: LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test::dtor,
        delete: |p0| unsafe {
            LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestSupportingAllocationOnly::ctor(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) =
            &raw const LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Regression test: http://crbug.com/661363.
        let object = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_43c5a(TestWithHeap::GetAllocationHandle(
            &raw const (*this).base.base,
        ));
        let header = HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object as *mut rt::c_void);
        let broker = LivenessBrokerFactory::Create();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapObjectHeader::TryMarkAtomic(header)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"header.TryMarkAtomic()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(
                    LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_31f26(&raw const broker, object),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        33,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"broker.IsHeapObjectAlive(object)".as_ptr(),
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
        let const_object = object as *const GCed;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_31f26(
                        &raw const broker,
                        const_object,
                    ),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"broker.IsHeapObjectAlive(const_object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }
}

pub static LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test_test_info_() {
    *LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cd31);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LivenessBrokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsHeapObjectAliveForConstPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            GetTypeId_TestSupportingAllocationOnly(),
            SuiteApiResolver::<TestSupportingAllocationOnly>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<TestSupportingAllocationOnly>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                27,
            ),
            unique_ptr_cd31::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test>>(
                    TestFactoryImpl::<LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test>::internal_new_8ec90(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LivenessBrokerTest_IsHeapObjectAliveForConstPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestSupportingAllocationOnly::dtor(this as *mut TestSupportingAllocationOnly);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTest_IsHeapObjectAliveNullptr_Test {
    pub base: TestSupportingAllocationOnly,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBrokerTest_IsHeapObjectAliveNullptr_Test_vtable {
    pub destroy: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveNullptr_Test),
    pub delete: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveNullptr_Test),
    pub SetUp: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveNullptr_Test),
    pub TearDown: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveNullptr_Test),
    pub TestBody: unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveNullptr_Test),
    pub Setup:
        unsafe fn(*mut LivenessBrokerTest_IsHeapObjectAliveNullptr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LivenessBrokerTest_IsHeapObjectAliveNullptr_Test_VTABLE: rt::Const<(
    rt::VTable<LivenessBrokerTest_IsHeapObjectAliveNullptr_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LivenessBrokerTest_IsHeapObjectAliveNullptr_Test_vtable {
        destroy: LivenessBrokerTest_IsHeapObjectAliveNullptr_Test::dtor,
        delete: |p0| unsafe {
            LivenessBrokerTest_IsHeapObjectAliveNullptr_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LivenessBrokerTest_IsHeapObjectAliveNullptr_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LivenessBrokerTest_IsHeapObjectAliveNullptr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestSupportingAllocationOnly::ctor(this as *mut TestSupportingAllocationOnly);
        *(this as *mut *const rt::Table) =
            &raw const LivenessBrokerTest_IsHeapObjectAliveNullptr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let object: *mut GCed = std::ptr::null_mut::<GCed>();
        let broker = LivenessBrokerFactory::Create();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_31f26(&raw const broker, object),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        41,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"broker.IsHeapObjectAlive(object)".as_ptr(),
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
    }
}

pub static LivenessBrokerTest_IsHeapObjectAliveNullptr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LivenessBrokerTest_IsHeapObjectAliveNullptr_Test_test_info_() {
    *LivenessBrokerTest_IsHeapObjectAliveNullptr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0bf6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LivenessBrokerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsHeapObjectAliveNullptr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            GetTypeId_TestSupportingAllocationOnly(),
            SuiteApiResolver::<TestSupportingAllocationOnly>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<TestSupportingAllocationOnly>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/liveness-broker-unittest.cc".as_ptr(),
                38,
            ),
            unique_ptr_0bf6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LivenessBrokerTest_IsHeapObjectAliveNullptr_Test>>(
                    TestFactoryImpl::<LivenessBrokerTest_IsHeapObjectAliveNullptr_Test>::internal_new_889d7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LivenessBrokerTest_IsHeapObjectAliveNullptr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestSupportingAllocationOnly::dtor(this as *mut TestSupportingAllocationOnly);
    }
}
