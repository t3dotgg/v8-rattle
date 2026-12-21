// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-crbug-1041240-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrNewUninitializedFixedArrayTestThrowOnNegativeLengthTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewUninitializedFixedArrayTestThrowOnNegativeLengthTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(NewUninitializedFixedArrayTestThrowOnNegativeLengthTest, base: TestWithIsolateAndZone);

impl NewUninitializedFixedArrayTestThrowOnNegativeLengthTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(
                        MatcherString,
                        t = make_death_test_matcher(c"Fatal JavaScript invalid size error -1".p())
                    );
                    !DeathTest::create(
                        c"{ factory()->NewFixedArray(-1); }".p(),
                        t,
                        c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".p(),
                        16,
                        gtest_dt.p(),
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                InternalTestWithIsolate::factory(self).new_fixed_array(
                                    u32::MAX,
                                    AllocationType::Young,
                                    AllocationHint::new(),
                                );
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".p(),
                            16,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NewUninitializedFixedArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"ThrowOnNegativeLength".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 14)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".p(), 14), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".p(), 14), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNewUninitializedFixedArrayTestThrowOnNegativeLengthTest>(TestFactoryImpl::<NewUninitializedFixedArrayTestThrowOnNegativeLengthTest>::new_new_uninitialized_fixed_array_test_throw_on_negative_length_test())).0).release().cast())
    };
}

impl NewUninitializedFixedArrayTestThrowOnNegativeLengthTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NEW_UNINITIALIZED_FIXED_ARRAY_TEST_THROW_ON_NEGATIVE_LENGTH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewUninitializedFixedArrayTestThrowOnNegativeLengthTestVtable {
    pub destroy: unsafe fn(*mut NewUninitializedFixedArrayTestThrowOnNegativeLengthTest),
    pub delete: unsafe fn(*mut NewUninitializedFixedArrayTestThrowOnNegativeLengthTest),
    pub set_up: unsafe fn(*mut NewUninitializedFixedArrayTestThrowOnNegativeLengthTest),
    pub tear_down: unsafe fn(*mut NewUninitializedFixedArrayTestThrowOnNegativeLengthTest),
    pub test_body: unsafe fn(*mut NewUninitializedFixedArrayTestThrowOnNegativeLengthTest),
    pub setup:
        unsafe fn(*mut NewUninitializedFixedArrayTestThrowOnNegativeLengthTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NEW_UNINITIALIZED_FIXED_ARRAY_TEST_THROW_ON_NEGATIVE_LENGTH_TEST_VTABLE: rt::Const<(
    rt::VTable<NewUninitializedFixedArrayTestThrowOnNegativeLengthTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NewUninitializedFixedArrayTestThrowOnNegativeLengthTestVtable {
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
