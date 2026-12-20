// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/smi-tagging-unittest.cc

use crate::lib::memory::{UniquePtrSmiTaggingTestAssertCornerCasesTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiTaggingTestAssertCornerCasesTest {
    pub base: Test,
}

impl SmiTaggingTestAssertCornerCasesTest {
    pub unsafe fn test_body(this: *mut Self) {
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmiTaggingTestAssertCornerCasesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmiTaggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssertCornerCases".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/smi-tagging-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/smi-tagging-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrSmiTaggingTestAssertCornerCasesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmiTaggingTestAssertCornerCasesTest>>(TestFactoryImplVtable::<SmiTaggingTestAssertCornerCasesTest>::new_smi_tagging_test_assert_corner_cases_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmiTaggingTestAssertCornerCasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMI_TAGGING_TEST_ASSERT_CORNER_CASES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiTaggingTestAssertCornerCasesTestVtable {
    pub destroy: unsafe fn(*mut SmiTaggingTestAssertCornerCasesTest),
    pub delete: unsafe fn(*mut SmiTaggingTestAssertCornerCasesTest),
    pub set_up: unsafe fn(*mut SmiTaggingTestAssertCornerCasesTest),
    pub tear_down: unsafe fn(*mut SmiTaggingTestAssertCornerCasesTest),
    pub test_body: unsafe fn(*mut SmiTaggingTestAssertCornerCasesTest),
    pub setup: unsafe fn(*mut SmiTaggingTestAssertCornerCasesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMI_TAGGING_TEST_ASSERT_CORNER_CASES_TEST_VTABLE: rt::Const<(
    rt::VTable<SmiTaggingTestAssertCornerCasesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmiTaggingTestAssertCornerCasesTestVtable {
        destroy: SmiTaggingTestAssertCornerCasesTest::destroy,
        delete: |p0| unsafe {
            SmiTaggingTestAssertCornerCasesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmiTaggingTestAssertCornerCasesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
