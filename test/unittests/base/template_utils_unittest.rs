// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/template-utils-unittest.cc

use crate::lib::array::array;
use crate::lib::memory::{
    UniquePtrTemplateUtilsTestMakeArrayConstexprTest, UniquePtrTemplateUtilsTestMakeArraySimpleTest, allocator,
    make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::check_eq;
use crate::test_::unittests::copies::src::base::template_utils::make_array;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};

//
// Test make_array.
//

pub unsafe fn check_array_equals(arr1: *const array<i32, 3>, arr2: *const array<i32, 3>) {
    for i in 0..3usize {
        check_eq!(
            *array::<i32, 3>::index_const(arr1, i),
            *array::<i32, 3>::index_const(arr2, i),
            c"arr1[i] == arr2[i]"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTestMakeArraySimpleTest {
    pub base: Test,
}

impl TemplateUtilsTestMakeArraySimpleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let computed_array = make_array(TemplateUtilsTestMakeArraySimpleTestTestBodyClosure { _empty: 0 });
        let expected = array::<i32, 3> { __elems: [1, 4, 7] };
        check_array_equals(&raw const computed_array, &raw const expected);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTemplateUtilsTestMakeArraySimpleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TemplateUtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MakeArraySimple".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    27,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                27,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                27,
            ),
            UniquePtrTemplateUtilsTestMakeArraySimpleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TemplateUtilsTestMakeArraySimpleTest>>(TestFactoryImplVtable::<TemplateUtilsTestMakeArraySimpleTest>::new_template_utils_test_make_array_simple_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTestMakeArraySimpleTestTestBodyClosure {
    pub _empty: u8,
}

impl TemplateUtilsTestMakeArraySimpleTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) -> i32 { 1i32.wrapping_add(i.wrapping_mul(3)) }
}

impl TemplateUtilsTestMakeArraySimpleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const TEMPLATE_UTILS_TEST_MAKE_ARRAY_SIMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: TemplateUtilsTestMakeArraySimpleTestVtable {
        destroy: TemplateUtilsTestMakeArraySimpleTest::destroy,
        delete: |p0| unsafe {
            TemplateUtilsTestMakeArraySimpleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TemplateUtilsTestMakeArraySimpleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateUtilsTestMakeArrayConstexprTest {
    pub base: Test,
}

impl TemplateUtilsTestMakeArrayConstexprTest {
    pub unsafe fn test_body(this: *mut Self) { check_array_equals(COMPUTED_ARRAY.p(), TEST_BODY_EXPECTED.p()); }
}

pub static TEMPLATE_UTILS_TEST_MAKE_ARRAY_CONSTEXPR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_template_utils_test_make_array_constexpr_test_test_info() {
    *TEMPLATE_UTILS_TEST_MAKE_ARRAY_CONSTEXPR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrTemplateUtilsTestMakeArrayConstexprTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"TemplateUtilsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MakeArrayConstexpr".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/template-utils-unittest.cc".as_ptr(),
                37,
            ),
            UniquePtrTemplateUtilsTestMakeArrayConstexprTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<TemplateUtilsTestMakeArrayConstexprTest>>(TestFactoryImplVtable::<TemplateUtilsTestMakeArrayConstexprTest>::new_template_utils_test_make_array_constexpr_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static COMPUTED_ARRAY: rt::Const<array<i32, 3>> = rt::Const::new(array::<i32, 3> { __elems: [0, 2, 4] });

pub static TEST_BODY_EXPECTED: rt::Const<array<i32, 3>> = rt::Const::new(array::<i32, 3> { __elems: [0, 2, 4] });

impl TemplateUtilsTestMakeArrayConstexprTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const TEMPLATE_UTILS_TEST_MAKE_ARRAY_CONSTEXPR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: TemplateUtilsTestMakeArrayConstexprTestVtable {
        destroy: TemplateUtilsTestMakeArrayConstexprTest::destroy,
        delete: |p0| unsafe {
            TemplateUtilsTestMakeArrayConstexprTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TemplateUtilsTestMakeArrayConstexprTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
