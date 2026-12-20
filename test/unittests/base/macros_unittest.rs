// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/macros-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_2a7c};
use crate::lib::string::basic_string;
use crate::src::base::macros::AlignedAddress_void;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedAddressTest_AlignedAddress_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AlignedAddressTest_AlignedAddress_Test_vtable {
    pub destroy: unsafe fn(*mut AlignedAddressTest_AlignedAddress_Test),
    pub delete: unsafe fn(*mut AlignedAddressTest_AlignedAddress_Test),
    pub SetUp: unsafe fn(*mut AlignedAddressTest_AlignedAddress_Test),
    pub TearDown: unsafe fn(*mut AlignedAddressTest_AlignedAddress_Test),
    pub TestBody: unsafe fn(*mut AlignedAddressTest_AlignedAddress_Test),
    pub Setup: unsafe fn(*mut AlignedAddressTest_AlignedAddress_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AlignedAddressTest_AlignedAddress_Test_VTABLE: rt::Const<(
    rt::VTable<AlignedAddressTest_AlignedAddress_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AlignedAddressTest_AlignedAddress_Test_vtable {
        destroy: AlignedAddressTest_AlignedAddress_Test::dtor,
        delete: |p0| unsafe {
            AlignedAddressTest_AlignedAddress_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AlignedAddressTest_AlignedAddress_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AlignedAddressTest_AlignedAddress_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AlignedAddressTest_AlignedAddress_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0xFFFF0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFF0), 16)".as_ptr(),
                &(0xFFFF0usize as *mut rt::c_void),
                &AlignedAddress_void(0xFFFF0usize as *mut rt::c_void, 16),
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
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        13,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0xFFFF0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFF2), 16)".as_ptr(),
                &(0xFFFF0usize as *mut rt::c_void),
                &AlignedAddress_void(0xFFFF2usize as *mut rt::c_void, 16),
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
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        15,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0xFFFF0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFF2), 16)".as_ptr(),
                &(0xFFFF0usize as *mut rt::c_void),
                &AlignedAddress_void(0xFFFF2usize as *mut rt::c_void, 16),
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
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0xFFFF0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFFF), 16)".as_ptr(),
                &(0xFFFF0usize as *mut rt::c_void),
                &AlignedAddress_void(0xFFFFFusize as *mut rt::c_void, 16),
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
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_void_ptr_void_ptr(
                &raw mut gtest_ar,
                c"reinterpret_cast<void*>(0x0)".as_ptr(),
                c"AlignedAddress(reinterpret_cast<void*>(0xFFFFF), 0x100000)".as_ptr(),
                &(0usize as *mut rt::c_void),
                &AlignedAddress_void(0xFFFFFusize as *mut rt::c_void, 0x100000),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static AlignedAddressTest_AlignedAddress_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AlignedAddressTest_AlignedAddress_Test_test_info_() {
    *AlignedAddressTest_AlignedAddress_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_2a7c);
            <basic_string<i8>>::ctor_0(t_1.p(), c"AlignedAddressTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AlignedAddress".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                    11,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/macros-unittest.cc".as_ptr(),
                    11,
                ),
                unique_ptr_2a7c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<AlignedAddressTest_AlignedAddress_Test>>(
                        TestFactoryImpl::<AlignedAddressTest_AlignedAddress_Test>::internal_new_d6cca(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl AlignedAddressTest_AlignedAddress_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
