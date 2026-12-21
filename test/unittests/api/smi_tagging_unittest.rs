// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/smi-tagging-unittest.cc

use std::ptr;
use crate::include::v8_internal::PlatformSmiTagging;
use crate::lib::memory::{UniquePtrSmiTaggingTestAssertCornerCasesTest, allocator, make_unique};
use crate::lib::string::string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiTaggingTestAssertCornerCasesTest {
    pub base: Test,
}

rt::derives!(SmiTaggingTestAssertCornerCasesTest, base: Test);

impl SmiTaggingTestAssertCornerCasesTest {
    pub unsafe fn test_body(&self) {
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

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"SmiTaggingTest".p(), rt::zeroed!(allocator<i8>))).0), c"AssertCornerCases".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/api/smi-tagging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 23)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/api/smi-tagging-unittest.cc".p(), 23), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/api/smi-tagging-unittest.cc".p(), 23), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrSmiTaggingTestAssertCornerCasesTest>(TestFactoryImpl::<SmiTaggingTestAssertCornerCasesTest>::new_smi_tagging_test_assert_corner_cases_test())).0).release().cast())
    };
}

impl SmiTaggingTestAssertCornerCasesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(SMI_TAGGING_TEST_ASSERT_CORNER_CASES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: SmiTaggingTestAssertCornerCasesTestVtable {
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
