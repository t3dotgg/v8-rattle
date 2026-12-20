// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/macros-unittest.cc

use crate::lib::memory::{UniquePtrAlignedAddressTestAlignedAddressTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::src::base::macros::aligned_address;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedAddressTestAlignedAddressTest {
    pub base: Test,
}

impl AlignedAddressTestAlignedAddressTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0xFFFF0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFF0), 16)".as_ptr(),
                &(0xFFFF0usize as *mut rt::c_void),
                &aligned_address(0xFFFF0usize as *mut rt::c_void, 16),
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
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        13,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0xFFFF0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFF2), 16)".as_ptr(),
                &(0xFFFF0usize as *mut rt::c_void),
                &aligned_address(0xFFFF2usize as *mut rt::c_void, 16),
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
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        15,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0xFFFF0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFF2), 16)".as_ptr(),
                &(0xFFFF0usize as *mut rt::c_void),
                &aligned_address(0xFFFF2usize as *mut rt::c_void, 16),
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
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0xFFFF0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFFF), 16)".as_ptr(),
                &(0xFFFF0usize as *mut rt::c_void),
                &aligned_address(0xFFFFFusize as *mut rt::c_void, 16),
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
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_void_void_3(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0x0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFFF), 0x100000)".as_ptr(),
                &(0usize as *mut rt::c_void),
                &aligned_address(0xFFFFFusize as *mut rt::c_void, 0x100000),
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
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAlignedAddressTestAlignedAddressTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AlignedAddressTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AlignedAddress".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    11,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                11,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                11,
            ),
            UniquePtrAlignedAddressTestAlignedAddressTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AlignedAddressTestAlignedAddressTest>>(TestFactoryImplVtable::<AlignedAddressTestAlignedAddressTest>::new_aligned_address_test_aligned_address_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AlignedAddressTestAlignedAddressTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ALIGNED_ADDRESS_TEST_ALIGNED_ADDRESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: AlignedAddressTestAlignedAddressTestVtable {
        destroy: AlignedAddressTestAlignedAddressTest::destroy,
        delete: |p0| unsafe {
            AlignedAddressTestAlignedAddressTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AlignedAddressTestAlignedAddressTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
