// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/find_by_first_test.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    UniquePtrFindByFirstObjectBySpanTest, UniquePtrFindByFirstSpanBySpanTest, UniquePtrTestObject, allocator,
    make_unique,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{PairU8SpanU8, make_pair_move};
use crate::lib::vector::{VectorU8SpanPairAllocatorTestObject, VectorU8SpanPairAllocatorU8};
use crate::test_::unittests::copies::lib::memory::make_unique_test_object;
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
use crate::third_party::inspector_protocol::crdtp::find_by_first::{find_by_first, find_by_first_with_default_value};
use crate::third_party::inspector_protocol::crdtp::span::span_from;

/// =============================================================================
/// find_by_first - Efficient retrieval from a sorted vector.
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirstSpanBySpanTest {
    pub base: Test,
}

impl FindByFirstSpanBySpanTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            sorted_span_by_span =
                VectorU8SpanPairAllocatorU8::construct_from_initializer_list_initializer_list_4(initializer_list::<
                    PairU8SpanU8,
                > {
                    __begin: &[
                        PairU8SpanU8::with_u1(span_from(c"foo1".as_ptr()), span_from(c"bar1".as_ptr())),
                        PairU8SpanU8::with_u1(span_from(c"foo2".as_ptr()), span_from(c"bar2".as_ptr())),
                        PairU8SpanU8::with_u1(span_from(c"foo3".as_ptr()), span_from(c"bar3".as_ptr()))
                    ] as *const [PairU8SpanU8; 3] as *const PairU8SpanU8,
                    __size: 3
                })
        );
        let result = find_by_first_with_default_value::<span<u8, *const u8>>(
            sorted_span_by_span,
            span_from(c"foo1".as_ptr()),
            span_from(c"not_found".as_ptr()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 5], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"bar1\"".as_ptr(),
                    c"std::string(result.begin(), result.end())".as_ptr(),
                    rt::literal(b"bar1\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            result.begin(),
                            result.end(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result = find_by_first_with_default_value::<span<u8, *const u8>>(
            sorted_span_by_span,
            span_from(c"foo3".as_ptr()),
            span_from(c"not_found".as_ptr()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 5], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"bar3\"".as_ptr(),
                    c"std::string(result.begin(), result.end())".as_ptr(),
                    rt::literal(b"bar3\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            result.begin(),
                            result.end(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let result = find_by_first_with_default_value::<span<u8, *const u8>>(
            sorted_span_by_span,
            span_from(c"baz".as_ptr()),
            span_from(c"not_found".as_ptr()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 10], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"not_found\"".as_ptr(),
                    c"std::string(result.begin(), result.end())".as_ptr(),
                    rt::literal(b"not_found\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            result.begin(),
                            result.end(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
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
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        33,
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
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFindByFirstSpanBySpanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FindByFirst".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpanBySpan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                14,
            ),
            UniquePtrFindByFirstSpanBySpanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FindByFirstSpanBySpanTest>>(
                    TestFactoryImplVtable::<FindByFirstSpanBySpanTest>::new_find_by_first_span_by_span_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FindByFirstSpanBySpanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FIND_BY_FIRST_SPAN_BY_SPAN_TEST_VTABLE.0.0.slots as *const rt::Table;
        // =============================================================================
        // find_by_first - Efficient retrieval from a sorted vector.
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FindByFirstSpanBySpanTestVtable {
            destroy: FindByFirstSpanBySpanTest::destroy,
            delete: |p0| unsafe {
                FindByFirstSpanBySpanTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FindByFirstSpanBySpanTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestObject {
    pub message: basic_string<i8>,
}

impl TestObject {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).message); }
}

impl Destroy<(), (), (), 0, 0, 0> for TestObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TestObject::destroy(this) }
}

impl TestObject {
    #[inline]
    pub unsafe fn construct(this: *mut Self, message: *const basic_string<i8>) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).message, message);
    }

    #[inline]
    pub unsafe fn message(this: *const Self) -> *const basic_string<i8> { &raw const (*this).message }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindByFirstObjectBySpanTest {
    pub base: Test,
}

impl FindByFirstObjectBySpanTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            VectorU8SpanPairAllocatorTestObject,
            sorted_object_by_span = VectorU8SpanPairAllocatorTestObject::new()
        );
        VectorU8SpanPairAllocatorTestObject::push_back_move(
            &raw mut sorted_object_by_span,
            &mut rt::scoped(make_pair_move::<span<u8, *const u8>, UniquePtrTestObject>(
                span_from(c"foo1".as_ptr()),
                &mut rt::scoped(make_unique_test_object(rt::literal(b"bar1\0"))).0,
            ))
            .0,
        );
        VectorU8SpanPairAllocatorTestObject::push_back_move(
            &raw mut sorted_object_by_span,
            &mut rt::scoped(make_pair_move::<span<u8, *const u8>, UniquePtrTestObject>(
                span_from(c"foo2".as_ptr()),
                &mut rt::scoped(make_unique_test_object(rt::literal(b"bar2\0"))).0,
            ))
            .0,
        );
        VectorU8SpanPairAllocatorTestObject::push_back_move(
            &raw mut sorted_object_by_span,
            &mut rt::scoped(make_pair_move::<span<u8, *const u8>, UniquePtrTestObject>(
                span_from(c"foo3".as_ptr()),
                &mut rt::scoped(make_unique_test_object(rt::literal(b"bar3\0"))).0,
            ))
            .0,
        );
        let result = find_by_first::<TestObject>(&raw const sorted_object_by_span, span_from(c"foo1".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<TestObject>(result),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        61,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 5], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"bar1\"".as_ptr(),
                c"result->message()".as_ptr(),
                rt::literal(b"bar1\0"),
                TestObject::message(result),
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
                        TestPartResultType::FatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let result = find_by_first::<TestObject>(&raw const sorted_object_by_span, span_from(c"foo3".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<TestObject>(result),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 5], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"bar3\"".as_ptr(),
                c"result->message()".as_ptr(),
                rt::literal(b"bar3\0"),
                TestObject::message(result),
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
                        TestPartResultType::FatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let result = find_by_first::<TestObject>(&raw const sorted_object_by_span, span_from(c"baz".as_ptr()));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_2::<TestObject>(result),
                    expected_result: false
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"result".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static FIND_BY_FIRST_OBJECT_BY_SPAN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_find_by_first_object_by_span_test_test_info() {
    *FIND_BY_FIRST_OBJECT_BY_SPAN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrFindByFirstObjectBySpanTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"FindByFirst".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ObjectBySpan".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/find_by_first_test.cc".as_ptr(),
                49,
            ),
            UniquePtrFindByFirstObjectBySpanTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<FindByFirstObjectBySpanTest>>(
                    TestFactoryImplVtable::<FindByFirstObjectBySpanTest>::new_find_by_first_object_by_span_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FindByFirstObjectBySpanTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const FIND_BY_FIRST_OBJECT_BY_SPAN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: FindByFirstObjectBySpanTestVtable {
            destroy: FindByFirstObjectBySpanTest::destroy,
            delete: |p0| unsafe {
                FindByFirstObjectBySpanTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: FindByFirstObjectBySpanTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
