// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/property-details-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrPropertyDetailsTestAsByteTest,
    UniquePtrPropertyDetailsTestExceedMaxEnumerationIndexTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::lib::vector::VectorPropertyDetails;
use crate::src::base::logging::v8_fatal;
use crate::src::objects::property_details::{
    NONE, PropertyAttributes, PropertyCellType, PropertyConstness, PropertyDetails, PropertyKind,
};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_property_details;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

pub unsafe fn make_details(ret: *mut VectorPropertyDetails) {
    *ret = VectorPropertyDetails::new();
    let _result = rt::guard(ret);
    {
        let mut t = rt::room!([PropertyKind; 2]);
        *(&raw mut t as *mut PropertyKind) = PropertyKind::Data;
        *(&raw mut t as *mut PropertyKind).add(1) = PropertyKind::Accessor;
        let range = initializer_list::<PropertyKind> { __begin: &raw mut t as *const PropertyKind, __size: 2 };
        for kind in rt::values(range.begin(), range.end()) {
            {
                let mut t_2 = rt::room!([PropertyConstness; 2]);
                *(&raw mut t_2 as *mut PropertyConstness) = PropertyConstness::Const;
                *(&raw mut t_2 as *mut PropertyConstness).add(1) = PropertyConstness::Mutable;
                let range_2 = initializer_list::<PropertyConstness> {
                    __begin: &raw mut t_2 as *const PropertyConstness,
                    __size: 2,
                };
                for constness in rt::values(range_2.begin(), range_2.end()) {
                    {
                        rt::local!(t_3, [PropertyCellType; 5]);
                        *(t_3 as *mut PropertyCellType) = PropertyCellType::Constant;
                        *(t_3 as *mut PropertyCellType).add(1) = PropertyCellType::ConstantType;
                        *(t_3 as *mut PropertyCellType).add(2) = PropertyCellType::Mutable;
                        *(t_3 as *mut PropertyCellType).add(3) = PropertyCellType::Undefined;
                        *(t_3 as *mut PropertyCellType).add(4) = PropertyCellType::NoCell;
                        let range_3 =
                            initializer_list::<PropertyCellType> { __begin: t_3 as *const PropertyCellType, __size: 5 };
                        for cell_type in rt::values(range_3.begin(), range_3.end()) {
                            for attrs in 0..8i32 {
                                let attributes = attrs as PropertyAttributes;
                                let mut details = PropertyDetails::with_kind(kind, attributes, cell_type, 0);
                                details = details.copy_with_constness(constness);
                                VectorPropertyDetails::push_back(ret, details);
                            }
                        }
                    }
                }
            }
        }
    }
    core::mem::forget(_result);
}

/// This test will trigger a CHECK failure.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDetailsTestExceedMaxEnumerationIndexTest {
    pub base: Test,
}

impl PropertyDetailsTestExceedMaxEnumerationIndexTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let too_large_enum_index: i32 = i32::MAX;
        // Death tests will retry when run inside a loop, causing quadratic behaviour,
        // so just test set_index for a single PropertyDetails instead of all of
        // make_details().
        let mut details = PropertyDetails::with_kind(PropertyKind::Data, NONE, PropertyCellType::NoCell, 0);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"details = details.set_index(too_large_enum_index)".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                        50,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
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
                                details = details.set_index(too_large_enum_index);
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
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                        50,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPropertyDetailsTestExceedMaxEnumerationIndexTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PropertyDetailsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ExceedMaxEnumerationIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrPropertyDetailsTestExceedMaxEnumerationIndexTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PropertyDetailsTestExceedMaxEnumerationIndexTest>>(TestFactoryImplVtable::<PropertyDetailsTestExceedMaxEnumerationIndexTest>::new_property_details_test_exceed_max_enumeration_index_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PropertyDetailsTestExceedMaxEnumerationIndexTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const PROPERTY_DETAILS_TEST_EXCEED_MAX_ENUMERATION_INDEX_TEST_VTABLE.0.0.slots as *const rt::Table;
        // This test will trigger a CHECK failure.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDetailsTestExceedMaxEnumerationIndexTestVtable {
    pub destroy: unsafe fn(*mut PropertyDetailsTestExceedMaxEnumerationIndexTest),
    pub delete: unsafe fn(*mut PropertyDetailsTestExceedMaxEnumerationIndexTest),
    pub set_up: unsafe fn(*mut PropertyDetailsTestExceedMaxEnumerationIndexTest),
    pub tear_down: unsafe fn(*mut PropertyDetailsTestExceedMaxEnumerationIndexTest),
    pub test_body: unsafe fn(*mut PropertyDetailsTestExceedMaxEnumerationIndexTest),
    pub setup: unsafe fn(*mut PropertyDetailsTestExceedMaxEnumerationIndexTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PROPERTY_DETAILS_TEST_EXCEED_MAX_ENUMERATION_INDEX_TEST_VTABLE: rt::Const<(
    rt::VTable<PropertyDetailsTestExceedMaxEnumerationIndexTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PropertyDetailsTestExceedMaxEnumerationIndexTestVtable {
        destroy: PropertyDetailsTestExceedMaxEnumerationIndexTest::destroy,
        delete: |p0| unsafe {
            PropertyDetailsTestExceedMaxEnumerationIndexTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: PropertyDetailsTestExceedMaxEnumerationIndexTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDetailsTestAsByteTest {
    pub base: Test,
}

impl PropertyDetailsTestAsByteTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            rt::object!(VectorPropertyDetails, range = make_details());
            for mut original in
                rt::values(VectorPropertyDetails::begin(range).__i, VectorPropertyDetails::end(range).__i)
            {
                if !matches!(original.cell_type(), PropertyCellType::NoCell) {
                    continue;
                }
                let as_byte = PropertyDetails::to_byte(&raw mut original);
                let from_byte = PropertyDetails::from_byte(as_byte);
                let _cmp = cmp_eq_impl_property_details(original, from_byte);
                rt::check!(_cmp, v8_fatal, c"original == from_byte");
            }
        }
    }
}

pub static PROPERTY_DETAILS_TEST_AS_BYTE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_property_details_test_as_byte_test_test_info() {
    *PROPERTY_DETAILS_TEST_AS_BYTE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrPropertyDetailsTestAsByteTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"PropertyDetailsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AsByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    53,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                53,
            ),
            UniquePtrPropertyDetailsTestAsByteTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<PropertyDetailsTestAsByteTest>>(
                    TestFactoryImplVtable::<PropertyDetailsTestAsByteTest>::new_property_details_test_as_byte_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PropertyDetailsTestAsByteTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const PROPERTY_DETAILS_TEST_AS_BYTE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDetailsTestAsByteTestVtable {
    pub destroy: unsafe fn(*mut PropertyDetailsTestAsByteTest),
    pub delete: unsafe fn(*mut PropertyDetailsTestAsByteTest),
    pub set_up: unsafe fn(*mut PropertyDetailsTestAsByteTest),
    pub tear_down: unsafe fn(*mut PropertyDetailsTestAsByteTest),
    pub test_body: unsafe fn(*mut PropertyDetailsTestAsByteTest),
    pub setup: unsafe fn(*mut PropertyDetailsTestAsByteTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static PROPERTY_DETAILS_TEST_AS_BYTE_TEST_VTABLE: rt::Const<(rt::VTable<PropertyDetailsTestAsByteTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PropertyDetailsTestAsByteTestVtable {
            destroy: PropertyDetailsTestAsByteTest::destroy,
            delete: |p0| unsafe {
                PropertyDetailsTestAsByteTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: PropertyDetailsTestAsByteTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
