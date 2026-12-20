// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/caged-heap-unittest.cc

use crate::include::cppgc::default_platform::DefaultPlatform;
use crate::include::cppgc::internal::caged_heap_local_data::{AgeTable, CagedHeapLocalData, age_table_age};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_DeathTest, unique_ptr_aa3b, unique_ptr_d124};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::cppgc_internal::caged_heap::CagedHeap;
use crate::src::heap::cppgc_internal::heap::Heap;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_CagedHeapDeathTest, GetTypeId_CagedHeapTest,
};
use crate::test_::unittests::heap::cppgc::tests::{TestWithHeap, TestWithPlatform};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTest_vtable {
    pub destroy: unsafe fn(*mut CagedHeapDeathTest),
    pub delete: unsafe fn(*mut CagedHeapDeathTest),
    pub SetUp: unsafe fn(*mut CagedHeapDeathTest),
    pub TearDown: unsafe fn(*mut CagedHeapDeathTest),
    pub TestBody: unsafe fn(*mut CagedHeapDeathTest),
    pub Setup: unsafe fn(*mut CagedHeapDeathTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CagedHeapDeathTest_VTABLE: rt::Const<(rt::VTable<CagedHeapDeathTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CagedHeapDeathTest_vtable {
            destroy: CagedHeapDeathTest::dtor,
            delete: |p0| unsafe {
                CagedHeapDeathTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl CagedHeapDeathTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CagedHeapDeathTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test {
    pub base: CagedHeapDeathTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test_vtable {
    pub destroy: unsafe fn(*mut CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test),
    pub delete: unsafe fn(*mut CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test),
    pub SetUp: unsafe fn(*mut CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test),
    pub TearDown: unsafe fn(*mut CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test),
    pub TestBody: unsafe fn(*mut CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test),
    pub Setup: unsafe fn(
        *mut CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test_VTABLE: rt::Const<(
    rt::VTable<CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test_vtable {
        destroy: CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test::dtor,
        delete: |p0| unsafe {
            CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CagedHeapDeathTest::ctor(this as *mut CagedHeapDeathTest);
        *(this as *mut *const rt::Table) =
            &raw const CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        // Test cannot run if Generational GC was already enabled.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapBase::generational_gc_supported(
                    Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base))
                        as *const HeapBase,
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        20,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Heap::From(GetHeap())->generational_gc_supported()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_5, Matcher_string_ref);
                    !DeathTest::Create(
                        c"CagedHeapLocalData::Get().age_table.SetAge(0, AgeTable::Age::kOld)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_5.p(), rt::EMPTY.as_ptr());
                            t_5.live()
                        },
                        c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                        23,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                AgeTable::SetAge(
                                    &raw mut (*CagedHeapLocalData::Get()).age_table,
                                    0,
                                    age_table_age::kOld,
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                        23,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
            break;
        }
    }
}

pub static CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test_test_info_() {
    *CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d124);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CagedHeapDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AgeTableUncommittedBeforeGenerationalGCEnabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            GetTypeId_CagedHeapDeathTest(),
            SuiteApiResolver::<CagedHeapDeathTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<CagedHeapDeathTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                18,
            ),
            unique_ptr_d124::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test>,
                >(TestFactoryImpl::<
                    CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test,
                >::internal_new_6d855());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CagedHeapDeathTest_AgeTableUncommittedBeforeGenerationalGCEnabled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CagedHeapDeathTest::dtor(this as *mut CagedHeapDeathTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapTest {
    pub base: TestWithHeap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapTest_vtable {
    pub destroy: unsafe fn(*mut CagedHeapTest),
    pub delete: unsafe fn(*mut CagedHeapTest),
    pub SetUp: unsafe fn(*mut CagedHeapTest),
    pub TearDown: unsafe fn(*mut CagedHeapTest),
    pub TestBody: unsafe fn(*mut CagedHeapTest),
    pub Setup: unsafe fn(*mut CagedHeapTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CagedHeapTest_VTABLE: rt::Const<(rt::VTable<CagedHeapTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CagedHeapTest_vtable {
        destroy: CagedHeapTest::dtor,
        delete: |p0| unsafe {
            CagedHeapTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CagedHeapTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithHeap::ctor(this as *mut TestWithHeap);
        *(this as *mut *const rt::Table) = &raw const CagedHeapTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { TestWithHeap::dtor(this as *mut TestWithHeap); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test {
    pub base: CagedHeapTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test_vtable {
    pub destroy: unsafe fn(*mut CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test),
    pub delete: unsafe fn(*mut CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test),
    pub SetUp: unsafe fn(*mut CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test),
    pub TearDown: unsafe fn(*mut CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test),
    pub TestBody: unsafe fn(*mut CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test),
    pub Setup: unsafe fn(
        *mut CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test_VTABLE: rt::Const<(
    rt::VTable<CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test_vtable {
        destroy: CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test::dtor,
        delete: |p0| unsafe {
            CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        CagedHeapTest::ctor(this as *mut CagedHeapTest);
        *(this as *mut *const rt::Table) =
            &raw const CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Test cannot run if Generational GC was already enabled.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(HeapBase::generational_gc_supported(
                    Heap::internal_From_Heap_ptr_ec67b(TestWithHeap::GetHeap(&raw const (*this).base.base))
                        as *const HeapBase,
                )),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                            __size_: 54,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Heap::From(GetHeap())->generational_gc_supported()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let this_5 = TestWithPlatform::GetPlatform(&raw const (*this).base.base.base) as *mut DefaultPlatform;
        CagedHeap::CommitAgeTable(DefaultPlatform::GetPageAllocator(this_5));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"CagedHeapLocalData::Get().age_table.GetAge(0)".as_ptr(),
                c"AgeTable::Age::kOld".as_ptr(),
                &AgeTable::GetAge(&raw const (*CagedHeapLocalData::Get()).age_table, 0),
                &age_table_age::kOld,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test_test_info_() {
    *CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CagedHeapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AgeTableCommittedAfterGenerationalGCEnabled".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    28,
                );
                t_2.live()
            },
            GetTypeId_CagedHeapTest(),
            SuiteApiResolver::<CagedHeapTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_7e335(
                c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                28,
            ),
            SuiteApiResolver::<CagedHeapTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_6e967(
                c"../../test/unittests/heap/cppgc/caged-heap-unittest.cc".as_ptr(),
                28,
            ),
            unique_ptr_aa3b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test>,
                >(TestFactoryImpl::<
                    CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test,
                >::internal_new_ceb41());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CagedHeapTest_AgeTableCommittedAfterGenerationalGCEnabled_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CagedHeapTest::dtor(this as *mut CagedHeapTest); }
}
