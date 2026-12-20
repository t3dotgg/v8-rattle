// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/objects/swiss-hash-table-helpers-unittest.cc

use crate::src::objects::swiss_hash_table_helpers::BitMask;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{AssertHelper, Test};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TypeParameterizedTest,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::objects::swiss_hash_table_helpers_unittest::EMPTY_GROUP;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are, elements_are_i32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::generate_names;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{Construct, ElementsAreMatcherImpl};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_type_util::Types2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::__wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::allocator;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{TupleI32I32I32, tuple, tuple_0, tuple_1_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::tuple::TupleI32I32;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::swiss_hash_table_helpers::{
    DELETED, EMPTY, GroupPortableImpl, GroupSse2Impl, GroupSse2Polyfill, SENTINEL, TrailingZeros,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, End, Inc, NeWithValue, NewWithFirst, PredicateFormatterFromMatcher,
    PredicateFormatterFromMatcherI32, elements_are_with_2_matchers, elements_are_with_6_matchers,
    elements_are_with_matcher, make_predicate_formatter_from_matcher_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSetupShouldBeSpelledSetUp;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::ToBool;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTest<T> {
    pub base: Test,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestVtable<T> {
    pub destroy: unsafe fn(*mut SwissTableGroupTest<T>),
    pub delete: unsafe fn(*mut SwissTableGroupTest<T>),
    pub set_up: unsafe fn(*mut SwissTableGroupTest<T>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTest<T>),
    pub test_body: unsafe fn(*mut SwissTableGroupTest<T>),
    pub setup: unsafe fn(*mut SwissTableGroupTest<T>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<T>,
}

pub trait New: Sized {
    unsafe fn new(pos: *const i8) -> Self;
}

pub trait Match<T, const N: i32, const M: i32>: Sized {
    unsafe fn match_(this: Self, hash: u8) -> BitMask<T, N, M>;
}

// Tests imported from Abseil's raw_hash_set_test.cc, modified to be
// parameterized.

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_> {
    pub base: SwissTableGroupTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<gtest_TypeParam_: Copy> SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_> {
    pub unsafe fn test_body<T: Copy, const N: i32, const M: i32>(this: *mut Self)
    where
        BitMask<T, N, M>: ToBool,
        gtest_TypeParam_: New + EmptyGroup + Match<T, N, M>,
    {
        let mut h: u8 = 0;
        while h != 128 {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_2(<gtest_TypeParam_ as Match<T, N, M>>::match_(
                            <gtest_TypeParam_ as New>::new(<gtest_TypeParam_ as EmptyGroup>::value().p() as *const i8),
                            h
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
                            string_view::of(c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc"),
                            36,
                            string::to_basic_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"TypeParam{kEmptyGroup}.Match(h)".as_ptr(),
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
            h = h.wrapping_add(1);
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_swiss_table_group_test_empty_group_registered() {
    *GTEST_SWISS_TABLE_GROUP_TEST_EMPTY_GROUP_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<Types2<GroupSse2Impl, GroupSse2Polyfill, GroupPortableImpl>>::register_str::<
            SwissTableGroupTestEmptyGroupTest<GroupSse2Impl>,
            SwissTableGroupTestEmptyGroupTest<GroupSse2Polyfill>,
            SwissTableGroupTestEmptyGroupTest<GroupPortableImpl>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 31);
                t_2.live()
            },
            c"SwissTableGroupTest".as_ptr(),
            c"EmptyGroup".as_ptr(),
            0,
            {
                generate_names(t_3.p());
                t_3.live()
            },
        )
    };
}

pub trait EmptyGroup: Sized {
    unsafe fn value() -> &'static rt::Const<[i8; 16]>;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestEmptyGroupTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut SwissTableGroupTestEmptyGroupTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
rt::forward!(GroupPortableImpl as EmptyGroup: value() -> &'static rt::Const<[i8; 16]> = &EMPTY_GROUP);
#[cfg(feature = "unittests")]
rt::forward!(GroupSse2Impl as EmptyGroup: value() -> &'static rt::Const<[i8; 16]> = &EMPTY_GROUP);
#[cfg(feature = "unittests")]
rt::forward!(GroupSse2Polyfill as EmptyGroup: value() -> &'static rt::Const<[i8; 16]> = &EMPTY_GROUP);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchTest<gtest_TypeParam_> {
    pub base: SwissTableGroupTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<gtest_TypeParam_: Copy> SwissTableGroupTestMatchTest<gtest_TypeParam_> {
    pub unsafe fn test_body<const N: usize, T: Copy, const M: i32, const K: i32>(this: *mut Self)
    where
        Matcher<*const BitMask<T, M, K>, BitMask<T, M, K>>: rt::Destroy + Construct<BitMask<T, M, K>>,
        ElementsAreMatcherImpl<*const BitMask<T, M, K>>:
            NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>,
        BitMask<T, M, K>: End + NeWithValue + TrailingZeros + Inc,
        gtest_TypeParam_: New + Match<T, M, K>,
    {
        if N == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_0>>::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<tuple_0>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &<gtest_TypeParam_ as Match<T, M, K>>::match_(
                        <gtest_TypeParam_ as New>::new(&raw mut group as *const i8),
                        0,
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            43,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32>>::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<TupleI32I32I32>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are_with_6_matchers::<i32>(
                        1, 11, 12, 13, 14, 15,
                    )),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &<gtest_TypeParam_ as Match<T, M, K>>::match_(
                        <gtest_TypeParam_ as New>::new(&raw mut group as *const i8),
                        1,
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32>>::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<TupleI32I32>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are_with_2_matchers::<i32, TupleI32I32>(3, 10)),
                    c"TypeParam{group}.Match(3)".as_ptr(),
                    &<gtest_TypeParam_ as Match<T, M, K>>::match_(
                        <gtest_TypeParam_ as New>::new(&raw mut group as *const i8),
                        3,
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            45,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32>>::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<TupleI32I32>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are_with_2_matchers::<i32, TupleI32I32>(5, 9)),
                    c"TypeParam{group}.Match(5)".as_ptr(),
                    &<gtest_TypeParam_ as Match<T, M, K>>::match_(
                        <gtest_TypeParam_ as New>::new(&raw mut group as *const i8),
                        5,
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32>>::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<TupleI32I32>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are_with_2_matchers::<i32, TupleI32I32>(7, 8)),
                    c"TypeParam{group}.Match(7)".as_ptr(),
                    &<gtest_TypeParam_ as Match<T, M, K>>::match_(
                        <gtest_TypeParam_ as New>::new(&raw mut group as *const i8),
                        7,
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            47,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if N == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_0>>::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<tuple_0>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are()),
                    c"TypeParam{group}.Match(0)".as_ptr(),
                    &<gtest_TypeParam_ as Match<T, M, K>>::match_(
                        <gtest_TypeParam_ as New>::new(&raw mut group as *const i8),
                        0,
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            50,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcherI32::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<tuple<i32, i32, i32>>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are_i32(1, 5, 7)),
                    c"TypeParam{group}.Match(1)".as_ptr(),
                    &<gtest_TypeParam_ as Match<T, M, K>>::match_(
                        <gtest_TypeParam_ as New>::new(&raw mut group as *const i8),
                        1,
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32>>::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<TupleI32I32>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are_with_2_matchers::<i32, TupleI32I32>(2, 4)),
                    c"TypeParam{group}.Match(2)".as_ptr(),
                    &<gtest_TypeParam_ as Match<T, M, K>>::match_(
                        <gtest_TypeParam_ as New>::new(&raw mut group as *const i8),
                        2,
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a =
                    Message::shl(Message::shl_i8_array(t.live(), rt::literal(b"No test coverage for kWidth==\0")), N)
                        as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    54,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_SWISS_TABLE_GROUP_TEST_MATCH_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_swiss_table_group_test_match_registered() {
    *GTEST_SWISS_TABLE_GROUP_TEST_MATCH_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<Types2<GroupSse2Impl, GroupSse2Polyfill, GroupPortableImpl>>::register_str::<
            SwissTableGroupTestMatchTest<GroupSse2Impl>,
            SwissTableGroupTestMatchTest<GroupSse2Polyfill>,
            SwissTableGroupTestMatchTest<GroupPortableImpl>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 39);
                t_2.live()
            },
            c"SwissTableGroupTest".as_ptr(),
            c"Match".as_ptr(),
            0,
            {
                generate_names(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>),
    pub setup: unsafe fn(*mut SwissTableGroupTestMatchTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}

pub trait MatchEmpty<T, const N: i32, const M: i32>: Sized {
    unsafe fn match_empty(this: Self) -> BitMask<T, N, M>;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_> {
    pub base: SwissTableGroupTest<gtest_TypeParam_>,
    pub _of: PhantomData<gtest_TypeParam_>,
}

#[cfg(feature = "unittests")]
impl<gtest_TypeParam_: Copy> SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_> {
    pub unsafe fn test_body<const N: usize, T: Copy, const M: i32, const K: i32>(this: *mut Self)
    where
        Matcher<*const BitMask<T, M, K>, BitMask<T, M, K>>: rt::Destroy + Construct<BitMask<T, M, K>>,
        ElementsAreMatcherImpl<*const BitMask<T, M, K>>:
            NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>,
        BitMask<T, M, K>: End + NeWithValue + TrailingZeros + Inc,
        gtest_TypeParam_: New + MatchEmpty<T, M, K>,
    {
        if N == 16 {
            let mut group: [i8; 16] = [EMPTY, 1, DELETED, 3, EMPTY, 5, SENTINEL, 7, 7, 5, 3, 1, 1, 1, 1, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32>>::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<TupleI32I32>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are_with_2_matchers::<i32, TupleI32I32>(0, 4)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &<gtest_TypeParam_ as MatchEmpty<T, M, K>>::match_empty(<gtest_TypeParam_ as New>::new(
                        &raw mut group as *const i8,
                    )),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            62,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else if N == 8 {
            let mut group: [i8; 8] = [EMPTY, 1, 2, DELETED, 2, 1, SENTINEL, 1];
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_1_3>>::call::<
                    BitMask<T, M, K>,
                    ElementsAreMatcher<tuple_1_3>,
                    (),
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2(elements_are_with_matcher::<i32, tuple_1_3>(0)),
                    c"TypeParam{group}.MatchEmpty()".as_ptr(),
                    &<gtest_TypeParam_ as MatchEmpty<T, M, K>>::match_empty(<gtest_TypeParam_ as New>::new(
                        &raw mut group as *const i8,
                    )),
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
                            c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        } else {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a =
                    Message::shl(Message::shl_i8_array(t.live(), rt::literal(b"No test coverage for kWidth==\0")), N)
                        as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    67,
                    c"Failed".as_ptr(),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
}

#[cfg(feature = "unittests")]
pub static GTEST_SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_REGISTERED: rt::Global<bool> = rt::Global::zeroed();

#[cfg(feature = "unittests")]
pub unsafe fn start_gtest_swiss_table_group_test_match_empty_registered() {
    *GTEST_SWISS_TABLE_GROUP_TEST_MATCH_EMPTY_REGISTERED.p() = {
        rt::temp!(t, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_3, vector<string, allocator<string>>);
        TypeParameterizedTest::<Types2<GroupSse2Impl, GroupSse2Polyfill, GroupPortableImpl>>::register_str::<
            SwissTableGroupTestMatchEmptyTest<GroupSse2Impl>,
            SwissTableGroupTestMatchEmptyTest<GroupSse2Polyfill>,
            SwissTableGroupTestMatchEmptyTest<GroupPortableImpl>,
        >(
            rt::EMPTY.as_ptr(),
            {
                *t.p() = string::with_value(
                    c"../../test/unittests/objects/swiss-hash-table-helpers-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                *t_2.p() = CodeLocation::new(t.live(), 58);
                t_2.live()
            },
            c"SwissTableGroupTest".as_ptr(),
            c"MatchEmpty".as_ptr(),
            0,
            {
                generate_names(t_3.p());
                t_3.live()
            },
        )
    };
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissTableGroupTestMatchEmptyTestVtable<gtest_TypeParam_> {
    pub destroy: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub delete: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub set_up: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub tear_down: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub test_body: unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>),
    pub setup:
        unsafe fn(*mut SwissTableGroupTestMatchEmptyTest<gtest_TypeParam_>) -> *mut TestSetupShouldBeSpelledSetUp,
    pub _of: PhantomData<gtest_TypeParam_>,
}
