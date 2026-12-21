// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/template-utils-unittest.cc

use std::ptr;
use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrTemplateUtilsTestMakeArrayConstexprTest, UniquePtrTemplateUtilsTestMakeArraySimpleTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::check_eq;
use crate::test_::unittests::copies::src::base::template_utils::make_array;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

//
// Test make_array.

pub unsafe fn check_array_equals(arr1: Ptr<array<i32, 3>>, arr2: Ptr<array<i32, 3>>) {
    for i in 0..3usize {
        check_eq!(*arr1.index(i), *arr2.index(i), c"arr1[i] == arr2[i]");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTestMakeArraySimpleTest {
    pub base: Test,
}

rt::derives!(TemplateUtilsTestMakeArraySimpleTest, base: Test);

impl TemplateUtilsTestMakeArraySimpleTest {
    pub unsafe fn test_body(&self) {
        let computed_array = make_array(|i: i32| 1i32.wrapping_add(i.wrapping_mul(3)));
        let expected = array::<i32, 3> { __elems: [1, 4, 7] };
        check_array_equals(computed_array.p(), expected.p());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TemplateUtilsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MakeArraySimple".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/template-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 27)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/template-utils-unittest.cc".p(), 27), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/template-utils-unittest.cc".p(), 27), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTemplateUtilsTestMakeArraySimpleTest>(TestFactoryImpl::<TemplateUtilsTestMakeArraySimpleTest>::new_template_utils_test_make_array_simple_test())).0).release().cast())
    };
}

impl TemplateUtilsTestMakeArraySimpleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TEMPLATE_UTILS_TEST_MAKE_ARRAY_SIMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTestMakeArraySimpleTestVtable {
    pub destroy: unsafe fn(*mut TemplateUtilsTestMakeArraySimpleTest),
    pub delete: unsafe fn(*mut TemplateUtilsTestMakeArraySimpleTest),
    pub set_up: unsafe fn(*mut TemplateUtilsTestMakeArraySimpleTest),
    pub tear_down: unsafe fn(*mut TemplateUtilsTestMakeArraySimpleTest),
    pub test_body: unsafe fn(*mut TemplateUtilsTestMakeArraySimpleTest),
    pub setup: unsafe fn(*mut TemplateUtilsTestMakeArraySimpleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEMPLATE_UTILS_TEST_MAKE_ARRAY_SIMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<TemplateUtilsTestMakeArraySimpleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TemplateUtilsTestMakeArraySimpleTestVtable {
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
pub struct TemplateUtilsTestMakeArrayConstexprTest {
    pub base: Test,
}

rt::derives!(TemplateUtilsTestMakeArrayConstexprTest, base: Test);

impl TemplateUtilsTestMakeArrayConstexprTest {
    pub unsafe fn test_body(&self) { check_array_equals(COMPUTED_ARRAY.p(), TEST_BODY_EXPECTED.p()); }
}

pub static TEMPLATE_UTILS_TEST_MAKE_ARRAY_CONSTEXPR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_template_utils_test_make_array_constexpr_test_test_info() {
    *TEMPLATE_UTILS_TEST_MAKE_ARRAY_CONSTEXPR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"TemplateUtilsTest".p(), rt::zeroed!(allocator<i8>))).0), c"MakeArrayConstexpr".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/template-utils-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 37)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/template-utils-unittest.cc".p(), 37), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/template-utils-unittest.cc".p(), 37), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrTemplateUtilsTestMakeArrayConstexprTest>(TestFactoryImpl::<TemplateUtilsTestMakeArrayConstexprTest>::new_template_utils_test_make_array_constexpr_test())).0).release().cast())
    };
}

pub static COMPUTED_ARRAY: rt::Const<array<i32, 3>> = rt::Const::new(array::<i32, 3> { __elems: [0, 2, 4] });

pub static TEST_BODY_EXPECTED: rt::Const<array<i32, 3>> = rt::Const::new(array::<i32, 3> { __elems: [0, 2, 4] });

impl TemplateUtilsTestMakeArrayConstexprTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(TEMPLATE_UTILS_TEST_MAKE_ARRAY_CONSTEXPR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTestMakeArrayConstexprTestVtable {
    pub destroy: unsafe fn(*mut TemplateUtilsTestMakeArrayConstexprTest),
    pub delete: unsafe fn(*mut TemplateUtilsTestMakeArrayConstexprTest),
    pub set_up: unsafe fn(*mut TemplateUtilsTestMakeArrayConstexprTest),
    pub tear_down: unsafe fn(*mut TemplateUtilsTestMakeArrayConstexprTest),
    pub test_body: unsafe fn(*mut TemplateUtilsTestMakeArrayConstexprTest),
    pub setup: unsafe fn(*mut TemplateUtilsTestMakeArrayConstexprTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TEMPLATE_UTILS_TEST_MAKE_ARRAY_CONSTEXPR_TEST_VTABLE: rt::Const<(
    rt::VTable<TemplateUtilsTestMakeArrayConstexprTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TemplateUtilsTestMakeArrayConstexprTestVtable {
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
