// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/macros-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrAlignedAddressTestAlignedAddressTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::macros::aligned_address;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedAddressTestAlignedAddressTest {
    pub base: Test,
}

rt::derives!(AlignedAddressTestAlignedAddressTest, base: Test);

impl AlignedAddressTestAlignedAddressTest {
    pub unsafe fn test_body(&self) {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"reinterpret_cast<void*>(0xFFFF0)".p(), c"AlignedAddress(reinterpret_cast<void*>(0xFFFF0), 16)".p(), Ptr::to(&mut Ptr::new(0xFFFF0usize as *mut rt::c_void)), Ptr::to(&mut aligned_address(Ptr::new(0xFFFF0usize as *mut rt::c_void), 16))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/macros-unittest.cc".p(),
                        13,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"reinterpret_cast<void*>(0xFFFF0)".p(), c"AlignedAddress(reinterpret_cast<void*>(0xFFFF2), 16)".p(), Ptr::to(&mut Ptr::new(0xFFFF0usize as *mut rt::c_void)), Ptr::to(&mut aligned_address(Ptr::new(0xFFFF2usize as *mut rt::c_void), 16))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/macros-unittest.cc".p(),
                        15,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"reinterpret_cast<void*>(0xFFFF0)".p(), c"AlignedAddress(reinterpret_cast<void*>(0xFFFF2), 16)".p(), Ptr::to(&mut Ptr::new(0xFFFF0usize as *mut rt::c_void)), Ptr::to(&mut aligned_address(Ptr::new(0xFFFF2usize as *mut rt::c_void), 16))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/macros-unittest.cc".p(),
                        17,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"reinterpret_cast<void*>(0xFFFF0)".p(), c"AlignedAddress(reinterpret_cast<void*>(0xFFFFF), 16)".p(), Ptr::to(&mut Ptr::new(0xFFFF0usize as *mut rt::c_void)), Ptr::to(&mut aligned_address(Ptr::new(0xFFFFFusize as *mut rt::c_void), 16))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/macros-unittest.cc".p(),
                        19,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_void_void(c"reinterpret_cast<void*>(0x0)".p(), c"AlignedAddress(reinterpret_cast<void*>(0xFFFFF), 0x100000)".p(), Ptr::to(&mut Ptr::new(0usize as *mut rt::c_void)), Ptr::to(&mut aligned_address(Ptr::new(0xFFFFFusize as *mut rt::c_void), 0x100000))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/macros-unittest.cc".p(),
                    21,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"AlignedAddressTest".p(), rt::zeroed!(allocator<i8>))).0), c"AlignedAddress".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/macros-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 11)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/macros-unittest.cc".p(), 11), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/macros-unittest.cc".p(), 11), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrAlignedAddressTestAlignedAddressTest>(TestFactoryImpl::<AlignedAddressTestAlignedAddressTest>::new_aligned_address_test_aligned_address_test())).0).release().cast())
    };
}

impl AlignedAddressTestAlignedAddressTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ALIGNED_ADDRESS_TEST_ALIGNED_ADDRESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedAddressTestAlignedAddressTestVtable {
    pub destroy: unsafe fn(*mut AlignedAddressTestAlignedAddressTest),
    pub delete: unsafe fn(*mut AlignedAddressTestAlignedAddressTest),
    pub set_up: unsafe fn(*mut AlignedAddressTestAlignedAddressTest),
    pub tear_down: unsafe fn(*mut AlignedAddressTestAlignedAddressTest),
    pub test_body: unsafe fn(*mut AlignedAddressTestAlignedAddressTest),
    pub setup: unsafe fn(*mut AlignedAddressTestAlignedAddressTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ALIGNED_ADDRESS_TEST_ALIGNED_ADDRESS_TEST_VTABLE: rt::Const<(
    rt::VTable<AlignedAddressTestAlignedAddressTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AlignedAddressTestAlignedAddressTestVtable {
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
