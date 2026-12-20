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
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::utils::bit_vector::{BitVector, BitVectorIterator, BitVectorReverseIterator, IteratorBase};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_zone;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolverTestWithZone, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitVectorTestSmallBitVectorTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestSmallBitVectorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                15,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        21,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        23,
                        <basic_string<i8>>::to_string_view({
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
        rt::local!(
            w = BitVector::construct_with_length(
                15,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        29,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestSmallBitVectorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallBitVector".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                18,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                18,
            ),
            UniquePtrBitVectorTestSmallBitVectorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestSmallBitVectorTest>>(
                    TestFactoryImplVtable::<BitVectorTestSmallBitVectorTest>::new_bit_vector_test_small_bit_vector_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestSmallBitVectorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_SMALL_BIT_VECTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestSmallBitVectorIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                64,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        53,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestSmallBitVectorIteratorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmallBitVectorIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrBitVectorTestSmallBitVectorIteratorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestSmallBitVectorIteratorTest>>(TestFactoryImplVtable::<BitVectorTestSmallBitVectorIteratorTest>::new_bit_vector_test_small_bit_vector_iterator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestSmallBitVectorIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_SMALL_BIT_VECTOR_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestUnionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                15,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
        BitVector::add(v, 0);
        rt::local!(
            w = BitVector::construct_with_length(
                15,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        80,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestUnionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Union".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    74,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                74,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                74,
            ),
            UniquePtrBitVectorTestUnionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestUnionTest>>(TestFactoryImplVtable::<
                    BitVectorTestUnionTest,
                >::new_bit_vector_test_union_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestUnionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const BIT_VECTOR_TEST_UNION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestCopyFromTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                15,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
        BitVector::add(v, 0);
        rt::local!(
            w = BitVector::construct_with_length(
                15,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        89,
                        <basic_string<i8>>::to_string_view({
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
        rt::local!(
            u = BitVector::construct_with_other(
                w,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        95,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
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
    *BIT_VECTOR_TEST_COPY_FROM_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrBitVectorTestCopyFromTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"CopyFrom".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        84,
                    );
                    t_2.live()
                },
                get_type_id_test_with_zone(),
                SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    84,
                ),
                SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                    c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                    84,
                ),
                UniquePtrBitVectorTestCopyFromTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestCopyFromTest>>(
                        TestFactoryImplVtable::<BitVectorTestCopyFromTest>::new_bit_vector_test_copy_from_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BitVectorTestCopyFromTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_COPY_FROM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestUnion2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                35,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
        BitVector::add(v, 0);
        rt::local!(
            w = BitVector::construct_with_length(
                35,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestUnion2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Union2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    99,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                99,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                99,
            ),
            UniquePtrBitVectorTestUnion2Test::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<BitVectorTestUnion2Test>>(TestFactoryImplVtable::<
                        BitVectorTestUnion2Test,
                    >::new_bit_vector_test_union2_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestUnion2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const BIT_VECTOR_TEST_UNION2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestIntersectTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                35,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
        BitVector::add(v, 32);
        BitVector::add(v, 33);
        rt::local!(
            w = BitVector::construct_with_length(
                35,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        116,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        117,
                        <basic_string<i8>>::to_string_view({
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
        rt::local!(
            r = BitVector::construct_with_length(
                35,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        121,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestIntersectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Intersect".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                109,
            ),
            UniquePtrBitVectorTestIntersectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestIntersectTest>>(
                    TestFactoryImplVtable::<BitVectorTestIntersectTest>::new_bit_vector_test_intersect_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestIntersectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_INTERSECT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestResizeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                35,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        128,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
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
        BitVector::resize(
            v,
            50,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        133,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        134,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        137,
                        <basic_string<i8>>::to_string_view({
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
        BitVector::resize(
            v,
            300,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        144,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestResizeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Resize".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    124,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                124,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                124,
            ),
            UniquePtrBitVectorTestResizeTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<BitVectorTestResizeTest>>(TestFactoryImplVtable::<
                        BitVectorTestResizeTest,
                    >::new_bit_vector_test_resize_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestResizeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const BIT_VECTOR_TEST_RESIZE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestBigBitVectorIteratorTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Big BitVector with big and small entries.
        rt::local!(
            v = BitVector::construct_with_length(
                500,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
            EqHelper::compare_4::<BitVectorIterator>(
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
            EqHelper::compare_4::<BitVectorReverseIterator>(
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
        BitVector::resize(
            v,
            1000,
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
        );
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
            EqHelper::compare_4::<BitVectorIterator>(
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
            EqHelper::compare_4::<BitVectorReverseIterator>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestBigBitVectorIteratorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BigBitVectorIterator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                147,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                147,
            ),
            UniquePtrBitVectorTestBigBitVectorIteratorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestBigBitVectorIteratorTest>>(TestFactoryImplVtable::<BitVectorTestBigBitVectorIteratorTest>::new_bit_vector_test_big_bit_vector_iterator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestBigBitVectorIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_BIG_BIT_VECTOR_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestMoveConstructorInlineTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                30,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        209,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        210,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        211,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        212,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        214,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        215,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        217,
                        <basic_string<i8>>::to_string_view({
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
            rt::local!(
                t = BitVector::construct_with_length(
                    31,
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                    )
                )
            );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        225,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        226,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        227,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestMoveConstructorInlineTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveConstructorInline".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrBitVectorTestMoveConstructorInlineTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestMoveConstructorInlineTest>>(TestFactoryImplVtable::<BitVectorTestMoveConstructorInlineTest>::new_bit_vector_test_move_constructor_inline_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestMoveConstructorInlineTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_INLINE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestMoveAssignInlineTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                30,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        234,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        235,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        236,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        237,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        241,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        242,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        <basic_string<i8>>::to_string_view({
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
            rt::local!(
                t = BitVector::construct_with_length(
                    31,
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                    )
                )
            );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        250,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        251,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        252,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        253,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestMoveAssignInlineTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveAssignInline".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    230,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                230,
            ),
            UniquePtrBitVectorTestMoveAssignInlineTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestMoveAssignInlineTest>>(TestFactoryImplVtable::<BitVectorTestMoveAssignInlineTest>::new_bit_vector_test_move_assign_inline_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestMoveAssignInlineTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_MOVE_ASSIGN_INLINE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestMoveConstructorLargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                200,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        260,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        261,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        262,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        263,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        265,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        266,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        267,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        268,
                        <basic_string<i8>>::to_string_view({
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
            rt::local!(
                t = BitVector::construct_with_length(
                    205,
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                    )
                )
            );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        275,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        276,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        277,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        278,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestMoveConstructorLargeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveConstructorLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrBitVectorTestMoveConstructorLargeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestMoveConstructorLargeTest>>(TestFactoryImplVtable::<BitVectorTestMoveConstructorLargeTest>::new_bit_vector_test_move_constructor_large_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestMoveConstructorLargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_MOVE_CONSTRUCTOR_LARGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl BitVectorTestMoveAssignLargeTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            v = BitVector::construct_with_length(
                200,
                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                )
            )
        );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        285,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        286,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        287,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        291,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        292,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        293,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        294,
                        <basic_string<i8>>::to_string_view({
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
            rt::local!(
                t = BitVector::construct_with_length(
                    205,
                    WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                    )
                )
            );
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        301,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        302,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        303,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            __size: 49,
                            _of: std::marker::PhantomData,
                        },
                        304,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestMoveAssignLargeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveAssignLarge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    281,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                281,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                281,
            ),
            UniquePtrBitVectorTestMoveAssignLargeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestMoveAssignLargeTest>>(TestFactoryImplVtable::<BitVectorTestMoveAssignLargeTest>::new_bit_vector_test_move_assign_large_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestMoveAssignLargeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_MOVE_ASSIGN_LARGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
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
            let range = initializer_list::<i32> { __begin: t as *const i32, __size: 11 };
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
                    let range_2 = initializer_list::<i32> { __begin: t_2 as *const i32, __size: 12 };
                    for count in rt::values(range_2.begin(), range_2.end()) {
                        if start.wrapping_add(count) > length {
                            continue;
                        }
                        rt::local!(
                            added = BitVector::construct_with_length(
                                length,
                                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                                )
                            )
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
                            removed = BitVector::construct_with_length(
                                length,
                                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                                )
                            )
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
                            src = BitVector::construct_with_length(
                                length,
                                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                                )
                            )
                        );
                        for i in 0..length {
                            if (i * 7 + 3) % 5 < 2 {
                                BitVector::add(src, i);
                            }
                        }
                        rt::local!(
                            dst_ones = BitVector::construct_with_length(
                                length,
                                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                                )
                            )
                        );
                        BitVector::add_all(dst_ones);
                        BitVector::copy_from_with_index(dst_ones, src, start, count);
                        rt::local!(
                            dst_zeros = BitVector::construct_with_length(
                                length,
                                WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
                                )
                            )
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
                                            rt::temp!(t_4, basic_string<i8>);
                                            rt::temp!(t_5, AssertHelper);
                                            Message::construct(t_3.p());
                                            let a = t_3.live() as *const Message;
                                            AssertHelper::construct_string_view(
                                                t_5.p(),
                                                TestPartResultType::NonFatalFailure,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"../../test/unittests/utils/bit-vector-unittest.cc"
                                                        .as_ptr(),
                                                    __size: 49,
                                                    _of: std::marker::PhantomData,
                                                },
                                                345,
                                                <basic_string<i8>>::to_string_view({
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
                                            rt::temp!(t_4, basic_string<i8>);
                                            rt::temp!(t_5, AssertHelper);
                                            Message::construct(t_3.p());
                                            let a = t_3.live() as *const Message;
                                            AssertHelper::construct_string_view(
                                                t_5.p(),
                                                TestPartResultType::NonFatalFailure,
                                                basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"../../test/unittests/utils/bit-vector-unittest.cc"
                                                        .as_ptr(),
                                                    __size: 49,
                                                    _of: std::marker::PhantomData,
                                                },
                                                346,
                                                <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBitVectorTestBoundedAddRemoveAndCopyFromTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BitVectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BoundedAddRemoveAndCopyFrom".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    307,
                );
                t_2.live()
            },
            get_type_id_test_with_zone(),
            SuiteApiResolverTestWithZone::get_set_up_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolverTestWithZone::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/bit-vector-unittest.cc".as_ptr(),
                307,
            ),
            UniquePtrBitVectorTestBoundedAddRemoveAndCopyFromTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BitVectorTestBoundedAddRemoveAndCopyFromTest>>(TestFactoryImplVtable::<BitVectorTestBoundedAddRemoveAndCopyFromTest>::new_bit_vector_test_bounded_add_remove_and_copy_from_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BitVectorTestBoundedAddRemoveAndCopyFromTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BIT_VECTOR_TEST_BOUNDED_ADD_REMOVE_AND_COPY_FROM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }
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
