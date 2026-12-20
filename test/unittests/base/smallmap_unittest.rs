// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map_unittest.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From test/unittests/base/smallmap-unittest.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope::New;
use crate::lib::functional::equal_to;
use crate::lib::hash_table::{HashNodeI32I32, __hash_const_iterator, __hash_iterator};
use crate::lib::map::__map_iterator;
use crate::lib::memory::{
    UniquePtrSmallMapTestAssignmentOperatorTest, UniquePtrSmallMapTestCopyConstructorTest,
    UniquePtrSmallMapTestDefaultEqualKeyWorksTest, UniquePtrSmallMapTestEmplaceTest,
    UniquePtrSmallMapTestEraseReturnsIteratorFollowingRemovedElementTest, UniquePtrSmallMapTestEraseTest,
    UniquePtrSmallMapTestGeneralTest, UniquePtrSmallMapTestInsertRangeTest, UniquePtrSmallMapTestInsertTest,
    UniquePtrSmallMapTestMoveOnlyValueTypeTest, UniquePtrSmallMapTestNonHashMapTest,
    UniquePtrSmallMapTestPostFixIteratorIncrementTest,
    UniquePtrSmallMapTestSubclassInitializationWithFunctionObjectTest,
    UniquePtrSmallMapTestSubclassInitializationWithFunctionPointerTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tree::TreeIteratorI32MoveOnlyType;
use crate::lib::unordered_map::{UnorderedMapI32I32PairAllocator, __hash_map_iterator};
use crate::lib::utility::{make_pair, make_pair_2, pair};
use crate::src::base::small_map::{
    SmallMapConstIteratorI32, SmallMapFn, SmallMapI32MoveOnlyType, SmallMapI32String, SmallMapIteratorI32,
    SmallMapIteratorI32Pair, SmallMapIteratorI8, SmallMapIteratorUsize, SmallMapMap,
    SmallMapUnorderedMapAddItemInitializer, SmallMapUsizeMoveOnlyType, SmallMap_2,
};
use crate::test_::unittests::copies::opaque::select_equal_key_equal_key;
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

// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map_unittest.h" in chromium.
// Keep in sync, especially when fixing bugs.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestGeneralTest {
    pub base: Test,
}

impl SmallMapTestGeneralTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            SmallMap_2<UnorderedMapI32I32PairAllocator>,
            m = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::empty_i32(&raw const m)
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        21,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &0) = 5;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::empty_i32(&raw const m)
                    ),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        25,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"1u".as_ptr(),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::size(&raw const m),
                &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &9) = 2;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::empty_i32(&raw const m)
                    ),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"2u".as_ptr(),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::size(&raw const m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[9]".as_ptr(),
                c"2".as_ptr(),
                <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &9),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[0]".as_ptr(),
                c"5".as_ptr(),
                <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &0),
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        34,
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
                    assertion_result: AssertionResult::from_bool(
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const m)
                    ),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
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
        let mut iter = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::begin::<
            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
        >(&raw mut m);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32Pair::eq_i32(
                        &raw const iter,
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::end::<
                            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
                        >(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        38,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"0".as_ptr(),
                &raw const (*iter.arrow_2()).first,
                &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        39,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"5".as_ptr(),
                &raw const (*iter.arrow_2()).second,
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI32Pair::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32Pair::eq_i32(
                        &raw const iter,
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::end::<
                            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
                        >(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"(*iter).first".as_ptr(),
                c"9".as_ptr(),
                &raw const (*iter.deref_i32()).first,
                &9,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"(*iter).second".as_ptr(),
                c"2".as_ptr(),
                &raw const (*iter.deref_i32()).second,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI32Pair::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapIteratorI32Pair::eq_i32(
                        &raw const iter,
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::end::<
                            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
                        >(&raw mut m)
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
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
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &8) = 23;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &1234) = 90;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &-5) = 6;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[9]".as_ptr(),
                c"2".as_ptr(),
                <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &9),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[0]".as_ptr(),
                c"5".as_ptr(),
                <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &0),
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[1234]".as_ptr(),
                c"90".as_ptr(),
                <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &1234),
                &90,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[8]".as_ptr(),
                c"23".as_ptr(),
                <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &8),
                &23,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[-5]".as_ptr(),
                c"6".as_ptr(),
                <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &-5),
                &6,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"5u".as_ptr(),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::size(&raw const m),
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        57,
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
                    assertion_result: AssertionResult::from_bool(
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::empty_i32(&raw const m)
                    ),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const m)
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        59,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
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
        iter = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::begin::<
            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
        >(&raw mut m);
        for _ in 0..5i32 {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32Pair::eq_i32(
                            &raw const iter,
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::end::<
                                __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
                            >(&raw mut m)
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            63,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"iter != m.end()".as_ptr(),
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
            SmallMapIteratorI32Pair::inc(&raw mut iter);
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapIteratorI32Pair::eq_i32(
                        &raw const iter,
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::end::<
                            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
                        >(&raw mut m)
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        66,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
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
        let ref_ = &raw const m;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapConstIteratorI32::eq::<
                        __hash_const_iterator<*mut HashNodeI32I32>,
                    >(
                        &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::find_const_i32(ref_, &1234),
                        &SmallMapConstIteratorI32::new(<SmallMap_2<UnorderedMapI32I32PairAllocator>>::end::<
                            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
                        >(&raw mut m))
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        69,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ref.find(1234) != m.end()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SmallMapConstIteratorI32::eq::<
                        __hash_const_iterator<*mut HashNodeI32I32>,
                    >(
                        &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::find_const_i32(ref_, &5678),
                        &SmallMapConstIteratorI32::new(<SmallMap_2<UnorderedMapI32I32PairAllocator>>::end::<
                            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
                        >(&raw mut m))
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ref.find(5678) == m.end()".as_ptr(),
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

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestGeneralTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"General".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrSmallMapTestGeneralTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<SmallMapTestGeneralTest>>(TestFactoryImplVtable::<
                        SmallMapTestGeneralTest,
                    >::new_small_map_test_general_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestGeneralTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_GENERAL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestGeneralTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestGeneralTest),
    pub delete: unsafe fn(*mut SmallMapTestGeneralTest),
    pub set_up: unsafe fn(*mut SmallMapTestGeneralTest),
    pub tear_down: unsafe fn(*mut SmallMapTestGeneralTest),
    pub test_body: unsafe fn(*mut SmallMapTestGeneralTest),
    pub setup: unsafe fn(*mut SmallMapTestGeneralTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_GENERAL_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestGeneralTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTestGeneralTestVtable {
            destroy: SmallMapTestGeneralTest::destroy,
            delete: |p0| unsafe {
                SmallMapTestGeneralTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SmallMapTestGeneralTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestPostFixIteratorIncrementTest {
    pub base: Test,
}

impl SmallMapTestPostFixIteratorIncrementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            SmallMap_2<UnorderedMapI32I32PairAllocator>,
            m = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
        );
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &0) = 5;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut m, &2) = 3;
        let mut iter = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::begin::<
            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
        >(&raw mut m);
        let mut last = SmallMapIteratorI32Pair::post_inc(&raw mut iter, 0);
        SmallMapIteratorI32Pair::inc(&raw mut last);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapIteratorI32Pair::eq_i32(
                        &raw const last,
                        iter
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"last == iter".as_ptr(),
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
        let mut iter = SmallMapConstIteratorI32::new(<SmallMap_2<UnorderedMapI32I32PairAllocator>>::begin::<
            __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
        >(&raw mut m));
        let mut last = SmallMapConstIteratorI32::post_inc(&raw mut iter, 0);
        SmallMapConstIteratorI32::inc(&raw mut last);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapConstIteratorI32::eq::<
                        __hash_const_iterator<*mut HashNodeI32I32>,
                    >(
                        &raw const last, &raw const iter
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"last == iter".as_ptr(),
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

pub static SMALL_MAP_TEST_POST_FIX_ITERATOR_INCREMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_post_fix_iterator_increment_test_test_info() {
    *SMALL_MAP_TEST_POST_FIX_ITERATOR_INCREMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestPostFixIteratorIncrementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PostFixIteratorIncrement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                73,
            ),
            UniquePtrSmallMapTestPostFixIteratorIncrementTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestPostFixIteratorIncrementTest>>(TestFactoryImplVtable::<SmallMapTestPostFixIteratorIncrementTest>::new_small_map_test_post_fix_iterator_increment_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestPostFixIteratorIncrementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const SMALL_MAP_TEST_POST_FIX_ITERATOR_INCREMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestPostFixIteratorIncrementTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub delete: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub set_up: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub tear_down: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub test_body: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest),
    pub setup: unsafe fn(*mut SmallMapTestPostFixIteratorIncrementTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_POST_FIX_ITERATOR_INCREMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestPostFixIteratorIncrementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTestPostFixIteratorIncrementTestVtable {
        destroy: SmallMapTestPostFixIteratorIncrementTest::destroy,
        delete: |p0| unsafe {
            SmallMapTestPostFixIteratorIncrementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmallMapTestPostFixIteratorIncrementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// Based on the General testcase.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestCopyConstructorTest {
    pub base: Test,
}

impl SmallMapTestCopyConstructorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            SmallMap_2<UnorderedMapI32I32PairAllocator>,
            src = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
        );
        {
            rt::object!(
                SmallMap_2<UnorderedMapI32I32PairAllocator>,
                m = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::construct_copy(&raw const src)
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::empty_i32(m)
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            99,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.empty()".as_ptr(),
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
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src, &0) = 5;
        {
            rt::object!(
                SmallMap_2<UnorderedMapI32I32PairAllocator>,
                m = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::construct_copy(&raw const src)
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::empty_i32(m)
                        ),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            106,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.empty()".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.size()".as_ptr(),
                    c"1u".as_ptr(),
                    &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::size(m),
                    &1,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            107,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src, &9) = 2;
        {
            rt::object!(
                SmallMap_2<UnorderedMapI32I32PairAllocator>,
                m = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::construct_copy(&raw const src)
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::empty_i32(m)
                        ),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            114,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.empty()".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.size()".as_ptr(),
                    c"2u".as_ptr(),
                    &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::size(m),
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            115,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[9]".as_ptr(),
                    c"2".as_ptr(),
                    <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(m, &9),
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            117,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[0]".as_ptr(),
                    c"5".as_ptr(),
                    <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(m, &0),
                    &5,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            118,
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
                        assertion_result: AssertionResult::from_bool(
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(m)
                        ),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            119,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.UsingFullMap()".as_ptr(),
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
        }
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src, &8) = 23;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src, &1234) = 90;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src, &-5) = 6;
        {
            rt::object!(
                SmallMap_2<UnorderedMapI32I32PairAllocator>,
                m = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::construct_copy(&raw const src)
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[9]".as_ptr(),
                    c"2".as_ptr(),
                    <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(m, &9),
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            128,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[0]".as_ptr(),
                    c"5".as_ptr(),
                    <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(m, &0),
                    &5,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            129,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[1234]".as_ptr(),
                    c"90".as_ptr(),
                    <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(m, &1234),
                    &90,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            130,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[8]".as_ptr(),
                    c"23".as_ptr(),
                    <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(m, &8),
                    &23,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            131,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[-5]".as_ptr(),
                    c"6".as_ptr(),
                    <SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(m, &-5),
                    &6,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            132,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.size()".as_ptr(),
                    c"5u".as_ptr(),
                    &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::size(m),
                    &5,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            133,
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
                        assertion_result: AssertionResult::from_bool(
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::empty_i32(m)
                        ),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            134,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.empty()".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(m)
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            135,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"m.UsingFullMap()".as_ptr(),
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
}

pub static SMALL_MAP_TEST_COPY_CONSTRUCTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_copy_constructor_test_test_info() {
    *SMALL_MAP_TEST_COPY_CONSTRUCTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestCopyConstructorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CopyConstructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrSmallMapTestCopyConstructorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestCopyConstructorTest>>(
                    TestFactoryImplVtable::<SmallMapTestCopyConstructorTest>::new_small_map_test_copy_constructor_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestCopyConstructorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_COPY_CONSTRUCTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Based on the General testcase.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestCopyConstructorTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub delete: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub set_up: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub tear_down: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub test_body: unsafe fn(*mut SmallMapTestCopyConstructorTest),
    pub setup: unsafe fn(*mut SmallMapTestCopyConstructorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_COPY_CONSTRUCTOR_TEST_VTABLE: rt::Const<
    (rt::VTable<SmallMapTestCopyConstructorTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTestCopyConstructorTestVtable {
        destroy: SmallMapTestCopyConstructorTest::destroy,
        delete: |p0| unsafe {
            SmallMapTestCopyConstructorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmallMapTestCopyConstructorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn small_map_is_subset(
    a: *const SmallMap_2<UnorderedMapI32I32PairAllocator>,
    b: *const SmallMap_2<UnorderedMapI32I32PairAllocator>,
) -> bool {
    let mut it = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::begin_const(a);
    while !SmallMapConstIteratorI32::eq::<__hash_const_iterator<*mut HashNodeI32I32>>(
        &raw const it,
        &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::end_const_i32(a),
    ) {
        let it_in_b = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::find_const_i32(b, &raw const (*it.arrow()).first);
        if SmallMapConstIteratorI32::eq::<__hash_const_iterator<*mut HashNodeI32I32>>(
            &raw const it_in_b,
            &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::end_const_i32(b),
        ) || (*it_in_b.arrow()).second != (*it.arrow()).second
        {
            return false;
        }
        SmallMapConstIteratorI32::inc(&raw mut it);
    }
    true
}

pub unsafe fn small_map_equal(
    a: *const SmallMap_2<UnorderedMapI32I32PairAllocator>,
    b: *const SmallMap_2<UnorderedMapI32I32PairAllocator>,
) -> bool {
    small_map_is_subset(a, b) && small_map_is_subset(b, a)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestAssignmentOperatorTest {
    pub base: Test,
}

impl SmallMapTestAssignmentOperatorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            SmallMap_2<UnorderedMapI32I32PairAllocator>,
            src_small = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
        );
        rt::scoped!(
            SmallMap_2<UnorderedMapI32I32PairAllocator>,
            src_large = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
        );
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src_small, &1) = 20;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src_small, &2) = 21;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src_small, &3) = 22;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const src_small)
                    ),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        162,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_small.UsingFullMap()".as_ptr(),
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
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src_large, &1) = 20;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src_large, &2) = 21;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src_large, &3) = 22;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src_large, &5) = 23;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src_large, &6) = 24;
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut src_large, &7) = 25;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const src_large)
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        170,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"src_large.UsingFullMap()".as_ptr(),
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
        // Assignments to empty.
        rt::scoped!(
            SmallMap_2<UnorderedMapI32I32PairAllocator>,
            dest_small = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
        );
        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::assign(&raw mut dest_small, &raw const src_small);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(small_map_equal(
                        &raw const dest_small,
                        &raw const src_small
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        175,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_small, src_small)".as_ptr(),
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
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"dest_small.UsingFullMap()".as_ptr(),
                c"src_small.UsingFullMap()".as_ptr(),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const dest_small),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const src_small),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(
            SmallMap_2<UnorderedMapI32I32PairAllocator>,
            dest_large = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
        );
        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::assign(&raw mut dest_large, &raw const src_large);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(small_map_equal(
                        &raw const dest_large,
                        &raw const src_large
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        180,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_large, src_large)".as_ptr(),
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
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"dest_large.UsingFullMap()".as_ptr(),
                c"src_large.UsingFullMap()".as_ptr(),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const dest_large),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const src_large),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Assignments which assign from full to small, and vice versa.
        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::assign(&raw mut dest_small, &raw const src_large);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(small_map_equal(
                        &raw const dest_small,
                        &raw const src_large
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_small, src_large)".as_ptr(),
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
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"dest_small.UsingFullMap()".as_ptr(),
                c"src_large.UsingFullMap()".as_ptr(),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const dest_small),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const src_large),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        <SmallMap_2<UnorderedMapI32I32PairAllocator>>::assign(&raw mut dest_large, &raw const src_small);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(small_map_equal(
                        &raw const dest_large,
                        &raw const src_small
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        189,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_large, src_small)".as_ptr(),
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
            EqHelper::compare::<bool, bool>(
                &raw mut gtest_ar,
                c"dest_large.UsingFullMap()".as_ptr(),
                c"src_small.UsingFullMap()".as_ptr(),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const dest_large),
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::using_full_map(&raw const src_small),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Double check that small_map_equal works:
        *<SmallMap_2<UnorderedMapI32I32PairAllocator>>::index_i32_unordered_map(&raw mut dest_large, &42) = 666;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(small_map_equal(
                        &raw const dest_large,
                        &raw const src_small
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SmallMapEqual(dest_large, src_small)".as_ptr(),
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
    }
}

pub static SMALL_MAP_TEST_ASSIGNMENT_OPERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_assignment_operator_test_test_info() {
    *SMALL_MAP_TEST_ASSIGNMENT_OPERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestAssignmentOperatorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AssignmentOperator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                155,
            ),
            UniquePtrSmallMapTestAssignmentOperatorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestAssignmentOperatorTest>>(TestFactoryImplVtable::<SmallMapTestAssignmentOperatorTest>::new_small_map_test_assignment_operator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestAssignmentOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_ASSIGNMENT_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestAssignmentOperatorTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub delete: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub set_up: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub tear_down: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub test_body: unsafe fn(*mut SmallMapTestAssignmentOperatorTest),
    pub setup: unsafe fn(*mut SmallMapTestAssignmentOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_ASSIGNMENT_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestAssignmentOperatorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTestAssignmentOperatorTestVtable {
        destroy: SmallMapTestAssignmentOperatorTest::destroy,
        delete: |p0| unsafe {
            SmallMapTestAssignmentOperatorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmallMapTestAssignmentOperatorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestInsertTest {
    pub base: Test,
}

impl SmallMapTestInsertTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            SmallMap_2<UnorderedMapI32I32PairAllocator>,
            sm = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
        );
        // loop through the transition from small map to map.
        let mut i: i32 = 1;
        while i <= 10 {
            // insert an element
            let mut ret_ = pair::<SmallMapIteratorI32Pair, bool>::new_small_map_iterator();
            pair::<SmallMapIteratorI32Pair, bool>::assign_move(
                &raw mut ret_,
                &mut <SmallMap_2<UnorderedMapI32I32PairAllocator>>::insert(
                    &raw mut sm,
                    &pair::<i32, i32>::from_pair_move_2(make_pair::<i32, i32>(i, 100i32.wrapping_mul(i))),
                ),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ret_.second),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            205,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.second".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(SmallMapIteratorI32Pair::eq_i32(
                            &raw const ret_.first,
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::find(&raw mut sm, &raw const i)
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            206,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.first == sm.find(i)".as_ptr(),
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
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"ret.first->first".as_ptr(),
                    c"i".as_ptr(),
                    &raw const (*ret_.first.arrow_2()).first,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            207,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"ret.first->second".as_ptr(),
                    c"100 * i".as_ptr(),
                    &raw const (*ret_.first.arrow_2()).second,
                    &100i32.wrapping_mul(i),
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            208,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // try to insert it again with different value, fails, but we still get an
            // iterator back with the original value.
            pair::<SmallMapIteratorI32Pair, bool>::assign_move(
                &raw mut ret_,
                &mut <SmallMap_2<UnorderedMapI32I32PairAllocator>>::insert(
                    &raw mut sm,
                    &pair::<i32, i32>::from_pair_move_2(make_pair::<i32, i32>(i, i.wrapping_neg())),
                ),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ret_.second),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            213,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.second".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(SmallMapIteratorI32Pair::eq_i32(
                            &raw const ret_.first,
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::find(&raw mut sm, &raw const i)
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            214,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.first == sm.find(i)".as_ptr(),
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
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"ret.first->first".as_ptr(),
                    c"i".as_ptr(),
                    &raw const (*ret_.first.arrow_2()).first,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            215,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"ret.first->second".as_ptr(),
                    c"100 * i".as_ptr(),
                    &raw const (*ret_.first.arrow_2()).second,
                    &100i32.wrapping_mul(i),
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            216,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // check the state of the map.
            let mut j: i32 = 1;
            while j <= i {
                let it = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::find(&raw mut sm, &raw const j);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32Pair::eq_i32(
                                &raw const it,
                                <SmallMap_2<UnorderedMapI32I32PairAllocator>>::end::<
                                    __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
                                >(&raw mut sm)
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
                                    __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                    __size: 46,
                                    _of: std::marker::PhantomData,
                                },
                                221,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"it != sm.end()".as_ptr(),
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
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"it->first".as_ptr(),
                        c"j".as_ptr(),
                        &raw const (*it.arrow_2()).first,
                        &raw const j,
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
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                222,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"it->second".as_ptr(),
                        c"j * 100".as_ptr(),
                        &raw const (*it.arrow_2()).second,
                        &j.wrapping_mul(100),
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
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                223,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"sm.size()".as_ptr(),
                    c"static_cast<size_t>(i)".as_ptr(),
                    &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::size(&raw const sm),
                    &(i as usize),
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            225,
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
                        assertion_result: AssertionResult::from_bool(
                            <SmallMap_2<UnorderedMapI32I32PairAllocator>>::empty_i32(&raw const sm)
                        ),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            226,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sm.empty()".as_ptr(),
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
            i = i.wrapping_add(1);
        }
    }
}

pub static SMALL_MAP_TEST_INSERT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_insert_test_test_info() {
    *SMALL_MAP_TEST_INSERT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestInsertTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Insert".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    197,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                197,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                197,
            ),
            UniquePtrSmallMapTestInsertTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestInsertTest>>(TestFactoryImplVtable::<
                    SmallMapTestInsertTest,
                >::new_small_map_test_insert_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestInsertTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_INSERT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestInsertTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestInsertTest),
    pub delete: unsafe fn(*mut SmallMapTestInsertTest),
    pub set_up: unsafe fn(*mut SmallMapTestInsertTest),
    pub tear_down: unsafe fn(*mut SmallMapTestInsertTest),
    pub test_body: unsafe fn(*mut SmallMapTestInsertTest),
    pub setup: unsafe fn(*mut SmallMapTestInsertTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_INSERT_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestInsertTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTestInsertTestVtable {
            destroy: SmallMapTestInsertTest::destroy,
            delete: |p0| unsafe {
                SmallMapTestInsertTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SmallMapTestInsertTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestInsertRangeTest {
    pub base: Test,
}

impl SmallMapTestInsertRangeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // loop through the transition from small map to map.
        let mut elements: i32 = 0;
        while elements <= 10 {
            {
                rt::scoped!(UnorderedMapI32I32PairAllocator, normal_map = UnorderedMapI32I32PairAllocator::new());
                let mut i: i32 = 1;
                while i <= elements {
                    UnorderedMapI32I32PairAllocator::insert_x_i32_pair_move(
                        &raw mut normal_map,
                        &mut make_pair::<i32, i32>(i, 100i32.wrapping_mul(i)),
                    );
                    i = i.wrapping_add(1);
                }
                rt::scoped!(
                    SmallMap_2<UnorderedMapI32I32PairAllocator>,
                    sm = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
                );
                <SmallMap_2<UnorderedMapI32I32PairAllocator>>::insert_hash_value_type(
                    &raw mut sm,
                    UnorderedMapI32I32PairAllocator::begin(&raw mut normal_map),
                    UnorderedMapI32I32PairAllocator::end(&raw mut normal_map),
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"normal_map.size()".as_ptr(),
                        c"sm.size()".as_ptr(),
                        &UnorderedMapI32I32PairAllocator::size(&raw const normal_map),
                        &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::size(&raw const sm),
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
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                240,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                let mut i: i32 = 1;
                while i <= elements {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32Pair::eq_i32(
                                    &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::find(&raw mut sm, &raw const i),
                                    <SmallMap_2<UnorderedMapI32I32PairAllocator>>::end::<
                                        __hash_map_iterator<__hash_iterator<*mut HashNodeI32I32>>,
                                    >(&raw mut sm)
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
                                        __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                        __size: 46,
                                        _of: std::marker::PhantomData,
                                    },
                                    242,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"sm.find(i) != sm.end()".as_ptr(),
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
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"sm.find(i)->first".as_ptr(),
                            c"i".as_ptr(),
                            &raw const (*<SmallMap_2<UnorderedMapI32I32PairAllocator>>::find(
                                &raw mut sm,
                                &raw const i,
                            )
                            .arrow_2())
                            .first,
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
                                    c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                    243,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    {
                        let mut gtest_ar = rt::room!(AssertionResult);
                        EqHelper::compare::<i32, i32>(
                            &raw mut gtest_ar,
                            c"sm.find(i)->second".as_ptr(),
                            c"100 * i".as_ptr(),
                            &raw const (*<SmallMap_2<UnorderedMapI32I32PairAllocator>>::find(
                                &raw mut sm,
                                &raw const i,
                            )
                            .arrow_2())
                            .second,
                            &100i32.wrapping_mul(i),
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
                                    c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                    244,
                                    AssertionResult::failure_message(&raw const gtest_ar),
                                );
                                AssertHelper::assign(t_2.live(), a);
                            }
                        }
                    }
                    i = i.wrapping_add(1);
                }
            }
            elements += 1;
        }
    }
}

pub static SMALL_MAP_TEST_INSERT_RANGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_insert_range_test_test_info() {
    *SMALL_MAP_TEST_INSERT_RANGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestInsertRangeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertRange".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    230,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                230,
            ),
            UniquePtrSmallMapTestInsertRangeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestInsertRangeTest>>(
                    TestFactoryImplVtable::<SmallMapTestInsertRangeTest>::new_small_map_test_insert_range_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestInsertRangeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_INSERT_RANGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestInsertRangeTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub delete: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub set_up: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub tear_down: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub test_body: unsafe fn(*mut SmallMapTestInsertRangeTest),
    pub setup: unsafe fn(*mut SmallMapTestInsertRangeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_INSERT_RANGE_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestInsertRangeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTestInsertRangeTestVtable {
            destroy: SmallMapTestInsertRangeTest::destroy,
            delete: |p0| unsafe {
                SmallMapTestInsertRangeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SmallMapTestInsertRangeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestEraseTest {
    pub base: Test,
}

impl SmallMapTestEraseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = SmallMapI32String::construct());
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"monday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMapI32String::index(m, t.live()) = 1;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMapI32String::index(m, t.live()) = 2;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"wednesday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMapI32String::index(m, t.live()) = 3;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[\"monday\"]".as_ptr(),
                    c"1".as_ptr(),
                    SmallMapI32String::index(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"monday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[\"tuesday\"]".as_ptr(),
                    c"2".as_ptr(),
                    SmallMapI32String::index(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &2,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[\"wednesday\"]".as_ptr(),
                    c"3".as_ptr(),
                    SmallMapI32String::index(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"wednesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &3,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.count(\"tuesday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMapI32String::count(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        260,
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
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::using_full_map(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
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
        let mut iter = SmallMapI32String::begin_string(m);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI8::eq_string(
                        &raw const iter,
                        SmallMapI32String::end_string(m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        264,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<basic_string<i8>, [i8; 7]>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"monday\"".as_ptr(),
                &raw const (*iter.arrow_2()).first,
                rt::literal(b"monday\0"),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"1".as_ptr(),
                &raw const (*iter.arrow_2()).second,
                &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        266,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI8::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI8::eq_string(
                        &raw const iter,
                        SmallMapI32String::end_string(m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        268,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<basic_string<i8>, [i8; 8]>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"tuesday\"".as_ptr(),
                &raw const (*iter.arrow_2()).first,
                rt::literal(b"tuesday\0"),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        269,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"2".as_ptr(),
                &raw const (*iter.arrow_2()).second,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        270,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI8::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI8::eq_string(
                        &raw const iter,
                        SmallMapI32String::end_string(m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        272,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<basic_string<i8>, [i8; 10]>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"wednesday\"".as_ptr(),
                &raw const (*iter.arrow_2()).first,
                rt::literal(b"wednesday\0"),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        273,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"3".as_ptr(),
                &raw const (*iter.arrow_2()).second,
                &3,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        274,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI8::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapIteratorI8::eq_string(
                        &raw const iter,
                        SmallMapI32String::end_string(m)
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        276,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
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
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.erase(\"tuesday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMapI32String::erase_string_2(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[\"monday\"]".as_ptr(),
                    c"1".as_ptr(),
                    SmallMapI32String::index(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"monday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"m[\"wednesday\"]".as_ptr(),
                    c"3".as_ptr(),
                    SmallMapI32String::index(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"wednesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &3,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.count(\"tuesday\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMapI32String::count(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        282,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.erase(\"tuesday\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMapI32String::erase_string_2(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"tuesday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        iter = SmallMapI32String::begin_string(m);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI8::eq_string(
                        &raw const iter,
                        SmallMapI32String::end_string(m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        286,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<basic_string<i8>, [i8; 7]>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"monday\"".as_ptr(),
                &raw const (*iter.arrow_2()).first,
                rt::literal(b"monday\0"),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        287,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"1".as_ptr(),
                &raw const (*iter.arrow_2()).second,
                &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        288,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI8::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI8::eq_string(
                        &raw const iter,
                        SmallMapI32String::end_string(m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        290,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<basic_string<i8>, [i8; 10]>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"\"wednesday\"".as_ptr(),
                &raw const (*iter.arrow_2()).first,
                rt::literal(b"wednesday\0"),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"3".as_ptr(),
                &raw const (*iter.arrow_2()).second,
                &3,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        292,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI8::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapIteratorI8::eq_string(
                        &raw const iter,
                        SmallMapI32String::end_string(m)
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        294,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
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
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"thursday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMapI32String::index(m, t.live()) = 4;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMapI32String::index(m, t.live()) = 5;
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"4u".as_ptr(),
                &SmallMapI32String::size(m),
                &4,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        298,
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
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::empty(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        299,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::using_full_map(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        300,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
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
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"saturday".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMapI32String::index(m, t.live()) = 6;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::using_full_map(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        303,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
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
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.count(\"friday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMapI32String::count(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        305,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.erase(\"friday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMapI32String::erase_string_2(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        306,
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
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::using_full_map(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        307,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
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
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.count(\"friday\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMapI32String::count(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.erase(\"friday\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMapI32String::erase_string_2(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"friday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"4u".as_ptr(),
                &SmallMapI32String::size(m),
                &4,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        311,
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
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::empty(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        312,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.erase(\"monday\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMapI32String::erase_string_2(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"monday".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"3u".as_ptr(),
                &SmallMapI32String::size(m),
                &3,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        314,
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
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::empty(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        315,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
        SmallMapI32String::clear(m);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::using_full_map(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"0u".as_ptr(),
                &SmallMapI32String::size(m),
                &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        319,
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
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::empty(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        320,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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

pub static SMALL_MAP_TEST_ERASE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_erase_test_test_info() {
    *SMALL_MAP_TEST_ERASE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestEraseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Erase".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                249,
            ),
            UniquePtrSmallMapTestEraseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestEraseTest>>(TestFactoryImplVtable::<
                    SmallMapTestEraseTest,
                >::new_small_map_test_erase_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestEraseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_ERASE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestEraseTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestEraseTest),
    pub delete: unsafe fn(*mut SmallMapTestEraseTest),
    pub set_up: unsafe fn(*mut SmallMapTestEraseTest),
    pub tear_down: unsafe fn(*mut SmallMapTestEraseTest),
    pub test_body: unsafe fn(*mut SmallMapTestEraseTest),
    pub setup: unsafe fn(*mut SmallMapTestEraseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_ERASE_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestEraseTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTestEraseTestVtable {
            destroy: SmallMapTestEraseTest::destroy,
            delete: |p0| unsafe {
                SmallMapTestEraseTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SmallMapTestEraseTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest {
    pub base: Test,
}

impl SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(m = SmallMapI32String::construct());
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMapI32String::index(m, t.live()) = 0;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMapI32String::index(m, t.live()) = 1;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
            *SmallMapI32String::index(m, t.live()) = 2;
        }
        // Erase first item.
        let mut following_iter = SmallMapI32String::erase_string(m, &SmallMapI32String::begin_string(m));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SmallMapIteratorI8, SmallMapIteratorI8>(
                &raw mut gtest_ar,
                c"m.begin()".as_ptr(),
                c"following_iter".as_ptr(),
                &SmallMapI32String::begin_string(m),
                &raw const following_iter,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        333,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"m.size()".as_ptr(),
                &2,
                &SmallMapI32String::size(m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        334,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.count(\"a\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMapI32String::count(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        335,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.count(\"b\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMapI32String::count(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        336,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.count(\"c\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMapI32String::count(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Iterate to last item and erase it.
        SmallMapIteratorI8::inc(&raw mut following_iter);
        following_iter = SmallMapI32String::erase_string(m, &raw const following_iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"m.size()".as_ptr(),
                &1,
                &SmallMapI32String::size(m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<SmallMapIteratorI8, SmallMapIteratorI8>(
                &raw mut gtest_ar,
                c"m.end()".as_ptr(),
                c"following_iter".as_ptr(),
                &SmallMapI32String::end_string(m),
                &raw const following_iter,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        343,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.count(\"b\")".as_ptr(),
                    c"0u".as_ptr(),
                    &SmallMapI32String::count(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        344,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<usize, u32>(
                    &raw mut gtest_ar,
                    c"m.count(\"c\")".as_ptr(),
                    c"1u".as_ptr(),
                    &SmallMapI32String::count(m, {
                        <basic_string<i8>>::construct_with_s(t.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    }),
                    &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Erase remaining item.
        following_iter = SmallMapI32String::erase_string(m, &SmallMapI32String::begin_string(m));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapI32String::empty(m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        349,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
            EqHelper::compare::<SmallMapIteratorI8, SmallMapIteratorI8>(
                &raw mut gtest_ar,
                c"m.end()".as_ptr(),
                c"following_iter".as_ptr(),
                &SmallMapI32String::end_string(m),
                &raw const following_iter,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SMALL_MAP_TEST_ERASE_RETURNS_ITERATOR_FOLLOWING_REMOVED_ELEMENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_small_map_test_erase_returns_iterator_following_removed_element_test_test_info() {
    *SMALL_MAP_TEST_ERASE_RETURNS_ITERATOR_FOLLOWING_REMOVED_ELEMENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestEraseReturnsIteratorFollowingRemovedElementTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EraseReturnsIteratorFollowingRemovedElement".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    323,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                323,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                323,
            ),
            UniquePtrSmallMapTestEraseReturnsIteratorFollowingRemovedElementTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest>,
                >(TestFactoryImplVtable::<
                    SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest,
                >::new_small_map_test_erase_returns_iterator_following_removed_element_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const SMALL_MAP_TEST_ERASE_RETURNS_ITERATOR_FOLLOWING_REMOVED_ELEMENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestEraseReturnsIteratorFollowingRemovedElementTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub delete: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub set_up: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub tear_down: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub test_body: unsafe fn(*mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest),
    pub setup: unsafe fn(
        *mut SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_ERASE_RETURNS_ITERATOR_FOLLOWING_REMOVED_ELEMENT_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestEraseReturnsIteratorFollowingRemovedElementTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTestEraseReturnsIteratorFollowingRemovedElementTestVtable {
        destroy: SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest::destroy,
        delete: |p0| unsafe {
            SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmallMapTestEraseReturnsIteratorFollowingRemovedElementTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestNonHashMapTest {
    pub base: Test,
}

impl SmallMapTestNonHashMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(SmallMapMap<equal_to<i32>>, m = <SmallMapMap<equal_to<i32>>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(<SmallMapMap<equal_to<i32>>>::empty(&raw const m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        355,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
        *<SmallMapMap<equal_to<i32>>>::index(&raw mut m, &9) = 2;
        *<SmallMapMap<equal_to<i32>>>::index(&raw mut m, &0) = 5;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[9]".as_ptr(),
                c"2".as_ptr(),
                <SmallMapMap<equal_to<i32>>>::index(&raw mut m, &9),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[0]".as_ptr(),
                c"5".as_ptr(),
                <SmallMapMap<equal_to<i32>>>::index(&raw mut m, &0),
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"2u".as_ptr(),
                &<SmallMapMap<equal_to<i32>>>::size(&raw const m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        362,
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
                    assertion_result: AssertionResult::from_bool(<SmallMapMap<equal_to<i32>>>::empty(&raw const m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        363,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(<SmallMapMap<equal_to<i32>>>::using_full_map(
                        &raw const m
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        364,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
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
        let mut iter = <SmallMapMap<equal_to<i32>>>::begin(&raw mut m);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        367,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"9".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).first,
                &9,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"2".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).second,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI32::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        371,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"0".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).first,
                &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        372,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"5".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).second,
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI32::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        375,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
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
        SmallMapIteratorI32::dec(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        377,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"0".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).first,
                &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"5".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).second,
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *<SmallMapMap<equal_to<i32>>>::index(&raw mut m, &8) = 23;
        *<SmallMapMap<equal_to<i32>>>::index(&raw mut m, &1234) = 90;
        *<SmallMapMap<equal_to<i32>>>::index(&raw mut m, &-5) = 6;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[9]".as_ptr(),
                c"2".as_ptr(),
                <SmallMapMap<equal_to<i32>>>::index(&raw mut m, &9),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[0]".as_ptr(),
                c"5".as_ptr(),
                <SmallMapMap<equal_to<i32>>>::index(&raw mut m, &0),
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[1234]".as_ptr(),
                c"90".as_ptr(),
                <SmallMapMap<equal_to<i32>>>::index(&raw mut m, &1234),
                &90,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        387,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[8]".as_ptr(),
                c"23".as_ptr(),
                <SmallMapMap<equal_to<i32>>>::index(&raw mut m, &8),
                &23,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        388,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[-5]".as_ptr(),
                c"6".as_ptr(),
                <SmallMapMap<equal_to<i32>>>::index(&raw mut m, &-5),
                &6,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        389,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"5u".as_ptr(),
                &<SmallMapMap<equal_to<i32>>>::size(&raw const m),
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        390,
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
                    assertion_result: AssertionResult::from_bool(<SmallMapMap<equal_to<i32>>>::empty(&raw const m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        391,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(<SmallMapMap<equal_to<i32>>>::using_full_map(
                        &raw const m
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        392,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.UsingFullMap()".as_ptr(),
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
        iter = <SmallMapMap<equal_to<i32>>>::begin(&raw mut m);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        395,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"-5".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).first,
                &-5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        396,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"6".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).second,
                &6,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        397,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI32::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        399,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"0".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).first,
                &0,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        400,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"5".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).second,
                &5,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        401,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI32::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        403,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"8".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).first,
                &8,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        404,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"23".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).second,
                &23,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        405,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI32::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        407,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"9".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).first,
                &9,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        408,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"2".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).second,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI32::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        411,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"1234".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).first,
                &1234,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"90".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).second,
                &90,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        413,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        SmallMapIteratorI32::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        415,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == m.end()".as_ptr(),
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
        SmallMapIteratorI32::dec(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!SmallMapIteratorI32::eq_small_map_iterator(
                        &raw const iter,
                        <SmallMapMap<equal_to<i32>>>::end(&raw mut m)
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        417,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != m.end()".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->first".as_ptr(),
                c"1234".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).first,
                &1234,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        418,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iter->second".as_ptr(),
                c"90".as_ptr(),
                &raw const (*SmallMapIteratorI32::arrow(&raw const iter)).second,
                &90,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        419,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SMALL_MAP_TEST_NON_HASH_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_non_hash_map_test_test_info() {
    *SMALL_MAP_TEST_NON_HASH_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestNonHashMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NonHashMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    353,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                353,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                353,
            ),
            UniquePtrSmallMapTestNonHashMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestNonHashMapTest>>(
                    TestFactoryImplVtable::<SmallMapTestNonHashMapTest>::new_small_map_test_non_hash_map_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestNonHashMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_NON_HASH_MAP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestNonHashMapTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub delete: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub set_up: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub tear_down: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub test_body: unsafe fn(*mut SmallMapTestNonHashMapTest),
    pub setup: unsafe fn(*mut SmallMapTestNonHashMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_NON_HASH_MAP_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestNonHashMapTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTestNonHashMapTestVtable {
            destroy: SmallMapTestNonHashMapTest::destroy,
            delete: |p0| unsafe {
                SmallMapTestNonHashMapTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SmallMapTestNonHashMapTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestDefaultEqualKeyWorksTest {
    pub base: Test,
}

impl SmallMapTestDefaultEqualKeyWorksTest {
    pub unsafe fn test_body(this: *mut Self) {
        // If these tests compile, they pass. The EXPECT calls are only there to avoid
        // unused variable warnings.
        rt::scoped!(
            SmallMap_2<UnorderedMapI32I32PairAllocator>,
            hm = <SmallMap_2<UnorderedMapI32I32PairAllocator>>::new()
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"hm.size()".as_ptr(),
                &0,
                &<SmallMap_2<UnorderedMapI32I32PairAllocator>>::size(&raw const hm),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        426,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(SmallMapMap<select_equal_key_equal_key>, m = <SmallMapMap<select_equal_key_equal_key>>::new());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"m.size()".as_ptr(),
                &0,
                &<SmallMapMap<select_equal_key_equal_key>>::size(&raw const m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        428,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SMALL_MAP_TEST_DEFAULT_EQUAL_KEY_WORKS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_default_equal_key_works_test_test_info() {
    *SMALL_MAP_TEST_DEFAULT_EQUAL_KEY_WORKS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestDefaultEqualKeyWorksTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DefaultEqualKeyWorks".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    422,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                422,
            ),
            UniquePtrSmallMapTestDefaultEqualKeyWorksTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestDefaultEqualKeyWorksTest>>(TestFactoryImplVtable::<SmallMapTestDefaultEqualKeyWorksTest>::new_small_map_test_default_equal_key_works_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestDefaultEqualKeyWorksTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_DEFAULT_EQUAL_KEY_WORKS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestDefaultEqualKeyWorksTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub delete: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub set_up: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub tear_down: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub test_body: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest),
    pub setup: unsafe fn(*mut SmallMapTestDefaultEqualKeyWorksTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_DEFAULT_EQUAL_KEY_WORKS_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestDefaultEqualKeyWorksTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTestDefaultEqualKeyWorksTestVtable {
        destroy: SmallMapTestDefaultEqualKeyWorksTest::destroy,
        delete: |p0| unsafe {
            SmallMapTestDefaultEqualKeyWorksTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmallMapTestDefaultEqualKeyWorksTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_add_item {
    pub base: UnorderedMapI32I32PairAllocator,
}

impl unordered_map_add_item {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapI32I32PairAllocator::destroy(this as *mut UnorderedMapI32I32PairAllocator);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for unordered_map_add_item {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { unordered_map_add_item::destroy(this) }
}

impl unordered_map_add_item {
    #[inline]
    pub unsafe fn construct(this: *mut Self, item: *const pair<i32, i32>) {
        *(this as *mut UnorderedMapI32I32PairAllocator) = UnorderedMapI32I32PairAllocator::new();
        UnorderedMapI32I32PairAllocator::insert_x_i32_pair(this as *mut UnorderedMapI32I32PairAllocator, item);
    }
}

pub unsafe fn init_map(map_ctor: *mut unordered_map_add_item) {
    unordered_map_add_item::construct(map_ctor, &make_pair::<i32, i32>(0, 0));
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_add_item_initializer {
    pub item: i32,
}

impl unordered_map_add_item_initializer {
    #[inline]
    pub unsafe fn new(item_to_add: i32) -> Self { Self { item: item_to_add } }

    #[inline]
    pub unsafe fn call(this: *const Self, map_ctor: *mut unordered_map_add_item) {
        unordered_map_add_item::construct(map_ctor, &make_pair_2::<i32, i32>((*this).item, (*this).item));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestSubclassInitializationWithFunctionPointerTest {
    pub base: Test,
}

impl SmallMapTestSubclassInitializationWithFunctionPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(SmallMapFn, m = SmallMapFn::with_functor(Some(init_map)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapFn::empty(&raw const m)),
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        464,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
        *SmallMapFn::index(&raw mut m, &1) = 1;
        *SmallMapFn::index(&raw mut m, &2) = 2;
        *SmallMapFn::index(&raw mut m, &3) = 3;
        *SmallMapFn::index(&raw mut m, &4) = 4;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"m.size()".as_ptr(),
                &4,
                &SmallMapFn::size_2(&raw const m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        471,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"m.count(0)".as_ptr(),
                &0,
                &SmallMapFn::count(&raw const m, &0),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        472,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *SmallMapFn::index(&raw mut m, &5) = 5;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"6u".as_ptr(),
                c"m.size()".as_ptr(),
                &6,
                &SmallMapFn::size_2(&raw const m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        475,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Our function adds an extra item when we convert to a map.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"m.count(0)".as_ptr(),
                &1,
                &SmallMapFn::count(&raw const m, &0),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_POINTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_small_map_test_subclass_initialization_with_function_pointer_test_test_info() {
    *SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_POINTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestSubclassInitializationWithFunctionPointerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SubclassInitializationWithFunctionPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    459,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                459,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                459,
            ),
            UniquePtrSmallMapTestSubclassInitializationWithFunctionPointerTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<SmallMapTestSubclassInitializationWithFunctionPointerTest>,
                >(TestFactoryImplVtable::<
                    SmallMapTestSubclassInitializationWithFunctionPointerTest,
                >::new_small_map_test_subclass_initialization_with_function_pointer_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestSubclassInitializationWithFunctionPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_POINTER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestSubclassInitializationWithFunctionPointerTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub delete: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub set_up: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub tear_down: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub test_body: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest),
    pub setup:
        unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestSubclassInitializationWithFunctionPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTestSubclassInitializationWithFunctionPointerTestVtable {
        destroy: SmallMapTestSubclassInitializationWithFunctionPointerTest::destroy,
        delete: |p0| unsafe {
            SmallMapTestSubclassInitializationWithFunctionPointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmallMapTestSubclassInitializationWithFunctionPointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestSubclassInitializationWithFunctionObjectTest {
    pub base: Test,
}

impl SmallMapTestSubclassInitializationWithFunctionObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            SmallMapUnorderedMapAddItemInitializer,
            m = SmallMapUnorderedMapAddItemInitializer::with_functor(unordered_map_add_item_initializer::new(-1))
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(SmallMapUnorderedMapAddItemInitializer::empty(
                        &raw const m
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
                            __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            __size: 46,
                            _of: std::marker::PhantomData,
                        },
                        485,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"m.empty()".as_ptr(),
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
        *SmallMapUnorderedMapAddItemInitializer::index(&raw mut m, &1) = 1;
        *SmallMapUnorderedMapAddItemInitializer::index(&raw mut m, &2) = 2;
        *SmallMapUnorderedMapAddItemInitializer::index(&raw mut m, &3) = 3;
        *SmallMapUnorderedMapAddItemInitializer::index(&raw mut m, &4) = 4;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"m.size()".as_ptr(),
                &4,
                &SmallMapUnorderedMapAddItemInitializer::size_2(&raw const m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"m.count(-1)".as_ptr(),
                &0,
                &SmallMapUnorderedMapAddItemInitializer::count(&raw const m, &-1),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        493,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *SmallMapUnorderedMapAddItemInitializer::index(&raw mut m, &5) = 5;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"6u".as_ptr(),
                c"m.size()".as_ptr(),
                &6,
                &SmallMapUnorderedMapAddItemInitializer::size_2(&raw const m),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        496,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Our functor adds an extra item when we convert to a map.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"m.count(-1)".as_ptr(),
                &1,
                &SmallMapUnorderedMapAddItemInitializer::count(&raw const m, &-1),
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        498,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_small_map_test_subclass_initialization_with_function_object_test_test_info() {
    *SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_OBJECT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestSubclassInitializationWithFunctionObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SubclassInitializationWithFunctionObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    480,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                480,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                480,
            ),
            UniquePtrSmallMapTestSubclassInitializationWithFunctionObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestSubclassInitializationWithFunctionObjectTest>>(TestFactoryImplVtable::<SmallMapTestSubclassInitializationWithFunctionObjectTest>::new_small_map_test_subclass_initialization_with_function_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestSubclassInitializationWithFunctionObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_OBJECT_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestSubclassInitializationWithFunctionObjectTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub delete: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub set_up: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub tear_down: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub test_body: unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest),
    pub setup:
        unsafe fn(*mut SmallMapTestSubclassInitializationWithFunctionObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_SUBCLASS_INITIALIZATION_WITH_FUNCTION_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestSubclassInitializationWithFunctionObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTestSubclassInitializationWithFunctionObjectTestVtable {
        destroy: SmallMapTestSubclassInitializationWithFunctionObjectTest::destroy,
        delete: |p0| unsafe {
            SmallMapTestSubclassInitializationWithFunctionObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmallMapTestSubclassInitializationWithFunctionObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

/// This class acts as a basic implementation of a move-only type. The canonical
/// example of such a type is scoped_ptr/unique_ptr.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOnlyType<V> {
    pub value: V,
}

impl MoveOnlyType<i32> {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: 0 } }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).value = (*other).value;
        (*other).value = 0;
        this
    }
}

impl<V: Copy> MoveOnlyType<V> {
    #[inline]
    pub unsafe fn with_value(value: V) -> Self { Self { value } }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        Self: AssignMove,
    {
        <Self as AssignMove>::assign_move(this, other);
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> V { (*this).value }
}

impl MoveOnlyType<usize> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).value = (*other).value;
        (*other).value = 0;
        this
    }
}

impl New for MoveOnlyType<i32> {
    #[inline(always)]
    unsafe fn new() -> Self { MoveOnlyType::<i32>::new() }
}

impl<V: Copy> ConstructCopy<*mut MoveOnlyType<V>, 0, (), (), (), (), (), (), (), (), (), (), 0> for MoveOnlyType<V>
where
    Self: AssignMove,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) { MoveOnlyType::<V>::construct_move(this, other) }
}

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self;
}

impl AssignMove for MoveOnlyType<i32> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        MoveOnlyType::<i32>::assign_move(this, other)
    }
}

impl AssignMove for MoveOnlyType<usize> {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        MoveOnlyType::<usize>::assign_move(this, other)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestMoveOnlyValueTypeTest {
    pub base: Test,
}

impl SmallMapTestMoveOnlyValueTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(SmallMapI32MoveOnlyType, m = SmallMapI32MoveOnlyType::new());
        let mut t = MoveOnlyType::<i32>::with_value(1);
        MoveOnlyType::<i32>::assign_move(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &0), &raw mut t);
        let mut t_2 = MoveOnlyType::<i32>::with_value(2);
        MoveOnlyType::<i32>::assign_move(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &1), &raw mut t_2);
        SmallMapI32MoveOnlyType::erase(
            &raw mut m,
            &SmallMapI32MoveOnlyType::begin::<__map_iterator<TreeIteratorI32MoveOnlyType>>(&raw mut m),
        );
        // SmallMap will move m[1] to an earlier index in the internal array.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"1u".as_ptr(),
                &SmallMapI32MoveOnlyType::size(&raw const m),
                &1,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        538,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[1].value()".as_ptr(),
                c"2".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &1)),
                &2,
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
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        539,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_4.live(), a);
                }
            }
        }
        let mut t_3 = MoveOnlyType::<i32>::with_value(1);
        MoveOnlyType::<i32>::assign_move(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &0), &raw mut t_3);
        // SmallMap must move the values from the array into the internal std::map.
        let mut t_4 = MoveOnlyType::<i32>::with_value(3);
        MoveOnlyType::<i32>::assign_move(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &2), &raw mut t_4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"3u".as_ptr(),
                &SmallMapI32MoveOnlyType::size(&raw const m),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t_5.p());
                    let a = t_5.live() as *const Message;
                    AssertHelper::construct(
                        t_6.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        545,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_6.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[0].value()".as_ptr(),
                c"1".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &0)),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t_5.p());
                    let a = t_5.live() as *const Message;
                    AssertHelper::construct(
                        t_6.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        546,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_6.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[1].value()".as_ptr(),
                c"2".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &1)),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t_5.p());
                    let a = t_5.live() as *const Message;
                    AssertHelper::construct(
                        t_6.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        547,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_6.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[2].value()".as_ptr(),
                c"3".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &2)),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t_5.p());
                    let a = t_5.live() as *const Message;
                    AssertHelper::construct(
                        t_6.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        548,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_6.live(), a);
                }
            }
        }
        SmallMapI32MoveOnlyType::erase(
            &raw mut m,
            &SmallMapI32MoveOnlyType::begin::<__map_iterator<TreeIteratorI32MoveOnlyType>>(&raw mut m),
        );
        // SmallMap should also let internal std::map erase with a move-only type.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(
                &raw mut gtest_ar,
                c"m.size()".as_ptr(),
                c"2u".as_ptr(),
                &SmallMapI32MoveOnlyType::size(&raw const m),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t_5.p());
                    let a = t_5.live() as *const Message;
                    AssertHelper::construct(
                        t_6.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        553,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_6.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[1].value()".as_ptr(),
                c"2".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &1)),
                &2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t_5.p());
                    let a = t_5.live() as *const Message;
                    AssertHelper::construct(
                        t_6.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        554,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_6.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"m[2].value()".as_ptr(),
                c"3".as_ptr(),
                &MoveOnlyType::<i32>::value(SmallMapI32MoveOnlyType::index_i32_map(&raw mut m, &2)),
                &3,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::construct(t_5.p());
                    let a = t_5.live() as *const Message;
                    AssertHelper::construct(
                        t_6.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                        555,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_6.live(), a);
                }
            }
        }
    }
}

pub static SMALL_MAP_TEST_MOVE_ONLY_VALUE_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_move_only_value_type_test_test_info() {
    *SMALL_MAP_TEST_MOVE_ONLY_VALUE_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestMoveOnlyValueTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveOnlyValueType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    530,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                530,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                530,
            ),
            UniquePtrSmallMapTestMoveOnlyValueTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<SmallMapTestMoveOnlyValueTypeTest>>(TestFactoryImplVtable::<SmallMapTestMoveOnlyValueTypeTest>::new_small_map_test_move_only_value_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestMoveOnlyValueTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_MOVE_ONLY_VALUE_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestMoveOnlyValueTypeTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub delete: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub set_up: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub tear_down: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub test_body: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest),
    pub setup: unsafe fn(*mut SmallMapTestMoveOnlyValueTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_MOVE_ONLY_VALUE_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<SmallMapTestMoveOnlyValueTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmallMapTestMoveOnlyValueTypeTestVtable {
        destroy: SmallMapTestMoveOnlyValueTypeTest::destroy,
        delete: |p0| unsafe {
            SmallMapTestMoveOnlyValueTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SmallMapTestMoveOnlyValueTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestEmplaceTest {
    pub base: Test,
}

impl SmallMapTestEmplaceTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(SmallMapUsizeMoveOnlyType, sm = SmallMapUsizeMoveOnlyType::new());
        // loop through the transition from small map to map.
        let mut i: usize = 1;
        while i <= 10 {
            // insert an element
            let mut ret_ = SmallMapUsizeMoveOnlyType::emplace(
                &raw mut sm,
                &raw mut i,
                &mut MoveOnlyType::<usize>::with_value(100usize.wrapping_mul(i)),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ret_.second),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            565,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.second".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(SmallMapIteratorUsize::eq(
                            &raw const ret_.first,
                            SmallMapUsizeMoveOnlyType::find(&raw mut sm, &raw const i)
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            566,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.first == sm.find(i)".as_ptr(),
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
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"ret.first->first".as_ptr(),
                    c"i".as_ptr(),
                    &raw const (*SmallMapIteratorUsize::arrow(&raw const ret_.first)).first,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            567,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"ret.first->second.value()".as_ptr(),
                    c"100 * i".as_ptr(),
                    &MoveOnlyType::<usize>::value(
                        &raw const (*SmallMapIteratorUsize::arrow(&raw const ret_.first)).second,
                    ),
                    &100usize.wrapping_mul(i),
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            568,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // try to insert it again with different value, fails, but we still get an
            // iterator back with the original value.
            pair::<SmallMapIteratorUsize, bool>::assign_move(
                &raw mut ret_,
                &mut SmallMapUsizeMoveOnlyType::emplace(
                    &raw mut sm,
                    &raw mut i,
                    &mut MoveOnlyType::<usize>::with_value(i),
                ),
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ret_.second),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            573,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.second".as_ptr(),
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
                        assertion_result: AssertionResult::from_bool(SmallMapIteratorUsize::eq(
                            &raw const ret_.first,
                            SmallMapUsizeMoveOnlyType::find(&raw mut sm, &raw const i)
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            574,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"ret.first == sm.find(i)".as_ptr(),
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
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"ret.first->first".as_ptr(),
                    c"i".as_ptr(),
                    &raw const (*SmallMapIteratorUsize::arrow(&raw const ret_.first)).first,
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            575,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"ret.first->second.value()".as_ptr(),
                    c"100 * i".as_ptr(),
                    &MoveOnlyType::<usize>::value(
                        &raw const (*SmallMapIteratorUsize::arrow(&raw const ret_.first)).second,
                    ),
                    &100usize.wrapping_mul(i),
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            576,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // check the state of the map.
            let mut j: usize = 1;
            while j <= i {
                let it = SmallMapUsizeMoveOnlyType::find(&raw mut sm, &raw const j);
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(!SmallMapIteratorUsize::eq(
                                &raw const it,
                                SmallMapUsizeMoveOnlyType::end(&raw mut sm)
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
                                    __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                    __size: 46,
                                    _of: std::marker::PhantomData,
                                },
                                581,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"it != sm.end()".as_ptr(),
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
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"it->first".as_ptr(),
                        c"j".as_ptr(),
                        &raw const (*SmallMapIteratorUsize::arrow(&raw const it)).first,
                        &raw const j,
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
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                582,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"it->second.value()".as_ptr(),
                        c"j * 100".as_ptr(),
                        &MoveOnlyType::<usize>::value(&raw const (*SmallMapIteratorUsize::arrow(&raw const it)).second),
                        &j.wrapping_mul(100),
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
                                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                583,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"sm.size()".as_ptr(),
                    c"i".as_ptr(),
                    &SmallMapUsizeMoveOnlyType::size(&raw const sm),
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
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            585,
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
                        assertion_result: AssertionResult::from_bool(SmallMapUsizeMoveOnlyType::empty(&raw const sm)),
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
                                __data: c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                                __size: 46,
                                _of: std::marker::PhantomData,
                            },
                            586,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"sm.empty()".as_ptr(),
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
            i = i.wrapping_add(1);
        }
    }
}

pub static SMALL_MAP_TEST_EMPLACE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_small_map_test_emplace_test_test_info() {
    *SMALL_MAP_TEST_EMPLACE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrSmallMapTestEmplaceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"SmallMapTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Emplace".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    558,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                558,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/smallmap-unittest.cc".as_ptr(),
                558,
            ),
            UniquePtrSmallMapTestEmplaceTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<SmallMapTestEmplaceTest>>(TestFactoryImplVtable::<
                        SmallMapTestEmplaceTest,
                    >::new_small_map_test_emplace_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmallMapTestEmplaceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const SMALL_MAP_TEST_EMPLACE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapTestEmplaceTestVtable {
    pub destroy: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub delete: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub set_up: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub tear_down: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub test_body: unsafe fn(*mut SmallMapTestEmplaceTest),
    pub setup: unsafe fn(*mut SmallMapTestEmplaceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SMALL_MAP_TEST_EMPLACE_TEST_VTABLE: rt::Const<(rt::VTable<SmallMapTestEmplaceTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SmallMapTestEmplaceTestVtable {
            destroy: SmallMapTestEmplaceTest::destroy,
            delete: |p0| unsafe {
                SmallMapTestEmplaceTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SmallMapTestEmplaceTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
