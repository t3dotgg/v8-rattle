// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/address-region-unittest.cc

use crate::lib::memory::{
    UniquePtrAddressRegionTestConstexprTest, UniquePtrAddressRegionTestContainsTest,
    UniquePtrAddressRegionTestGetOverlapTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::check;
use crate::src::base::macros::arraysize;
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
pub struct AddressRegionTestContainsTest {
    pub base: Test,
}

impl AddressRegionTestContainsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut test_cases: [AddressRegionTestContainsTestTestBodyStruct; 3] = [
            AddressRegionTestContainsTestTestBodyStruct { start: 153, size: 771 },
            AddressRegionTestContainsTestTestBodyStruct { start: 0, size: 227 },
            AddressRegionTestContainsTestTestBodyStruct { start: 18446744073709551169, size: 447 },
        ];
        for i in 0..arraysize!(test_cases) {
            let start = (*(&raw mut test_cases as *mut AddressRegionTestContainsTestTestBodyStruct).add(i)).start;
            let size = (*(&raw mut test_cases as *mut AddressRegionTestContainsTestTestBodyStruct).add(i)).size;
            let end = start.wrapping_add(size); // exclusive
            let region = AddressRegion::with_address(start, size);
            // Test single-argument contains().
            check!(!region.contains(start.wrapping_sub(1041)), c"!region.contains(start - 1041)");
            check!(!region.contains(start.wrapping_sub(1)), c"!region.contains(start - 1)");
            check!(!region.contains(end), c"!region.contains(end)");
            check!(!region.contains(end.wrapping_add(1)), c"!region.contains(end + 1)");
            check!(!region.contains(end.wrapping_add(113)), c"!region.contains(end + 113)");
            check!(region.contains(start), c"region.contains(start)");
            check!(region.contains(start.wrapping_add(1)), c"region.contains(start + 1)");
            check!(region.contains(start.wrapping_add(size / 2)), c"region.contains(start + size / 2)");
            check!(region.contains(end.wrapping_sub(1)), c"region.contains(end - 1)");
            // Test two-arguments contains().
            check!(!region.contains_with_size(start.wrapping_sub(1), size), c"!region.contains(start - 1, size)");
            check!(!region.contains_with_size(start, size.wrapping_add(1)), c"!region.contains(start, size + 1)");
            check!(!region.contains_with_size(start.wrapping_sub(17), 17), c"!region.contains(start - 17, 17)");
            check!(
                !region.contains_with_size(start.wrapping_sub(17), size.wrapping_mul(2)),
                c"!region.contains(start - 17, size * 2)"
            );
            check!(!region.contains_with_size(end, 1), c"!region.contains(end, 1)");
            check!(
                !region.contains_with_size(end, 0usize.wrapping_sub(end)),
                c"!region.contains(end, static_cast<size_t>(0 - end))"
            );
            check!(region.contains_with_size(start, size), c"region.contains(start, size)");
            check!(region.contains_with_size(start, 10), c"region.contains(start, 10)");
            check!(region.contains_with_size(start.wrapping_add(11), 120), c"region.contains(start + 11, 120)");
            check!(region.contains_with_size(end.wrapping_sub(13), 13), c"region.contains(end - 13, 13)");
            check!(!region.contains_with_size(end, 0), c"!region.contains(end, 0)");
            // Zero-size queries.
            check!(!region.contains_with_size(start.wrapping_sub(10), 0), c"!region.contains(start - 10, 0)");
            check!(!region.contains_with_size(start.wrapping_sub(1), 0), c"!region.contains(start - 1, 0)");
            check!(!region.contains_with_size(end, 0), c"!region.contains(end, 0)");
            check!(!region.contains_with_size(end.wrapping_add(10), 0), c"!region.contains(end + 10, 0)");
            check!(region.contains_with_size(start, 0), c"region.contains(start, 0)");
            check!(region.contains_with_size(start.wrapping_add(10), 0), c"region.contains(start + 10, 0)");
            check!(region.contains_with_size(end.wrapping_sub(1), 0), c"region.contains(end - 1, 0)");
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAddressRegionTestContainsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AddressRegionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Contains".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                13,
            ),
            UniquePtrAddressRegionTestContainsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AddressRegionTestContainsTest>>(
                    TestFactoryImplVtable::<AddressRegionTestContainsTest>::new_address_region_test_contains_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTestContainsTestTestBodyStruct {
    pub start: usize,
    pub size: usize,
}

impl AddressRegionTestContainsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ADDRESS_REGION_TEST_CONTAINS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTestContainsTestVtable {
    pub destroy: unsafe fn(*mut AddressRegionTestContainsTest),
    pub delete: unsafe fn(*mut AddressRegionTestContainsTest),
    pub set_up: unsafe fn(*mut AddressRegionTestContainsTest),
    pub tear_down: unsafe fn(*mut AddressRegionTestContainsTest),
    pub test_body: unsafe fn(*mut AddressRegionTestContainsTest),
    pub setup: unsafe fn(*mut AddressRegionTestContainsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADDRESS_REGION_TEST_CONTAINS_TEST_VTABLE: rt::Const<(rt::VTable<AddressRegionTestContainsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AddressRegionTestContainsTestVtable {
            destroy: AddressRegionTestContainsTest::destroy,
            delete: |p0| unsafe {
                AddressRegionTestContainsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AddressRegionTestContainsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTestGetOverlapTest {
    pub base: Test,
}

impl AddressRegionTestGetOverlapTest {
    pub unsafe fn test_body(this: *mut Self) {
        let region = AddressRegion { address: 100, size: 20 };
        // No overlap.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(0, 20)).size()".as_ptr(),
                &0,
                &AddressRegion { address: 100, size: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(120, 20)).size()".as_ptr(),
                &0,
                &AddressRegion { address: 120, size: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Adjacent.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(80, 20)).size()".as_ptr(),
                &0,
                &AddressRegion { address: 100, size: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(120, 20)).size()".as_ptr(),
                &0,
                &AddressRegion { address: 120, size: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Simple overlap.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AddressRegion, AddressRegion>(
                &raw mut gtest_ar,
                c"AddressRegion(100, 10)".as_ptr(),
                c"region.GetOverlap(AddressRegion(90, 20))".as_ptr(),
                &AddressRegion::with_address(100, 10),
                &AddressRegion { address: 100, size: 10 },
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AddressRegion, AddressRegion>(
                &raw mut gtest_ar,
                c"AddressRegion(110, 10)".as_ptr(),
                c"region.GetOverlap(AddressRegion(110, 20))".as_ptr(),
                &AddressRegion::with_address(110, 10),
                &AddressRegion { address: 110, size: 10 },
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Full overlap.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AddressRegion, AddressRegion>(
                &raw mut gtest_ar,
                c"region".as_ptr(),
                c"region.GetOverlap(AddressRegion(90, 40))".as_ptr(),
                &raw const region,
                &AddressRegion { address: 100, size: 20 },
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Identical.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<AddressRegion, AddressRegion>(
                &raw mut gtest_ar,
                c"region".as_ptr(),
                c"region.GetOverlap(region)".as_ptr(),
                &raw const region,
                &AddressRegion { address: 100, size: 20 },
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Zero-sized regions.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(0, 0)).size()".as_ptr(),
                &0,
                &AddressRegion { address: 100, size: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(100, 0)).size()".as_ptr(),
                &0,
                &AddressRegion { address: 100, size: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(110, 0)).size()".as_ptr(),
                &0,
                &AddressRegion { address: 110, size: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"region.GetOverlap(AddressRegion(120, 0)).size()".as_ptr(),
                &0,
                &AddressRegion { address: 120, size: 0 }.size(),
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
                        c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ADDRESS_REGION_TEST_GET_OVERLAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_address_region_test_get_overlap_test_test_info() {
    *ADDRESS_REGION_TEST_GET_OVERLAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAddressRegionTestGetOverlapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AddressRegionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetOverlap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrAddressRegionTestGetOverlapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AddressRegionTestGetOverlapTest>>(
                    TestFactoryImplVtable::<AddressRegionTestGetOverlapTest>::new_address_region_test_get_overlap_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AddressRegionTestGetOverlapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ADDRESS_REGION_TEST_GET_OVERLAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTestGetOverlapTestVtable {
    pub destroy: unsafe fn(*mut AddressRegionTestGetOverlapTest),
    pub delete: unsafe fn(*mut AddressRegionTestGetOverlapTest),
    pub set_up: unsafe fn(*mut AddressRegionTestGetOverlapTest),
    pub tear_down: unsafe fn(*mut AddressRegionTestGetOverlapTest),
    pub test_body: unsafe fn(*mut AddressRegionTestGetOverlapTest),
    pub setup: unsafe fn(*mut AddressRegionTestGetOverlapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADDRESS_REGION_TEST_GET_OVERLAP_TEST_VTABLE: rt::Const<
    (rt::VTable<AddressRegionTestGetOverlapTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AddressRegionTestGetOverlapTestVtable {
        destroy: AddressRegionTestGetOverlapTest::destroy,
        delete: |p0| unsafe {
            AddressRegionTestGetOverlapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: AddressRegionTestGetOverlapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTestConstexprTest {
    pub base: Test,
}

impl AddressRegionTestConstexprTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static ADDRESS_REGION_TEST_CONSTEXPR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_address_region_test_constexpr_test_test_info() {
    *ADDRESS_REGION_TEST_CONSTEXPR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrAddressRegionTestConstexprTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"AddressRegionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Constexpr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                86,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".as_ptr(),
                86,
            ),
            UniquePtrAddressRegionTestConstexprTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<AddressRegionTestConstexprTest>>(
                    TestFactoryImplVtable::<AddressRegionTestConstexprTest>::new_address_region_test_constexpr_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl AddressRegionTestConstexprTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ADDRESS_REGION_TEST_CONSTEXPR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTestConstexprTestVtable {
    pub destroy: unsafe fn(*mut AddressRegionTestConstexprTest),
    pub delete: unsafe fn(*mut AddressRegionTestConstexprTest),
    pub set_up: unsafe fn(*mut AddressRegionTestConstexprTest),
    pub tear_down: unsafe fn(*mut AddressRegionTestConstexprTest),
    pub test_body: unsafe fn(*mut AddressRegionTestConstexprTest),
    pub setup: unsafe fn(*mut AddressRegionTestConstexprTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ADDRESS_REGION_TEST_CONSTEXPR_TEST_VTABLE: rt::Const<(rt::VTable<AddressRegionTestConstexprTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AddressRegionTestConstexprTestVtable {
            destroy: AddressRegionTestConstexprTest::destroy,
            delete: |p0| unsafe {
                AddressRegionTestConstexprTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: AddressRegionTestConstexprTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
