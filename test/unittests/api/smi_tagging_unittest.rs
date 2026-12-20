// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/smi-tagging-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_4be1_34be1, make_unique_T_712};
use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiTaggingTest_AssertCornerCases_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiTaggingTest_AssertCornerCases_Test_vtable {
    pub destroy: unsafe fn(*mut SmiTaggingTest_AssertCornerCases_Test),
    pub delete: unsafe fn(*mut SmiTaggingTest_AssertCornerCases_Test),
    pub SetUp: unsafe fn(*mut SmiTaggingTest_AssertCornerCases_Test),
    pub TearDown: unsafe fn(*mut SmiTaggingTest_AssertCornerCases_Test),
    pub TestBody: unsafe fn(*mut SmiTaggingTest_AssertCornerCases_Test),
    pub Setup: unsafe fn(*mut SmiTaggingTest_AssertCornerCases_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmiTaggingTest_AssertCornerCases_Test_VTABLE: rt::Const<(
    rt::VTable<SmiTaggingTest_AssertCornerCases_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmiTaggingTest_AssertCornerCases_Test_vtable {
        destroy: SmiTaggingTest_AssertCornerCases_Test::dtor,
        delete: |p0| unsafe {
            SmiTaggingTest_AssertCornerCases_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmiTaggingTest_AssertCornerCases_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmiTaggingTest_AssertCornerCases_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmiTaggingTest_AssertCornerCases_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // int8_t, uint8_t
        // int16_t, uint16_t
        // int31_t, uint31_t
        // int32_t, uint32_t
        // int64_t, uint64_t
        // int8_t, uint8_t
        // int16_t, uint16_t
        // int31_t, uint31_t
        // int32_t, uint32_t
        // int64_t, uint64_t
    }
}

pub static SmiTaggingTest_AssertCornerCases_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmiTaggingTest_AssertCornerCases_Test_test_info_() {
    *SmiTaggingTest_AssertCornerCases_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_4be1_34be1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmiTaggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AssertCornerCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/api/smi-tagging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/api/smi-tagging-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/api/smi-tagging-unittest.cc".as_ptr(),
                23,
            ),
            __Cr_unique_ptr_4be1_34be1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SmiTaggingTest_AssertCornerCases_Test>>(TestFactoryImpl::<
                        SmiTaggingTest_AssertCornerCases_Test,
                    >::internal_new_f80b3(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmiTaggingTest_AssertCornerCases_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
