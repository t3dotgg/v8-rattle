// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/property-details-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_1f71, unique_ptr_868b, unique_ptr_DeathTest};
use crate::lib::__vector::vector::vector_PropertyDetails;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::src::objects::property_details::{
    NONE, PropertyAttributes, PropertyCellType, PropertyConstness, PropertyDetails, PropertyKind, property_cell_type,
    property_constness, property_kind,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_7c8a;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, GetTestTypeId, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

pub unsafe fn make_details(ret: *mut vector_PropertyDetails) {
    *ret = vector_PropertyDetails::new();
    let _result = rt::guard(ret);
    {
        let mut t_1 = rt::room!([PropertyKind; 2]);
        *(&raw mut t_1 as *mut PropertyKind) = property_kind::kData;
        *(&raw mut t_1 as *mut PropertyKind).add(1) = property_kind::kAccessor;
        let range_1 = initializer_list::<i32> { __begin_: &raw mut t_1 as *const PropertyKind, __size_: 2 };
        for kind in rt::values(range_1.begin(), range_1.end()) {
            {
                let mut t_2 = rt::room!([PropertyConstness; 2]);
                *(&raw mut t_2 as *mut PropertyConstness) = property_constness::kConst;
                *(&raw mut t_2 as *mut PropertyConstness).add(1) = property_constness::kMutable;
                let range_2 =
                    initializer_list::<i32> { __begin_: &raw mut t_2 as *const PropertyConstness, __size_: 2 };
                for constness in rt::values(range_2.begin(), range_2.end()) {
                    {
                        rt::local!(t_3, [PropertyCellType; 5]);
                        *(t_3 as *mut PropertyCellType) = property_cell_type::kConstant;
                        *(t_3 as *mut PropertyCellType).add(1) = property_cell_type::kConstantType;
                        *(t_3 as *mut PropertyCellType).add(2) = property_cell_type::kMutable;
                        *(t_3 as *mut PropertyCellType).add(3) = property_cell_type::kUndefined;
                        *(t_3 as *mut PropertyCellType).add(4) = property_cell_type::kNoCell;
                        let range_3 = initializer_list::<i32> { __begin_: t_3 as *const PropertyCellType, __size_: 5 };
                        for cell_type in rt::values(range_3.begin(), range_3.end()) {
                            for attrs in 0..8i32 {
                                let attributes = attrs as PropertyAttributes;
                                let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
                                    kind, attributes, cell_type, 0,
                                );
                                details = details.CopyWithConstness(constness);
                                vector_PropertyDetails::__Cr_push_back_T_7444b(ret, details);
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
pub struct PropertyDetailsTest_ExceedMaxEnumerationIndex_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDetailsTest_ExceedMaxEnumerationIndex_Test_vtable {
    pub destroy: unsafe fn(*mut PropertyDetailsTest_ExceedMaxEnumerationIndex_Test),
    pub delete: unsafe fn(*mut PropertyDetailsTest_ExceedMaxEnumerationIndex_Test),
    pub SetUp: unsafe fn(*mut PropertyDetailsTest_ExceedMaxEnumerationIndex_Test),
    pub TearDown: unsafe fn(*mut PropertyDetailsTest_ExceedMaxEnumerationIndex_Test),
    pub TestBody: unsafe fn(*mut PropertyDetailsTest_ExceedMaxEnumerationIndex_Test),
    pub Setup:
        unsafe fn(*mut PropertyDetailsTest_ExceedMaxEnumerationIndex_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PropertyDetailsTest_ExceedMaxEnumerationIndex_Test_VTABLE: rt::Const<(
    rt::VTable<PropertyDetailsTest_ExceedMaxEnumerationIndex_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PropertyDetailsTest_ExceedMaxEnumerationIndex_Test_vtable {
        destroy: PropertyDetailsTest_ExceedMaxEnumerationIndex_Test::dtor,
        delete: |p0| unsafe {
            PropertyDetailsTest_ExceedMaxEnumerationIndex_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: PropertyDetailsTest_ExceedMaxEnumerationIndex_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl PropertyDetailsTest_ExceedMaxEnumerationIndex_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const PropertyDetailsTest_ExceedMaxEnumerationIndex_Test_VTABLE.0.0.slots as *const rt::Table;
        // This test will trigger a CHECK failure.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let too_large_enum_index: i32 = i32::MAX;
        // Death tests will retry when run inside a loop, causing quadratic behaviour,
        // so just test set_index for a single PropertyDetails instead of all of
        // make_details().
        let mut details = PropertyDetails::new_PropertyKind_PropertyAttributes_PropertyCellTyp(
            property_kind::kData,
            NONE,
            property_cell_type::kNoCell,
            0,
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"details = details.set_index(too_large_enum_index)".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                details = details.set_index(too_large_enum_index);
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                        50,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static PropertyDetailsTest_ExceedMaxEnumerationIndex_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PropertyDetailsTest_ExceedMaxEnumerationIndex_Test_test_info_() {
    *PropertyDetailsTest_ExceedMaxEnumerationIndex_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1f71);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PropertyDetailsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ExceedMaxEnumerationIndex".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                42,
            ),
            unique_ptr_1f71::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PropertyDetailsTest_ExceedMaxEnumerationIndex_Test>>(
                    TestFactoryImpl::<PropertyDetailsTest_ExceedMaxEnumerationIndex_Test>::internal_new_f13ee(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PropertyDetailsTest_ExceedMaxEnumerationIndex_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDetailsTest_AsByte_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDetailsTest_AsByte_Test_vtable {
    pub destroy: unsafe fn(*mut PropertyDetailsTest_AsByte_Test),
    pub delete: unsafe fn(*mut PropertyDetailsTest_AsByte_Test),
    pub SetUp: unsafe fn(*mut PropertyDetailsTest_AsByte_Test),
    pub TearDown: unsafe fn(*mut PropertyDetailsTest_AsByte_Test),
    pub TestBody: unsafe fn(*mut PropertyDetailsTest_AsByte_Test),
    pub Setup: unsafe fn(*mut PropertyDetailsTest_AsByte_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static PropertyDetailsTest_AsByte_Test_VTABLE: rt::Const<(rt::VTable<PropertyDetailsTest_AsByte_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PropertyDetailsTest_AsByte_Test_vtable {
            destroy: PropertyDetailsTest_AsByte_Test::dtor,
            delete: |p0| unsafe {
                PropertyDetailsTest_AsByte_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: PropertyDetailsTest_AsByte_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl PropertyDetailsTest_AsByte_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const PropertyDetailsTest_AsByte_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            rt::local!(range_1, vector_PropertyDetails);
            make_details(range_1);
            let _range_1 = rt::guard(range_1);
            for mut original in
                rt::values(vector_PropertyDetails::begin(range_1).__i_, vector_PropertyDetails::end(range_1).__i_)
            {
                if original.cell_type() != property_cell_type::kNoCell {
                    continue;
                }
                let as_byte = PropertyDetails::ToByte(&raw mut original);
                let from_byte = PropertyDetails::FromByte(as_byte);
                let _cmp = CmpEQImpl_7c8a(original, from_byte);
                rt::check!(_cmp, V8_Fatal, c"original == from_byte");
            }
        }
    }
}

pub static PropertyDetailsTest_AsByte_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_PropertyDetailsTest_AsByte_Test_test_info_() {
    *PropertyDetailsTest_AsByte_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_868b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"PropertyDetailsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AsByte".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                53,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/objects/property-details-unittest.cc".as_ptr(),
                53,
            ),
            unique_ptr_868b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<PropertyDetailsTest_AsByte_Test>>(TestFactoryImpl::<
                    PropertyDetailsTest_AsByte_Test,
                >::internal_new_277c7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl PropertyDetailsTest_AsByte_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
