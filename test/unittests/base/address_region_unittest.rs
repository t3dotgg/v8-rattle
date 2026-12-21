// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/address-region-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrAddressRegionTestConstexprTest, UniquePtrAddressRegionTestContainsTest,
    UniquePtrAddressRegionTestGetOverlapTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::address_region::AddressRegion;
use crate::src::base::logging::check;
use crate::src::base::macros::arraysize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTestContainsTest {
    pub base: Test,
}

rt::derives!(AddressRegionTestContainsTest, base: Test);

impl AddressRegionTestContainsTest {
    pub unsafe fn test_body(&self) {
        let mut test_cases: [AddressRegionTestContainsTestTestBodyStruct; 3] = [
            AddressRegionTestContainsTestTestBodyStruct { start: 153, size: 771 },
            AddressRegionTestContainsTestTestBodyStruct { start: 0, size: 227 },
            AddressRegionTestContainsTestTestBodyStruct { start: 18446744073709551169, size: 447 },
        ];
        for i in 0..arraysize!(test_cases) {
            let start = test_cases.p().cast::<AddressRegionTestContainsTestTestBodyStruct>().add(i).start;
            let size = test_cases.p().cast::<AddressRegionTestContainsTestTestBodyStruct>().add(i).size;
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

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AddressRegionTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Contains".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/address-region-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    13,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".p(),
                13,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".p(),
                13,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAddressRegionTestContainsTest>(
                    TestFactoryImpl::<AddressRegionTestContainsTest>::new_address_region_test_contains_test(),
                ))
                .0,
            )
            .release()
            .cast(),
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
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ADDRESS_REGION_TEST_CONTAINS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: AddressRegionTestContainsTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTestGetOverlapTest {
    pub base: Test,
}

rt::derives!(AddressRegionTestGetOverlapTest, base: Test);

impl AddressRegionTestGetOverlapTest {
    pub unsafe fn test_body(&self) {
        let region = AddressRegion { address: 100, size: 20 };
        // No overlap.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut AddressRegion { address: 100, size: 0 }.size()),
            u32,
            usize,
            c"0u",
            c"region.GetOverlap(AddressRegion(0, 20)).size()",
            c"../../test/unittests/base/address-region-unittest.cc",
            67
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut AddressRegion { address: 120, size: 0 }.size()),
            u32,
            usize,
            c"0u",
            c"region.GetOverlap(AddressRegion(120, 20)).size()",
            c"../../test/unittests/base/address-region-unittest.cc",
            68
        );
        // Adjacent.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut AddressRegion { address: 100, size: 0 }.size()),
            u32,
            usize,
            c"0u",
            c"region.GetOverlap(AddressRegion(80, 20)).size()",
            c"../../test/unittests/base/address-region-unittest.cc",
            70
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut AddressRegion { address: 120, size: 0 }.size()),
            u32,
            usize,
            c"0u",
            c"region.GetOverlap(AddressRegion(120, 20)).size()",
            c"../../test/unittests/base/address-region-unittest.cc",
            71
        );
        // Simple overlap.
        expect_eq!(
            Ptr::to(&mut AddressRegion::with_address(100, 10)),
            Ptr::to(&mut AddressRegion { address: 100, size: 10 }),
            AddressRegion,
            AddressRegion,
            c"AddressRegion(100, 10)",
            c"region.GetOverlap(AddressRegion(90, 20))",
            c"../../test/unittests/base/address-region-unittest.cc",
            73
        );
        expect_eq!(
            Ptr::to(&mut AddressRegion::with_address(110, 10)),
            Ptr::to(&mut AddressRegion { address: 110, size: 10 }),
            AddressRegion,
            AddressRegion,
            c"AddressRegion(110, 10)",
            c"region.GetOverlap(AddressRegion(110, 20))",
            c"../../test/unittests/base/address-region-unittest.cc",
            74
        );
        // Full overlap.
        expect_eq!(
            region.p(),
            Ptr::to(&mut AddressRegion { address: 100, size: 20 }),
            AddressRegion,
            AddressRegion,
            c"region",
            c"region.GetOverlap(AddressRegion(90, 40))",
            c"../../test/unittests/base/address-region-unittest.cc",
            76
        );
        // Identical.
        expect_eq!(
            region.p(),
            Ptr::to(&mut AddressRegion { address: 100, size: 20 }),
            AddressRegion,
            AddressRegion,
            c"region",
            c"region.GetOverlap(region)",
            c"../../test/unittests/base/address-region-unittest.cc",
            78
        );
        // Zero-sized regions.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut AddressRegion { address: 100, size: 0 }.size()),
            u32,
            usize,
            c"0u",
            c"region.GetOverlap(AddressRegion(0, 0)).size()",
            c"../../test/unittests/base/address-region-unittest.cc",
            80
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut AddressRegion { address: 100, size: 0 }.size()),
            u32,
            usize,
            c"0u",
            c"region.GetOverlap(AddressRegion(100, 0)).size()",
            c"../../test/unittests/base/address-region-unittest.cc",
            81
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut AddressRegion { address: 110, size: 0 }.size()),
            u32,
            usize,
            c"0u",
            c"region.GetOverlap(AddressRegion(110, 0)).size()",
            c"../../test/unittests/base/address-region-unittest.cc",
            82
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut AddressRegion { address: 120, size: 0 }.size()),
            u32,
            usize,
            c"0u",
            c"region.GetOverlap(AddressRegion(120, 0)).size()",
            c"../../test/unittests/base/address-region-unittest.cc",
            83
        );
    }
}

pub static ADDRESS_REGION_TEST_GET_OVERLAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_address_region_test_get_overlap_test_test_info() {
    *ADDRESS_REGION_TEST_GET_OVERLAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AddressRegionTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"GetOverlap".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/address-region-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    64,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".p(),
                64,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".p(),
                64,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAddressRegionTestGetOverlapTest>(
                    TestFactoryImpl::<AddressRegionTestGetOverlapTest>::new_address_region_test_get_overlap_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AddressRegionTestGetOverlapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ADDRESS_REGION_TEST_GET_OVERLAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: AddressRegionTestGetOverlapTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressRegionTestConstexprTest {
    pub base: Test,
}

rt::derives!(AddressRegionTestConstexprTest, base: Test);

impl AddressRegionTestConstexprTest {
    pub unsafe fn test_body(&self) {}
}

pub static ADDRESS_REGION_TEST_CONSTEXPR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_address_region_test_constexpr_test_test_info() {
    *ADDRESS_REGION_TEST_CONSTEXPR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"AddressRegionTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Constexpr".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/address-region-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    86,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".p(),
                86,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/address-region-unittest.cc".p(),
                86,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrAddressRegionTestConstexprTest>(
                    TestFactoryImpl::<AddressRegionTestConstexprTest>::new_address_region_test_constexpr_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl AddressRegionTestConstexprTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ADDRESS_REGION_TEST_CONSTEXPR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: AddressRegionTestConstexprTestVtable {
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
