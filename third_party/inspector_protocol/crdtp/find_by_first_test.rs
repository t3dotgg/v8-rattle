// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first_test.cc

use std::ptr;
use crate::lib::initializer_list::InitializerListU8;
use crate::lib::memory::{
    UniquePtrFindByFirstObjectBySpanTest, UniquePtrFindByFirstSpanBySpanTest, allocator, default_delete, make_unique,
    unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{PairU8SpanTestObject, make_pair, pair};
use crate::lib::vector::{VectorU8PairU8, vector};
use crate::test_::unittests::copies::lib::memory::make_unique_with_args_test_object;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::inspector_protocol::crdtp::find_by_first::{find_by_first, find_by_first_with_default_value};
use crate::third_party::inspector_protocol::crdtp::span::span_from;
use rt::{Place as _, Ptr, Text as _};

/// =============================================================================
/// find_by_first - Efficient retrieval from a sorted vector.
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirstSpanBySpanTest {
    pub base: Test,
}

rt::derives!(FindByFirstSpanBySpanTest, base: Test);

impl FindByFirstSpanBySpanTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            VectorU8PairU8,
            sorted_span_by_span = VectorU8PairU8::from_initializer_list_initializer_list(InitializerListU8::of(&[
                pair::with_u1(span_from(c"foo1".p()), span_from(c"bar1".p())),
                pair::with_u1(span_from(c"foo2".p()), span_from(c"bar2".p())),
                pair::with_u1(span_from(c"foo3".p()), span_from(c"bar3".p()))
            ]))
        );
        {
            let result = find_by_first_with_default_value(
                sorted_span_by_span.p(),
                span_from(c"foo1".p()),
                span_from(c"not_found".p()),
            );
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 5], string, ()>(c"\"bar1\"".p(), c"std::string(result.begin(), result.end())".p(), Ptr::new(rt::literal(b"bar1\0")), Ptr::to(&mut rt::scoped(string::with_first(result.begin(), result.end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                        23,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let result = find_by_first_with_default_value(
                sorted_span_by_span.p(),
                span_from(c"foo3".p()),
                span_from(c"not_found".p()),
            );
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 5], string, ()>(c"\"bar3\"".p(), c"std::string(result.begin(), result.end())".p(), Ptr::new(rt::literal(b"bar3\0")), Ptr::to(&mut rt::scoped(string::with_first(result.begin(), result.end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                        28,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let result = find_by_first_with_default_value(
            sorted_span_by_span.p(),
            span_from(c"baz".p()),
            span_from(c"not_found".p()),
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 10], string, ()>(c"\"not_found\"".p(), c"std::string(result.begin(), result.end())".p(), Ptr::new(rt::literal(b"not_found\0")), Ptr::to(&mut rt::scoped(string::with_first(result.begin(), result.end(), rt::zeroed!(allocator<i8>))).0)));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                    33,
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
            Ptr::to(&mut rt::scoped(string::with_value(c"FindByFirst".p(), rt::zeroed!(allocator<i8>))).0),
            c"SpanBySpan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    14,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFindByFirstSpanBySpanTest>(
                    TestFactoryImpl::<FindByFirstSpanBySpanTest>::new_find_by_first_span_by_span_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FindByFirstSpanBySpanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FIND_BY_FIRST_SPAN_BY_SPAN_TEST_VTABLE));
        // =============================================================================
        // find_by_first - Efficient retrieval from a sorted vector.
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirstSpanBySpanTestVtable {
    pub destroy: unsafe fn(*mut FindByFirstSpanBySpanTest),
    pub delete: unsafe fn(*mut FindByFirstSpanBySpanTest),
    pub set_up: unsafe fn(*mut FindByFirstSpanBySpanTest),
    pub tear_down: unsafe fn(*mut FindByFirstSpanBySpanTest),
    pub test_body: unsafe fn(*mut FindByFirstSpanBySpanTest),
    pub setup: unsafe fn(*mut FindByFirstSpanBySpanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIND_BY_FIRST_SPAN_BY_SPAN_TEST_VTABLE: rt::Const<(rt::VTable<FindByFirstSpanBySpanTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FindByFirstSpanBySpanTestVtable {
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
pub struct TestObject {
    pub message: string,
}

impl TestObject {
    #[inline]
    pub unsafe fn destroy(&self) { self.message.destroy(); }

    #[inline]
    pub unsafe fn new(message: Ptr<string>) -> Self { Self { message: string::new_copy(message) } }

    #[inline]
    pub unsafe fn message(&self) -> Ptr<string> { self.message.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirstObjectBySpanTest {
    pub base: Test,
}

rt::derives!(FindByFirstObjectBySpanTest, base: Test);

impl FindByFirstObjectBySpanTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>, sorted_object_by_span = vector::<PairU8SpanTestObject, allocator<PairU8SpanTestObject>>::new());
        sorted_object_by_span.push_back(Ptr::to(
            &mut rt::scoped(make_pair::<
                span<u8>,
                unique_ptr<TestObject, default_delete<TestObject>>,
                _,
                Ptr<unique_ptr<TestObject, default_delete<TestObject>>>,
                span<u8>,
                unique_ptr<TestObject, default_delete<TestObject>>,
            >(
                span_from(c"foo1".p()),
                Ptr::to(&mut rt::scoped(make_unique_with_args_test_object(Ptr::new(rt::literal(b"bar1\0")))).0),
            ))
            .0,
        ));
        sorted_object_by_span.push_back(Ptr::to(
            &mut rt::scoped(make_pair::<
                span<u8>,
                unique_ptr<TestObject, default_delete<TestObject>>,
                _,
                Ptr<unique_ptr<TestObject, default_delete<TestObject>>>,
                span<u8>,
                unique_ptr<TestObject, default_delete<TestObject>>,
            >(
                span_from(c"foo2".p()),
                Ptr::to(&mut rt::scoped(make_unique_with_args_test_object(Ptr::new(rt::literal(b"bar2\0")))).0),
            ))
            .0,
        ));
        sorted_object_by_span.push_back(Ptr::to(
            &mut rt::scoped(make_pair::<
                span<u8>,
                unique_ptr<TestObject, default_delete<TestObject>>,
                _,
                Ptr<unique_ptr<TestObject, default_delete<TestObject>>>,
                span<u8>,
                unique_ptr<TestObject, default_delete<TestObject>>,
            >(
                span_from(c"foo3".p()),
                Ptr::to(&mut rt::scoped(make_unique_with_args_test_object(Ptr::new(rt::literal(b"bar3\0")))).0),
            ))
            .0,
        ));
        {
            let result = find_by_first(sorted_object_by_span.p(), span_from(c"foo1".p()));
            assert_true_4!(result, c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc", c"result", 61);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 5], string, ()>(c"\"bar1\"".p(), c"result->message()".p(), Ptr::new(rt::literal(b"bar1\0")), result.message()));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                            62,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        {
            let result = find_by_first(sorted_object_by_span.p(), span_from(c"foo3".p()));
            assert_true_4!(result, c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc", c"result", 67);
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 5], string, ()>(c"\"bar3\"".p(), c"result->message()".p(), Ptr::new(rt::literal(b"bar3\0")), result.message()));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                            68,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        let result = find_by_first(sorted_object_by_span.p(), span_from(c"baz".p()));
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ =
                AssertionResultExpectation { assertion_result: AssertionResult::new_2(result), expected_result: false }
        );
        if !gtest_are_.to_bool() {
            {
                rt::object!(t = Message::construct());
                let a = string_view::of(c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"result".p(),
                        c"true".p(),
                        c"false".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::FatalFailure,
                        a,
                        73,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
            return;
        }
    }
}

pub static FIND_BY_FIRST_OBJECT_BY_SPAN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_find_by_first_object_by_span_test_test_info() {
    *FIND_BY_FIRST_OBJECT_BY_SPAN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"FindByFirst".p(), rt::zeroed!(allocator<i8>))).0),
            c"ObjectBySpan".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    49,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                49,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".p(),
                49,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrFindByFirstObjectBySpanTest>(
                    TestFactoryImpl::<FindByFirstObjectBySpanTest>::new_find_by_first_object_by_span_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl FindByFirstObjectBySpanTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(FIND_BY_FIRST_OBJECT_BY_SPAN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirstObjectBySpanTestVtable {
    pub destroy: unsafe fn(*mut FindByFirstObjectBySpanTest),
    pub delete: unsafe fn(*mut FindByFirstObjectBySpanTest),
    pub set_up: unsafe fn(*mut FindByFirstObjectBySpanTest),
    pub tear_down: unsafe fn(*mut FindByFirstObjectBySpanTest),
    pub test_body: unsafe fn(*mut FindByFirstObjectBySpanTest),
    pub setup: unsafe fn(*mut FindByFirstObjectBySpanTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static FIND_BY_FIRST_OBJECT_BY_SPAN_TEST_VTABLE: rt::Const<(rt::VTable<FindByFirstObjectBySpanTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FindByFirstObjectBySpanTestVtable {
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
