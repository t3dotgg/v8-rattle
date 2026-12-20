// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/bit-vector-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrBitVectorTestBigBitVectorIteratorTest, UniquePtrBitVectorTestBoundedAddRemoveAndCopyFromTest,
    UniquePtrBitVectorTestCopyFromTest, UniquePtrBitVectorTestIntersectTest,
    UniquePtrBitVectorTestMoveAssignInlineTest, UniquePtrBitVectorTestMoveAssignLargeTest,
    UniquePtrBitVectorTestMoveConstructorInlineTest, UniquePtrBitVectorTestMoveConstructorLargeTest,
    UniquePtrBitVectorTestResizeTest, UniquePtrBitVectorTestSmallBitVectorIteratorTest,
    UniquePtrBitVectorTestSmallBitVectorTest, UniquePtrBitVectorTestUnion2Test, UniquePtrBitVectorTestUnionTest,
    allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::utils::bit_vector::{BitVector, BitVectorIterator, BitVectorReverseIterator, IteratorBase};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_zone;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_2,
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
pub struct BitVectorTestSmallBitVectorTest {
    pub base: TestWithZone,
}

impl BitVectorTestSmallBitVectorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(15, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 1)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        21,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(1)".as_ptr(),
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
        BitVector::remove(v, 0);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 0)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        23,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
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
        BitVector::add(v, 0);
        BitVector::add(v, 1);
        rt::local!(w = BitVector::construct_with_length(15, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(w, 1);
        BitVector::intersect(v, w);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 0)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        29,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 1)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        30,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(1)".as_ptr(),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SmallBitVector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                18,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrBitVectorTestSmallBitVectorTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BitVectorTestSmallBitVectorTest>,
                    UniquePtrBitVectorTestSmallBitVectorTest,
                >(
                    TestFactoryImpl::<BitVectorTestSmallBitVectorTest>::new_bit_vector_test_small_bit_vector_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestSmallBitVectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_SMALL_BIT_VECTOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestSmallBitVectorTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub delete: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub set_up: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub tear_down: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub test_body: unsafe fn(*mut BitVectorTestSmallBitVectorTest),
    pub setup: unsafe fn(*mut BitVectorTestSmallBitVectorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_SMALL_BIT_VECTOR_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestSmallBitVectorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTestSmallBitVectorTestVtable {
        destroy: BitVectorTestSmallBitVectorTest::destroy,
        delete: |p0| unsafe {
            BitVectorTestSmallBitVectorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BitVectorTestSmallBitVectorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestSmallBitVectorIteratorTest {
    pub base: TestWithZone,
}

impl BitVectorTestSmallBitVectorIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(64, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 27);
        BitVector::add(v, 30);
        BitVector::add(v, 31);
        BitVector::add(v, 33);
        let mut iter = BitVector::begin(v);
        let end = BitVector::end(v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        41,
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
                c"27".as_ptr(),
                c"*iter".as_ptr(),
                &27,
                &IteratorBase::deref(&raw const iter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorIterator::inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        44,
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
                c"30".as_ptr(),
                c"*iter".as_ptr(),
                &30,
                &IteratorBase::deref(&raw const iter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorIterator::inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        47,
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
                c"31".as_ptr(),
                c"*iter".as_ptr(),
                &31,
                &IteratorBase::deref(&raw const iter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorIterator::inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        50,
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
                c"33".as_ptr(),
                c"*iter".as_ptr(),
                &33,
                &IteratorBase::deref(&raw const iter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorIterator::inc(&raw mut iter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(IteratorBase::eq(
                        &raw const iter.base,
                        &raw const end.base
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        53,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter == end".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(!IteratorBase::eq(
                        &raw const iter.base,
                        &raw const end.base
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        54,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iter != end".as_ptr(),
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
        let mut riter = BitVector::rbegin(v);
        let rend = BitVector::rend(v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        58,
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
                c"33".as_ptr(),
                c"*riter".as_ptr(),
                &33,
                &IteratorBase::deref(&raw const riter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorReverseIterator::inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        61,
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
                c"31".as_ptr(),
                c"*riter".as_ptr(),
                &31,
                &IteratorBase::deref(&raw const riter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorReverseIterator::inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        64,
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
                c"30".as_ptr(),
                c"*riter".as_ptr(),
                &30,
                &IteratorBase::deref(&raw const riter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorReverseIterator::inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        67,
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
                c"27".as_ptr(),
                c"*riter".as_ptr(),
                &27,
                &IteratorBase::deref(&raw const riter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorReverseIterator::inc(&raw mut riter);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(IteratorBase::eq(
                        &raw const riter.base,
                        &raw const rend.base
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        70,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"riter == rend".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(!IteratorBase::eq(
                        &raw const riter.base,
                        &raw const rend.base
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        71,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"riter != rend".as_ptr(),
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

pub static BIT_VECTOR_TEST_SMALL_BIT_VECTOR_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_small_bit_vector_iterator_test_test_info() {
    *BIT_VECTOR_TEST_SMALL_BIT_VECTOR_ITERATOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SmallBitVectorIterator".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 33)).0, get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 33), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 33), UniquePtrBitVectorTestSmallBitVectorIteratorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BitVectorTestSmallBitVectorIteratorTest>, UniquePtrBitVectorTestSmallBitVectorIteratorTest>(TestFactoryImpl::<BitVectorTestSmallBitVectorIteratorTest>::new_bit_vector_test_small_bit_vector_iterator_test())).0) as *mut TestFactoryBase)
    };
}

impl BitVectorTestSmallBitVectorIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_SMALL_BIT_VECTOR_ITERATOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestSmallBitVectorIteratorTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub delete: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub set_up: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub tear_down: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub test_body: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest),
    pub setup: unsafe fn(*mut BitVectorTestSmallBitVectorIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_SMALL_BIT_VECTOR_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestSmallBitVectorIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTestSmallBitVectorIteratorTestVtable {
        destroy: BitVectorTestSmallBitVectorIteratorTest::destroy,
        delete: |p0| unsafe {
            BitVectorTestSmallBitVectorIteratorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BitVectorTestSmallBitVectorIteratorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestUnionTest {
    pub base: TestWithZone,
}

impl BitVectorTestUnionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(15, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 0);
        rt::local!(w = BitVector::construct_with_length(15, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(w, 1);
        BitVector::union_(v, w);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 0)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        80,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 1)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        81,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(1)".as_ptr(),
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

pub static BIT_VECTOR_TEST_UNION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_union_test_test_info() {
    *BIT_VECTOR_TEST_UNION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Union".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                74,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                74,
            ),
            UniquePtrBitVectorTestUnionTest::release(
                &mut rt::scoped(
                    make_unique::<TestFactoryImpl<BitVectorTestUnionTest>, UniquePtrBitVectorTestUnionTest>(
                        TestFactoryImpl::<BitVectorTestUnionTest>::new_bit_vector_test_union_test(),
                    ),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestUnionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_UNION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestUnionTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestUnionTest),
    pub delete: unsafe fn(*mut BitVectorTestUnionTest),
    pub set_up: unsafe fn(*mut BitVectorTestUnionTest),
    pub tear_down: unsafe fn(*mut BitVectorTestUnionTest),
    pub test_body: unsafe fn(*mut BitVectorTestUnionTest),
    pub setup: unsafe fn(*mut BitVectorTestUnionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_UNION_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestUnionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTestUnionTestVtable {
            destroy: BitVectorTestUnionTest::destroy,
            delete: |p0| unsafe {
                BitVectorTestUnionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitVectorTestUnionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestCopyFromTest {
    pub base: TestWithZone,
}

impl BitVectorTestCopyFromTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(15, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 0);
        rt::local!(w = BitVector::construct_with_length(15, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::copy_from(w, v);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(w, 0)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        89,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"w.Contains(0)".as_ptr(),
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
        BitVector::add(w, 1);
        rt::local!(u = BitVector::construct_with_other(w, TestWithZone::zone(this as *mut TestWithZone)));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(u, 0)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        92,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"u.Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(u, 1)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        93,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"u.Contains(1)".as_ptr(),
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
        BitVector::union_(v, w);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 0)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        95,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 1)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        96,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(1)".as_ptr(),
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

pub static BIT_VECTOR_TEST_COPY_FROM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_copy_from_test_test_info() {
    *BIT_VECTOR_TEST_COPY_FROM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CopyFrom".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                84,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                84,
            ),
            UniquePtrBitVectorTestCopyFromTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BitVectorTestCopyFromTest>,
                    UniquePtrBitVectorTestCopyFromTest,
                >(
                    TestFactoryImpl::<BitVectorTestCopyFromTest>::new_bit_vector_test_copy_from_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestCopyFromTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_COPY_FROM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestCopyFromTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub delete: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub set_up: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub tear_down: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub test_body: unsafe fn(*mut BitVectorTestCopyFromTest),
    pub setup: unsafe fn(*mut BitVectorTestCopyFromTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_COPY_FROM_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestCopyFromTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTestCopyFromTestVtable {
            destroy: BitVectorTestCopyFromTest::destroy,
            delete: |p0| unsafe {
                BitVectorTestCopyFromTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitVectorTestCopyFromTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestUnion2Test {
    pub base: TestWithZone,
}

impl BitVectorTestUnion2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(35, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 0);
        rt::local!(w = BitVector::construct_with_length(35, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(w, 33);
        BitVector::union_(v, w);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 0)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        105,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(0)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 33)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        106,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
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

pub static BIT_VECTOR_TEST_UNION2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_union2_test_test_info() {
    *BIT_VECTOR_TEST_UNION2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Union2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                99,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                99,
            ),
            UniquePtrBitVectorTestUnion2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BitVectorTestUnion2Test>,
                    UniquePtrBitVectorTestUnion2Test,
                >(
                    TestFactoryImpl::<BitVectorTestUnion2Test>::new_bit_vector_test_union2_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestUnion2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_UNION2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestUnion2TestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestUnion2Test),
    pub delete: unsafe fn(*mut BitVectorTestUnion2Test),
    pub set_up: unsafe fn(*mut BitVectorTestUnion2Test),
    pub tear_down: unsafe fn(*mut BitVectorTestUnion2Test),
    pub test_body: unsafe fn(*mut BitVectorTestUnion2Test),
    pub setup: unsafe fn(*mut BitVectorTestUnion2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_UNION2_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestUnion2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTestUnion2TestVtable {
            destroy: BitVectorTestUnion2Test::destroy,
            delete: |p0| unsafe {
                BitVectorTestUnion2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitVectorTestUnion2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestIntersectTest {
    pub base: TestWithZone,
}

impl BitVectorTestIntersectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(35, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 32);
        BitVector::add(v, 33);
        rt::local!(w = BitVector::construct_with_length(35, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(w, 33);
        BitVector::intersect(v, w);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 32)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        116,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(32)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 33)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        117,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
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
        rt::local!(r = BitVector::construct_with_length(35, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::copy_from(r, v);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(r, 32)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        120,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Contains(32)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(r, 33)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        121,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"r.Contains(33)".as_ptr(),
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

pub static BIT_VECTOR_TEST_INTERSECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_intersect_test_test_info() {
    *BIT_VECTOR_TEST_INTERSECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Intersect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                109,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrBitVectorTestIntersectTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BitVectorTestIntersectTest>,
                    UniquePtrBitVectorTestIntersectTest,
                >(
                    TestFactoryImpl::<BitVectorTestIntersectTest>::new_bit_vector_test_intersect_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestIntersectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_INTERSECT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestIntersectTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestIntersectTest),
    pub delete: unsafe fn(*mut BitVectorTestIntersectTest),
    pub set_up: unsafe fn(*mut BitVectorTestIntersectTest),
    pub tear_down: unsafe fn(*mut BitVectorTestIntersectTest),
    pub test_body: unsafe fn(*mut BitVectorTestIntersectTest),
    pub setup: unsafe fn(*mut BitVectorTestIntersectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_INTERSECT_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestIntersectTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTestIntersectTestVtable {
            destroy: BitVectorTestIntersectTest::destroy,
            delete: |p0| unsafe {
                BitVectorTestIntersectTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitVectorTestIntersectTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestResizeTest {
    pub base: TestWithZone,
}

impl BitVectorTestResizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(35, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 32);
        BitVector::add(v, 33);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 32)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        128,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(32)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 33)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        129,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 22)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        130,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 34)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        131,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(34)".as_ptr(),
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
        BitVector::resize(v, 50, TestWithZone::zone(this as *mut TestWithZone));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 32)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        133,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(32)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 33)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        134,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 22)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        135,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 34)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        136,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(34)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 43)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        137,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(43)".as_ptr(),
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
        BitVector::resize(v, 300, TestWithZone::zone(this as *mut TestWithZone));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 32)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        139,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(32)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 33)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        140,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(33)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 22)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        141,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 34)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        142,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(34)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 43)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        143,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(43)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 243)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        144,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(243)".as_ptr(),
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

pub static BIT_VECTOR_TEST_RESIZE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_resize_test_test_info() {
    *BIT_VECTOR_TEST_RESIZE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Resize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                124,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrBitVectorTestResizeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BitVectorTestResizeTest>,
                    UniquePtrBitVectorTestResizeTest,
                >(
                    TestFactoryImpl::<BitVectorTestResizeTest>::new_bit_vector_test_resize_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestResizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_RESIZE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestResizeTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestResizeTest),
    pub delete: unsafe fn(*mut BitVectorTestResizeTest),
    pub set_up: unsafe fn(*mut BitVectorTestResizeTest),
    pub tear_down: unsafe fn(*mut BitVectorTestResizeTest),
    pub test_body: unsafe fn(*mut BitVectorTestResizeTest),
    pub setup: unsafe fn(*mut BitVectorTestResizeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_RESIZE_TEST_VTABLE: rt::Const<(rt::VTable<BitVectorTestResizeTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BitVectorTestResizeTestVtable {
            destroy: BitVectorTestResizeTest::destroy,
            delete: |p0| unsafe {
                BitVectorTestResizeTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: BitVectorTestResizeTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestBigBitVectorIteratorTest {
    pub base: TestWithZone,
}

impl BitVectorTestBigBitVectorIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Big BitVector with big and small entries.
        rt::local!(v = BitVector::construct_with_length(500, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 27);
        BitVector::add(v, 300);
        BitVector::add(v, 499);
        let mut iter = BitVector::begin(v);
        let mut end = BitVector::end(v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        155,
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
                c"27".as_ptr(),
                c"*iter".as_ptr(),
                &27,
                &IteratorBase::deref(&raw const iter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorIterator::inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        158,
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
                c"300".as_ptr(),
                c"*iter".as_ptr(),
                &300,
                &IteratorBase::deref(&raw const iter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorIterator::inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        161,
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
                c"499".as_ptr(),
                c"*iter".as_ptr(),
                &499,
                &IteratorBase::deref(&raw const iter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorIterator::inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut riter = BitVector::rbegin(v);
        let mut rend = BitVector::rend(v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        168,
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
                c"499".as_ptr(),
                c"*riter".as_ptr(),
                &499,
                &IteratorBase::deref(&raw const riter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorReverseIterator::inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        171,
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
                c"300".as_ptr(),
                c"*riter".as_ptr(),
                &300,
                &IteratorBase::deref(&raw const riter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorReverseIterator::inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        174,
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
                c"27".as_ptr(),
                c"*riter".as_ptr(),
                &27,
                &IteratorBase::deref(&raw const riter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorReverseIterator::inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Remove small entries, add another big one.
        BitVector::resize(v, 1000, TestWithZone::zone(this as *mut TestWithZone));
        BitVector::remove(v, 27);
        BitVector::remove(v, 300);
        BitVector::add(v, 500);
        iter = BitVector::begin(v);
        end = BitVector::end(v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        186,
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
                c"499".as_ptr(),
                c"*iter".as_ptr(),
                &499,
                &IteratorBase::deref(&raw const iter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorIterator::inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        189,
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
                c"500".as_ptr(),
                c"*iter".as_ptr(),
                &500,
                &IteratorBase::deref(&raw const iter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorIterator::inc(&raw mut iter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5::<BitVectorIterator>(
                &raw mut gtest_ar,
                c"iter".as_ptr(),
                c"end".as_ptr(),
                &raw const iter,
                &raw const end,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        riter = BitVector::rbegin(v);
        rend = BitVector::rend(v);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        196,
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
                c"500".as_ptr(),
                c"*riter".as_ptr(),
                &500,
                &IteratorBase::deref(&raw const riter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorReverseIterator::inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_2::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        199,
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
                c"499".as_ptr(),
                c"*riter".as_ptr(),
                &499,
                &IteratorBase::deref(&raw const riter.base),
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        BitVectorReverseIterator::inc(&raw mut riter);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5::<BitVectorReverseIterator>(
                &raw mut gtest_ar,
                c"riter".as_ptr(),
                c"rend".as_ptr(),
                &raw const riter,
                &raw const rend,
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
                        c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                        202,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static BIT_VECTOR_TEST_BIG_BIT_VECTOR_ITERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_big_bit_vector_iterator_test_test_info() {
    *BIT_VECTOR_TEST_BIG_BIT_VECTOR_ITERATOR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BigBitVectorIterator".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 147)).0, get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 147), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 147), UniquePtrBitVectorTestBigBitVectorIteratorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BitVectorTestBigBitVectorIteratorTest>, UniquePtrBitVectorTestBigBitVectorIteratorTest>(TestFactoryImpl::<BitVectorTestBigBitVectorIteratorTest>::new_bit_vector_test_big_bit_vector_iterator_test())).0) as *mut TestFactoryBase)
    };
}

impl BitVectorTestBigBitVectorIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_BIG_BIT_VECTOR_ITERATOR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestBigBitVectorIteratorTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub delete: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub set_up: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub tear_down: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub test_body: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest),
    pub setup: unsafe fn(*mut BitVectorTestBigBitVectorIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_BIG_BIT_VECTOR_ITERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestBigBitVectorIteratorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTestBigBitVectorIteratorTestVtable {
        destroy: BitVectorTestBigBitVectorIteratorTest::destroy,
        delete: |p0| unsafe {
            BitVectorTestBigBitVectorIteratorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BitVectorTestBigBitVectorIteratorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveConstructorInlineTest {
    pub base: TestWithZone,
}

impl BitVectorTestMoveConstructorInlineTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(30, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 12);
        BitVector::add(v, 29);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 12)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        209,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(12)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 29)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        210,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(29)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 22)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        211,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 28)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        212,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(28)".as_ptr(),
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
        rt::local!(a = BitVector::construct_move(v));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 12)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        214,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 29)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        215,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 22)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        216,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 28)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        217,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            rt::local!(t = BitVector::construct_with_length(31, TestWithZone::zone(this as *mut TestWithZone)));
            BitVector::assign_move(v, t);
        }
        BitVector::add(v, 22);
        BitVector::add(v, 28);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 12)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        224,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 29)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        225,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 22)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        226,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 28)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        227,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_INLINE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_move_constructor_inline_test_test_info() {
    *BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_INLINE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MoveConstructorInline".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 205)).0, get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 205), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 205), UniquePtrBitVectorTestMoveConstructorInlineTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BitVectorTestMoveConstructorInlineTest>, UniquePtrBitVectorTestMoveConstructorInlineTest>(TestFactoryImpl::<BitVectorTestMoveConstructorInlineTest>::new_bit_vector_test_move_constructor_inline_test())).0) as *mut TestFactoryBase)
    };
}

impl BitVectorTestMoveConstructorInlineTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_INLINE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveConstructorInlineTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub delete: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub set_up: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub tear_down: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub test_body: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest),
    pub setup: unsafe fn(*mut BitVectorTestMoveConstructorInlineTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_INLINE_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestMoveConstructorInlineTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTestMoveConstructorInlineTestVtable {
        destroy: BitVectorTestMoveConstructorInlineTest::destroy,
        delete: |p0| unsafe {
            BitVectorTestMoveConstructorInlineTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BitVectorTestMoveConstructorInlineTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveAssignInlineTest {
    pub base: TestWithZone,
}

impl BitVectorTestMoveAssignInlineTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(30, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 12);
        BitVector::add(v, 29);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 12)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        234,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(12)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 29)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        235,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(29)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 22)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        236,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 28)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        237,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(28)".as_ptr(),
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
        rt::local!(a = BitVector::construct());
        BitVector::assign_move(a, v);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 12)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        240,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 29)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        241,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 22)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        242,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 28)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        243,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            rt::local!(t = BitVector::construct_with_length(31, TestWithZone::zone(this as *mut TestWithZone)));
            BitVector::assign_move(v, t);
        }
        BitVector::add(v, 22);
        BitVector::add(v, 28);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 12)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        250,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(12)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 29)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        251,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(29)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 22)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        252,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 28)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        253,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(28)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BIT_VECTOR_TEST_MOVE_ASSIGN_INLINE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_move_assign_inline_test_test_info() {
    *BIT_VECTOR_TEST_MOVE_ASSIGN_INLINE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MoveAssignInline".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                230,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                230,
            ),
            UniquePtrBitVectorTestMoveAssignInlineTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BitVectorTestMoveAssignInlineTest>,
                    UniquePtrBitVectorTestMoveAssignInlineTest,
                >(
                    TestFactoryImpl::<BitVectorTestMoveAssignInlineTest>::new_bit_vector_test_move_assign_inline_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestMoveAssignInlineTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_MOVE_ASSIGN_INLINE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveAssignInlineTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub delete: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub set_up: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub tear_down: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub test_body: unsafe fn(*mut BitVectorTestMoveAssignInlineTest),
    pub setup: unsafe fn(*mut BitVectorTestMoveAssignInlineTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_MOVE_ASSIGN_INLINE_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestMoveAssignInlineTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTestMoveAssignInlineTestVtable {
        destroy: BitVectorTestMoveAssignInlineTest::destroy,
        delete: |p0| unsafe {
            BitVectorTestMoveAssignInlineTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BitVectorTestMoveAssignInlineTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveConstructorLargeTest {
    pub base: TestWithZone,
}

impl BitVectorTestMoveConstructorLargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(200, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 31);
        BitVector::add(v, 133);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 31)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        260,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(31)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 133)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        261,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(133)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 22)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        262,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 134)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        263,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(134)".as_ptr(),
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
        rt::local!(a = BitVector::construct_move(v));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 31)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        265,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 133)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        266,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 22)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        267,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 134)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        268,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            rt::local!(t = BitVector::construct_with_length(205, TestWithZone::zone(this as *mut TestWithZone)));
            BitVector::assign_move(v, t);
        }
        BitVector::add(v, 22);
        BitVector::add(v, 134);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 31)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        275,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 133)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        276,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 22)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        277,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 134)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        278,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_LARGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_move_constructor_large_test_test_info() {
    *BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_LARGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MoveConstructorLarge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 256)).0, get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 256), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 256), UniquePtrBitVectorTestMoveConstructorLargeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BitVectorTestMoveConstructorLargeTest>, UniquePtrBitVectorTestMoveConstructorLargeTest>(TestFactoryImpl::<BitVectorTestMoveConstructorLargeTest>::new_bit_vector_test_move_constructor_large_test())).0) as *mut TestFactoryBase)
    };
}

impl BitVectorTestMoveConstructorLargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_LARGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveConstructorLargeTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub delete: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub set_up: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub tear_down: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub test_body: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest),
    pub setup: unsafe fn(*mut BitVectorTestMoveConstructorLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestMoveConstructorLargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTestMoveConstructorLargeTestVtable {
        destroy: BitVectorTestMoveConstructorLargeTest::destroy,
        delete: |p0| unsafe {
            BitVectorTestMoveConstructorLargeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BitVectorTestMoveConstructorLargeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveAssignLargeTest {
    pub base: TestWithZone,
}

impl BitVectorTestMoveAssignLargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(v = BitVector::construct_with_length(200, TestWithZone::zone(this as *mut TestWithZone)));
        BitVector::add(v, 31);
        BitVector::add(v, 133);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 31)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        285,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(31)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 133)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        286,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(133)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 22)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        287,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(22)".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(BitVector::contains(v, 134)),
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
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        288,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"v.Contains(134)".as_ptr(),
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
        rt::local!(a = BitVector::construct());
        BitVector::assign_move(a, v);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 31)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        291,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 133)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        292,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 22)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        293,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 134)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        294,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        // Check the data from `v` was properly moved out and doesn't affect `a`.
        // As moving out doesn't provide a clear state of the moved out object,
        // explicitly set it to a well-known state.
        {
            rt::local!(t = BitVector::construct_with_length(205, TestWithZone::zone(this as *mut TestWithZone)));
            BitVector::assign_move(v, t);
        }
        BitVector::add(v, 22);
        BitVector::add(v, 134);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 31)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        301,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(31)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 133)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        302,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(133)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 22)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        303,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(22)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(a, 134)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                        304,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"a.Contains(134)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BIT_VECTOR_TEST_MOVE_ASSIGN_LARGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_move_assign_large_test_test_info() {
    *BIT_VECTOR_TEST_MOVE_ASSIGN_LARGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MoveAssignLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                281,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                281,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                281,
            ),
            UniquePtrBitVectorTestMoveAssignLargeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<BitVectorTestMoveAssignLargeTest>,
                    UniquePtrBitVectorTestMoveAssignLargeTest,
                >(
                    TestFactoryImpl::<BitVectorTestMoveAssignLargeTest>::new_bit_vector_test_move_assign_large_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestMoveAssignLargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_MOVE_ASSIGN_LARGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestMoveAssignLargeTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub delete: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub set_up: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub tear_down: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub test_body: unsafe fn(*mut BitVectorTestMoveAssignLargeTest),
    pub setup: unsafe fn(*mut BitVectorTestMoveAssignLargeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_MOVE_ASSIGN_LARGE_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestMoveAssignLargeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTestMoveAssignLargeTestVtable {
        destroy: BitVectorTestMoveAssignLargeTest::destroy,
        delete: |p0| unsafe {
            BitVectorTestMoveAssignLargeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BitVectorTestMoveAssignLargeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestBoundedAddRemoveAndCopyFromTest {
    pub base: TestWithZone,
}

impl BitVectorTestBoundedAddRemoveAndCopyFromTest {
    pub unsafe fn test_body(this: *mut Self) {
        let length: i32 = 250;
        {
            rt::local!(t, [i32; 11]);
            *(t as *mut i32) = 0;
            *(t as *mut i32).add(1) = 1;
            *(t as *mut i32).add(2) = 7;
            *(t as *mut i32).add(3) = 31;
            *(t as *mut i32).add(4) = 32;
            *(t as *mut i32).add(5) = 63;
            *(t as *mut i32).add(6) = 64;
            *(t as *mut i32).add(7) = 65;
            *(t as *mut i32).add(8) = 127;
            *(t as *mut i32).add(9) = 128;
            *(t as *mut i32).add(10) = 190;
            let range = initializer_list::<i32>::of(t);
            for start in rt::values(range.begin(), range.end()) {
                {
                    rt::local!(t_2, [i32; 12]);
                    *(t_2 as *mut i32) = 0;
                    *(t_2 as *mut i32).add(1) = 1;
                    *(t_2 as *mut i32).add(2) = 2;
                    *(t_2 as *mut i32).add(3) = 5;
                    *(t_2 as *mut i32).add(4) = 31;
                    *(t_2 as *mut i32).add(5) = 32;
                    *(t_2 as *mut i32).add(6) = 33;
                    *(t_2 as *mut i32).add(7) = 63;
                    *(t_2 as *mut i32).add(8) = 64;
                    *(t_2 as *mut i32).add(9) = 65;
                    *(t_2 as *mut i32).add(10) = 128;
                    *(t_2 as *mut i32).add(11) = 135;
                    let range_2 = initializer_list::<i32>::of(t_2);
                    for count in rt::values(range_2.begin(), range_2.end()) {
                        if start.wrapping_add(count) > length {
                            continue;
                        }
                        rt::local!(
                            added =
                                BitVector::construct_with_length(length, TestWithZone::zone(this as *mut TestWithZone))
                        );
                        BitVector::add_with_count(added, start, count);
                        for i in 0..length {
                            let expected = i >= start && i < start.wrapping_add(count);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<bool, bool>(
                                    &raw mut gtest_ar,
                                    c"expected".as_ptr(),
                                    c"added.Contains(i)".as_ptr(),
                                    &raw const expected,
                                    &BitVector::contains(added, i),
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
                                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                                            317,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_4.live(), a);
                                    }
                                }
                            }
                        }
                        rt::local!(
                            removed =
                                BitVector::construct_with_length(length, TestWithZone::zone(this as *mut TestWithZone))
                        );
                        BitVector::add_all(removed);
                        BitVector::remove_with_count(removed, start, count);
                        for i in 0..length {
                            let expected = i < start || i >= start.wrapping_add(count);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::compare::<bool, bool>(
                                    &raw mut gtest_ar,
                                    c"expected".as_ptr(),
                                    c"removed.Contains(i)".as_ptr(),
                                    &raw const expected,
                                    &BitVector::contains(removed, i),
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
                                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                                            325,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_4.live(), a);
                                    }
                                }
                            }
                        }
                        rt::local!(
                            src =
                                BitVector::construct_with_length(length, TestWithZone::zone(this as *mut TestWithZone))
                        );
                        for i in 0..length {
                            if (i * 7 + 3) % 5 < 2 {
                                BitVector::add(src, i);
                            }
                        }
                        rt::local!(
                            dst_ones =
                                BitVector::construct_with_length(length, TestWithZone::zone(this as *mut TestWithZone))
                        );
                        BitVector::add_all(dst_ones);
                        BitVector::copy_from_with_index(dst_ones, src, start, count);
                        rt::local!(
                            dst_zeros =
                                BitVector::construct_with_length(length, TestWithZone::zone(this as *mut TestWithZone))
                        );
                        BitVector::copy_from_with_index(dst_zeros, src, start, count);
                        for i in 0..length {
                            if i >= start && i < start.wrapping_add(count) {
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::compare::<bool, bool>(
                                        &raw mut gtest_ar,
                                        c"src.Contains(i)".as_ptr(),
                                        c"dst_ones.Contains(i)".as_ptr(),
                                        &BitVector::contains(src, i),
                                        &BitVector::contains(dst_ones, i),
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
                                                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                                                342,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::assign(t_4.live(), a);
                                        }
                                    }
                                }
                                {
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    EqHelper::compare::<bool, bool>(
                                        &raw mut gtest_ar,
                                        c"src.Contains(i)".as_ptr(),
                                        c"dst_zeros.Contains(i)".as_ptr(),
                                        &BitVector::contains(src, i),
                                        &BitVector::contains(dst_zeros, i),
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
                                                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                                                343,
                                                AssertionResult::failure_message(&raw const gtest_ar),
                                            );
                                            AssertHelper::assign(t_4.live(), a);
                                        }
                                    }
                                }
                            } else {
                                {
                                    rt::scoped!(
                                        AssertionResultExpectation,
                                        gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::from_bool(BitVector::contains(
                                                dst_ones, i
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
                                                string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                                                345,
                                                string::to_string_view({
                                                    get_bool_assertion_failure_message(
                                                        t_4.p(),
                                                        &raw const gtest_are_.assertion_result,
                                                        c"dst_ones.Contains(i)".as_ptr(),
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
                                            assertion_result: AssertionResult::from_bool(BitVector::contains(
                                                dst_zeros, i
                                            )),
                                            expected_result: false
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
                                                string_view::of(c"../../test/unittests/utils/bit-vector-unittest.cc"),
                                                346,
                                                string::to_string_view({
                                                    get_bool_assertion_failure_message(
                                                        t_4.p(),
                                                        &raw const gtest_are_.assertion_result,
                                                        c"dst_zeros.Contains(i)".as_ptr(),
                                                        c"true".as_ptr(),
                                                        c"false".as_ptr(),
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
                    }
                }
            }
        }
    }
}

pub static BIT_VECTOR_TEST_BOUNDED_ADD_REMOVE_AND_COPY_FROM_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bit_vector_test_bounded_add_remove_and_copy_from_test_test_info() {
    *BIT_VECTOR_TEST_BOUNDED_ADD_REMOVE_AND_COPY_FROM_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BoundedAddRemoveAndCopyFrom".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 307)).0, get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 307), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(), 307), UniquePtrBitVectorTestBoundedAddRemoveAndCopyFromTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<BitVectorTestBoundedAddRemoveAndCopyFromTest>, UniquePtrBitVectorTestBoundedAddRemoveAndCopyFromTest>(TestFactoryImpl::<BitVectorTestBoundedAddRemoveAndCopyFromTest>::new_bit_vector_test_bounded_add_remove_and_copy_from_test())).0) as *mut TestFactoryBase)
    };
}

impl BitVectorTestBoundedAddRemoveAndCopyFromTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(BIT_VECTOR_TEST_BOUNDED_ADD_REMOVE_AND_COPY_FROM_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestBoundedAddRemoveAndCopyFromTestVtable {
    pub destroy: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub delete: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub set_up: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub tear_down: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub test_body: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest),
    pub setup: unsafe fn(*mut BitVectorTestBoundedAddRemoveAndCopyFromTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BIT_VECTOR_TEST_BOUNDED_ADD_REMOVE_AND_COPY_FROM_TEST_VTABLE: rt::Const<(
    rt::VTable<BitVectorTestBoundedAddRemoveAndCopyFromTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BitVectorTestBoundedAddRemoveAndCopyFromTestVtable {
        destroy: BitVectorTestBoundedAddRemoveAndCopyFromTest::destroy,
        delete: |p0| unsafe {
            BitVectorTestBoundedAddRemoveAndCopyFromTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BitVectorTestBoundedAddRemoveAndCopyFromTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
