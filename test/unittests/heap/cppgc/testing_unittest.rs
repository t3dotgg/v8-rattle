// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/testing-unittest.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::heap::Heap;
use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::testing::{OverrideEmbedderStackStateScope, StandaloneTestingHeap};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_8ecc, unique_ptr_ae9d};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::include::cppgc::allocation::cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_51070;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_749ad, __Cr_source_location___impl_value_9730d,
    __Cr_source_location___impl_value_cab92,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestingTest;
use crate::test_::unittests::heap::cppgc::tests::TestWithHeap;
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
pub struct TestingTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTest_vtable {
    pub destroy: unsafe fn(*mut TestingTest),
    pub delete: unsafe fn(*mut TestingTest),
    pub SetUp: unsafe fn(*mut TestingTest),
    pub TearDown: unsafe fn(*mut TestingTest),
    pub TestBody: unsafe fn(*mut TestingTest),
    pub Setup: unsafe fn(*mut TestingTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestingTest_VTABLE: rt::Const<(rt::VTable<TestingTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestingTest_vtable {
        destroy: TestingTest::dtor,
        delete: |p0| unsafe {
            TestingTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestingTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const TestingTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test {
    pub base: TestingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test_vtable {
    pub destroy: unsafe fn(*mut TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test),
    pub delete: unsafe fn(*mut TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test),
    pub SetUp: unsafe fn(*mut TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test),
    pub TearDown: unsafe fn(*mut TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test),
    pub TestBody: unsafe fn(*mut TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test),
    pub Setup: unsafe fn(
        *mut TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test_VTABLE: rt::Const<(
    rt::VTable<TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test_vtable {
        destroy: TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test::dtor,
        delete: |p0| unsafe {
            TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        {
            let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_51070(Heap::GetAllocationHandle(
                TestWithHeap::GetHeap(&raw const (*this).base.base),
            ));
            rt::local!(weak, BasicPersistent<GCed, WeakPersistentPolicy>);
            BasicPersistent::<GCed, WeakPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_3b563(
                weak,
                gced,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_cab92.p() }),
            );
            let _weak = rt::guard(weak);
            crate::src::heap::cppgc_internal::heap::Heap::CollectGarbage(
                crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )),
                GCConfig::PreciseAtomicConfig(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(weak),
                    expected_result: false,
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
                                __data_: c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            32,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak".as_ptr(),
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
        }
        {
            let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_51070(Heap::GetAllocationHandle(
                TestWithHeap::GetHeap(&raw const (*this).base.base),
            ));
            rt::local!(weak, BasicPersistent<GCed, WeakPersistentPolicy>);
            BasicPersistent::<GCed, WeakPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_3b563(
                weak,
                gced,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_9730d.p() }),
            );
            let _weak_2 = rt::guard(weak);
            rt::local!(override_stack, OverrideEmbedderStackStateScope);
            OverrideEmbedderStackStateScope::ctor(
                override_stack,
                Heap::GetHeapHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)),
                embedder_stack_state::kMayContainHeapPointers,
            );
            let _override_stack = rt::guard(override_stack);
            crate::src::heap::cppgc_internal::heap::Heap::CollectGarbage(
                crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )),
                GCConfig::PreciseAtomicConfig(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(weak),
                    expected_result: false,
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
                                __data_: c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            42,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
        {
            let gced = cppgc_MakeGarbageCollected_GCed_AllocationHandle_ref_336_51070(Heap::GetAllocationHandle(
                TestWithHeap::GetHeap(&raw const (*this).base.base),
            ));
            rt::local!(weak, BasicPersistent<GCed, WeakPersistentPolicy>);
            BasicPersistent::<GCed, WeakPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_3b563(
                weak,
                gced,
                SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_749ad.p() }),
            );
            let _weak_3 = rt::guard(weak);
            rt::local!(override_stack, OverrideEmbedderStackStateScope);
            OverrideEmbedderStackStateScope::ctor(
                override_stack,
                Heap::GetHeapHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)),
                embedder_stack_state::kNoHeapPointers,
            );
            let _override_stack_2 = rt::guard(override_stack);
            crate::src::heap::cppgc_internal::heap::Heap::CollectGarbage(
                crate::src::heap::cppgc_internal::heap::Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(
                    &raw const (*this).base.base,
                )),
                GCConfig::ConservativeAtomicConfig(),
            );
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::testing_new_T_161_f3a39::<GCed, WeakPersistentPolicy>(weak),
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
                                __data_: c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            51,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_12.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"weak".as_ptr(),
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestingTest::ctor(this as *mut TestingTest);
        *(this as *mut *const rt::Table) =
            &raw const TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }
}

pub static TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test_test_info_() {
    *TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ae9d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TestingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            GetTypeId_TestingTest(),
            SuiteApiResolver::<TestingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<TestingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_ae9d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test>,
                >(TestFactoryImpl::<
                    TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test,
                >::internal_new_24e3470c29768f37());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TestingTest_OverrideEmbeddertackStateScopeDoesNotOverrideExplicitCalls_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestingTest::dtor(this as *mut TestingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTest_StandaloneTestingHeap_Test {
    pub base: TestingTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestingTest_StandaloneTestingHeap_Test_vtable {
    pub destroy: unsafe fn(*mut TestingTest_StandaloneTestingHeap_Test),
    pub delete: unsafe fn(*mut TestingTest_StandaloneTestingHeap_Test),
    pub SetUp: unsafe fn(*mut TestingTest_StandaloneTestingHeap_Test),
    pub TearDown: unsafe fn(*mut TestingTest_StandaloneTestingHeap_Test),
    pub TestBody: unsafe fn(*mut TestingTest_StandaloneTestingHeap_Test),
    pub Setup: unsafe fn(*mut TestingTest_StandaloneTestingHeap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TestingTest_StandaloneTestingHeap_Test_VTABLE: rt::Const<(
    rt::VTable<TestingTest_StandaloneTestingHeap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestingTest_StandaloneTestingHeap_Test_vtable {
        destroy: TestingTest_StandaloneTestingHeap_Test::dtor,
        delete: |p0| unsafe {
            TestingTest_StandaloneTestingHeap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: TestingTest_StandaloneTestingHeap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TestingTest_StandaloneTestingHeap_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        // Perform garbage collection through the StandaloneTestingHeap API.
        rt::local!(heap, StandaloneTestingHeap);
        StandaloneTestingHeap::ctor(heap, Heap::GetHeapHandle(TestWithHeap::GetHeap(&raw const (*this).base.base)));
        StandaloneTestingHeap::StartGarbageCollection(heap);
        StandaloneTestingHeap::PerformMarkingStep(heap, embedder_stack_state::kNoHeapPointers);
        StandaloneTestingHeap::FinalizeGarbageCollection(heap, embedder_stack_state::kNoHeapPointers);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestingTest::ctor(this as *mut TestingTest);
        *(this as *mut *const rt::Table) =
            &raw const TestingTest_StandaloneTestingHeap_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TestingTest_StandaloneTestingHeap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TestingTest_StandaloneTestingHeap_Test_test_info_() {
    *TestingTest_StandaloneTestingHeap_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_8ecc);
            <basic_string<i8>>::ctor_0(t_1.p(), c"TestingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"StandaloneTestingHeap".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        55,
                    );
                    t_2.live()
                },
                GetTypeId_TestingTest(),
                SuiteApiResolver::<TestingTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                    c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                    55,
                ),
                SuiteApiResolver::<TestingTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                    c"../../test/unittests/heap/cppgc/testing-unittest.cc".as_ptr(),
                    55,
                ),
                unique_ptr_8ecc::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<TestingTest_StandaloneTestingHeap_Test>>(
                        TestFactoryImpl::<TestingTest_StandaloneTestingHeap_Test>::internal_new_2d533(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl TestingTest_StandaloneTestingHeap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestingTest::dtor(this as *mut TestingTest); }
}
