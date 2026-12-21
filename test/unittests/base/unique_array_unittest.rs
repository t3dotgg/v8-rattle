// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/unique-array-unittest.cc

use std::ptr;
use crate::lib::algorithm::find_if_ptr;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::memory::{
    UniquePtrUniqueArrayTestEqualsTest, UniquePtrUniqueArrayTestFactoriesAndViewsTest,
    UniquePtrUniqueArrayTestMoveConstructionAndAssignmentTest, allocator, make_unique,
};
use crate::lib::span::{span, span_2};
use crate::lib::string::string;
use crate::lib::tuple::tuple_1_2;
use crate::src::base::unique_array::{UniqueArray, unique_copy_of, unique_copy_of_array, unique_copy_of_with_size};
use crate::src::copies::lib::tuple::TupleI32I32;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_array, elements_are_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i32_unique_array;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher, PredicateFormatterFromMatcher, elements_are_with_2_matchers, elements_are_with_matcher,
    make_predicate_formatter_from_matcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTestEqualsTest {
    pub base: Test,
}

rt::derives!(UniqueArrayTestEqualsTest, base: Test);

impl UniqueArrayTestEqualsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(mut int_arr = UniqueArray::<i32>::make(4));
        expect_eq!(
            Ptr::to(&mut 4),
            Ptr::to(&mut int_arr.size()),
            u32,
            usize,
            c"4u",
            c"int_arr.size()",
            c"../../test/unittests/base/unique-array-unittest.cc",
            17
        );
        let find_non_zero = |i: i32| i != 0;
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"int_arr.end()".p(), c"std::find_if(int_arr.begin(), int_arr.end(), find_non_zero)".p(), Ptr::to(&mut int_arr.end()), Ptr::to(&mut find_if_ptr(int_arr.begin(), int_arr.end(), find_non_zero))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        20,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(UniqueArray<i32>, mut init_arr1 = unique_copy_of_array::<i32, 3>(TEST_BODY_INIT.p()));
        // Note: `const int` should also work: We initialize the unique array, but
        // afterwards it's non-modifiable.
        rt::object!(UniqueArray<i32>, mut init_arr2 = unique_copy_of::<span<i32>, i32, span<i32>>(span::<i32>::from_arr::<3>(TEST_BODY_INIT.p())));
        expect_eq!(init_arr1.p(), Ptr::to(&mut span_2::<i32, 3>::new(TEST_BODY_INIT.p())), UniqueArray<i32>, span_2<i32, 3>, c"init_arr1", c"std::span(kInit)", c"../../test/unittests/base/unique-array-unittest.cc", 27);
        expect_eq!(Ptr::to(&mut span_2::<i32, 3>::new(TEST_BODY_INIT.p())), init_arr1.p(), span_2<i32, 3>, UniqueArray<i32>, c"std::span(kInit)", c"init_arr1", c"../../test/unittests/base/unique-array-unittest.cc", 28);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<UniqueArray<i32>>(c"init_arr1".p(), c"init_arr2".p(), init_arr1.p(), init_arr2.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        29,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<UniqueArray<i32>>(c"init_arr2".p(), c"init_arr1".p(), init_arr2.p(), init_arr1.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        30,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i32_unique_array(c"init_arr1".p(), c"int_arr".p(), init_arr1.p(), int_arr.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/unique-array-unittest.cc".p(),
                    31,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"UniqueArrayTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Equals".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/unique-array-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    15,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/unique-array-unittest.cc".p(),
                15,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/unique-array-unittest.cc".p(),
                15,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrUniqueArrayTestEqualsTest>(
                    TestFactoryImpl::<UniqueArrayTestEqualsTest>::new_unique_array_test_equals_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static TEST_BODY_INIT: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

impl UniqueArrayTestEqualsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UNIQUE_ARRAY_TEST_EQUALS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTestEqualsTestVtable {
    pub destroy: unsafe fn(*mut UniqueArrayTestEqualsTest),
    pub delete: unsafe fn(*mut UniqueArrayTestEqualsTest),
    pub set_up: unsafe fn(*mut UniqueArrayTestEqualsTest),
    pub tear_down: unsafe fn(*mut UniqueArrayTestEqualsTest),
    pub test_body: unsafe fn(*mut UniqueArrayTestEqualsTest),
    pub setup: unsafe fn(*mut UniqueArrayTestEqualsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIQUE_ARRAY_TEST_EQUALS_TEST_VTABLE: rt::Const<(rt::VTable<UniqueArrayTestEqualsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UniqueArrayTestEqualsTestVtable {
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
pub struct UniqueArrayTestFactoriesAndViewsTest {
    pub base: Test,
}

rt::derives!(UniqueArrayTestFactoriesAndViewsTest, base: Test);

impl UniqueArrayTestFactoriesAndViewsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(mut fill_arr = UniqueArray::<i32>::make_with_init(3, 42));
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut fill_arr.size()),
            u32,
            usize,
            c"3u",
            c"fill_arr.size()",
            c"../../test/unittests/base/unique-array-unittest.cc",
            36
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_i32(42, 42, 42)).call_i32::<3>(c"fill_arr.as_span()".p(), Ptr::to(&mut fill_arr.as_span())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        37,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(mut const_fill_arr = UniqueArray::<i32>::make_with_init_i32(2, 7));
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut const_fill_arr.size()),
            u32,
            usize,
            c"2u",
            c"const_fill_arr.size()",
            c"../../test/unittests/base/unique-array-unittest.cc",
            40
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(7, 7)).call_2::<span<i32>, Matcher<Ptr<i32>, i32>, i32, 0>(c"const_fill_arr.as_span()".p(), Ptr::to(&mut const_fill_arr.as_span())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        41,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(mut copied_ptr = UniqueArray::<i32>::copied_from_data(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p().cast(), 3));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    ElementsAreArrayMatcher<i32>,
                    t = elements_are_array(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p())
                );
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<i32>>(t)
                );
                t_2.call_i32::<0>(gtest_ar.p(), c"copied_ptr.as_span()".p(), Ptr::to(&mut copied_ptr.as_span()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        45,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(copied_ptr.p(), Ptr::to(&mut span_2::<i32, 3>::new(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p())), UniqueArray<i32>, span_2<i32, 3>, c"copied_ptr", c"std::span(kInit)", c"../../test/unittests/base/unique-array-unittest.cc", 46);
        rt::object!(mut copied_span = UniqueArray::<i32>::copied_from(span::from_span_3(span_2::new(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p()))));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    ElementsAreArrayMatcher<i32>,
                    t = elements_are_array(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p())
                );
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<i32>>(t)
                );
                t_2.call_i32::<0>(gtest_ar.p(), c"copied_span.as_span()".p(), Ptr::to(&mut copied_span.as_span()));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        49,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(copied_span.p(), Ptr::to(&mut span_2::<i32, 3>::new(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p())), UniqueArray<i32>, span_2<i32, 3>, c"copied_span", c"std::span(kInit)", c"../../test/unittests/base/unique-array-unittest.cc", 50);
        rt::object!(mut const_copied_span = UniqueArray::<i32>::copied_from_i32(span::from_span_3(span_2::new(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p()))));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    ElementsAreArrayMatcher<i32>,
                    t = elements_are_array(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p())
                );
                rt::object!(
                    PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<ElementsAreArrayMatcher<i32>>(t)
                );
                t_2.call_2::<span<i32>, (), (), 0>(
                    gtest_ar.p(),
                    c"const_copied_span.as_span()".p(),
                    Ptr::to(&mut const_copied_span.as_span()),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        54,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(const_copied_span.p(), Ptr::to(&mut span_2::<i32, 3>::new(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p())), UniqueArray<i32>, span_2<i32, 3>, c"const_copied_span", c"std::span(kInit)", c"../../test/unittests/base/unique-array-unittest.cc", 55);
        rt::object!(UniqueArray<i32>, mut copy_of_ptr = unique_copy_of_with_size::<i32>(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p().cast(), 2));
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(4, 11)).call_i32::<0>(c"copy_of_ptr.as_span()".p(), Ptr::to(&mut copy_of_ptr.as_span())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        58,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(4, 11)).call_i32::<0>(c"copied_span.first(2)".p(), Ptr::to(&mut copied_span.first(2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        60,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(11, 3)).call_i32::<0>(c"copied_span.last(2)".p(), Ptr::to(&mut copied_span.last(2))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        61,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_2_matchers::<_, TupleI32I32>(11, 3)).call_i32::<0>(c"copied_span.subspan(1)".p(), Ptr::to(&mut copied_span.subspan(1, DYNAMIC_EXTENT))));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".p(),
                        62,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1_2>(11)).call_i32::<0>(c"copied_span.subspan(1, 1)".p(), Ptr::to(&mut copied_span.subspan(1, 1))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/unique-array-unittest.cc".p(),
                    63,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_unique_array_test_factories_and_views_test_test_info() {
    *UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UniqueArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"FactoriesAndViews".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/unique-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 34)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/unique-array-unittest.cc".p(), 34), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/unique-array-unittest.cc".p(), 34), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUniqueArrayTestFactoriesAndViewsTest>(TestFactoryImpl::<UniqueArrayTestFactoriesAndViewsTest>::new_unique_array_test_factories_and_views_test())).0).release().cast())
    };
}

pub static UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

impl UniqueArrayTestFactoriesAndViewsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTestFactoriesAndViewsTestVtable {
    pub destroy: unsafe fn(*mut UniqueArrayTestFactoriesAndViewsTest),
    pub delete: unsafe fn(*mut UniqueArrayTestFactoriesAndViewsTest),
    pub set_up: unsafe fn(*mut UniqueArrayTestFactoriesAndViewsTest),
    pub tear_down: unsafe fn(*mut UniqueArrayTestFactoriesAndViewsTest),
    pub test_body: unsafe fn(*mut UniqueArrayTestFactoriesAndViewsTest),
    pub setup: unsafe fn(*mut UniqueArrayTestFactoriesAndViewsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_VTABLE: rt::Const<(
    rt::VTable<UniqueArrayTestFactoriesAndViewsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UniqueArrayTestFactoriesAndViewsTestVtable {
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
pub struct UniqueArrayTestMoveConstructionAndAssignmentTest {
    pub base: Test,
}

rt::derives!(UniqueArrayTestMoveConstructionAndAssignmentTest, base: Test);

impl UniqueArrayTestMoveConstructionAndAssignmentTest {
    pub unsafe fn test_body(&self) {
        rt::object!(UniqueArray<i32>, mut int_arr = unique_copy_of_array::<i32, 3>(TEST_BODY_VALUES.p()));
        expect_eq!(
            Ptr::to(&mut 3),
            Ptr::to(&mut int_arr.size()),
            u32,
            usize,
            c"3u",
            c"int_arr.size()",
            c"../../test/unittests/base/unique-array-unittest.cc",
            69
        );
        rt::object!(move_constructed_arr = UniqueArray::<i32>::construct(int_arr.p()));
        expect_eq!(move_constructed_arr, Ptr::to(&mut span_2::<i32, 3>::new(TEST_BODY_VALUES.p())), UniqueArray<i32>, span_2<i32, 3>, c"move_constructed_arr", c"std::span(kValues)", c"../../test/unittests/base/unique-array-unittest.cc", 72);
        rt::scoped!(UniqueArray<i32>, move_assigned_to_empty = UniqueArray::<i32>::new());
        move_assigned_to_empty.assign(move_constructed_arr);
        expect_eq!(move_assigned_to_empty.p(), Ptr::to(&mut span_2::<i32, 3>::new(TEST_BODY_VALUES.p())), UniqueArray<i32>, span_2<i32, 3>, c"move_assigned_to_empty", c"std::span(kValues)", c"../../test/unittests/base/unique-array-unittest.cc", 76);
        rt::object!(mut move_assigned_to_non_empty = UniqueArray::<i32>::make(2));
        move_assigned_to_non_empty.assign(move_assigned_to_empty.p());
        expect_eq!(move_assigned_to_non_empty.p(), Ptr::to(&mut span_2::<i32, 3>::new(TEST_BODY_VALUES.p())), UniqueArray<i32>, span_2<i32, 3>, c"move_assigned_to_non_empty", c"std::span(kValues)", c"../../test/unittests/base/unique-array-unittest.cc", 80);
        // All but the last array must be empty (length 0, nullptr data).
        expect_true!(int_arr.empty(), c"../../test/unittests/base/unique-array-unittest.cc", c"int_arr.empty()", 83);
        expect_true!(
            int_arr.begin().is_null(),
            c"../../test/unittests/base/unique-array-unittest.cc",
            c"int_arr.begin() == nullptr",
            84
        );
        expect_true!(
            move_constructed_arr.empty(),
            c"../../test/unittests/base/unique-array-unittest.cc",
            c"move_constructed_arr.empty()",
            85
        );
        expect_true!(
            move_constructed_arr.begin().is_null(),
            c"../../test/unittests/base/unique-array-unittest.cc",
            c"move_constructed_arr.begin() == nullptr",
            86
        );
        expect_true!(
            move_assigned_to_empty.empty(),
            c"../../test/unittests/base/unique-array-unittest.cc",
            c"move_assigned_to_empty.empty()",
            87
        );
        expect_true_2!(
            move_assigned_to_empty.begin().is_null(),
            c"../../test/unittests/base/unique-array-unittest.cc",
            c"move_assigned_to_empty.begin() == nullptr",
            88
        );
    }
}

pub static UNIQUE_ARRAY_TEST_MOVE_CONSTRUCTION_AND_ASSIGNMENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_unique_array_test_move_construction_and_assignment_test_test_info() {
    *UNIQUE_ARRAY_TEST_MOVE_CONSTRUCTION_AND_ASSIGNMENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UniqueArrayTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveConstructionAndAssignment".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/unique-array-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 66)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/unique-array-unittest.cc".p(), 66), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/unique-array-unittest.cc".p(), 66), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUniqueArrayTestMoveConstructionAndAssignmentTest>(TestFactoryImpl::<UniqueArrayTestMoveConstructionAndAssignmentTest>::new_unique_array_test_move_construction_and_assignment_test())).0).release().cast())
    };
}

pub static TEST_BODY_VALUES: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

impl UniqueArrayTestMoveConstructionAndAssignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UNIQUE_ARRAY_TEST_MOVE_CONSTRUCTION_AND_ASSIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTestMoveConstructionAndAssignmentTestVtable {
    pub destroy: unsafe fn(*mut UniqueArrayTestMoveConstructionAndAssignmentTest),
    pub delete: unsafe fn(*mut UniqueArrayTestMoveConstructionAndAssignmentTest),
    pub set_up: unsafe fn(*mut UniqueArrayTestMoveConstructionAndAssignmentTest),
    pub tear_down: unsafe fn(*mut UniqueArrayTestMoveConstructionAndAssignmentTest),
    pub test_body: unsafe fn(*mut UniqueArrayTestMoveConstructionAndAssignmentTest),
    pub setup: unsafe fn(*mut UniqueArrayTestMoveConstructionAndAssignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UNIQUE_ARRAY_TEST_MOVE_CONSTRUCTION_AND_ASSIGNMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<UniqueArrayTestMoveConstructionAndAssignmentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UniqueArrayTestMoveConstructionAndAssignmentTestVtable {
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
