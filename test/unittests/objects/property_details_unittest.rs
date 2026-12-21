// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/property-details-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrPropertyDetailsTestAsByteTest, UniquePtrPropertyDetailsTestExceedMaxEnumerationIndexTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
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
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn make_details(ret: Ptr<vector<PropertyDetails, allocator<PropertyDetails>>>) {
    *ret.m() = vector::new();
    let _result = rt::guard(ret);
    {
        let mut t = rt::room!([PropertyKind; 2]);
        *t.p().cast::<PropertyKind>().m() = PropertyKind::Data;
        *t.p().cast::<PropertyKind>().add(1).m() = PropertyKind::Accessor;
        let range = initializer_list::<PropertyKind>::of(t.p().raw());
        for kind in rt::values(range.begin(), range.end()) {
            let mut t_2 = rt::room!([PropertyConstness; 2]);
            *t_2.p().cast::<PropertyConstness>().m() = PropertyConstness::Const;
            *t_2.p().cast::<PropertyConstness>().add(1).m() = PropertyConstness::Mutable;
            let range_2 = initializer_list::<PropertyConstness>::of(t_2.p().raw());
            for constness in rt::values(range_2.begin(), range_2.end()) {
                rt::local!(t_3, [PropertyCellType; 5]);
                *t_3.cast::<PropertyCellType>().m() = PropertyCellType::Constant;
                *t_3.cast::<PropertyCellType>().add(1).m() = PropertyCellType::ConstantType;
                *t_3.cast::<PropertyCellType>().add(2).m() = PropertyCellType::Mutable;
                *t_3.cast::<PropertyCellType>().add(3).m() = PropertyCellType::Undefined;
                *t_3.cast::<PropertyCellType>().add(4).m() = PropertyCellType::NO_CELL;
                let range_3 = initializer_list::<PropertyCellType>::of(t_3.raw());
                for cell_type in rt::values(range_3.begin(), range_3.end()) {
                    for attrs in 0..8i32 {
                        let attributes = attrs as PropertyAttributes;
                        let mut details = PropertyDetails::with_kind(kind, attributes, cell_type, 0);
                        details = details.copy_with_constness(constness);
                        ret.push_back_copy(details);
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

rt::derives!(PropertyDetailsTestExceedMaxEnumerationIndexTest, base: Test);

impl PropertyDetailsTestExceedMaxEnumerationIndexTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let too_large_enum_index: i32 = i32::MAX;
        // Death tests will retry when run inside a loop, causing quadratic behaviour,
        // so just test set_index for a single PropertyDetails instead of all of
        // make_details().
        let mut details = PropertyDetails::with_kind(PropertyKind::Data, NONE, PropertyCellType::NO_CELL, 0);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(
                        c"details = details.set_index(too_large_enum_index)".p(),
                        t,
                        c"../../test/unittests/objects/property-details-unittest.cc".p(),
                        50,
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
                                details = details.set_index(too_large_enum_index);
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/objects/property-details-unittest.cc".p(),
                        50,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"PropertyDetailsTest".p(), rt::zeroed!(allocator<i8>))).0), c"ExceedMaxEnumerationIndex".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/objects/property-details-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 42)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/objects/property-details-unittest.cc".p(), 42), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/objects/property-details-unittest.cc".p(), 42), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrPropertyDetailsTestExceedMaxEnumerationIndexTest>(TestFactoryImpl::<PropertyDetailsTestExceedMaxEnumerationIndexTest>::new_property_details_test_exceed_max_enumeration_index_test())).0).release().cast())
    };
}

impl PropertyDetailsTestExceedMaxEnumerationIndexTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PROPERTY_DETAILS_TEST_EXCEED_MAX_ENUMERATION_INDEX_TEST_VTABLE));
        // This test will trigger a CHECK failure.
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: PropertyDetailsTestExceedMaxEnumerationIndexTestVtable {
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
pub struct PropertyDetailsTestAsByteTest {
    pub base: Test,
}

rt::derives!(PropertyDetailsTestAsByteTest, base: Test);

impl PropertyDetailsTestAsByteTest {
    pub unsafe fn test_body(&self) {
        rt::object!(vector<PropertyDetails, allocator<PropertyDetails>>, range = make_details());
        for original in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            if !matches!(original.cell_type(), PropertyCellType::NO_CELL) {
                continue;
            }
            let as_byte = original.to_byte();
            let from_byte = PropertyDetails::from_byte(as_byte);
            let _cmp = cmp_eq_impl_property_details(original, from_byte);
            rt::check!(_cmp, v8_fatal, c"original == from_byte");
        }
    }
}

pub static PROPERTY_DETAILS_TEST_AS_BYTE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_property_details_test_as_byte_test_test_info() {
    *PROPERTY_DETAILS_TEST_AS_BYTE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"PropertyDetailsTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AsByte".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/objects/property-details-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    53,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/objects/property-details-unittest.cc".p(),
                53,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/objects/property-details-unittest.cc".p(),
                53,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrPropertyDetailsTestAsByteTest>(
                    TestFactoryImpl::<PropertyDetailsTestAsByteTest>::new_property_details_test_as_byte_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl PropertyDetailsTestAsByteTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(PROPERTY_DETAILS_TEST_AS_BYTE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: PropertyDetailsTestAsByteTestVtable {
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
