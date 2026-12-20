// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/unique-array-unittest.cc

use crate::experimental::redline::commands::minimize_command::Call;
use crate::lib::algorithm::find_if_ptr;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::memory::{
    UniquePtrUniqueArrayTestEqualsTest, UniquePtrUniqueArrayTestFactoriesAndViewsTest,
    UniquePtrUniqueArrayTestMoveConstructionAndAssignmentTest, allocator, make_unique,
};
use crate::lib::span::{SpanI32_3, span};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{TupleI32I32I32_5, tuple};
use crate::src::base::unique_array::{UniqueArray, unique_copy_of, unique_copy_of_array, unique_copy_of_with_size_ptr};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_array, elements_are_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_ne_i32_unique_array;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher, ElementsAreMatcher, ElementsAreMatcherI32, PredicateFormatterFromMatcher,
    PredicateFormatterFromMatcherI32, elements_are, elements_are_3, make_predicate_formatter_from_matcher_2,
    make_predicate_formatter_from_matcher_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTestEqualsTest {
    pub base: Test,
}

impl UniqueArrayTestEqualsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut int_arr = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::make(&raw mut int_arr, 4);
        let _int_arr = rt::guard(&raw mut int_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"int_arr.size()".as_ptr(),
                &4,
                &<UniqueArray<i32>>::size(&raw const int_arr),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let find_non_zero = UniqueArrayTestEqualsTestTestBodyClosure { _empty: 0 };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut i32, *mut i32>(
                &raw mut gtest_ar,
                c"int_arr.end()".as_ptr(),
                c"std::find_if(int_arr.begin(), int_arr.end(), find_non_zero)".as_ptr(),
                &<UniqueArray<i32>>::end(&raw const int_arr),
                &find_if_ptr::<i32, UniqueArrayTestEqualsTestTestBodyClosure>(
                    <UniqueArray<i32>>::begin(&raw const int_arr),
                    <UniqueArray<i32>>::end(&raw const int_arr),
                    find_non_zero,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut init_arr1 = rt::room!(UniqueArray<i32>);
        unique_copy_of_array::<i32, 3>(&raw mut init_arr1, TEST_BODY_INIT.p());
        let _init_arr1 = rt::guard(&raw mut init_arr1);
        // Note: `const int` should also work: We initialize the unique array, but
        // afterwards it's non-modifiable.
        let mut init_arr2 = rt::room!(UniqueArray<i32>);
        unique_copy_of::<i32, span<i32, *const i32>, span<i32, *const i32>>(
            &raw mut init_arr2,
            span::<i32, *const i32>::from_arr::<3>(TEST_BODY_INIT.p()),
        );
        let _init_arr2 = rt::guard(&raw mut init_arr2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<UniqueArray<i32>, SpanI32_3>(
                &raw mut gtest_ar,
                c"init_arr1".as_ptr(),
                c"std::span(kInit)".as_ptr(),
                &raw const init_arr1,
                &SpanI32_3::new(TEST_BODY_INIT.p()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SpanI32_3, UniqueArray<i32>>(
                &raw mut gtest_ar,
                c"std::span(kInit)".as_ptr(),
                c"init_arr1".as_ptr(),
                &SpanI32_3::new(TEST_BODY_INIT.p()),
                &raw const init_arr1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_3::<UniqueArray<i32>>(
                &raw mut gtest_ar,
                c"init_arr1".as_ptr(),
                c"init_arr2".as_ptr(),
                &raw const init_arr1,
                &raw const init_arr2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_3::<UniqueArray<i32>>(
                &raw mut gtest_ar,
                c"init_arr2".as_ptr(),
                c"init_arr1".as_ptr(),
                &raw const init_arr2,
                &raw const init_arr1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_i32_unique_array(
                &raw mut gtest_ar,
                c"init_arr1".as_ptr(),
                c"int_arr".as_ptr(),
                &raw const init_arr1,
                &raw const int_arr,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrUniqueArrayTestEqualsTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"UniqueArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Equals".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        15,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                    15,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                    15,
                ),
                UniquePtrUniqueArrayTestEqualsTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<UniqueArrayTestEqualsTest>>(
                        TestFactoryImplVtable::<UniqueArrayTestEqualsTest>::new_unique_array_test_equals_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTestEqualsTestTestBodyClosure {
    pub _empty: u8,
}

impl UniqueArrayTestEqualsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, i: i32) -> bool { i != 0 }
}

pub static TEST_BODY_INIT: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

impl UniqueArrayTestEqualsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UNIQUE_ARRAY_TEST_EQUALS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: UniqueArrayTestEqualsTestVtable {
            destroy: UniqueArrayTestEqualsTest::destroy,
            delete: |p0| unsafe {
                UniqueArrayTestEqualsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: UniqueArrayTestEqualsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl Call<i32, bool, 0, (), 0> for UniqueArrayTestEqualsTestTestBodyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: i32) -> bool { UniqueArrayTestEqualsTestTestBodyClosure::call(this, i) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTestFactoriesAndViewsTest {
    pub base: Test,
}

impl UniqueArrayTestFactoriesAndViewsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut fill_arr = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::make_with_init(&raw mut fill_arr, 3, 42);
        let _fill_arr = rt::guard(&raw mut fill_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"fill_arr.size()".as_ptr(),
                &3,
                &<UniqueArray<i32>>::size(&raw const fill_arr),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                span<i32>,
                ElementsAreMatcher<TupleI32I32I32_5>,
                3,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                    42, 42, 42,
                )),
                c"fill_arr.as_span()".as_ptr(),
                &<UniqueArray<i32>>::as_span(&raw const fill_arr),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut const_fill_arr = rt::room!(UniqueArray<i32, *const i32>);
        UniqueArray::<i32, *const i32>::make_with_init_i32(&raw mut const_fill_arr, 2, 7);
        let _const_fill_arr = rt::guard(&raw mut const_fill_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"const_fill_arr.size()".as_ptr(),
                &2,
                &UniqueArray::<i32, *const i32>::size(&raw const const_fill_arr),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                span<i32, *const i32>,
                ElementsAreMatcherI32,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(7, 7)),
                c"const_fill_arr.as_span()".as_ptr(),
                &UniqueArray::<i32, *const i32>::as_span(&raw const const_fill_arr),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut copied_ptr = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::copied_from_data_ptr(
            &raw mut copied_ptr,
            UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p() as *const i32,
            3,
        );
        let _copied_ptr = rt::guard(&raw mut copied_ptr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, ElementsAreArrayMatcher<i32>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<i32>>(t_2.p(), {
                    elements_are_array(t.p(), UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<i32>>::call::<
                    span<i32>,
                    ElementsAreArrayMatcher<i32>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"copied_ptr.as_span()".as_ptr(),
                    &<UniqueArray<i32>>::as_span(&raw const copied_ptr),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<UniqueArray<i32>, SpanI32_3>(
                &raw mut gtest_ar,
                c"copied_ptr".as_ptr(),
                c"std::span(kInit)".as_ptr(),
                &raw const copied_ptr,
                &SpanI32_3::new(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut copied_span = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::copied_from(
            &raw mut copied_span,
            span::<i32, *const i32>::from_span_3(SpanI32_3::new(
                UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p(),
            )),
        );
        let _copied_span = rt::guard(&raw mut copied_span);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, ElementsAreArrayMatcher<i32>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<i32>>(t_2.p(), {
                    elements_are_array(t.p(), UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<i32>>::call::<
                    span<i32>,
                    ElementsAreArrayMatcher<i32>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"copied_span.as_span()".as_ptr(),
                    &<UniqueArray<i32>>::as_span(&raw const copied_span),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<UniqueArray<i32>, SpanI32_3>(
                &raw mut gtest_ar,
                c"copied_span".as_ptr(),
                c"std::span(kInit)".as_ptr(),
                &raw const copied_span,
                &SpanI32_3::new(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut const_copied_span = rt::room!(UniqueArray<i32, *const i32>);
        UniqueArray::<i32, *const i32>::copied_from(
            &raw mut const_copied_span,
            span::<i32, *const i32>::from_span_3(SpanI32_3::new(
                UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p(),
            )),
        );
        let _const_copied_span = rt::guard(&raw mut const_copied_span);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, ElementsAreArrayMatcher<i32>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<i32>>(t_2.p(), {
                    elements_are_array(t.p(), UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<i32>>::call::<
                    span<i32, *const i32>,
                    ElementsAreArrayMatcher<i32>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"const_copied_span.as_span()".as_ptr(),
                    &UniqueArray::<i32, *const i32>::as_span(&raw const const_copied_span),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<UniqueArray<i32, *const i32>, SpanI32_3>(
                &raw mut gtest_ar,
                c"const_copied_span".as_ptr(),
                c"std::span(kInit)".as_ptr(),
                &raw const const_copied_span,
                &SpanI32_3::new(UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut copy_of_ptr = rt::room!(UniqueArray<i32>);
        unique_copy_of_with_size_ptr::<i32>(
            &raw mut copy_of_ptr,
            UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT.p() as *const i32,
            2,
        );
        let _copy_of_ptr = rt::guard(&raw mut copy_of_ptr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<span<i32>, ElementsAreMatcherI32, 2, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(4, 11)),
                c"copy_of_ptr.as_span()".as_ptr(),
                &<UniqueArray<i32>>::as_span(&raw const copy_of_ptr),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<span<i32>, ElementsAreMatcherI32, 2, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(4, 11)),
                c"copied_span.first(2)".as_ptr(),
                &<UniqueArray<i32>>::first(&raw const copied_span, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<span<i32>, ElementsAreMatcherI32, 2, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(11, 3)),
                c"copied_span.last(2)".as_ptr(),
                &<UniqueArray<i32>>::last(&raw const copied_span, 2),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<span<i32>, ElementsAreMatcherI32, 2, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(11, 3)),
                c"copied_span.subspan(1)".as_ptr(),
                &<UniqueArray<i32>>::subspan(&raw const copied_span, 1, DYNAMIC_EXTENT),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcherI32::call::<span<i32>, ElementsAreMatcher<tuple<i32>>, 1, ()>(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<i32>>>(elements_are_3::<i32>(11)),
                c"copied_span.subspan(1, 1)".as_ptr(),
                &<UniqueArray<i32>>::subspan(&raw const copied_span, 1, 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_unique_array_test_factories_and_views_test_test_info() {
    *UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUniqueArrayTestFactoriesAndViewsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UniqueArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FactoriesAndViews".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrUniqueArrayTestFactoriesAndViewsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UniqueArrayTestFactoriesAndViewsTest>>(TestFactoryImplVtable::<UniqueArrayTestFactoriesAndViewsTest>::new_unique_array_test_factories_and_views_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_TEST_BODY_INIT: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

impl UniqueArrayTestFactoriesAndViewsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UNIQUE_ARRAY_TEST_FACTORIES_AND_VIEWS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: UniqueArrayTestFactoriesAndViewsTestVtable {
        destroy: UniqueArrayTestFactoriesAndViewsTest::destroy,
        delete: |p0| unsafe {
            UniqueArrayTestFactoriesAndViewsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UniqueArrayTestFactoriesAndViewsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UniqueArrayTestMoveConstructionAndAssignmentTest {
    pub base: Test,
}

impl UniqueArrayTestMoveConstructionAndAssignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut int_arr = rt::room!(UniqueArray<i32>);
        unique_copy_of_array::<i32, 3>(&raw mut int_arr, TEST_BODY_VALUES.p());
        let _int_arr = rt::guard(&raw mut int_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"3u".as_ptr(),
                c"int_arr.size()".as_ptr(),
                &3,
                &<UniqueArray<i32>>::size(&raw const int_arr),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(UniqueArray<i32>, move_constructed_arr = <UniqueArray<i32>>::construct(&raw mut int_arr));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<UniqueArray<i32>, SpanI32_3>(
                &raw mut gtest_ar,
                c"move_constructed_arr".as_ptr(),
                c"std::span(kValues)".as_ptr(),
                move_constructed_arr,
                &SpanI32_3::new(TEST_BODY_VALUES.p()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(UniqueArray<i32>, move_assigned_to_empty = <UniqueArray<i32>>::new());
        <UniqueArray<i32>>::assign(&raw mut move_assigned_to_empty, move_constructed_arr);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<UniqueArray<i32>, SpanI32_3>(
                &raw mut gtest_ar,
                c"move_assigned_to_empty".as_ptr(),
                c"std::span(kValues)".as_ptr(),
                &raw const move_assigned_to_empty,
                &SpanI32_3::new(TEST_BODY_VALUES.p()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut move_assigned_to_non_empty = rt::room!(UniqueArray<i32>);
        <UniqueArray<i32>>::make(&raw mut move_assigned_to_non_empty, 2);
        let _move_assigned_to_non_empty = rt::guard(&raw mut move_assigned_to_non_empty);
        <UniqueArray<i32>>::assign(&raw mut move_assigned_to_non_empty, &raw mut move_assigned_to_empty);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<UniqueArray<i32>, SpanI32_3>(
                &raw mut gtest_ar,
                c"move_assigned_to_non_empty".as_ptr(),
                c"std::span(kValues)".as_ptr(),
                &raw const move_assigned_to_non_empty,
                &SpanI32_3::new(TEST_BODY_VALUES.p()),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // All but the last array must be empty (length 0, nullptr data).
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<UniqueArray<i32>>::empty(&raw const int_arr)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        83,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"int_arr.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        <UniqueArray<i32>>::begin(&raw const int_arr).is_null()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"int_arr.begin() == nullptr".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<UniqueArray<i32>>::empty(move_constructed_arr)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_constructed_arr.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        <UniqueArray<i32>>::begin(move_constructed_arr).is_null()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_constructed_arr.begin() == nullptr".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<UniqueArray<i32>>::empty(
                        &raw const move_assigned_to_empty
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_assigned_to_empty.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        <UniqueArray<i32>>::begin(&raw const move_assigned_to_empty).is_null()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            __size: 50,
                            _of: std::marker::PhantomData,
                        },
                        88,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"move_assigned_to_empty.begin() == nullptr".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static UNIQUE_ARRAY_TEST_MOVE_CONSTRUCTION_AND_ASSIGNMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_unique_array_test_move_construction_and_assignment_test_test_info() {
    *UNIQUE_ARRAY_TEST_MOVE_CONSTRUCTION_AND_ASSIGNMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUniqueArrayTestMoveConstructionAndAssignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UniqueArrayTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveConstructionAndAssignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    66,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                66,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/unique-array-unittest.cc".as_ptr(),
                66,
            ),
            UniquePtrUniqueArrayTestMoveConstructionAndAssignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UniqueArrayTestMoveConstructionAndAssignmentTest>>(TestFactoryImplVtable::<UniqueArrayTestMoveConstructionAndAssignmentTest>::new_unique_array_test_move_construction_and_assignment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_VALUES: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

impl UniqueArrayTestMoveConstructionAndAssignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const UNIQUE_ARRAY_TEST_MOVE_CONSTRUCTION_AND_ASSIGNMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: UniqueArrayTestMoveConstructionAndAssignmentTestVtable {
        destroy: UniqueArrayTestMoveConstructionAndAssignmentTest::destroy,
        delete: |p0| unsafe {
            UniqueArrayTestMoveConstructionAndAssignmentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UniqueArrayTestMoveConstructionAndAssignmentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
