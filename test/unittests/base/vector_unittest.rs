// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/vector-unittest.cc

use crate::lib::array::array;
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::memory::{
    UniquePtrVectorTestArrayConversionTest, UniquePtrVectorTestConstexprFactoriesTest, UniquePtrVectorTestEqualsTest,
    UniquePtrVectorTestFactoriesTest, UniquePtrVectorTestSpanCompatibleMethodsTest,
    UniquePtrVectorTestSpanConversionTest, allocator, make_unique,
};
use crate::lib::span::{span, span_2};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::TupleI32I32I32_5;
use crate::src::base::vector::{
    ConstVector, Vector, array_vector, array_vector_const, one_byte_vector, static_one_byte_vector, vector_of_with_size,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    elements_are_array, elements_are_i32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ne_i8_ptr_i8, cmp_helper_ne_str,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreArrayMatcher, ElementsAreMatcher, ElementsAreMatcherI32, PredicateFormatterFromMatcher, elements_are,
    make_predicate_formatter_from_matcher_2, make_predicate_formatter_from_matcher_3,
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
pub struct VectorTestFactoriesTest {
    pub base: Test,
}

impl VectorTestFactoriesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut vec = one_byte_vector(c"foo".as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"3u".as_ptr(), c"vec.size()".as_ptr(), &3, &vec.size());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        16,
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
                c"0".as_ptr(),
                c"memcmp(vec.begin(), \"foo\", 3)".as_ptr(),
                &0,
                &rt::memcmp(vec.begin() as *const rt::c_void, c"foo".as_ptr() as *const rt::c_void, 3usize),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let char_vec = array_vector_const::<i8, 4>(rt::literal(b"foo\0"));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"char_vec.size()".as_ptr(),
                &4,
                &char_vec.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        20,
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
                c"0".as_ptr(),
                c"memcmp(char_vec.begin(), \"foo\\0\", 4)".as_ptr(),
                &0,
                &rt::memcmp(char_vec.begin() as *const rt::c_void, b"foo\0\0".as_ptr() as *const rt::c_void, 4usize),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        vec = one_byte_vector(b"foo\0\0\0".as_ptr() as *const i8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"3u".as_ptr(), c"vec.size()".as_ptr(), &3, &vec.size());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        24,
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
                c"0".as_ptr(),
                c"memcmp(vec.begin(), \"foo\", 3)".as_ptr(),
                &0,
                &rt::memcmp(vec.begin() as *const rt::c_void, c"foo".as_ptr() as *const rt::c_void, 3usize),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        vec = one_byte_vector(rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"0u".as_ptr(), c"vec.size()".as_ptr(), &0, &vec.size());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        vec = one_byte_vector(b"\0\0".as_ptr() as *const i8);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"0u".as_ptr(), c"vec.size()".as_ptr(), &0, &vec.size());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        vec = static_one_byte_vector::<6>(rt::literal(b"foo\0\0\0"));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(&raw mut gtest_ar, c"5u".as_ptr(), c"vec.size()".as_ptr(), &5, &vec.size());
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        34,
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
                c"0".as_ptr(),
                c"memcmp(vec.begin(), \"foo\\0\\0\", 5)".as_ptr(),
                &0,
                &rt::memcmp(vec.begin() as *const rt::c_void, b"foo\0\0\0".as_ptr() as *const rt::c_void, 5usize),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        35,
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
        rt::temp!(t_4, UniquePtrVectorTestFactoriesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Factories".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                14,
            ),
            UniquePtrVectorTestFactoriesTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<VectorTestFactoriesTest>>(TestFactoryImplVtable::<
                        VectorTestFactoriesTest,
                    >::new_vector_test_factories_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VectorTestFactoriesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VECTOR_TEST_FACTORIES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestFactoriesTestVtable {
    pub destroy: unsafe fn(*mut VectorTestFactoriesTest),
    pub delete: unsafe fn(*mut VectorTestFactoriesTest),
    pub set_up: unsafe fn(*mut VectorTestFactoriesTest),
    pub tear_down: unsafe fn(*mut VectorTestFactoriesTest),
    pub test_body: unsafe fn(*mut VectorTestFactoriesTest),
    pub setup: unsafe fn(*mut VectorTestFactoriesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_FACTORIES_TEST_VTABLE: rt::Const<(rt::VTable<VectorTestFactoriesTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorTestFactoriesTestVtable {
            destroy: VectorTestFactoriesTest::destroy,
            delete: |p0| unsafe {
                VectorTestFactoriesTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VectorTestFactoriesTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Test operator== and operator!= on different Vector types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestEqualsTest {
    pub base: Test,
}

impl VectorTestEqualsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let foo1 = vector_of_with_size::<*const i8, ConstVector<i8>>(c"foo".as_ptr(), 3);
        let mut foo2 = array_vector_const::<i8, 5>(rt::literal(b"ffoo\0")).add(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"foo2.size()".as_ptr(),
                &4,
                &foo2.size(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        ConstVector::<i8>::truncate(&raw mut foo2, foo2.size().wrapping_sub(1));
        // This is a requirement for the test.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_str(
                &raw mut gtest_ar,
                c"foo1.begin()".as_ptr(),
                c"foo2.begin()".as_ptr(),
                &foo1.begin(),
                &foo2.begin(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ConstVector<i8>, ConstVector<i8>>(
                &raw mut gtest_ar,
                c"foo1".as_ptr(),
                c"foo2".as_ptr(),
                &raw const foo1,
                &raw const foo2,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        // Compare base::Vector<char> against base::Vector<const char>.
        let mut arr1: [i8; 3] = [b'a' as i8, b'b' as i8, b'c' as i8];
        let mut arr2: [i8; 3] = [b'a' as i8, b'b' as i8, b'c' as i8];
        let mut arr3: [i8; 3] = [b'a' as i8, b'b' as i8, b'd' as i8];
        let vec1_char = array_vector::<i8, 3>(&raw mut arr1);
        let vec1_const_char = vec1_char.to_i8_vector();
        let vec2_char = array_vector::<i8, 3>(&raw mut arr2);
        let vec3_char = array_vector::<i8, 3>(&raw mut arr3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_i8_ptr_i8(
                &raw mut gtest_ar,
                c"vec1_char.begin()".as_ptr(),
                c"vec2_char.begin()".as_ptr(),
                &vec1_char.begin(),
                &vec2_char.begin(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
        // Note: We directly call operator== and operator!= here (without EXPECT_EQ or
        // EXPECT_NE) to have full control over the arguments.
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(vec1_char.eq_2(vec1_const_char)),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        59,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec1_char == vec1_const_char".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(vec1_char.eq(vec2_char)),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        60,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec1_char == vec2_char".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(vec2_char.eq_2(vec1_const_char)),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        61,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec1_const_char == vec2_char".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(!vec3_char.eq_2(vec1_const_char)),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec1_const_char != vec3_char".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(!vec3_char.eq(vec2_char)),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        63,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec3_char != vec2_char".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(!vec3_char.eq_2(vec1_const_char)),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        64,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"vec3_char != vec1_const_char".as_ptr(),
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
    }
}

pub static VECTOR_TEST_EQUALS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vector_test_equals_test_test_info() {
    *VECTOR_TEST_EQUALS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVectorTestEqualsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrVectorTestEqualsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VectorTestEqualsTest>>(TestFactoryImplVtable::<
                    VectorTestEqualsTest,
                >::new_vector_test_equals_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VectorTestEqualsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VECTOR_TEST_EQUALS_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test operator== and operator!= on different Vector types.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestEqualsTestVtable {
    pub destroy: unsafe fn(*mut VectorTestEqualsTest),
    pub delete: unsafe fn(*mut VectorTestEqualsTest),
    pub set_up: unsafe fn(*mut VectorTestEqualsTest),
    pub tear_down: unsafe fn(*mut VectorTestEqualsTest),
    pub test_body: unsafe fn(*mut VectorTestEqualsTest),
    pub setup: unsafe fn(*mut VectorTestEqualsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_EQUALS_TEST_VTABLE: rt::Const<(rt::VTable<VectorTestEqualsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorTestEqualsTestVtable {
            destroy: VectorTestEqualsTest::destroy,
            delete: |p0| unsafe {
                VectorTestEqualsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VectorTestEqualsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

/// Test that the constexpr factory methods work.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestConstexprFactoriesTest {
    pub base: Test,
}

impl VectorTestConstexprFactoriesTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, ElementsAreArrayMatcher<i32>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>);
                make_predicate_formatter_from_matcher_3::<ElementsAreArrayMatcher<i32>>(t_2.p(), {
                    elements_are_array(t.p(), TEST_BODY_INIT1.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<i32>>::call::<
                    ConstVector<i32>,
                    ElementsAreArrayMatcher<i32>,
                    0,
                    (),
                >(&raw mut gtest_ar, t_2.live(), c"kVec1".as_ptr(), TEST_BODY_VEC1.p());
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                ConstVector<i32>,
                ElementsAreMatcherI32,
                2,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(4, 11)),
                c"kVec2".as_ptr(),
                TEST_BODY_VEC2.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VECTOR_TEST_CONSTEXPR_FACTORIES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vector_test_constexpr_factories_test_test_info() {
    *VECTOR_TEST_CONSTEXPR_FACTORIES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVectorTestConstexprFactoriesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstexprFactories".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    68,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                68,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                68,
            ),
            UniquePtrVectorTestConstexprFactoriesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VectorTestConstexprFactoriesTest>>(
                    TestFactoryImplVtable::<VectorTestConstexprFactoriesTest>::new_vector_test_constexpr_factories_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_INIT1: rt::Const<[i32; 3]> = rt::Const::new([4, 11, 3]);

pub static TEST_BODY_VEC1: rt::Const<ConstVector<i32>> = rt::Const::new(ConstVector::<i32> {
    span: span::<i32, *const i32> {
        __data: TEST_BODY_INIT1.p() as *const i32,
        __size: 3,
        _of: std::marker::PhantomData,
    },
});

pub static TEST_BODY_VEC2: rt::Const<ConstVector<i32>> = rt::Const::new(ConstVector::<i32> {
    span: span::<i32, *const i32> {
        __data: TEST_BODY_INIT1.p() as *const i32,
        __size: 2,
        _of: std::marker::PhantomData,
    },
});

impl VectorTestConstexprFactoriesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VECTOR_TEST_CONSTEXPR_FACTORIES_TEST_VTABLE.0.0.slots as *const rt::Table;
        // Test that the constexpr factory methods work.
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestConstexprFactoriesTestVtable {
    pub destroy: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub delete: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub set_up: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub tear_down: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub test_body: unsafe fn(*mut VectorTestConstexprFactoriesTest),
    pub setup: unsafe fn(*mut VectorTestConstexprFactoriesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_CONSTEXPR_FACTORIES_TEST_VTABLE: rt::Const<(
    rt::VTable<VectorTestConstexprFactoriesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VectorTestConstexprFactoriesTestVtable {
        destroy: VectorTestConstexprFactoriesTest::destroy,
        delete: |p0| unsafe {
            VectorTestConstexprFactoriesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VectorTestConstexprFactoriesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestSpanConversionTest {
    pub base: Test,
}

impl VectorTestSpanConversionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut arr: [i32; 3] = [1, 2, 3];
        let static_span = <span_2<i32, 3>>::from_array_ref(&raw mut arr);
        let dynamic_span = <span<i32>>::from_arr_array_ref::<3>(&raw mut arr);
        let vec_from_static = Vector::<i32>::from_span_i32(static_span);
        let vec_from_dynamic = Vector::<i32>::from_span(dynamic_span);
        let const_vec_from_mutable_span = ConstVector::<i32>::from_span_2(dynamic_span);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Vector<i32>, Vector<i32>>(
                &raw mut gtest_ar,
                c"vec_from_static".as_ptr(),
                c"vec_from_dynamic".as_ptr(),
                &raw const vec_from_static,
                &raw const vec_from_dynamic,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Vector<i32>, ConstVector<i32>>(
                &raw mut gtest_ar,
                c"vec_from_dynamic".as_ptr(),
                c"const_vec_from_mutable_span".as_ptr(),
                &raw const vec_from_dynamic,
                &raw const const_vec_from_mutable_span,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let span_from_vec = <span<i32>>::from_r(vec_from_dynamic);
        let const_span_from_vec = span::<i32, *const i32>::from_r_3(vec_from_dynamic);
        let explicit_span_from_vec = <span<i32>>::from_r(vec_from_dynamic);
        let explicit_const_span_from_vec = span::<i32, *const i32>::from_r_3(vec_from_dynamic);
        let s = <span<i32>>::from_r(vec_from_dynamic);
        let const_vec_of_mutable = Vector::<i32>::from_span(dynamic_span);
        let span_from_const_vec = <span<i32>>::from_r(const_vec_of_mutable);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut i32, [i32; 3]>(
                &raw mut gtest_ar,
                c"span_from_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &span_from_vec.data(),
                &raw const arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        100,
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
                c"span_from_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &span_from_vec.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const i32, [i32; 3]>(
                &raw mut gtest_ar,
                c"const_span_from_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &const_span_from_vec.data(),
                &raw const arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        102,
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
                c"const_span_from_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &const_span_from_vec.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut i32, [i32; 3]>(
                &raw mut gtest_ar,
                c"explicit_span_from_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &explicit_span_from_vec.data(),
                &raw const arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        104,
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
                c"explicit_span_from_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &explicit_span_from_vec.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const i32, [i32; 3]>(
                &raw mut gtest_ar,
                c"explicit_const_span_from_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &explicit_const_span_from_vec.data(),
                &raw const arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        106,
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
                c"explicit_const_span_from_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &explicit_const_span_from_vec.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut i32, [i32; 3]>(
                &raw mut gtest_ar,
                c"s.data()".as_ptr(),
                c"arr".as_ptr(),
                &s.data(),
                &raw const arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, u32>(&raw mut gtest_ar, c"s.size()".as_ptr(), c"3u".as_ptr(), &s.size(), &3);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut i32, [i32; 3]>(
                &raw mut gtest_ar,
                c"span_from_const_vec.data()".as_ptr(),
                c"arr".as_ptr(),
                &span_from_const_vec.data(),
                &raw const arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        110,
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
                c"span_from_const_vec.size()".as_ptr(),
                c"3u".as_ptr(),
                &span_from_const_vec.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VECTOR_TEST_SPAN_CONVERSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vector_test_span_conversion_test_test_info() {
    *VECTOR_TEST_SPAN_CONVERSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVectorTestSpanConversionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpanConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                79,
            ),
            UniquePtrVectorTestSpanConversionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VectorTestSpanConversionTest>>(
                    TestFactoryImplVtable::<VectorTestSpanConversionTest>::new_vector_test_span_conversion_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl VectorTestSpanConversionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VECTOR_TEST_SPAN_CONVERSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestSpanConversionTestVtable {
    pub destroy: unsafe fn(*mut VectorTestSpanConversionTest),
    pub delete: unsafe fn(*mut VectorTestSpanConversionTest),
    pub set_up: unsafe fn(*mut VectorTestSpanConversionTest),
    pub tear_down: unsafe fn(*mut VectorTestSpanConversionTest),
    pub test_body: unsafe fn(*mut VectorTestSpanConversionTest),
    pub setup: unsafe fn(*mut VectorTestSpanConversionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_SPAN_CONVERSION_TEST_VTABLE: rt::Const<(rt::VTable<VectorTestSpanConversionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorTestSpanConversionTestVtable {
            destroy: VectorTestSpanConversionTest::destroy,
            delete: |p0| unsafe {
                VectorTestSpanConversionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VectorTestSpanConversionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestSpanCompatibleMethodsTest {
    pub base: Test,
}

impl VectorTestSpanCompatibleMethodsTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                ConstVector<i32>,
                ElementsAreMatcherI32,
                2,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(10, 20)),
                c"kFirst2".as_ptr(),
                TEST_BODY_FIRST2.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ConstVector<i32>, ConstVector<i32>>(
                &raw mut gtest_ar,
                c"kVec.first(5)".as_ptr(),
                c"kVec".as_ptr(),
                &(*TEST_BODY_VEC.p()).first(5),
                TEST_BODY_VEC.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        126,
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
                    assertion_result: AssertionResult::from_bool((*TEST_BODY_VEC.p()).first(0).empty()),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.first(0).empty()".as_ptr(),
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
            PredicateFormatterFromMatcher::<ElementsAreMatcherI32>::call::<
                ConstVector<i32>,
                ElementsAreMatcherI32,
                2,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcherI32>(elements_are::<i32>(40, 50)),
                c"kLast2".as_ptr(),
                TEST_BODY_LAST2.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ConstVector<i32>, ConstVector<i32>>(
                &raw mut gtest_ar,
                c"kVec.last(5)".as_ptr(),
                c"kVec".as_ptr(),
                &(*TEST_BODY_VEC.p()).last(5),
                TEST_BODY_VEC.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        134,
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
                    assertion_result: AssertionResult::from_bool((*TEST_BODY_VEC.p()).last(0).empty()),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        135,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.last(0).empty()".as_ptr(),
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
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                ConstVector<i32>,
                ElementsAreMatcher<TupleI32I32I32_5>,
                3,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                    30, 40, 50,
                )),
                c"kSubFrom2".as_ptr(),
                SUB_FROM2.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ConstVector<i32>, ConstVector<i32>>(
                &raw mut gtest_ar,
                c"kVec.subspan(0)".as_ptr(),
                c"kVec".as_ptr(),
                &(*TEST_BODY_VEC.p()).subspan(0, DYNAMIC_EXTENT),
                TEST_BODY_VEC.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        142,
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
                        (*TEST_BODY_VEC.p()).subspan(5, DYNAMIC_EXTENT).empty()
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.subspan(5).empty()".as_ptr(),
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
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                ConstVector<i32>,
                ElementsAreMatcher<TupleI32I32I32_5>,
                3,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                    20, 30, 40,
                )),
                c"kSubMiddle".as_ptr(),
                SUB_MIDDLE.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ConstVector<i32>, ConstVector<i32>>(
                &raw mut gtest_ar,
                c"kVec.subspan(0, 5)".as_ptr(),
                c"kVec".as_ptr(),
                &(*TEST_BODY_VEC.p()).subspan(0, 5),
                TEST_BODY_VEC.p(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        150,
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
                    assertion_result: AssertionResult::from_bool((*TEST_BODY_VEC.p()).subspan(2, 0).empty()),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        151,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.subspan(2, 0).empty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool((*TEST_BODY_VEC.p()).subspan(5, 0).empty()),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"kVec.subspan(5, 0).empty()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(Vector::<i32>::new().subspan(0, 0).empty()),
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
                            __data: c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            __size: 44,
                            _of: std::marker::PhantomData,
                        },
                        153,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"base::Vector<int>{}.subspan(0, 0).empty()".as_ptr(),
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
        let mut mutable_arr: [i32; 3] = [1, 2, 3];
        let mutable_vec = array_vector::<i32, 3>(&raw mut mutable_arr);
        *mutable_vec.front() = 100;
        *mutable_vec.back() = 300;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                Vector<i32>,
                ElementsAreMatcher<TupleI32I32I32_5>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                    100, 2, 300,
                )),
                c"mutable_vec".as_ptr(),
                &raw const mutable_vec,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let const_mutable_vec = mutable_vec;
        *const_mutable_vec.front() = 10;
        *const_mutable_vec.back() = 30;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<TupleI32I32I32_5>>::call::<
                Vector<i32>,
                ElementsAreMatcher<TupleI32I32I32_5>,
                0,
                (),
            >(
                &raw mut gtest_ar,
                &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<TupleI32I32I32_5>>(elements_are_i32(
                    10, 2, 30,
                )),
                c"mutable_vec".as_ptr(),
                &raw const mutable_vec,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        164,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VECTOR_TEST_SPAN_COMPATIBLE_METHODS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vector_test_span_compatible_methods_test_test_info() {
    *VECTOR_TEST_SPAN_COMPATIBLE_METHODS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVectorTestSpanCompatibleMethodsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpanCompatibleMethods".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                114,
            ),
            UniquePtrVectorTestSpanCompatibleMethodsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VectorTestSpanCompatibleMethodsTest>>(TestFactoryImplVtable::<VectorTestSpanCompatibleMethodsTest>::new_vector_test_span_compatible_methods_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_ARR: rt::Const<[i32; 5]> = rt::Const::new([10, 20, 30, 40, 50]);

pub static TEST_BODY_VEC: rt::Const<ConstVector<i32>> = rt::Const::new(ConstVector::<i32> {
    span: span::<i32, *const i32> { __data: TEST_BODY_ARR.p() as *const i32, __size: 5, _of: std::marker::PhantomData },
});

pub static TEST_BODY_FIRST2: rt::Const<ConstVector<i32>> = rt::Const::new(ConstVector::<i32> {
    span: span::<i32, *const i32> { __data: TEST_BODY_ARR.p() as *const i32, __size: 2, _of: std::marker::PhantomData },
});

pub static TEST_BODY_LAST2: rt::Const<ConstVector<i32>> = rt::Const::new(unsafe {
    ConstVector::<i32> {
        span: span::<i32, *const i32> {
            __data: (TEST_BODY_ARR.p() as *const i32).add(3),
            __size: 2,
            _of: std::marker::PhantomData,
        },
    }
});

pub static SUB_FROM2: rt::Const<ConstVector<i32>> = rt::Const::new(unsafe {
    ConstVector::<i32> {
        span: span::<i32, *const i32> {
            __data: (TEST_BODY_ARR.p() as *const i32).add(2),
            __size: 3,
            _of: std::marker::PhantomData,
        },
    }
});

pub static SUB_MIDDLE: rt::Const<ConstVector<i32>> = rt::Const::new(unsafe {
    ConstVector::<i32> {
        span: span::<i32, *const i32> {
            __data: (TEST_BODY_ARR.p() as *const i32).add(1),
            __size: 3,
            _of: std::marker::PhantomData,
        },
    }
});

impl VectorTestSpanCompatibleMethodsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VECTOR_TEST_SPAN_COMPATIBLE_METHODS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestSpanCompatibleMethodsTestVtable {
    pub destroy: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub delete: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub set_up: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub tear_down: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub test_body: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest),
    pub setup: unsafe fn(*mut VectorTestSpanCompatibleMethodsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_SPAN_COMPATIBLE_METHODS_TEST_VTABLE: rt::Const<(
    rt::VTable<VectorTestSpanCompatibleMethodsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VectorTestSpanCompatibleMethodsTestVtable {
        destroy: VectorTestSpanCompatibleMethodsTest::destroy,
        delete: |p0| unsafe {
            VectorTestSpanCompatibleMethodsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: VectorTestSpanCompatibleMethodsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestArrayConversionTest {
    pub base: Test,
}

impl VectorTestArrayConversionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut arr = array::<i32, 3> { __elems: [1, 2, 3] };
        let vec_from_arr = Vector::<i32>::from_array::<3>(&raw mut arr);
        let const_vec_from_arr = ConstVector::<i32>::from_array::<3>(&raw mut arr);
        let const_vec_from_const_arr = ConstVector::<i32>::from_i32(CONST_ARR.p());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut i32, *mut i32>(
                &raw mut gtest_ar,
                c"vec_from_arr.data()".as_ptr(),
                c"arr.data()".as_ptr(),
                &vec_from_arr.data(),
                &array::<i32, 3>::data(&raw mut arr),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        175,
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
                c"vec_from_arr.size()".as_ptr(),
                c"3u".as_ptr(),
                &vec_from_arr.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const i32, *mut i32>(
                &raw mut gtest_ar,
                c"const_vec_from_arr.data()".as_ptr(),
                c"arr.data()".as_ptr(),
                &const_vec_from_arr.data(),
                &array::<i32, 3>::data(&raw mut arr),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        177,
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
                c"const_vec_from_arr.size()".as_ptr(),
                c"3u".as_ptr(),
                &const_vec_from_arr.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*const i32, *const i32>(
                &raw mut gtest_ar,
                c"const_vec_from_const_arr.data()".as_ptr(),
                c"const_arr.data()".as_ptr(),
                &const_vec_from_const_arr.data(),
                &array::<i32, 3>::data_const(CONST_ARR.p()),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        179,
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
                c"const_vec_from_const_arr.size()".as_ptr(),
                c"3u".as_ptr(),
                &const_vec_from_const_arr.size(),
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Vector<i32>, ConstVector<i32>>(
                &raw mut gtest_ar,
                c"vec_from_arr".as_ptr(),
                c"const_vec_from_arr".as_ptr(),
                &raw const vec_from_arr,
                &raw const const_vec_from_arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<ConstVector<i32>, ConstVector<i32>>(
                &raw mut gtest_ar,
                c"const_vec_from_arr".as_ptr(),
                c"const_vec_from_const_arr".as_ptr(),
                &raw const const_vec_from_arr,
                &raw const const_vec_from_const_arr,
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
                        c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static VECTOR_TEST_ARRAY_CONVERSION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_vector_test_array_conversion_test_test_info() {
    *VECTOR_TEST_ARRAY_CONVERSION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrVectorTestArrayConversionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"VectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ArrayConversion".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/vector-unittest.cc".as_ptr(),
                167,
            ),
            UniquePtrVectorTestArrayConversionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<VectorTestArrayConversionTest>>(
                    TestFactoryImplVtable::<VectorTestArrayConversionTest>::new_vector_test_array_conversion_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static CONST_ARR: rt::Const<array<i32, 3>> = rt::Const::new(array::<i32, 3> { __elems: [1, 2, 3] });

impl VectorTestArrayConversionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const VECTOR_TEST_ARRAY_CONVERSION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VectorTestArrayConversionTestVtable {
    pub destroy: unsafe fn(*mut VectorTestArrayConversionTest),
    pub delete: unsafe fn(*mut VectorTestArrayConversionTest),
    pub set_up: unsafe fn(*mut VectorTestArrayConversionTest),
    pub tear_down: unsafe fn(*mut VectorTestArrayConversionTest),
    pub test_body: unsafe fn(*mut VectorTestArrayConversionTest),
    pub setup: unsafe fn(*mut VectorTestArrayConversionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static VECTOR_TEST_ARRAY_CONVERSION_TEST_VTABLE: rt::Const<(rt::VTable<VectorTestArrayConversionTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: VectorTestArrayConversionTestVtable {
            destroy: VectorTestArrayConversionTest::destroy,
            delete: |p0| unsafe {
                VectorTestArrayConversionTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: VectorTestArrayConversionTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
