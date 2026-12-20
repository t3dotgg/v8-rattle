// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/address-region-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_9694, unique_ptr_a7de, unique_ptr_f721};
use crate::lib::string::basic_string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::V8_Fatal;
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
pub struct AddressRegionTest_Contains_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTest_Contains_Test_vtable {
    pub destroy: unsafe fn(*mut AddressRegionTest_Contains_Test),
    pub delete: unsafe fn(*mut AddressRegionTest_Contains_Test),
    pub SetUp: unsafe fn(*mut AddressRegionTest_Contains_Test),
    pub TearDown: unsafe fn(*mut AddressRegionTest_Contains_Test),
    pub TestBody: unsafe fn(*mut AddressRegionTest_Contains_Test),
    pub Setup: unsafe fn(*mut AddressRegionTest_Contains_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AddressRegionTest_Contains_Test_VTABLE: rt::Const<(rt::VTable<AddressRegionTest_Contains_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AddressRegionTest_Contains_Test_vtable {
            destroy: AddressRegionTest_Contains_Test::dtor,
            delete: |p0| unsafe {
                AddressRegionTest_Contains_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AddressRegionTest_Contains_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AddressRegionTest_Contains_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AddressRegionTest_Contains_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut test_cases: [AddressRegionTest_Contains_Test_TestBody_Struct; 3] = [
            AddressRegionTest_Contains_Test_TestBody_Struct { start: 153, size: 771 },
            AddressRegionTest_Contains_Test_TestBody_Struct { start: 0, size: 227 },
            AddressRegionTest_Contains_Test_TestBody_Struct { start: 18446744073709551169, size: 447 },
        ];
        for i in 0..rt::len(&raw const test_cases) {
            let start = (*(&raw mut test_cases as *mut AddressRegionTest_Contains_Test_TestBody_Struct).add(i)).start;
            let size = (*(&raw mut test_cases as *mut AddressRegionTest_Contains_Test_TestBody_Struct).add(i)).size;
            let end = start.wrapping_add(size); // exclusive
            let region = AddressRegion::new_usize(start, size);
            // Test single-argument contains().
            rt::check!(!region.contains(start.wrapping_sub(1041)), V8_Fatal, c"!region.contains(start - 1041)");
            rt::check!(!region.contains(start.wrapping_sub(1)), V8_Fatal, c"!region.contains(start - 1)");
            rt::check!(!region.contains(end), V8_Fatal, c"!region.contains(end)");
            rt::check!(!region.contains(end.wrapping_add(1)), V8_Fatal, c"!region.contains(end + 1)");
            rt::check!(!region.contains(end.wrapping_add(113)), V8_Fatal, c"!region.contains(end + 113)");
            rt::check!(region.contains(start), V8_Fatal, c"region.contains(start)");
            rt::check!(region.contains(start.wrapping_add(1)), V8_Fatal, c"region.contains(start + 1)");
            rt::check!(region.contains(start.wrapping_add(size / 2)), V8_Fatal, c"region.contains(start + size / 2)");
            rt::check!(region.contains(end.wrapping_sub(1)), V8_Fatal, c"region.contains(end - 1)");
            // Test two-arguments contains().
            rt::check!(
                !region.contains_usize(start.wrapping_sub(1), size),
                V8_Fatal,
                c"!region.contains(start - 1, size)"
            );
            rt::check!(
                !region.contains_usize(start, size.wrapping_add(1)),
                V8_Fatal,
                c"!region.contains(start, size + 1)"
            );
            rt::check!(
                !region.contains_usize(start.wrapping_sub(17), 17),
                V8_Fatal,
                c"!region.contains(start - 17, 17)"
            );
            rt::check!(
                !region.contains_usize(start.wrapping_sub(17), size.wrapping_mul(2)),
                V8_Fatal,
                c"!region.contains(start - 17, size * 2)"
            );
            rt::check!(!region.contains_usize(end, 1), V8_Fatal, c"!region.contains(end, 1)");
            rt::check!(
                !region.contains_usize(end, 0usize.wrapping_sub(end)),
                V8_Fatal,
                c"!region.contains(end, static_cast<size_t>(0 - end))"
            );
            rt::check!(region.contains_usize(start, size), V8_Fatal, c"region.contains(start, size)");
            rt::check!(region.contains_usize(start, 10), V8_Fatal, c"region.contains(start, 10)");
            rt::check!(
                region.contains_usize(start.wrapping_add(11), 120),
                V8_Fatal,
                c"region.contains(start + 11, 120)"
            );
            rt::check!(region.contains_usize(end.wrapping_sub(13), 13), V8_Fatal, c"region.contains(end - 13, 13)");
            rt::check!(!region.contains_usize(end, 0), V8_Fatal, c"!region.contains(end, 0)");
            // Zero-size queries.
            rt::check!(!region.contains_usize(start.wrapping_sub(10), 0), V8_Fatal, c"!region.contains(start - 10, 0)");
            rt::check!(!region.contains_usize(start.wrapping_sub(1), 0), V8_Fatal, c"!region.contains(start - 1, 0)");
            rt::check!(!region.contains_usize(end, 0), V8_Fatal, c"!region.contains(end, 0)");
            rt::check!(!region.contains_usize(end.wrapping_add(10), 0), V8_Fatal, c"!region.contains(end + 10, 0)");
            rt::check!(region.contains_usize(start, 0), V8_Fatal, c"region.contains(start, 0)");
            rt::check!(region.contains_usize(start.wrapping_add(10), 0), V8_Fatal, c"region.contains(start + 10, 0)");
            rt::check!(region.contains_usize(end.wrapping_sub(1), 0), V8_Fatal, c"region.contains(end - 1, 0)");
        }
    }
}

pub static AddressRegionTest_Contains_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AddressRegionTest_Contains_Test_test_info_() {
    *AddressRegionTest_Contains_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a7de);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AddressRegionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Contains".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    13,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                13,
            ),
            unique_ptr_a7de::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AddressRegionTest_Contains_Test>>(TestFactoryImpl::<
                    AddressRegionTest_Contains_Test,
                >::internal_new_1115b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AddressRegionTest_Contains_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTest_Contains_Test_TestBody_Struct {
    pub start: usize,
    pub size: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTest_GetOverlap_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTest_GetOverlap_Test_vtable {
    pub destroy: unsafe fn(*mut AddressRegionTest_GetOverlap_Test),
    pub delete: unsafe fn(*mut AddressRegionTest_GetOverlap_Test),
    pub SetUp: unsafe fn(*mut AddressRegionTest_GetOverlap_Test),
    pub TearDown: unsafe fn(*mut AddressRegionTest_GetOverlap_Test),
    pub TestBody: unsafe fn(*mut AddressRegionTest_GetOverlap_Test),
    pub Setup: unsafe fn(*mut AddressRegionTest_GetOverlap_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AddressRegionTest_GetOverlap_Test_VTABLE: rt::Const<
    (rt::VTable<AddressRegionTest_GetOverlap_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AddressRegionTest_GetOverlap_Test_vtable {
        destroy: AddressRegionTest_GetOverlap_Test::dtor,
        delete: |p0| unsafe {
            AddressRegionTest_GetOverlap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: AddressRegionTest_GetOverlap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl AddressRegionTest_GetOverlap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AddressRegionTest_GetOverlap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let region = AddressRegion { address_: 100, size_: 20 };
        // No overlap.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(0, 20)).size()".as_ptr(),
                &0,
                &AddressRegion { address_: 100, size_: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(120, 20)).size()".as_ptr(),
                &0,
                &AddressRegion { address_: 120, size_: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Adjacent.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(80, 20)).size()".as_ptr(),
                &0,
                &AddressRegion { address_: 100, size_: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(120, 20)).size()".as_ptr(),
                &0,
                &AddressRegion { address_: 120, size_: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // Simple overlap.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_AddressRegion_AddressRegion(
                &raw mut gtest_ar,
                c"AddressRegion(100, 10)".as_ptr(),
                c"region.GetOverlap(AddressRegion(90, 20))".as_ptr(),
                &AddressRegion::new_usize(100, 10),
                &AddressRegion { address_: 100, size_: 10 },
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_AddressRegion_AddressRegion(
                &raw mut gtest_ar,
                c"AddressRegion(110, 10)".as_ptr(),
                c"region.GetOverlap(AddressRegion(110, 20))".as_ptr(),
                &AddressRegion::new_usize(110, 10),
                &AddressRegion { address_: 110, size_: 10 },
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // Full overlap.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_AddressRegion_AddressRegion(
                &raw mut gtest_ar,
                c"region".as_ptr(),
                c"region.GetOverlap(AddressRegion(90, 40))".as_ptr(),
                &raw const region,
                &AddressRegion { address_: 100, size_: 20 },
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        // Identical.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_AddressRegion_AddressRegion(
                &raw mut gtest_ar,
                c"region".as_ptr(),
                c"region.GetOverlap(region)".as_ptr(),
                &raw const region,
                &AddressRegion { address_: 100, size_: 20 },
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        // Zero-sized regions.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(0, 0)).size()".as_ptr(),
                &0,
                &AddressRegion { address_: 100, size_: 0 }.size(),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(100, 0)).size()".as_ptr(),
                &0,
                &AddressRegion { address_: 100, size_: 0 }.size(),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(110, 0)).size()".as_ptr(),
                &0,
                &AddressRegion { address_: 110, size_: 0 }.size(),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(120, 0)).size()".as_ptr(),
                &0,
                &AddressRegion { address_: 120, size_: 0 }.size(),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }
}

pub static AddressRegionTest_GetOverlap_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AddressRegionTest_GetOverlap_Test_test_info_() {
    *AddressRegionTest_GetOverlap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f721);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AddressRegionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetOverlap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_f721::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AddressRegionTest_GetOverlap_Test>>(TestFactoryImpl::<
                    AddressRegionTest_GetOverlap_Test,
                >::internal_new_3c36d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AddressRegionTest_GetOverlap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTest_Constexpr_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTest_Constexpr_Test_vtable {
    pub destroy: unsafe fn(*mut AddressRegionTest_Constexpr_Test),
    pub delete: unsafe fn(*mut AddressRegionTest_Constexpr_Test),
    pub SetUp: unsafe fn(*mut AddressRegionTest_Constexpr_Test),
    pub TearDown: unsafe fn(*mut AddressRegionTest_Constexpr_Test),
    pub TestBody: unsafe fn(*mut AddressRegionTest_Constexpr_Test),
    pub Setup: unsafe fn(*mut AddressRegionTest_Constexpr_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static AddressRegionTest_Constexpr_Test_VTABLE: rt::Const<(rt::VTable<AddressRegionTest_Constexpr_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AddressRegionTest_Constexpr_Test_vtable {
            destroy: AddressRegionTest_Constexpr_Test::dtor,
            delete: |p0| unsafe {
                AddressRegionTest_Constexpr_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: AddressRegionTest_Constexpr_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl AddressRegionTest_Constexpr_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const AddressRegionTest_Constexpr_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static AddressRegionTest_Constexpr_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_AddressRegionTest_Constexpr_Test_test_info_() {
    *AddressRegionTest_Constexpr_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9694);
        <basic_string<i8>>::ctor_0(t_1.p(), c"AddressRegionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constexpr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    86,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                86,
            ),
            unique_ptr_9694::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<AddressRegionTest_Constexpr_Test>>(TestFactoryImpl::<
                    AddressRegionTest_Constexpr_Test,
                >::internal_new_67ec0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AddressRegionTest_Constexpr_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
