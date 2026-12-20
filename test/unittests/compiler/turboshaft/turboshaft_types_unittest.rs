// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrTurboshaftTypesTestFloat32LeastUpperBoundTest, UniquePtrTurboshaftTypesTestFloat32Test,
    UniquePtrTurboshaftTypesTestFloat64LeastUpperBoundTest, UniquePtrTurboshaftTypesTestFloat64Test,
    UniquePtrTurboshaftTypesTestWord32LeastUpperBoundTest, UniquePtrTurboshaftTypesTestWord32Test,
    UniquePtrTurboshaftTypesTestWord64LeastUpperBoundTest, UniquePtrTurboshaftTypesTestWord64Test,
    UniquePtrTurboshaftTypesTestWordIntersectWrappingRangesTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::logging::{cmp_gt_impl, v8_fatal};
use crate::src::compiler::turboshaft::types::{
    Float32Type, Float64Type, FloatTypeSpecial, MAX_SET_SIZE, ResolutionMode, Type, Word32Type, Word64Type,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_turboshaft_types_test;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_2, expect_true_3, expect_true_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTest {
    pub base: TestWithNativeContextAndZone,
}

impl TurboshaftTypesTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TestWithNativeContextAndZone::destroy(this as *mut TestWithNativeContextAndZone);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithNativeContextAndZone::construct(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestVtable {
            destroy: TurboshaftTypesTest::destroy,
            delete: |p0| unsafe {
                TurboshaftTypesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord32Test {
    pub base: TurboshaftTypesTest,
}

impl TurboshaftTypesTestWord32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let max_value: u32 = u32::MAX;
        // Complete range
        let t = Word32Type::any();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(0),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        25,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(800),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        26,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(800).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(max_value),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        27,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(max_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[0, 1]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        28,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({0, 1}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::of(&[0, max_value]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        29,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({0, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::of(&[3, 9, max_value.wrapping_sub(1)]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        30,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({3, 9, max_value - 1}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            0,
                            10,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        31,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(0, 10, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            800,
                            1200,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        32,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(800, 1200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            1,
                            max_value.wrapping_sub(1),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        33,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(1, max_value - 1, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            0,
                            max_value,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        34,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(0, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            max_value.wrapping_sub(20),
                            20,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        35,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(max_value - 20, 20, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            1000,
                            999,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        36,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(1000, 999, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::any(),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        37,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &raw const t,
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        38,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        // Range (non-wrapping)
        let t = Word32Type::range_with_from(
            100,
            300,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(0),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        44,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(99),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        45,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(99).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(100),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        46,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(100).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(250),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        47,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(250).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(300),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        48,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(300).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(301),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        49,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(301).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[0, 150]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        50,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 150}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[99, 100]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        51,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({99, 100}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        expect_true_3!(
            Word32Type::is_subtype_of(
                &Word32Type::set_initializer_list(
                    initializer_list::<u32>::of(&[100, 105]),
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                ),
                &raw const t
            ),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"Word32Type::Set({100, 105}, zone()).IsSubtypeOf(t)"
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[150, 200, 250]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        53,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({150, 200, 250}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[150, 300]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        54,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({150, 300}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[300, 301]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        55,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({300, 301}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            50,
                            150,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        56,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(50, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            99,
                            150,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        57,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(99, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            100,
                            150,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        58,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(100, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            150,
                            250,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        59,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(150, 250, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            250,
                            300,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        60,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(250, 300, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            250,
                            301,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        61,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(250, 301, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            99,
                            301,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        62,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(99, 301, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            800,
                            9000,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        63,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(800, 9000, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            max_value.wrapping_sub(100),
                            100,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        65,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(max_value - 100, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            250,
                            200,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        66,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(250, 200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::any(),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        67,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &raw const t,
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        68,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        // Range (wrapping)
        let large_value = max_value.wrapping_sub(1000);
        let t = Word32Type::range_with_from(
            large_value,
            800,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(0),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        75,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(800),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        76,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(800).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(801),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        77,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(801).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(5000),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        78,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(5000).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(large_value.wrapping_sub(1)),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        79,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(large_value - 1).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(large_value),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        80,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(large_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(large_value.wrapping_add(5)),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        81,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(large_value + 5).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(max_value),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        82,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(max_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[0, 800]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        83,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({0, 800}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[0, 801]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        84,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 801}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[0, 600, 900]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        85,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 600, 900}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::of(&[0, max_value]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        86,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({0, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::of(&[100, max_value.wrapping_sub(100)]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        87,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({100, max_value - 100}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::of(&[large_value.wrapping_sub(1), large_value.wrapping_add(5)]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        89,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({large_value - 1, large_value + 5}, zone()) .IsSubtypeOf(t)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::of(&[
                                large_value,
                                large_value.wrapping_add(5),
                                max_value.wrapping_sub(5)
                            ]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        92,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(t_3.p(), &raw const gtest_are_.assertion_result, c"Word32Type::Set({large_value, large_value + 5, max_value - 5}, zone()) .IsSubtypeOf(t)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            0,
                            800,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        93,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(0, 800, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            100,
                            300,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        94,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(100, 300, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            0,
                            801,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        95,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(0, 801, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            200,
                            max_value.wrapping_sub(200),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        97,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(200, max_value - 200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            large_value.wrapping_sub(1),
                            max_value,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        99,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(large_value - 1, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            large_value,
                            max_value,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        101,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(large_value, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            large_value.wrapping_add(100),
                            max_value.wrapping_sub(100),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        103,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(large_value + 100, max_value - 100, zone()) .IsSubtypeOf(t)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            large_value,
                            800,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        104,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Range(large_value, 800, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        expect_true_4!(
            Word32Type::is_subtype_of(
                &Word32Type::range_with_from(
                    large_value.wrapping_add(100),
                    700,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                ),
                &raw const t
            ),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"Word32Type::Range(large_value + 100, 700, zone()).IsSubtypeOf(t)"
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            large_value.wrapping_sub(1),
                            799,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        108,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(large_value - 1, 799, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            large_value.wrapping_add(1),
                            801,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        110,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(large_value + 1, 801, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            5000,
                            100,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        111,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(5000, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::any(),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        112,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &raw const t,
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        113,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        // Set
        let _cmp = cmp_gt_impl(MAX_SET_SIZE, 2);
        rt::check!(_cmp, v8_fatal, c"Word32Type::kMaxSetSize > 2");
        let t = Word32Type::set_initializer_list(
            initializer_list::<u32>::of(&[4, 890]),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(0),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        120,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(3),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        121,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(3).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(4),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        122,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(4).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(5),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        123,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(5).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::constant(889),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        124,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Constant(889).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::constant(890),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        125,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Constant(890).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[0, 4]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        126,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 4}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[4, 90]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        127,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({4, 90}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[4, 890]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        128,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word32Type::Set({4, 890}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[0, 4, 890]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        129,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({0, 4, 890}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::<u32>::of(&[4, 890, 1000]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        130,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({4, 890, 1000}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::set_initializer_list(
                            initializer_list::of(&[890, max_value]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        131,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Set({890, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            0,
                            100,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        132,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(0, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            4,
                            890,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        133,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(4, 890, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            800,
                            900,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        134,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(800, 900, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        expect_true_2!(
            !Word32Type::is_subtype_of(
                &Word32Type::range_with_from(
                    800,
                    100,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                ),
                &raw const t
            ),
            c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
            c"!Word32Type::Range(800, 100, zone()).IsSubtypeOf(t)"
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            890,
                            4,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        136,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(890, 4, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::range_with_from(
                            max_value.wrapping_sub(5),
                            4,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        137,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Range(max_value - 5, 4, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word32Type::is_subtype_of(
                        &Word32Type::any(),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        138,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word32Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        &raw const t,
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        139,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_value(c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Word32".as_ptr(),
            ptr::null(),
            ptr::null(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                19,
            ))
            .0,
            get_type_id_turboshaft_types_test(),
            SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                19,
            ),
            UniquePtrTurboshaftTypesTestWord32Test::release(
                &mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWord32Test>(
                    TestFactoryImpl::<TurboshaftTypesTestWord32Test>::new_turboshaft_types_test_word32_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTestWord32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftTypesTest::construct(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_WORD32_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TurboshaftTypesTest::destroy(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord32TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWord32Test),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWord32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD32_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestWord32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestWord32TestVtable {
            destroy: TurboshaftTypesTestWord32Test::destroy,
            delete: |p0| unsafe {
                TurboshaftTypesTestWord32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TurboshaftTypesTestWord32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord64Test {
    pub base: TurboshaftTypesTest,
}

impl TurboshaftTypesTestWord64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let max_value: usize = usize::MAX;
        // Complete range
        let t = Word64Type::any();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(0),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        149,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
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
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(800),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        150,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(800).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(max_value),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        151,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(max_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[0, 1]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        152,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({0, 1}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::of(&[0, max_value]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        153,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({0, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::of(&[3, 9, max_value.wrapping_sub(1)]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        154,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({3, 9, max_value - 1}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            0,
                            10,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        155,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(0, 10, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            800,
                            1200,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        156,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(800, 1200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            1,
                            max_value.wrapping_sub(1),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        157,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(1, max_value - 1, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            0,
                            max_value,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        158,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(0, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            max_value.wrapping_sub(20),
                            20,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        159,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(max_value - 20, 20, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            1000,
                            999,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        160,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(1000, 999, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::any(),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        161,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &raw const t,
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        162,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        // Range (non-wrapping)
        let t = Word64Type::range_with_from(
            100,
            300,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(0),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        168,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(99),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        169,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(99).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(100),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        170,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(100).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(250),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        171,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(250).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(300),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        172,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(300).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(301),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        173,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(301).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[0, 150]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        174,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 150}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[99, 100]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        175,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({99, 100}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[100, 105]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        176,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({100, 105}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[150, 200, 250]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        177,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({150, 200, 250}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[150, 300]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        178,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({150, 300}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[300, 301]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        179,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({300, 301}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            50,
                            150,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        180,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(50, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            99,
                            150,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        181,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(99, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            100,
                            150,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        182,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(100, 150, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            150,
                            250,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        183,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(150, 250, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            250,
                            300,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        184,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(250, 300, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            250,
                            301,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        185,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(250, 301, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            99,
                            301,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        186,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(99, 301, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            800,
                            9000,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        187,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(800, 9000, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            max_value.wrapping_sub(100),
                            100,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        189,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(max_value - 100, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            250,
                            200,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        190,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(250, 200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::any(),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        191,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &raw const t,
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        192,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        // Range (wrapping)
        let large_value = max_value.wrapping_sub(1000);
        let t = Word64Type::range_with_from(
            large_value,
            800,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(0),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        199,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(800),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        200,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(800).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(801),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        201,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(801).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(5000),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        202,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(5000).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(large_value.wrapping_sub(1)),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        203,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(large_value - 1).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(large_value),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        204,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(large_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(large_value.wrapping_add(5)),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        205,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(large_value + 5).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(max_value),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        206,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(max_value).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[0, 800]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        207,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({0, 800}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[0, 801]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        208,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 801}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[0, 600, 900]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        209,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 600, 900}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::of(&[0, max_value]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        210,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({0, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::of(&[100, max_value.wrapping_sub(100)]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        211,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({100, max_value - 100}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::of(&[large_value.wrapping_sub(1), large_value.wrapping_add(5)]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        213,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({large_value - 1, large_value + 5}, zone()) .IsSubtypeOf(t)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::of(&[
                                large_value,
                                large_value.wrapping_add(5),
                                max_value.wrapping_sub(5)
                            ]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        216,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(t_3.p(), &raw const gtest_are_.assertion_result, c"Word64Type::Set({large_value, large_value + 5, max_value - 5}, zone()) .IsSubtypeOf(t)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            0,
                            800,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        217,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(0, 800, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            100,
                            300,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        218,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(100, 300, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            0,
                            801,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        219,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(0, 801, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            200,
                            max_value.wrapping_sub(200),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        221,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(200, max_value - 200, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            large_value.wrapping_sub(1),
                            max_value,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        223,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(large_value - 1, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            large_value,
                            max_value,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        225,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(large_value, max_value, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            large_value.wrapping_add(100),
                            max_value.wrapping_sub(100),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        227,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(large_value + 100, max_value - 100, zone()) .IsSubtypeOf(t)"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            large_value,
                            800,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        228,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(large_value, 800, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            large_value.wrapping_add(100),
                            700,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        230,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Range(large_value + 100, 700, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            large_value.wrapping_sub(1),
                            799,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        232,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(large_value - 1, 799, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            large_value.wrapping_add(1),
                            801,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        234,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(large_value + 1, 801, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            5000,
                            100,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        235,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(5000, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::any(),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        236,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &raw const t,
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        237,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        // Set
        let _cmp = cmp_gt_impl(MAX_SET_SIZE, 2);
        rt::check!(_cmp, v8_fatal, c"Word64Type::kMaxSetSize > 2");
        let t = Word64Type::set_initializer_list(
            initializer_list::<usize>::of(&[4, 890]),
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(0),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        244,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(0).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(3),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        245,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(3).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(4),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        246,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(4).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(5),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        247,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(5).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::constant(889),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        248,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Constant(889).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::constant(890),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        249,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Constant(890).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[0, 4]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        250,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 4}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[4, 90]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        251,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({4, 90}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[4, 890]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        252,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"Word64Type::Set({4, 890}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[0, 4, 890]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        253,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({0, 4, 890}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::<usize>::of(&[4, 890, 1000]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        254,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({4, 890, 1000}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::set_initializer_list(
                            initializer_list::of(&[890, max_value]),
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        255,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Set({890, max_value}, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            0,
                            100,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        256,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(0, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            4,
                            890,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        257,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(4, 890, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            800,
                            900,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        258,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(800, 900, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            800,
                            100,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        259,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(800, 100, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            890,
                            4,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        260,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(890, 4, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::range_with_from(
                            max_value.wrapping_sub(5),
                            4,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        261,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Range(max_value - 5, 4, zone()).IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Word64Type::is_subtype_of(
                        &Word64Type::any(),
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        262,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Word64Type::Any().IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        &raw const t,
                        &raw const t
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, string);
                    rt::temp!(t_4, AssertHelper);
                    Message::construct(t_2.p());
                    let a = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_4.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        263,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_3.p(),
                                &raw const gtest_are_.assertion_result,
                                c"t.IsSubtypeOf(t)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_3.live()
                        }),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
    }
}

pub static TURBOSHAFT_TYPES_TEST_WORD64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_word64_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_WORD64_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_value(c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Word64".as_ptr(),
            ptr::null(),
            ptr::null(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                143,
            ))
            .0,
            get_type_id_turboshaft_types_test(),
            SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                143,
            ),
            SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                143,
            ),
            UniquePtrTurboshaftTypesTestWord64Test::release(
                &mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWord64Test>(
                    TestFactoryImpl::<TurboshaftTypesTestWord64Test>::new_turboshaft_types_test_word64_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTestWord64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftTypesTest::construct(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_WORD64_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TurboshaftTypesTest::destroy(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord64TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWord64Test),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWord64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD64_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestWord64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestWord64TestVtable {
            destroy: TurboshaftTypesTestWord64Test::destroy,
            delete: |p0| unsafe {
                TurboshaftTypesTestWord64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TurboshaftTypesTestWord64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat32Test {
    pub base: TurboshaftTypesTest,
}

impl TurboshaftTypesTestFloat32Test {
    pub unsafe fn test_body(this: *mut Self) {
        let large_value: f32 = f32::MAX * 0.99;
        let inf: f32 = f32::INFINITY;
        let nan = FloatTypeSpecial::NaN;
        let minus_zero = FloatTypeSpecial::MinusZero;
        let no_special_values = FloatTypeSpecial::NoSpecialValues;
        // Complete range (with NaN)
        {
            let mut t_3 = rt::room!([bool; 2]);
            *(&raw mut t_3 as *mut bool) = false;
            *(&raw mut t_3 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_3);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::any(nan as u32 | minus_zero as u32);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_5, string);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                279,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_5.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_5.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(0.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                280,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(0.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                281,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(391.113),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                282,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(391.113f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[0.13, 91.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                283,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({0.13f, 91.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::of(&[-100.4, large_value]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                285,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-100.4f, large_value}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::of(&[-inf, inf]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                286,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    0.0,
                                    inf,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                287,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(0.0f, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -inf,
                                    12.3,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                288,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(-inf, 12.3f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -inf,
                                    inf,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                289,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                290,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                291,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Complete range (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::any(minus_zero as u32);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                298,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                expect_true_3!(
                    t_3,
                    Float32Type::is_subtype_of(&Float32Type::constant(0.0), &raw const t),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"Float32Type::Constant(0.0f).IsSubtypeOf(t)"
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                300,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(391.113),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                301,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(391.113f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({0.13f, 91.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::set_initializer_list(
                                initializer_list::<f32>::of(&[0.13, 91.0]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                303,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-100.4f, large_value}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::set_initializer_list(
                                initializer_list::of(&[-100.4, large_value]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                306,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::set_initializer_list(
                                initializer_list::of(&[-inf, inf]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                308,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(0.0f, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::range_with_min_u32(
                                0.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                310,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(-inf, 12.3f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::range_with_min_u32(
                                -inf,
                                12.3,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                312,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::range_with_min_u32(
                                -inf,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                314,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(&Float32Type::any(sv), &raw const t),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                315,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                316,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Range (with NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::range_with_min_u32(
                    -1.0,
                    3.14159,
                    nan as u32 | minus_zero as u32,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                324,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(-100.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                325,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(-1.01),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                326,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(-1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                327,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(-0.99),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                328,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-0.99f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                329,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(0.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                330,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(0.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(3.14159),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                331,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(3.15),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                332,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(3.15f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[-0.5]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                333,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-0.5f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[-1.1, 1.5]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                334,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-1.1f, 1.5f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[-0.9, 1.88]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                335,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-0.9f, 1.88f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[0.0, 3.142]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                336,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({0.0f, 3.142f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::of(&[-inf, 0.3]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                337,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-inf, 0.3f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -inf,
                                    0.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                338,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -1.01,
                                    0.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                339,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.01f, 0.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -1.0,
                                    1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                340,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(-1.0f, 1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    0.0,
                                    3.14159,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                341,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Range(0.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    0.0,
                                    3.142,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                342,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(0.0f, 3.142f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    3.0,
                                    inf,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                343,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(3.0f, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                344,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                345,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Range (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::range_with_min_u32(
                    -1.0,
                    3.14159,
                    minus_zero as u32,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                352,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(-100.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                353,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(-1.01),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                354,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(-1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                355,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(-0.99),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                356,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-0.99f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                357,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(0.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                358,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(0.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(3.14159),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                359,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(3.15),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                360,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(3.15f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-0.5f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::set_initializer_list(
                                initializer_list::<f32>::of(&[-0.5]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                361,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[-1.1, 1.5]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                362,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-1.1f, 1.5f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-0.9f, 1.88f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::set_initializer_list(
                                initializer_list::<f32>::of(&[-0.9, 1.88]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                364,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[0.0, 3.142]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                365,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({0.0f, 3.142f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::of(&[-inf, 0.3]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                366,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-inf, 0.3f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -inf,
                                    0.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                367,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -1.01,
                                    0.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                368,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.01f, 0.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(-1.0f, 1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::range_with_min_u32(
                                -1.0,
                                1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                370,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Range(0.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::range_with_min_u32(
                                0.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                372,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    0.0,
                                    3.142,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                373,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(0.0f, 3.142f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    3.0,
                                    inf,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                374,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(3.0f, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                375,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                376,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Set (with NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::set_initializer_list(
                    initializer_list::<f32>::of(&[-1.0, 3.14159]),
                    nan as u32,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                383,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(-100.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                384,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(-1.01),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                385,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(-1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                386,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                387,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(3.14159),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                388,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(3.1415),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                389,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(3.1415f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(inf),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                390,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(inf).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::of(&[-inf, 0.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                391,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-inf, 0.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[-1.0, 0.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                392,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-1.0f, 0.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[-1.0, 3.14159]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                393,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Set({-1.0f, 3.14159f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[3.14159, 3.1416]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                395,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({3.14159f, 3.1416f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -inf,
                                    -1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                396,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-inf, -1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -1.01,
                                    -1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                397,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.01f, -1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -1.0,
                                    3.14159,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                399,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    3.14159,
                                    4.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                400,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(3.14159f, 4.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                401,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                402,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Set (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = if with_nan { nan } else { no_special_values } as u32;
                let t = Float32Type::set_initializer_list(
                    initializer_list::<f32>::of(&[-1.0, 3.14159]),
                    no_special_values as u32,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                410,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(-100.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                411,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-100.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(-1.01),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                412,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(-1.01f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(-1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                413,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(-1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                414,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(1.0f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &Float32Type::constant(3.14159),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                415,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float32Type::Constant(3.14159f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(3.1415),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                416,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(3.1415f).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::constant(inf),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                417,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Constant(inf).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::of(&[-inf, 0.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                418,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-inf, 0.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[-1.0, 0.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                419,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({-1.0f, 0.0f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float32Type::Set({-1.0f, 3.14159f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float32Type::is_subtype_of(
                            &Float32Type::set_initializer_list(
                                initializer_list::<f32>::of(&[-1.0, 3.14159]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                421,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::set_initializer_list(
                                    initializer_list::<f32>::of(&[3.14159, 3.1416]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                423,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Set({3.14159f, 3.1416f}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -inf,
                                    -1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                424,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-inf, -1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -1.01,
                                    -1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                425,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.01f, -1.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    -1.0,
                                    3.14159,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                427,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(-1.0f, 3.14159f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::range_with_min_u32(
                                    3.14159,
                                    4.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                428,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Range(3.14159f, 4.0f, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                                &Float32Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                429,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float32Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                430,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // -0.0f corner cases
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                        &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>(),
                        &Float32Type::set(
                            &rt::scoped(vector::from_initializer_list(initializer_list::<f32>::of(&[0.0, 1.0]))).0,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        436,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Float32Type::MinusZero().IsSubtypeOf( Float32Type::Set({0.0f, 1.0f}, zone()))"
                                    .as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                        &Float32Type::constant(0.0),
                        &Float32Type::minus_zero::<{ Float32Type::KIND as u8 }>()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        438,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Float32Type::Constant(0.0f).IsSubtypeOf(Float32Type::MinusZero())".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                        &Float32Type::set_initializer_list(
                            initializer_list::<f32>::of(&[3.2]),
                            minus_zero as u32,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &Float32Type::range_with_min_u32(
                            0.0,
                            4.0,
                            minus_zero as u32,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        441,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Float32Type::Set({3.2f}, kMinusZero, zone()) .IsSubtypeOf(Float32Type::Range(0.0f, 4.0f, kMinusZero, zone()))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                    assertion_result: AssertionResult::from_bool_2(!Float32Type::is_subtype_of(
                        &Float32Type::set_initializer_list(
                            initializer_list::<f32>::of(&[-1.0, 0.0]),
                            minus_zero as u32,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &Float32Type::range_with_min(
                            -inf,
                            0.0,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        443,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"!Float32Type::Set({-1.0f, 0.0f}, kMinusZero, zone()) .IsSubtypeOf(Float32Type::Range(-inf, 0.0f, zone()))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_float32_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_FLOAT32_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_value(c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Float32".as_ptr(),
            ptr::null(),
            ptr::null(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                267,
            ))
            .0,
            get_type_id_turboshaft_types_test(),
            SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrTurboshaftTypesTestFloat32Test::release(
                &mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestFloat32Test>(
                    TestFactoryImpl::<TurboshaftTypesTestFloat32Test>::new_turboshaft_types_test_float32_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTestFloat32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftTypesTest::construct(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_FLOAT32_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TurboshaftTypesTest::destroy(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat32TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestFloat32Test),
    pub setup: unsafe fn(*mut TurboshaftTypesTestFloat32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT32_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestFloat32TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestFloat32TestVtable {
            destroy: TurboshaftTypesTestFloat32Test::destroy,
            delete: |p0| unsafe {
                TurboshaftTypesTestFloat32Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TurboshaftTypesTestFloat32Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat64Test {
    pub base: TurboshaftTypesTest,
}

impl TurboshaftTypesTestFloat64Test {
    pub unsafe fn test_body(this: *mut Self) {
        let large_value: f64 = f64::MAX * 0.99;
        let inf: f64 = f64::INFINITY;
        let nan = FloatTypeSpecial::NaN;
        let minus_zero = FloatTypeSpecial::MinusZero;
        let no_special_values = FloatTypeSpecial::NoSpecialValues;
        // Complete range (with NaN)
        {
            let mut t_3 = rt::room!([bool; 2]);
            *(&raw mut t_3 as *mut bool) = false;
            *(&raw mut t_3 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_3);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::any(nan as u32 | minus_zero as u32);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_5, string);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                459,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_5.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_5.live()
                                }),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(0.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                460,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(0.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                461,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(391.113),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                462,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(391.113).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[0.13, 91.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                463,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({0.13, 91.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::of(&[-100.4, large_value]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                465,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-100.4, large_value}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::of(&[-inf, inf]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                466,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    0.0,
                                    inf,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                467,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(0.0, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -inf,
                                    12.3,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                468,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(-inf, 12.3, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -inf,
                                    inf,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                469,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                470,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_2, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_2.p());
                            let a = t_2.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                471,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Complete range (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::any(minus_zero as u32);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                478,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(0.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                479,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(0.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                480,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(391.113),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                481,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(391.113).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({0.13, 91.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::set_initializer_list(
                                initializer_list::<f64>::of(&[0.13, 91.0]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                483,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-100.4, large_value}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::set_initializer_list(
                                initializer_list::of(&[-100.4, large_value]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                486,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-inf, inf}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::set_initializer_list(
                                initializer_list::of(&[-inf, inf]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                488,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(0.0, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::range_with_min_u32(
                                0.0,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                490,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(-inf, 12.3, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::range_with_min_u32(
                                -inf,
                                12.3,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                492,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(-inf, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::range_with_min_u32(
                                -inf,
                                inf,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                494,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(&Float64Type::any(sv), &raw const t),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                495,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                496,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Range (with NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::range_with_min_u32(
                    -1.0,
                    3.14159,
                    nan as u32 | minus_zero as u32,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                504,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(-100.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                505,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(-1.01),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                506,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(-1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                507,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(-0.99),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                508,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-0.99).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                509,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(0.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                510,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(0.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(3.14159),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                511,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(3.14159).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(3.15),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                512,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(3.15).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[-0.5]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                513,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-0.5}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[-1.1, 1.5]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                514,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-1.1, 1.5}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[-0.9, 1.88]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                515,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-0.9, 1.88}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[0.0, 3.142]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                516,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({0.0, 3.142}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::of(&[-inf, 0.3]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                517,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-inf, 0.3}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -inf,
                                    0.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                518,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -1.01,
                                    0.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                519,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.01, 0.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -1.0,
                                    1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                520,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(-1.0, 1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    0.0,
                                    3.14159,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                521,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Range(0.0, 3.14159, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    0.0,
                                    3.142,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                522,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(0.0, 3.142, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    3.0,
                                    inf,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                523,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(3.0, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                524,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                525,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Range (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = minus_zero as u32 | if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::range_with_min_u32(
                    -1.0,
                    3.14159,
                    minus_zero as u32,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                532,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(-100.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                533,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(-1.01),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                534,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(-1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                535,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(-0.99),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                536,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-0.99).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                537,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::MinusZero().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(0.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                538,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(0.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(3.14159),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                539,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(3.14159).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(3.15),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                540,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(3.15).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-0.5}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::set_initializer_list(
                                initializer_list::<f64>::of(&[-0.5]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                541,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[-1.1, 1.5]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                542,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-1.1, 1.5}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-0.9, 1.88}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::set_initializer_list(
                                initializer_list::<f64>::of(&[-0.9, 1.88]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                544,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[0.0, 3.142]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                545,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({0.0, 3.142}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::of(&[-inf, 0.3]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                546,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-inf, 0.3}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -inf,
                                    0.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                547,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-inf, 0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                expect_true_4!(
                    t_3,
                    !Float64Type::is_subtype_of(
                        &Float64Type::range_with_min_u32(
                            -1.01,
                            0.0,
                            sv,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &raw const t
                    ),
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                    c"!Float64Type::Range(-1.01, 0.0, sv, zone()).IsSubtypeOf(t)"
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(-1.0, 1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::range_with_min_u32(
                                -1.0,
                                1.0,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                550,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Range(0.0, 3.14159, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::range_with_min_u32(
                                0.0,
                                3.14159,
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                552,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    0.0,
                                    3.142,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                553,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(0.0, 3.142, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    3.0,
                                    inf,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                554,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(3.0, inf, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                555,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                556,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Set (with NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::set_initializer_list(
                    initializer_list::<f64>::of(&[-1.0, 3.14159]),
                    nan as u32,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                563,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(-100.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                564,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(-1.01),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                565,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(-1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                566,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                567,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(3.14159),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                568,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(3.14159).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(3.1415),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                569,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(3.1415).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(inf),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                570,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(inf).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::of(&[-inf, 0.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                571,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-inf, 0.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[-1.0, 0.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                572,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-1.0, 0.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[-1.0, 3.14159]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                573,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Set({-1.0, 3.14159}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[3.14159, 3.1416]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                575,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({3.14159, 3.1416}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -inf,
                                    -1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                576,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-inf, -1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -1.01,
                                    -1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                577,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.01, -1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -1.0,
                                    3.14159,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                578,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.0, 3.14159, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    3.14159,
                                    4.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                579,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(3.14159, 4.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                580,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                581,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // Set (without NaN)
        {
            let mut t_2 = rt::room!([bool; 2]);
            *(&raw mut t_2 as *mut bool) = false;
            *(&raw mut t_2 as *mut bool).add(1) = true;
            let range = initializer_list::<bool>::of(&raw mut t_2);
            for with_nan in rt::values(range.begin(), range.end()) {
                let sv = if with_nan { nan } else { no_special_values } as u32;
                let t = Float64Type::set_initializer_list(
                    initializer_list::<f64>::of(&[-1.0, 3.14159]),
                    no_special_values as u32,
                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                );
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                588,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::NaN().IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(-100.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                589,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-100.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(-1.01),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                590,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(-1.01).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(-1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                591,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(-1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(1.0),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                592,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(1.0).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &Float64Type::constant(3.14159),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                593,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Float64Type::Constant(3.14159).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(3.1415),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                594,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(3.1415).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::constant(inf),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                595,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Constant(inf).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::of(&[-inf, 0.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                596,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-inf, 0.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[-1.0, 0.0]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                597,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({-1.0, 0.0}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare(
                        &raw mut gtest_ar,
                        c"!with_nan".as_ptr(),
                        c"Float64Type::Set({-1.0, 3.14159}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                        &!with_nan,
                        &Float64Type::is_subtype_of(
                            &Float64Type::set_initializer_list(
                                initializer_list::<f64>::of(&[-1.0, 3.14159]),
                                sv,
                                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
                            ),
                            &raw const t,
                        ),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct(
                                t_4.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                                599,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_4.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::set_initializer_list(
                                    initializer_list::<f64>::of(&[3.14159, 3.1416]),
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                601,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Set({3.14159, 3.1416}, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -inf,
                                    -1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                602,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-inf, -1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -1.01,
                                    -1.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                603,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.01, -1.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    -1.0,
                                    3.14159,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                604,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(-1.0, 3.14159, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::range_with_min_u32(
                                    3.14159,
                                    4.0,
                                    sv,
                                    TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                                ),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                605,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Range(3.14159, 4.0, sv, zone()).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                                &Float64Type::any(sv),
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                606,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"!Float64Type::Any(sv).IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                                &raw const t,
                                &raw const t
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_3, Message);
                            rt::temp!(t_4, string);
                            rt::temp!(t_5, AssertHelper);
                            Message::construct(t_3.p());
                            let a = t_3.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_5.p(),
                                TestPartResultType::NonFatalFailure,
                                string_view::of(
                                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc",
                                ),
                                607,
                                string::to_basic_string_view({
                                    get_bool_assertion_failure_message(
                                        t_4.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"t.IsSubtypeOf(t)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_4.live()
                                }),
                            );
                            AssertHelper::assign(t_5.live(), a);
                        }
                    }
                }
            }
        }
        // -0.0 corner cases
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                        &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>(),
                        &Float64Type::set(
                            &rt::scoped(vector::from_initializer_list(initializer_list::<f64>::of(&[0.0, 1.0]))).0,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        613,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Float64Type::MinusZero().IsSubtypeOf( Float64Type::Set({0.0, 1.0}, zone()))"
                                    .as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(!Float64Type::is_subtype_of(
                        &Float64Type::constant(0.0),
                        &Float64Type::minus_zero::<{ Float64Type::KIND as u8 }>()
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        615,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!Float64Type::Constant(0.0).IsSubtypeOf(Float64Type::MinusZero())".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                        &Float64Type::set_initializer_list(
                            initializer_list::<f64>::of(&[3.2]),
                            minus_zero as u32,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &Float64Type::range_with_min_u32(
                            0.0,
                            4.0,
                            minus_zero as u32,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        618,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Float64Type::Set({3.2}, kMinusZero, zone()) .IsSubtypeOf(Float64Type::Range(0.0, 4.0, kMinusZero, zone()))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                    assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                        &Float64Type::set_initializer_list(
                            initializer_list::<f64>::of(&[0.0]),
                            minus_zero as u32,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        ),
                        &Float64Type::range_with_min_u32(
                            -inf,
                            0.0,
                            minus_zero as u32,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        621,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Float64Type::Set({0.0}, kMinusZero, zone()) .IsSubtypeOf(Float64Type::Range(-inf, 0.0, kMinusZero, zone()))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_float64_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_FLOAT64_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_value(c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Float64".as_ptr(),
            ptr::null(),
            ptr::null(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_value(
                    c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                447,
            ))
            .0,
            get_type_id_turboshaft_types_test(),
            SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                447,
            ),
            SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                447,
            ),
            UniquePtrTurboshaftTypesTestFloat64Test::release(
                &mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestFloat64Test>(
                    TestFactoryImpl::<TurboshaftTypesTestFloat64Test>::new_turboshaft_types_test_float64_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftTypesTestFloat64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftTypesTest::construct(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_FLOAT64_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TurboshaftTypesTest::destroy(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat64TestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub delete: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestFloat64Test),
    pub setup: unsafe fn(*mut TurboshaftTypesTestFloat64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT64_TEST_VTABLE: rt::Const<(rt::VTable<TurboshaftTypesTestFloat64TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TurboshaftTypesTestFloat64TestVtable {
            destroy: TurboshaftTypesTestFloat64Test::destroy,
            delete: |p0| unsafe {
                TurboshaftTypesTestFloat64Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: TurboshaftTypesTestFloat64Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord32LeastUpperBoundTest {
    pub base: TurboshaftTypesTest,
}

impl TurboshaftTypesTestWord32LeastUpperBoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_lub_is = move |lhs: *const Word32Type, rhs: *const Word32Type, expected: *const Word32Type| {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_subtype_of(
                        expected,
                        &Word32Type::least_upper_bound(
                            lhs,
                            rhs,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        629,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected.IsSubtypeOf(Word32Type::LeastUpperBound(lhs, rhs, zone()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        };
        let lhs = Word32Type::range_with_from(
            100,
            400,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        check_lub_is(&raw const lhs, &raw const lhs, &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Word32Type::range_with_from(
                50,
                350,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::range_with_from(
                50,
                400,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::range_with_from(
                150,
                600,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::range_with_from(
                100,
                600,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::range_with_from(
                150,
                350,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &raw const lhs,
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::range_with_from(
                350,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::range_with_from(
                100,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::range_with_from(
                400,
                100,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::any(),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::range_with_from(
                600,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::range_with_from(
                600,
                400,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::range_with_from(
                300,
                150,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::any(),
        );
        let lhs = Word32Type::constant(18);
        check_lub_is(&raw const lhs, &raw const lhs, &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Word32Type::constant(1119),
            &Word32Type::set_initializer_list(
                initializer_list::<u32>::of(&[18, 1119]),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::constant(0),
            &Word32Type::set_initializer_list(
                initializer_list::<u32>::of(&[0, 18]),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::range_with_from(
                40,
                100,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::range_with_from(
                18,
                100,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::range_with_from(
                4,
                90,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::range_with_from(
                4,
                90,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::set_initializer_list(
                initializer_list::<u32>::of(&[0, 1, 2, 3]),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word32Type::set_initializer_list(
                initializer_list::<u32>::of(&[0, 1, 2, 3, 18]),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word32Type::constant(u32::MAX),
            &Word32Type::set_initializer_list(
                initializer_list::<u32>::of(&[18, u32::MAX]),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_WORD32_LEAST_UPPER_BOUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_word32_least_upper_bound_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_WORD32_LEAST_UPPER_BOUND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Word32LeastUpperBound".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 625)).0, get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 625), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 625), UniquePtrTurboshaftTypesTestWord32LeastUpperBoundTest::release(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWord32LeastUpperBoundTest>(TestFactoryImpl::<TurboshaftTypesTestWord32LeastUpperBoundTest>::new_turboshaft_types_test_word32_least_upper_bound_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftTypesTestWord32LeastUpperBoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftTypesTest::construct(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_WORD32_LEAST_UPPER_BOUND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TurboshaftTypesTest::destroy(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord32LeastUpperBoundTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWord32LeastUpperBoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD32_LEAST_UPPER_BOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestWord32LeastUpperBoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestWord32LeastUpperBoundTestVtable {
        destroy: TurboshaftTypesTestWord32LeastUpperBoundTest::destroy,
        delete: |p0| unsafe {
            TurboshaftTypesTestWord32LeastUpperBoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftTypesTestWord32LeastUpperBoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord64LeastUpperBoundTest {
    pub base: TurboshaftTypesTest,
}

impl TurboshaftTypesTestWord64LeastUpperBoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_lub_is = move |lhs: *const Word64Type, rhs: *const Word64Type, expected: *const Word64Type| {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_subtype_of(
                        expected,
                        &Word64Type::least_upper_bound(
                            lhs,
                            rhs,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        670,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected.IsSubtypeOf(Word64Type::LeastUpperBound(lhs, rhs, zone()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        };
        let lhs = Word64Type::range_with_from(
            100,
            400,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        check_lub_is(&raw const lhs, &raw const lhs, &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                50,
                350,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word64Type::range_with_from(
                50,
                400,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                150,
                600,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word64Type::range_with_from(
                100,
                600,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                150,
                350,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &raw const lhs,
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                350,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word64Type::range_with_from(
                100,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                400,
                100,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word64Type::any(),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                600,
                0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word64Type::range_with_from(
                600,
                400,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                300,
                150,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word64Type::any(),
        );
        let lhs = Word64Type::constant(18);
        check_lub_is(&raw const lhs, &raw const lhs, &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Word64Type::constant(1119),
            &Word64Type::set_initializer_list(
                initializer_list::<usize>::of(&[18, 1119]),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::constant(0),
            &Word64Type::set_initializer_list(
                initializer_list::<usize>::of(&[0, 18]),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                40,
                100,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word64Type::range_with_from(
                18,
                100,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                4,
                90,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word64Type::range_with_from(
                4,
                90,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::range_with_from(
                0,
                3,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Word64Type::set_initializer_list(
                initializer_list::<usize>::of(&[0, 1, 2, 3, 18]),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Word64Type::constant(usize::MAX),
            &Word64Type::set_initializer_list(
                initializer_list::<usize>::of(&[18, usize::MAX]),
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_WORD64_LEAST_UPPER_BOUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_word64_least_upper_bound_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_WORD64_LEAST_UPPER_BOUND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Word64LeastUpperBound".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 666)).0, get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 666), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 666), UniquePtrTurboshaftTypesTestWord64LeastUpperBoundTest::release(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWord64LeastUpperBoundTest>(TestFactoryImpl::<TurboshaftTypesTestWord64LeastUpperBoundTest>::new_turboshaft_types_test_word64_least_upper_bound_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftTypesTestWord64LeastUpperBoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftTypesTest::construct(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_WORD64_LEAST_UPPER_BOUND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TurboshaftTypesTest::destroy(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWord64LeastUpperBoundTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWord64LeastUpperBoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD64_LEAST_UPPER_BOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestWord64LeastUpperBoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestWord64LeastUpperBoundTestVtable {
        destroy: TurboshaftTypesTestWord64LeastUpperBoundTest::destroy,
        delete: |p0| unsafe {
            TurboshaftTypesTestWord64LeastUpperBoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftTypesTestWord64LeastUpperBoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat32LeastUpperBoundTest {
    pub base: TurboshaftTypesTest,
}

impl TurboshaftTypesTestFloat32LeastUpperBoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_lub_is = move |lhs: *const Float32Type, rhs: *const Float32Type, expected: *const Float32Type| {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Float32Type::is_subtype_of(
                        expected,
                        &Float32Type::least_upper_bound(
                            lhs,
                            rhs,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        711,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected.IsSubtypeOf(Float32Type::LeastUpperBound(lhs, rhs, zone()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        };
        let nan = FloatTypeSpecial::NaN;
        let lhs = Float32Type::range_with_min(
            -32.19,
            94.07,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        check_lub_is(&raw const lhs, &raw const lhs, &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Float32Type::range_with_min_u32(
                -32.19,
                94.07,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::range_with_min_u32(
                -32.19,
                94.07,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
            &Float32Type::range_with_min_u32(
                -32.19,
                94.07,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(&raw const lhs, &Float32Type::constant(0.0), &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Float32Type::range_with_min(
                -19.9,
                31.29,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &raw const lhs,
        );
        check_lub_is(
            &raw const lhs,
            &Float32Type::range_with_min(
                -91.22,
                -40.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::range_with_min(
                -91.22,
                94.07,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float32Type::range_with_min(
                0.0,
                1993.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::range_with_min(
                -32.19,
                1993.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float32Type::range_with_min_u32(
                -100.0,
                100.0,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::range_with_min_u32(
                -100.0,
                100.0,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        let lhs = Float32Type::constant(-0.04);
        check_lub_is(&raw const lhs, &raw const lhs, &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Float32Type::nan::<{ Float32Type::KIND as u8 }>(),
            &Float32Type::set_initializer_list(
                initializer_list::<f32>::of(&[-0.04]),
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float32Type::constant(17.14),
            &Float32Type::set(
                &rt::scoped(vector::from_initializer_list(initializer_list::<f32>::of(&[-0.04, 17.14]))).0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float32Type::range_with_min(
                -75.4,
                -12.7,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::range_with_min(
                -75.4,
                -0.04,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float32Type::set_initializer_list(
                initializer_list::<f32>::of(&[0.04]),
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float32Type::set_initializer_list(
                initializer_list::<f32>::of(&[-0.04, 0.04]),
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT32_LEAST_UPPER_BOUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_float32_least_upper_bound_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_FLOAT32_LEAST_UPPER_BOUND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Float32LeastUpperBound".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 707)).0, get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 707), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 707), UniquePtrTurboshaftTypesTestFloat32LeastUpperBoundTest::release(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestFloat32LeastUpperBoundTest>(TestFactoryImpl::<TurboshaftTypesTestFloat32LeastUpperBoundTest>::new_turboshaft_types_test_float32_least_upper_bound_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftTypesTestFloat32LeastUpperBoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftTypesTest::construct(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_FLOAT32_LEAST_UPPER_BOUND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TurboshaftTypesTest::destroy(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat32LeastUpperBoundTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestFloat32LeastUpperBoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT32_LEAST_UPPER_BOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestFloat32LeastUpperBoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestFloat32LeastUpperBoundTestVtable {
        destroy: TurboshaftTypesTestFloat32LeastUpperBoundTest::destroy,
        delete: |p0| unsafe {
            TurboshaftTypesTestFloat32LeastUpperBoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftTypesTestFloat32LeastUpperBoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat64LeastUpperBoundTest {
    pub base: TurboshaftTypesTest,
}

impl TurboshaftTypesTestFloat64LeastUpperBoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        let check_lub_is = move |lhs: *const Float64Type, rhs: *const Float64Type, expected: *const Float64Type| {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Float64Type::is_subtype_of(
                        expected,
                        &Float64Type::least_upper_bound(
                            lhs,
                            rhs,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        750,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expected.IsSubtypeOf(Float64Type::LeastUpperBound(lhs, rhs, zone()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        };
        let nan = FloatTypeSpecial::NaN;
        let lhs = Float64Type::range_with_min(
            -32.19,
            94.07,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        check_lub_is(&raw const lhs, &raw const lhs, &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Float64Type::range_with_min_u32(
                -32.19,
                94.07,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::range_with_min_u32(
                -32.19,
                94.07,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
            &Float64Type::range_with_min_u32(
                -32.19,
                94.07,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(&raw const lhs, &Float64Type::constant(0.0), &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Float64Type::range_with_min(
                -19.9,
                31.29,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &raw const lhs,
        );
        check_lub_is(
            &raw const lhs,
            &Float64Type::range_with_min(
                -91.22,
                -40.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::range_with_min(
                -91.22,
                94.07,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float64Type::range_with_min(
                0.0,
                1993.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::range_with_min(
                -32.19,
                1993.0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float64Type::range_with_min_u32(
                -100.0,
                100.0,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::range_with_min_u32(
                -100.0,
                100.0,
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        let lhs = Float64Type::constant(-0.04);
        check_lub_is(&raw const lhs, &raw const lhs, &raw const lhs);
        check_lub_is(
            &raw const lhs,
            &Float64Type::nan::<{ Float64Type::KIND as u8 }>(),
            &Float64Type::set_initializer_list(
                initializer_list::<f64>::of(&[-0.04]),
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float64Type::constant(17.14),
            &Float64Type::set(
                &rt::scoped(vector::from_initializer_list(initializer_list::<f64>::of(&[-0.04, 17.14]))).0,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float64Type::range_with_min(
                -75.4,
                -12.7,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::range_with_min(
                -75.4,
                -0.04,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
        check_lub_is(
            &raw const lhs,
            &Float64Type::set_initializer_list(
                initializer_list::<f64>::of(&[0.04]),
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
            &Float64Type::set_initializer_list(
                initializer_list::<f64>::of(&[-0.04, 0.04]),
                nan as u32,
                TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            ),
        );
    }
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT64_LEAST_UPPER_BOUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_float64_least_upper_bound_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_FLOAT64_LEAST_UPPER_BOUND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Float64LeastUpperBound".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 746)).0, get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 746), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 746), UniquePtrTurboshaftTypesTestFloat64LeastUpperBoundTest::release(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestFloat64LeastUpperBoundTest>(TestFactoryImpl::<TurboshaftTypesTestFloat64LeastUpperBoundTest>::new_turboshaft_types_test_float64_least_upper_bound_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftTypesTestFloat64LeastUpperBoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftTypesTest::construct(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_FLOAT64_LEAST_UPPER_BOUND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TurboshaftTypesTest::destroy(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestFloat64LeastUpperBoundTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestFloat64LeastUpperBoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_FLOAT64_LEAST_UPPER_BOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestFloat64LeastUpperBoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestFloat64LeastUpperBoundTestVtable {
        destroy: TurboshaftTypesTestFloat64LeastUpperBoundTest::destroy,
        delete: |p0| unsafe {
            TurboshaftTypesTestFloat64LeastUpperBoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftTypesTestFloat64LeastUpperBoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWordIntersectWrappingRangesTest {
    pub base: TurboshaftTypesTest,
}

impl TurboshaftTypesTestWordIntersectWrappingRangesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let max32: u32 = u32::MAX;
        // Case 1: Disjoint wrapping ranges (no overlap in the middle):
        // lhs: |-------|                        |---|
        //           lhs_to (50)          lhs_from (max - 100)
        //
        // rhs: |---|                   |------------|
        //       rhs_to (20)      rhs_from (max - 200)
        //
        // res: |---|                            |---|
        //       res_to (20)             res_from (max - 100)
        let lhs = Word32Type::range_with_from(
            max32.wrapping_sub(100),
            50,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let rhs = Word32Type::range_with_from(
            max32.wrapping_sub(200),
            20,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_wrapping(&raw const lhs)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        800,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.is_wrapping()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_wrapping(&raw const rhs)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        801,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.is_wrapping()".as_ptr(),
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
        let res = Word32Type::intersect(
            &raw const lhs,
            &raw const rhs,
            ResolutionMode::PreciseOrInvalid,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Type::is_word32(&raw const res)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        805,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.IsWord32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_wrapping(Type::as_word32(
                        &raw const res
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        806,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().is_wrapping()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::equals(
                        Type::as_word32(&raw const res),
                        &Word32Type::range_with_from(
                            max32.wrapping_sub(100),
                            20,
                            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)
                        )
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        808,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Equals(Word32Type::Range(max32 - 100, 20, zone()))".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        809,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        20
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        810,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(20)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        21
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        811,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(21)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        max32.wrapping_sub(101)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        812,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32 - 101)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        max32.wrapping_sub(100)
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        813,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32 - 100)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        max32
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        814,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32)".as_ptr(),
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
        // Case 2: Overlapping wrapping ranges (producing 3 disconnected intervals):
        // lhs: |-------------------|               |
        //                       lhs_to          lhs_from (max)
        //
        // rhs: |-------|    |----------------------|
        //           rhs_to rhs_from
        //
        // res: |-------|    |------|               |
        //       (not representable as a single range)
        //
        // Middle interval [2126514467, 2438280307] is in both lhs and rhs.
        let lhs = Word32Type::range_with_from(
            u32::MAX,
            2438280307,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let rhs = Word32Type::range_with_from(
            2126514467,
            829474146,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_wrapping(&raw const lhs)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        831,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.is_wrapping()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_wrapping(&raw const rhs)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        832,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.is_wrapping()".as_ptr(),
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
        // In PreciseOrInvalid mode, must return Invalid since 3 intervals cannot be
        // represented.
        let res_precise = Word32Type::intersect(
            &raw const lhs,
            &raw const rhs,
            ResolutionMode::PreciseOrInvalid,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Type::is_invalid(&raw const res_precise)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        838,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_precise.IsInvalid()".as_ptr(),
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
        // In OverApproximate mode, the returned type must contain all points in
        // both lhs and rhs, including the middle intersection point 2438280307u.
        let res_over = Word32Type::intersect(
            &raw const lhs,
            &raw const rhs,
            ResolutionMode::OverApproximate,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Type::is_word32(&raw const res_over)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        844,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.IsWord32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_wrapping(Type::as_word32(
                        &raw const res_over
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        845,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.AsWord32().is_wrapping()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(&raw const lhs, 2438280307)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        846,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.Contains(2438280307u)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(&raw const rhs, 2438280307)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        847,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.Contains(2438280307u)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res_over),
                        2438280307
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        848,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.AsWord32().Contains(2438280307u)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res_over),
                        0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        849,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.AsWord32().Contains(0u)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res_over),
                        u32::MAX
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        850,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_over.AsWord32().Contains(4294967295u)".as_ptr(),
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
        // In GreatestLowerBound mode, returns the wrapping candidate
        // [max, min(lhs_to, rhs_to)] = [4294967295, 829474146].
        let res_glb = Word32Type::intersect(
            &raw const lhs,
            &raw const rhs,
            ResolutionMode::GreatestLowerBound,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Type::is_word32(&raw const res_glb)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        856,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.IsWord32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_wrapping(Type::as_word32(
                        &raw const res_glb
                    ))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        857,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.AsWord32().is_wrapping()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res_glb),
                        0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        858,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.AsWord32().Contains(0u)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res_glb),
                        u32::MAX
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        859,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.AsWord32().Contains(4294967295u)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res_glb),
                        2438280307
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        860,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res_glb.AsWord32().Contains(2438280307u)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Case 3: Small wrapping range intersection that normalizes to a Set:
        // lhs: |                               |---|
        //   lhs_to (0)                 lhs_from (max - 10)
        //
        // rhs: |-------|                           |
        //           rhs_to (100)         rhs_from (max)
        //
        // res: |                                   |
        //   res_to (0)                   res_from (max)
        // -> {0, max} (normalized to Set)
        let lhs = Word32Type::range_with_from(
            max32.wrapping_sub(10),
            0,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let rhs = Word32Type::range_with_from(
            max32,
            100,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_wrapping(&raw const lhs)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        876,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.is_wrapping()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_wrapping(&raw const rhs)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        877,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.is_wrapping()".as_ptr(),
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
        let res = Word32Type::intersect(
            &raw const lhs,
            &raw const rhs,
            ResolutionMode::PreciseOrInvalid,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Type::is_word32(&raw const res)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        881,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.IsWord32()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::is_set(Type::as_word32(&raw const res))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        882,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().is_set()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<_, i32>(
                &raw mut gtest_ar,
                c"res.AsWord32().set_size()".as_ptr(),
                c"2".as_ptr(),
                &Word32Type::set_size(Type::as_word32(&raw const res)),
                &2,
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
                        c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                        883,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        884,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        max32
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        885,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        1
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        886,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word32Type::contains(
                        Type::as_word32(&raw const res),
                        max32.wrapping_sub(1)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        887,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord32().Contains(max32 - 1)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // 4. Same test with Word64Type
        let max64: usize = usize::MAX;
        let lhs = Word64Type::range_with_from(
            max64.wrapping_sub(10),
            0,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        let rhs = Word64Type::range_with_from(
            max64,
            100,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_wrapping(&raw const lhs)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        895,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"lhs.is_wrapping()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_wrapping(&raw const rhs)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        896,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"rhs.is_wrapping()".as_ptr(),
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
        let res = Word64Type::intersect(
            &raw const lhs,
            &raw const rhs,
            ResolutionMode::PreciseOrInvalid,
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Type::is_word64(&raw const res)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        900,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.IsWord64()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::is_set(Type::as_word64(&raw const res))),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        901,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord64().is_set()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<_, i32>(
                &raw mut gtest_ar,
                c"res.AsWord64().set_size()".as_ptr(),
                c"2".as_ptr(),
                &Word64Type::set_size(Type::as_word64(&raw const res)),
                &2,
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
                        c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(),
                        902,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2(Word64Type::contains(
                        Type::as_word64(&raw const res),
                        0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        903,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord64().Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool_2(Word64Type::contains(
                        Type::as_word64(&raw const res),
                        max64
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc"),
                        904,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"res.AsWord64().Contains(max64)".as_ptr(),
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

pub static TURBOSHAFT_TYPES_TEST_WORD_INTERSECT_WRAPPING_RANGES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_turboshaft_types_test_word_intersect_wrapping_ranges_test_test_info() {
    *TURBOSHAFT_TYPES_TEST_WORD_INTERSECT_WRAPPING_RANGES_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_value(c"TurboshaftTypesTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"WordIntersectWrappingRanges".as_ptr(), ptr::null(), ptr::null(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 785)).0, get_type_id_turboshaft_types_test(), SuiteApiResolver::<TurboshaftTypesTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 785), SuiteApiResolver::<TurboshaftTypesTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/turboshaft/turboshaft-types-unittest.cc".as_ptr(), 785), UniquePtrTurboshaftTypesTestWordIntersectWrappingRangesTest::release(&mut rt::scoped(make_unique::<_, UniquePtrTurboshaftTypesTestWordIntersectWrappingRangesTest>(TestFactoryImpl::<TurboshaftTypesTestWordIntersectWrappingRangesTest>::new_turboshaft_types_test_word_intersect_wrapping_ranges_test())).0) as *mut TestFactoryBase)
    };
}

impl TurboshaftTypesTestWordIntersectWrappingRangesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TurboshaftTypesTest::construct(this as *mut TurboshaftTypesTest);
        *(this as *mut *const rt::Table) = rt::table!(TURBOSHAFT_TYPES_TEST_WORD_INTERSECT_WRAPPING_RANGES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TurboshaftTypesTest::destroy(this as *mut TurboshaftTypesTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftTypesTestWordIntersectWrappingRangesTestVtable {
    pub destroy: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub delete: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub set_up: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub tear_down: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub test_body: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest),
    pub setup: unsafe fn(*mut TurboshaftTypesTestWordIntersectWrappingRangesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static TURBOSHAFT_TYPES_TEST_WORD_INTERSECT_WRAPPING_RANGES_TEST_VTABLE: rt::Const<(
    rt::VTable<TurboshaftTypesTestWordIntersectWrappingRangesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TurboshaftTypesTestWordIntersectWrappingRangesTestVtable {
        destroy: TurboshaftTypesTestWordIntersectWrappingRangesTest::destroy,
        delete: |p0| unsafe {
            TurboshaftTypesTestWordIntersectWrappingRangesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: TurboshaftTypesTestWordIntersectWrappingRangesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
