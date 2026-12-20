// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-crbug-1041240-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_8627, unique_ptr_DeathTest};
use crate::lib::string::basic_string;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithIsolateAndZone;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test_vtable {
    pub destroy: unsafe fn(*mut NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test),
    pub delete: unsafe fn(*mut NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test),
    pub SetUp: unsafe fn(*mut NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test),
    pub TearDown: unsafe fn(*mut NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test),
    pub TestBody: unsafe fn(*mut NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test),
    pub Setup: unsafe fn(
        *mut NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test_VTABLE: rt::Const<(
    rt::VTable<NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test_vtable {
        destroy: NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test::dtor,
        delete: |p0| unsafe {
            NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"{ factory()->NewFixedArray(-1); }".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"Fatal JavaScript invalid size error -1".as_ptr());
                            t_1.live()
                        },
                        c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".as_ptr(),
                        16,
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
                                FactoryBase::<Factory>::internal_NewFixedArray_u32_AllocationType_AllocationHint_4a089(
                                    WithInternalIsolateMixin::<TestWithIsolate>::factory::<WithDefaultPlatformMixin<Test>>(
                                        this as *const WithInternalIsolateMixin<TestWithIsolate>,
                                    ) as *mut FactoryBase<Factory>,
                                    u32::MAX,
                                    allocation_type::kYoung,
                                    AllocationHint::new(),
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
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".as_ptr(),
                        16,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test_test_info_() {
    *NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8627);
        <basic_string<i8>>::ctor_0(t_1.p(), c"NewUninitializedFixedArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ThrowOnNegativeLength".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_8627::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test>,
                >(TestFactoryImpl::<
                    NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test,
                >::internal_new_b07d5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NewUninitializedFixedArrayTest_ThrowOnNegativeLength_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
