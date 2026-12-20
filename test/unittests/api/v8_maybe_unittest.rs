// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/api/v8-maybe-unittest.cc

use crate::include::v8_maybe::{Maybe, just, nothing_3};
use crate::lib::memory::{UniquePtrMaybeTestAllowMovableTypesTest, allocator, make_unique};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Movable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeTestAllowMovableTypesTest {
    pub base: Test,
}

impl MaybeTestAllowMovableTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let m1 = just::<Movable>(rt::zeroed!(Movable));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(m1.is_just()),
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
                        string_view::of(c"../../test/unittests/api/v8-maybe-unittest.cc"),
                        28,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m1.IsJust()".as_ptr(),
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
        let m2 = just::<Movable>(rt::zeroed!(Movable));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(m2.is_just()),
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
                        string_view::of(c"../../test/unittests/api/v8-maybe-unittest.cc"),
                        31,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m2.IsJust()".as_ptr(),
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
        let m3 = nothing_3::<Movable>();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(m3.is_nothing()),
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
                        string_view::of(c"../../test/unittests/api/v8-maybe-unittest.cc"),
                        34,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m3.IsNothing()".as_ptr(),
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
        let mut m4 = just::<Movable>(rt::zeroed!(Movable));
        Maybe::<Movable>::from_just_move(&raw mut m4);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MaybeTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"AllowMovableTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/api/v8-maybe-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                26,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/api/v8-maybe-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/api/v8-maybe-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrMaybeTestAllowMovableTypesTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MaybeTestAllowMovableTypesTest>,
                    UniquePtrMaybeTestAllowMovableTypesTest,
                >(
                    TestFactoryImpl::<MaybeTestAllowMovableTypesTest>::new_maybe_test_allow_movable_types_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MaybeTestAllowMovableTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(MAYBE_TEST_ALLOW_MOVABLE_TYPES_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeTestAllowMovableTypesTestVtable {
    pub destroy: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub delete: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub set_up: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub tear_down: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub test_body: unsafe fn(*mut MaybeTestAllowMovableTypesTest),
    pub setup: unsafe fn(*mut MaybeTestAllowMovableTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static MAYBE_TEST_ALLOW_MOVABLE_TYPES_TEST_VTABLE: rt::Const<(rt::VTable<MaybeTestAllowMovableTypesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaybeTestAllowMovableTypesTestVtable {
            destroy: MaybeTestAllowMovableTypesTest::destroy,
            delete: |p0| unsafe {
                MaybeTestAllowMovableTypesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MaybeTestAllowMovableTypesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
