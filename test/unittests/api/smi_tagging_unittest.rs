// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/smi-tagging-unittest.cc

use crate::include::v8_internal::PlatformSmiTagging;
use crate::lib::memory::{UniquePtrSmiTaggingTestAssertCornerCasesTest, allocator, make_unique};
use crate::lib::string::string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
        const { assert!(u8::MAX as usize <= PlatformSmiTagging::SMI_MAX_VALUE as usize) };
        const { assert!(u8::MIN as usize <= PlatformSmiTagging::SMI_MAX_VALUE as usize) };
        // int16_t, uint16_t
        const { assert!(u16::MAX as usize <= PlatformSmiTagging::SMI_MAX_VALUE as usize) };
        const { assert!(u16::MIN as usize <= PlatformSmiTagging::SMI_MAX_VALUE as usize) };
        // int31_t, uint31_t
        // int32_t, uint32_t
        const { assert!(u32::MAX as usize > PlatformSmiTagging::SMI_MAX_VALUE as usize) };
        // int64_t, uint64_t
        const { assert!(usize::MAX > PlatformSmiTagging::SMI_MAX_VALUE as usize) };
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SmiTaggingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"AssertCornerCases".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/api/smi-tagging-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 23)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/api/smi-tagging-unittest.cc".as_ptr(), 23), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/api/smi-tagging-unittest.cc".as_ptr(), 23), UniquePtrSmiTaggingTestAssertCornerCasesTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SmiTaggingTestAssertCornerCasesTest>, UniquePtrSmiTaggingTestAssertCornerCasesTest>(TestFactoryImpl::<SmiTaggingTestAssertCornerCasesTest>::new_smi_tagging_test_assert_corner_cases_test())).0) as *mut TestFactoryBase)
    };
}

impl SmiTaggingTestAssertCornerCasesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(SMI_TAGGING_TEST_ASSERT_CORNER_CASES_TEST_VTABLE);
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
