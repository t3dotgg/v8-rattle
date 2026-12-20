// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/iterator-unittest.cc

use crate::lib::algorithm::count;
use crate::lib::deque::{DequeIteratorI32Ref, deque, eq};
use crate::lib::memory::{
    UniquePtrIteratorTestIteratorRangeArrayTest, UniquePtrIteratorTestIteratorRangeDequeTest,
    UniquePtrIteratorTestIteratorRangeEmptyTest, UniquePtrIteratorTestIteratorTypeDeductionTest, allocator,
    make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::iterator::{iterator_range, make_iterator_range};
use crate::src::base::macros::arraysize;
use crate::test_::unittests::copies::lib::algorithm::find;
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
pub struct IteratorTestIteratorRangeEmptyTest {
    pub base: Test,
}

impl IteratorTestIteratorRangeEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let r = iterator_range::<*mut i8>::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8_ptr(
                &raw mut gtest_ar,
                c"r.begin()".as_ptr(),
                c"r.end()".as_ptr(),
                &r.begin(),
                &r.end(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8_ptr(&raw mut gtest_ar, c"r.end()".as_ptr(), c"r.cend()".as_ptr(), &r.end(), &r.cend());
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8_ptr(
                &raw mut gtest_ar,
                c"r.begin()".as_ptr(),
                c"r.cbegin()".as_ptr(),
                &r.begin(),
                &r.cbegin(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        18,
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
                    assertion_result: AssertionResult::from_bool(r.empty()),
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
                            __data: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        19,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.empty()".as_ptr(),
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
            EqHelper::compare::<i32, isize>(&raw mut gtest_ar, c"0".as_ptr(), c"r.size()".as_ptr(), &0, &r.size());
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        20,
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
        rt::temp!(t_4, UniquePtrIteratorTestIteratorRangeEmptyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratorRangeEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrIteratorTestIteratorRangeEmptyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorTestIteratorRangeEmptyTest>>(TestFactoryImplVtable::<IteratorTestIteratorRangeEmptyTest>::new_iterator_test_iterator_range_empty_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorTestIteratorRangeEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ITERATOR_TEST_ITERATOR_RANGE_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorRangeEmptyTestVtable {
    pub destroy: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub delete: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub set_up: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub tear_down: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub test_body: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest),
    pub setup: unsafe fn(*mut IteratorTestIteratorRangeEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATOR_TEST_ITERATOR_RANGE_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorTestIteratorRangeEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorTestIteratorRangeEmptyTestVtable {
        destroy: IteratorTestIteratorRangeEmptyTest::destroy,
        delete: |p0| unsafe {
            IteratorTestIteratorRangeEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorTestIteratorRangeEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorRangeArrayTest {
    pub base: Test,
}

impl IteratorTestIteratorRangeArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut array: [i32; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
        let mut r1 = iterator_range::<*mut i32>::with_begin(&raw mut array[0], (&raw mut array as *mut i32).add(10));
        for i in rt::values(r1.begin(), r1.end()) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"array[i]".as_ptr(),
                    c"i".as_ptr(),
                    (&raw mut array as *mut i32).offset(i as isize),
                    &raw const i,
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
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            27,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(&raw mut gtest_ar, c"10".as_ptr(), c"r1.size()".as_ptr(), &10, &r1.size());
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        29,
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
                    assertion_result: AssertionResult::from_bool(r1.empty()),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r1.empty()".as_ptr(),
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
        let mut i: usize = 0;
        while i < arraysize!(array) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"r1[i]".as_ptr(),
                    c"array[i]".as_ptr(),
                    iterator_range::<*mut i32>::index(&raw mut r1, i as isize),
                    (&raw mut array as *mut i32).add(i),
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
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            32,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1;
        }
        let r2 = iterator_range::<*mut i32>::with_begin(&raw mut array[0], &raw mut array[0]);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(&raw mut gtest_ar, c"0".as_ptr(), c"r2.size()".as_ptr(), &0, &r2.size());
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        35,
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
                    assertion_result: AssertionResult::from_bool(r2.empty()),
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
                            __data: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r2.empty()".as_ptr(),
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
        for i in rt::values_in(&raw const array) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut i32, *mut i32>(
                    &raw mut gtest_ar,
                    c"r2.end()".as_ptr(),
                    c"std::find(r2.begin(), r2.end(), i)".as_ptr(),
                    &r2.end(),
                    &find(r2.begin(), r2.end(), i),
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
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            38,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static ITERATOR_TEST_ITERATOR_RANGE_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_iterator_test_iterator_range_array_test_test_info() {
    *ITERATOR_TEST_ITERATOR_RANGE_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorTestIteratorRangeArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratorRangeArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                23,
            ),
            UniquePtrIteratorTestIteratorRangeArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorTestIteratorRangeArrayTest>>(TestFactoryImplVtable::<IteratorTestIteratorRangeArrayTest>::new_iterator_test_iterator_range_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorTestIteratorRangeArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ITERATOR_TEST_ITERATOR_RANGE_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorRangeArrayTestVtable {
    pub destroy: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub delete: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub set_up: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub tear_down: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub test_body: unsafe fn(*mut IteratorTestIteratorRangeArrayTest),
    pub setup: unsafe fn(*mut IteratorTestIteratorRangeArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATOR_TEST_ITERATOR_RANGE_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorTestIteratorRangeArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorTestIteratorRangeArrayTestVtable {
        destroy: IteratorTestIteratorRangeArrayTest::destroy,
        delete: |p0| unsafe {
            IteratorTestIteratorRangeArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorTestIteratorRangeArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorRangeDequeTest {
    pub base: Test,
}

impl IteratorTestIteratorRangeDequeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(deque<i32>, c = deque::<i32>::new());
        deque::<i32>::push_back_move::<128>(&raw mut c, &mut 1);
        deque::<i32>::push_back_move::<128>(&raw mut c, &mut 2);
        deque::<i32>::push_back_move::<128>(&raw mut c, &mut 2);
        let r = iterator_range::<DequeIteratorI32Ref>::with_begin(
            deque::<i32>::begin::<128>(&raw mut c),
            deque::<i32>::end::<128>(&raw mut c),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"r.size()".as_ptr(),
                &3,
                &iterator_range::<DequeIteratorI32Ref>::size_i32(&raw const r),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        49,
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
                    assertion_result: AssertionResult::from_bool(iterator_range::<DequeIteratorI32Ref>::empty_i32(
                        &raw const r
                    )),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        50,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.empty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(eq::<i32>(
                        deque::<i32>::begin::<128>(&raw mut c),
                        iterator_range::<DequeIteratorI32Ref>::begin_2(&raw const r)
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
                            __data: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"c.begin() == r.begin()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(eq::<i32>(
                        deque::<i32>::end::<128>(&raw mut c),
                        iterator_range::<DequeIteratorI32Ref>::end_2(&raw const r)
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
                            __data: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        52,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"c.end() == r.end()".as_ptr(),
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
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"std::count(r.begin(), r.end(), 0)".as_ptr(),
                &0,
                &count::<DequeIteratorI32Ref, *const i32>(
                    iterator_range::<DequeIteratorI32Ref>::begin_2(&raw const r),
                    iterator_range::<DequeIteratorI32Ref>::end_2(&raw const r),
                    &0,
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"std::count(r.begin(), r.end(), 1)".as_ptr(),
                &1,
                &count::<DequeIteratorI32Ref, *const i32>(
                    iterator_range::<DequeIteratorI32Ref>::begin_2(&raw const r),
                    iterator_range::<DequeIteratorI32Ref>::end_2(&raw const r),
                    &1,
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"std::count(r.begin(), r.end(), 2)".as_ptr(),
                &2,
                &count::<DequeIteratorI32Ref, *const i32>(
                    iterator_range::<DequeIteratorI32Ref>::begin_2(&raw const r),
                    iterator_range::<DequeIteratorI32Ref>::end_2(&raw const r),
                    &2,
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ITERATOR_TEST_ITERATOR_RANGE_DEQUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_iterator_test_iterator_range_deque_test_test_info() {
    *ITERATOR_TEST_ITERATOR_RANGE_DEQUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorTestIteratorRangeDequeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratorRangeDeque".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    42,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                42,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                42,
            ),
            UniquePtrIteratorTestIteratorRangeDequeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorTestIteratorRangeDequeTest>>(TestFactoryImplVtable::<IteratorTestIteratorRangeDequeTest>::new_iterator_test_iterator_range_deque_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorTestIteratorRangeDequeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ITERATOR_TEST_ITERATOR_RANGE_DEQUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorRangeDequeTestVtable {
    pub destroy: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub delete: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub set_up: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub tear_down: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub test_body: unsafe fn(*mut IteratorTestIteratorRangeDequeTest),
    pub setup: unsafe fn(*mut IteratorTestIteratorRangeDequeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATOR_TEST_ITERATOR_RANGE_DEQUE_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorTestIteratorRangeDequeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorTestIteratorRangeDequeTestVtable {
        destroy: IteratorTestIteratorRangeDequeTest::destroy,
        delete: |p0| unsafe {
            IteratorTestIteratorRangeDequeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorTestIteratorRangeDequeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorTypeDeductionTest {
    pub base: Test,
}

impl IteratorTestIteratorTypeDeductionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let r = iterator_range::<*mut i8>::new();
        let r2 = make_iterator_range::<*mut i8>(r.begin(), r.end());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8_ptr(
                &raw mut gtest_ar,
                c"r2.begin()".as_ptr(),
                c"r.begin()".as_ptr(),
                &r2.begin(),
                &r.begin(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8_ptr(
                &raw mut gtest_ar,
                c"r2.end()".as_ptr(),
                c"r2.end()".as_ptr(),
                &r2.end(),
                &r2.end(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let i = r.begin();
        let e = r.end();
        // Check that this compiles and does the correct thing even if the iterators
        // are lvalues:
        let r3 = make_iterator_range::<*mut i8>(i, e);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(true),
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
                            __data: c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"(std::is_same_v<decltype(r2), decltype(r3)>)".as_ptr(),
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
            EqHelper::compare_i8_ptr(
                &raw mut gtest_ar,
                c"r3.begin()".as_ptr(),
                c"r.begin()".as_ptr(),
                &r3.begin(),
                &r.begin(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_i8_ptr(
                &raw mut gtest_ar,
                c"r3.end()".as_ptr(),
                c"r2.end()".as_ptr(),
                &r3.end(),
                &r2.end(),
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
                        c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ITERATOR_TEST_ITERATOR_TYPE_DEDUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_iterator_test_iterator_type_deduction_test_test_info() {
    *ITERATOR_TEST_ITERATOR_TYPE_DEDUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrIteratorTestIteratorTypeDeductionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"IteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IteratorTypeDeduction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/iterator-unittest.cc".as_ptr(),
                58,
            ),
            UniquePtrIteratorTestIteratorTypeDeductionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<IteratorTestIteratorTypeDeductionTest>>(TestFactoryImplVtable::<IteratorTestIteratorTypeDeductionTest>::new_iterator_test_iterator_type_deduction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IteratorTestIteratorTypeDeductionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ITERATOR_TEST_ITERATOR_TYPE_DEDUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorTestIteratorTypeDeductionTestVtable {
    pub destroy: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub delete: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub set_up: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub tear_down: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub test_body: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest),
    pub setup: unsafe fn(*mut IteratorTestIteratorTypeDeductionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ITERATOR_TEST_ITERATOR_TYPE_DEDUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<IteratorTestIteratorTypeDeductionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IteratorTestIteratorTypeDeductionTestVtable {
        destroy: IteratorTestIteratorTypeDeductionTest::destroy,
        delete: |p0| unsafe {
            IteratorTestIteratorTypeDeductionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: IteratorTestIteratorTypeDeductionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
