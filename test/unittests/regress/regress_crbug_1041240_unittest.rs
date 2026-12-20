// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/regress/regress-crbug-1041240-unittest.cc

use crate::lib::memory::{
    UniquePtrNewUninitializedFixedArrayTestThrowOnNegativeLengthTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::string::string;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewUninitializedFixedArrayTestThrowOnNegativeLengthTest {
    pub base: TestWithIsolateAndZone,
}

impl NewUninitializedFixedArrayTestThrowOnNegativeLengthTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"{ factory()->NewFixedArray(-1); }".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Fatal JavaScript invalid size error -1".as_ptr());
                            t.live()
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
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_p(gtest_dt));
                    match DeathTest::assume_role(gtest_dt) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                FactoryBase::<Factory>::new_fixed_array(
                                    InternalTestWithIsolate::factory(this as *const InternalTestWithIsolate)
                                        as *mut FactoryBase<Factory>,
                                    u32::MAX,
                                    AllocationType::Young,
                                    AllocationHint::new(),
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".as_ptr(),
                        16,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NewUninitializedFixedArrayTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ThrowOnNegativeLength".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 14)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".as_ptr(), 14), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/regress/regress-crbug-1041240-unittest.cc".as_ptr(), 14), UniquePtrNewUninitializedFixedArrayTestThrowOnNegativeLengthTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NewUninitializedFixedArrayTestThrowOnNegativeLengthTest>, UniquePtrNewUninitializedFixedArrayTestThrowOnNegativeLengthTest>(TestFactoryImpl::<NewUninitializedFixedArrayTestThrowOnNegativeLengthTest>::new_new_uninitialized_fixed_array_test_throw_on_negative_length_test())).0) as *mut TestFactoryBase)
    };
}

impl NewUninitializedFixedArrayTestThrowOnNegativeLengthTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) =
            rt::table!(NEW_UNINITIALIZED_FIXED_ARRAY_TEST_THROW_ON_NEGATIVE_LENGTH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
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
    type_info: std::ptr::null(),
    slots: NewUninitializedFixedArrayTestThrowOnNegativeLengthTestVtable {
        destroy: NewUninitializedFixedArrayTestThrowOnNegativeLengthTest::destroy,
        delete: |p0| unsafe {
            NewUninitializedFixedArrayTestThrowOnNegativeLengthTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NewUninitializedFixedArrayTestThrowOnNegativeLengthTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
