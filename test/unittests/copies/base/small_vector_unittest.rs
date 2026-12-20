// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/small-vector-unittest.cc

use crate::lib::algorithm::{max, min};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::reverse_iterator;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{
    integer_sequence, integer_sequence_0, integer_sequence_10, integer_sequence_19, integer_sequence_2,
    integer_sequence_4, integer_sequence_5, integer_sequence_7, integer_sequence_9,
};
use crate::lib::vector::vector;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{vector_of, vector_of_array_ref_2};
use crate::src::copies::base::small_vector::INLINE_SIZE_10;
use crate::test_::unittests::base::small_vector_unittest::{
    CounterType, copy_assign, make_int_list, make_non_trivial_array, make_non_trivial_array_17,
    make_non_trivial_array_2, move_assign,
};
use crate::test_::unittests::copies::lib::utility::{integer_sequence_14, integer_sequence_15, integer_sequence_17};
use crate::test_::unittests::copies::src::base::logging::cmp_lt_impl_counter_type;
use crate::test_::unittests::copies::src::base::small_vector::INLINE_SIZE_0;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_le_usize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, expect_eq, expect_eq_2, expect_eq_3, expect_eq_4, expect_le, expect_le_2, expect_le_3,
    expect_le_4, expect_true, expect_true_2, expect_true_3, expect_true_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::src::gtest::get_bool_assertion_failure_message;

pub unsafe fn make_int_list_impl_0_(s: integer_sequence_0<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_0_.p()
}

pub unsafe fn make_int_list_impl_1000_(s: integer_sequence_0<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_1000_.p()
}

pub unsafe fn make_int_list_impl_1_(s: integer_sequence_0<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_1_.p()
}

pub unsafe fn make_int_list_impl_10(s: integer_sequence_10<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_10.p()
}

pub unsafe fn make_int_list_impl_14(s: integer_sequence_14) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_14.p()
}

pub unsafe fn make_int_list_impl_15(s: integer_sequence_15) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_15.p()
}

pub unsafe fn make_int_list_impl_17_(s: integer_sequence_17) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_17_.p()
}

pub unsafe fn make_int_list_impl_18_(s: integer_sequence_17) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_18_.p()
}

pub unsafe fn make_int_list_impl_1017_(s: integer_sequence_17) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_1017_.p()
}

pub unsafe fn make_int_list_impl_19(s: integer_sequence_19<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_19.p()
}

pub unsafe fn make_int_list_impl_3_(s: integer_sequence_2<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_3_.p()
}

pub unsafe fn make_int_list_impl_1002_(s: integer_sequence_2<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_1002_.p()
}

pub unsafe fn make_int_list_impl_3(s: integer_sequence<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_3.p()
}

pub unsafe fn make_int_list_impl_4(s: integer_sequence_4<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_4.p()
}

pub unsafe fn make_int_list_impl_5_(s: integer_sequence_5<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_5_.p()
}

pub unsafe fn make_int_list_impl_1005_(s: integer_sequence_5<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_1005_.p()
}

pub unsafe fn make_int_list_impl_7_(s: integer_sequence_7<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_7_.p()
}

pub unsafe fn make_int_list_impl_8_(s: integer_sequence_7<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_8_.p()
}

pub unsafe fn make_int_list_impl_1007_(s: integer_sequence_7<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_1007_.p()
}

pub unsafe fn make_int_list_impl_9(s: integer_sequence_9<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_9.p()
}

pub static MAKE_INT_LIST_IMPL_RESULT_10_VALUE: rt::Const<[i32; 10]> =
    rt::Const::new([1, 1 + 1, 1 + 2, 1 + 3, 1 + 4, 1 + 5, 1 + 6, 1 + 7, 1 + 8, 1 + 9]);

pub static MAKE_INT_LIST_IMPL_RESULT_14_VALUE: rt::Const<[i32; 14]> =
    rt::Const::new([0, 0 + 1, 0 + 2, 0 + 3, 0 + 4, 0 + 5, 0 + 6, 0 + 7, 0 + 8, 0 + 9, 0 + 10, 0 + 11, 0 + 12, 0 + 13]);

pub static MAKE_INT_LIST_IMPL_RESULT_15_VALUE: rt::Const<[i32; 15]> = rt::Const::new([
    0,
    0 + 1,
    0 + 2,
    0 + 3,
    0 + 4,
    0 + 5,
    0 + 6,
    0 + 7,
    0 + 8,
    0 + 9,
    0 + 10,
    0 + 11,
    0 + 12,
    0 + 13,
    0 + 14,
]);

pub static MAKE_INT_LIST_IMPL_RESULT_17__VALUE: rt::Const<[i32; 17]> = rt::Const::new([
    0,
    0 + 1,
    0 + 2,
    0 + 3,
    0 + 4,
    0 + 5,
    0 + 6,
    0 + 7,
    0 + 8,
    0 + 9,
    0 + 10,
    0 + 11,
    0 + 12,
    0 + 13,
    0 + 14,
    0 + 15,
    0 + 16,
]);

pub static MAKE_INT_LIST_IMPL_RESULT_18__VALUE: rt::Const<[i32; 17]> = rt::Const::new([
    1,
    1 + 1,
    1 + 2,
    1 + 3,
    1 + 4,
    1 + 5,
    1 + 6,
    1 + 7,
    1 + 8,
    1 + 9,
    1 + 10,
    1 + 11,
    1 + 12,
    1 + 13,
    1 + 14,
    1 + 15,
    1 + 16,
]);

pub static MAKE_INT_LIST_IMPL_RESULT_1017__VALUE: rt::Const<[i32; 17]> = rt::Const::new([
    1000,
    1000 + 1,
    1000 + 2,
    1000 + 3,
    1000 + 4,
    1000 + 5,
    1000 + 6,
    1000 + 7,
    1000 + 8,
    1000 + 9,
    1000 + 10,
    1000 + 11,
    1000 + 12,
    1000 + 13,
    1000 + 14,
    1000 + 15,
    1000 + 16,
]);

pub static MAKE_INT_LIST_IMPL_RESULT_19_VALUE: rt::Const<[i32; 19]> = rt::Const::new([
    0,
    0 + 1,
    0 + 2,
    0 + 3,
    0 + 4,
    0 + 5,
    0 + 6,
    0 + 7,
    0 + 8,
    0 + 9,
    0 + 10,
    0 + 11,
    0 + 12,
    0 + 13,
    0 + 14,
    0 + 15,
    0 + 16,
    0 + 17,
    0 + 18,
]);

pub static MAKE_INT_LIST_IMPL_RESULT_3__VALUE: rt::Const<[i32; 2]> = rt::Const::new([1, 1 + 1]);

pub static MAKE_INT_LIST_IMPL_RESULT_1002__VALUE: rt::Const<[i32; 2]> = rt::Const::new([1000, 1000 + 1]);

pub static MAKE_INT_LIST_IMPL_RESULT_3_VALUE: rt::Const<[i32; 3]> = rt::Const::new([1000, 1000 + 1, 1000 + 2]);

pub static MAKE_INT_LIST_IMPL_RESULT_4_VALUE: rt::Const<[i32; 4]> =
    rt::Const::new([1000, 1000 + 1, 1000 + 2, 1000 + 3]);

pub static MAKE_INT_LIST_IMPL_RESULT_5__VALUE: rt::Const<[i32; 5]> = rt::Const::new([0, 0 + 1, 0 + 2, 0 + 3, 0 + 4]);

pub static MAKE_INT_LIST_IMPL_RESULT_1005__VALUE: rt::Const<[i32; 5]> =
    rt::Const::new([1000, 1000 + 1, 1000 + 2, 1000 + 3, 1000 + 4]);

pub static MAKE_INT_LIST_IMPL_RESULT_7__VALUE: rt::Const<[i32; 7]> =
    rt::Const::new([0, 0 + 1, 0 + 2, 0 + 3, 0 + 4, 0 + 5, 0 + 6]);

pub static MAKE_INT_LIST_IMPL_RESULT_8__VALUE: rt::Const<[i32; 7]> =
    rt::Const::new([1, 1 + 1, 1 + 2, 1 + 3, 1 + 4, 1 + 5, 1 + 6]);

pub static MAKE_INT_LIST_IMPL_RESULT_1007__VALUE: rt::Const<[i32; 7]> =
    rt::Const::new([1000, 1000 + 1, 1000 + 2, 1000 + 3, 1000 + 4, 1000 + 5, 1000 + 6]);

pub static MAKE_INT_LIST_IMPL_RESULT_9_VALUE: rt::Const<[i32; 9]> =
    rt::Const::new([0, 0 + 1, 0 + 2, 0 + 3, 0 + 4, 0 + 5, 0 + 6, 0 + 7, 0 + 8]);

pub static MAKE_INT_LIST_IMPL_RESULT_3_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_3__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_9: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_9_VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_1007_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_1007__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_4: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_4_VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_17_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_17__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_15: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_15_VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_18_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_18__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_14: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_14_VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_1002_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_1002__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_7_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_7__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_19: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_19_VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_3: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_3_VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_5_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_5__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_1017_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_1017__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_10: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_10_VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_1005_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_1005__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_8_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_8__VALUE.p()));

pub static MAKE_INT_LIST_IMPL_RESULT_0_: rt::Global<initializer_list<i32>> = rt::Global::zeroed();

pub static MAKE_INT_LIST_IMPL_RESULT_1000_: rt::Global<initializer_list<i32>> = rt::Global::zeroed();

pub static MAKE_INT_LIST_IMPL_RESULT_1_: rt::Global<initializer_list<i32>> = rt::Global::zeroed();

#[inline]
pub unsafe fn make_int_list_1000_() -> initializer_list<i32> {
    make_int_list_impl_1000_(rt::zeroed!(integer_sequence_0<i32>))
}

#[inline]
pub unsafe fn make_int_list_1_() -> initializer_list<i32> {
    make_int_list_impl_1_(rt::zeroed!(integer_sequence_0<i32>))
}

#[inline]
pub unsafe fn make_int_list_1017_() -> initializer_list<i32> {
    make_int_list_impl_1017_(rt::zeroed!(integer_sequence_17))
}

#[inline]
pub unsafe fn make_int_list_18_() -> initializer_list<i32> { make_int_list_impl_18_(rt::zeroed!(integer_sequence_17)) }

#[inline]
pub unsafe fn make_int_list_2() -> initializer_list<i32> {
    make_int_list_impl_1002_(rt::zeroed!(integer_sequence_2<i32>))
}

#[inline]
pub unsafe fn make_int_list_5() -> initializer_list<i32> {
    make_int_list_impl_1005_(rt::zeroed!(integer_sequence_5<i32>))
}

#[inline]
pub unsafe fn make_int_list_1007_() -> initializer_list<i32> {
    make_int_list_impl_1007_(rt::zeroed!(integer_sequence_7<i32>))
}

#[inline]
pub unsafe fn make_int_list_8_() -> initializer_list<i32> {
    make_int_list_impl_8_(rt::zeroed!(integer_sequence_7<i32>))
}

pub unsafe fn test_assign_trivial() {
    let src_isize: i32 = 7;
    rt::object!(SmallVector<i32, 0, i8>, src = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list::<integer_sequence_7<i32>>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, 0, i8>, trg = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_5(), rt::zeroed!(allocator<i32>)));
    SmallVector::assign(trg, src);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"src.size()".as_ptr(),
            &7,
            &SmallVector::size(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    205,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"src.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    206,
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
                assertion_result: AssertionResult::from_bool_2(false == SmallVector::empty(src)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    207,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(src_size == 0) == src.empty()".as_ptr(),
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
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.size()".as_ptr(),
            &7,
            &SmallVector::size(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    208,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &7,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    209,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    210,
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
                assertion_result: AssertionResult::from_bool_2(false == SmallVector::empty(trg)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    211,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(src_size == 0) == trg.empty()".as_ptr(),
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
    let mut i: i32 = 0;
    while i < src_isize {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"src[i]".as_ptr(),
                &raw const i,
                SmallVector::index_mut(src, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"trg[i]".as_ptr(),
                &raw const i,
                SmallVector::index_mut(trg, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn test_move_assign_trivial() {
    let src_isize: i32 = 7;
    rt::object!(SmallVector<i32, 0, i8>, src = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list::<integer_sequence_7<i32>>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, 0, i8>, trg = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_5(), rt::zeroed!(allocator<i32>)));
    SmallVector::<i32, 0, i8>::assign_move(trg, src);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"src.size()".as_ptr(),
            &0,
            &SmallVector::size(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    247,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"src.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    248,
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
                assertion_result: AssertionResult::from_bool_2(SmallVector::empty(src)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    249,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"src.empty()".as_ptr(),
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
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.size()".as_ptr(),
            &7,
            &SmallVector::size(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    250,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &7,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    251,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    252,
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
                assertion_result: AssertionResult::from_bool_2(false == SmallVector::empty(trg)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    253,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(src_size == 0) == trg.empty()".as_ptr(),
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
    let mut i: i32 = 0;
    while i < src_isize {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"trg[i]".as_ptr(),
                &raw const i,
                SmallVector::index_mut(trg, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn test_iterators_trivial_17() {
    let isize_: i32 = 17;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    // Forward.
    let mut it = SmallVector::begin_mut(v);
    for i in 0..isize_ {
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"*it".as_ptr(), c"v.front()".as_ptr(), it, SmallVector::front(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            348,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 17 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"v.back()".as_ptr(),
                    it,
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            349,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v[i]".as_ptr(),
                it,
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v.at(i)".as_ptr(),
                it,
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(&raw mut gtest_ar, c"*it".as_ptr(), c"i + 1".as_ptr(), it, &(i + 1));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        it = it.add(1);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"it".as_ptr(),
            c"v.end()".as_ptr(),
            &raw const it,
            &SmallVector::end_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    355,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut i: i32 = 17 - 1;
    while i >= 0 {
        it = it.sub(1);
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"*it".as_ptr(), c"v.front()".as_ptr(), it, SmallVector::front(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 17 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"v.back()".as_ptr(),
                    it,
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            359,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v[i]".as_ptr(),
                it,
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v.at(i)".as_ptr(),
                it,
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(&raw mut gtest_ar, c"*it".as_ptr(), c"i + 1".as_ptr(), it, &i.wrapping_add(1));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i -= 1;
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"it".as_ptr(),
            c"v.begin()".as_ptr(),
            &raw const it,
            &SmallVector::begin_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    364,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Reverse.
    let mut rit = SmallVector::rbegin_mut(v);
    let mut i: i32 = 17 - 1;
    while i >= 0 {
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.front()".as_ptr(),
                    rit.deref(),
                    SmallVector::front(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            371,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 17 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.back()".as_ptr(),
                    rit.deref(),
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            372,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v[i]".as_ptr(),
                rit.deref(),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v.at(i)".as_ptr(),
                rit.deref(),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(&raw mut gtest_ar, c"*rit".as_ptr(), c"i + 1".as_ptr(), rit.deref(), &i.wrapping_add(1));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        375,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        reverse_iterator::<*mut i32>::inc_2(&raw mut rit);
        i -= 1;
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"rit".as_ptr(),
            c"v.rend()".as_ptr(),
            &raw const rit,
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    378,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..isize_ {
        reverse_iterator::<*mut i32>::dec(&raw mut rit);
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.front()".as_ptr(),
                    rit.deref(),
                    SmallVector::front(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            381,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 17 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.back()".as_ptr(),
                    rit.deref(),
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            382,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v[i]".as_ptr(),
                rit.deref(),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v.at(i)".as_ptr(),
                rit.deref(),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(&raw mut gtest_ar, c"*rit".as_ptr(), c"i + 1".as_ptr(), rit.deref(), &(i + 1));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"rit".as_ptr(),
            c"v.rbegin()".as_ptr(),
            &raw const rit,
            &SmallVector::rbegin_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // For loops.
    let mut s: i32 = 0;
    for x in rt::values(SmallVector::begin_mut(v), SmallVector::end_mut(v)) {
        s = s.wrapping_add(x);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"isize * (isize + 1) / 2".as_ptr(),
            c"s".as_ptr(),
            &(17 * 18 / 2),
            &raw const s,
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    s = 0;
    for x in rt::each(SmallVector::begin_mut(v), SmallVector::end_mut(v)) {
        s = s.wrapping_add(*x);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"isize * (isize + 1) / 2".as_ptr(),
            c"s".as_ptr(),
            &(17 * 18 / 2),
            &raw const s,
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    397,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for x in rt::each(SmallVector::begin_mut(v), SmallVector::end_mut(v)) {
        *x = (*x).wrapping_add(1000);
    }
    for i in 0..isize_ {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1001".as_ptr(),
                c"v[i]".as_ptr(),
                &i.wrapping_add(1001),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        399,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn test_iterators_trivial_2() {
    let isize_: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_2<i32>>(), rt::zeroed!(allocator<i32>)));
    // Forward.
    let mut it = SmallVector::begin_mut(v);
    for i in 0..isize_ {
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"*it".as_ptr(), c"v.front()".as_ptr(), it, SmallVector::front(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            348,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 2 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"v.back()".as_ptr(),
                    it,
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            349,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v[i]".as_ptr(),
                it,
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v.at(i)".as_ptr(),
                it,
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(&raw mut gtest_ar, c"*it".as_ptr(), c"i + 1".as_ptr(), it, &(i + 1));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        it = it.add(1);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"it".as_ptr(),
            c"v.end()".as_ptr(),
            &raw const it,
            &SmallVector::end_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    355,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut i: i32 = 2 - 1;
    while i >= 0 {
        it = it.sub(1);
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(&raw mut gtest_ar, c"*it".as_ptr(), c"v.front()".as_ptr(), it, SmallVector::front(v));
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            358,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 2 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"v.back()".as_ptr(),
                    it,
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            359,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v[i]".as_ptr(),
                it,
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        360,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v.at(i)".as_ptr(),
                it,
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        361,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(&raw mut gtest_ar, c"*it".as_ptr(), c"i + 1".as_ptr(), it, &i.wrapping_add(1));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i -= 1;
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"it".as_ptr(),
            c"v.begin()".as_ptr(),
            &raw const it,
            &SmallVector::begin_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    364,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Reverse.
    let mut rit = SmallVector::rbegin_mut(v);
    let mut i: i32 = 2 - 1;
    while i >= 0 {
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.front()".as_ptr(),
                    rit.deref(),
                    SmallVector::front(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            371,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 2 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.back()".as_ptr(),
                    rit.deref(),
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            372,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v[i]".as_ptr(),
                rit.deref(),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v.at(i)".as_ptr(),
                rit.deref(),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        374,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(&raw mut gtest_ar, c"*rit".as_ptr(), c"i + 1".as_ptr(), rit.deref(), &i.wrapping_add(1));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        375,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        reverse_iterator::<*mut i32>::inc_2(&raw mut rit);
        i -= 1;
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"rit".as_ptr(),
            c"v.rend()".as_ptr(),
            &raw const rit,
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    378,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..isize_ {
        reverse_iterator::<*mut i32>::dec(&raw mut rit);
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.front()".as_ptr(),
                    rit.deref(),
                    SmallVector::front(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            381,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 2 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.back()".as_ptr(),
                    rit.deref(),
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            382,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v[i]".as_ptr(),
                rit.deref(),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v.at(i)".as_ptr(),
                rit.deref(),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        384,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(&raw mut gtest_ar, c"*rit".as_ptr(), c"i + 1".as_ptr(), rit.deref(), &(i + 1));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        385,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"rit".as_ptr(),
            c"v.rbegin()".as_ptr(),
            &raw const rit,
            &SmallVector::rbegin_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // For loops.
    let mut s: i32 = 0;
    for x in rt::values(SmallVector::begin_mut(v), SmallVector::end_mut(v)) {
        s = s.wrapping_add(x);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"isize * (isize + 1) / 2".as_ptr(),
            c"s".as_ptr(),
            &(2 * 3 / 2),
            &raw const s,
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    394,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    s = 0;
    for x in rt::each(SmallVector::begin_mut(v), SmallVector::end_mut(v)) {
        s = s.wrapping_add(*x);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"isize * (isize + 1) / 2".as_ptr(),
            c"s".as_ptr(),
            &(2 * 3 / 2),
            &raw const s,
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    397,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for x in rt::each(SmallVector::begin_mut(v), SmallVector::end_mut(v)) {
        *x = (*x).wrapping_add(1000);
    }
    for i in 0..isize_ {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1001".as_ptr(),
                c"v[i]".as_ptr(),
                &i.wrapping_add(1001),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        399,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn test_accessors_trivial_17() {
    let isize_: i32 = 17;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    // Front.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[0]".as_ptr(),
            c"v.front()".as_ptr(),
            SmallVector::index_mut(v, 0),
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    421,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(&raw mut gtest_ar, c"1".as_ptr(), c"v.front()".as_ptr(), &1, SmallVector::front(v));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    422,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let p = SmallVector::front(v);
    *p = (*p).wrapping_add(1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[0]".as_ptr(),
            c"v.front()".as_ptr(),
            SmallVector::index_mut(v, 0),
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    424,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1001".as_ptr(),
            c"v.front()".as_ptr(),
            &1001,
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    425,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let p_2 = SmallVector::front(v);
    *p_2 = (*p_2).wrapping_sub(1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[0]".as_ptr(),
            c"v.front()".as_ptr(),
            SmallVector::index_mut(v, 0),
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    427,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(&raw mut gtest_ar, c"1".as_ptr(), c"v.front()".as_ptr(), &1, SmallVector::front(v));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    428,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Back.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[size - 1]".as_ptr(),
            c"v.back()".as_ptr(),
            SmallVector::index_mut(v, 17 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    433,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back()".as_ptr(),
            &raw const isize_,
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    434,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let p_3 = SmallVector::back_mut(v);
    *p_3 = (*p_3).wrapping_add(1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[size - 1]".as_ptr(),
            c"v.back()".as_ptr(),
            SmallVector::index_mut(v, 17 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    436,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + isize".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 17),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    437,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let p_4 = SmallVector::back_mut(v);
    *p_4 = (*p_4).wrapping_sub(1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[size - 1]".as_ptr(),
            c"v.back()".as_ptr(),
            SmallVector::index_mut(v, 17 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    439,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back()".as_ptr(),
            &raw const isize_,
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    440,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // At, operator[].
    for i in 0..isize_ {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"v[i]".as_ptr(),
                c"v.at(i)".as_ptr(),
                SmallVector::index_mut(v, i as usize),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v.at(i)".as_ptr(),
                &(i + 1),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let p_5 = SmallVector::at_mut(v, i as usize);
        *p_5 = (*p_5).wrapping_add(1000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"v[i]".as_ptr(),
                c"v.at(i)".as_ptr(),
                SmallVector::index_mut(v, i as usize),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1001".as_ptr(),
                c"v.at(i)".as_ptr(),
                &i.wrapping_add(1001),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let p_6 = SmallVector::at_mut(v, i as usize);
        *p_6 = (*p_6).wrapping_sub(1000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"v[i]".as_ptr(),
                c"v.at(i)".as_ptr(),
                SmallVector::index_mut(v, i as usize),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        452,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v.at(i)".as_ptr(),
                &(i + 1),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn test_accessors_trivial_2() {
    let isize_: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_2<i32>>(), rt::zeroed!(allocator<i32>)));
    // Front.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[0]".as_ptr(),
            c"v.front()".as_ptr(),
            SmallVector::index_mut(v, 0),
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    421,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(&raw mut gtest_ar, c"1".as_ptr(), c"v.front()".as_ptr(), &1, SmallVector::front(v));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    422,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let p = SmallVector::front(v);
    *p = (*p).wrapping_add(1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[0]".as_ptr(),
            c"v.front()".as_ptr(),
            SmallVector::index_mut(v, 0),
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    424,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1001".as_ptr(),
            c"v.front()".as_ptr(),
            &1001,
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    425,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let p_2 = SmallVector::front(v);
    *p_2 = (*p_2).wrapping_sub(1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[0]".as_ptr(),
            c"v.front()".as_ptr(),
            SmallVector::index_mut(v, 0),
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    427,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(&raw mut gtest_ar, c"1".as_ptr(), c"v.front()".as_ptr(), &1, SmallVector::front(v));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    428,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Back.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[size - 1]".as_ptr(),
            c"v.back()".as_ptr(),
            SmallVector::index_mut(v, 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    433,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back()".as_ptr(),
            &raw const isize_,
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    434,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let p_3 = SmallVector::back_mut(v);
    *p_3 = (*p_3).wrapping_add(1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[size - 1]".as_ptr(),
            c"v.back()".as_ptr(),
            SmallVector::index_mut(v, 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    436,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + isize".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 2),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    437,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let p_4 = SmallVector::back_mut(v);
    *p_4 = (*p_4).wrapping_sub(1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v[size - 1]".as_ptr(),
            c"v.back()".as_ptr(),
            SmallVector::index_mut(v, 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    439,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back()".as_ptr(),
            &raw const isize_,
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    440,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // At, operator[].
    for i in 0..isize_ {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"v[i]".as_ptr(),
                c"v.at(i)".as_ptr(),
                SmallVector::index_mut(v, i as usize),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v.at(i)".as_ptr(),
                &(i + 1),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        447,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let p_5 = SmallVector::at_mut(v, i as usize);
        *p_5 = (*p_5).wrapping_add(1000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"v[i]".as_ptr(),
                c"v.at(i)".as_ptr(),
                SmallVector::index_mut(v, i as usize),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1001".as_ptr(),
                c"v.at(i)".as_ptr(),
                &i.wrapping_add(1001),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        450,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let p_6 = SmallVector::at_mut(v, i as usize);
        *p_6 = (*p_6).wrapping_sub(1000);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"v[i]".as_ptr(),
                c"v.at(i)".as_ptr(),
                SmallVector::index_mut(v, i as usize),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        452,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v.at(i)".as_ptr(),
                &(i + 1),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn test_push_pop_trivial_10() {
    let isize_: i32 = 10;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        <SmallVector<i32, 10>>::push_back(v, 1000i32.wrapping_add(i));
        expect_eq_3!(
            gtest_ar,
            _gtest_ar,
            t,
            t_2,
            a,
            &10usize.wrapping_add(i as usize).wrapping_add(1),
            &SmallVector::size(v)
        );
        expect_le!(
            gtest_ar,
            _gtest_ar,
            t,
            t_2,
            a,
            &10usize.wrapping_add(i as usize).wrapping_add(1),
            &SmallVector::capacity(v)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000 + i".as_ptr(),
                c"v[size + i]".as_ptr(),
                &1000i32.wrapping_add(i),
                SmallVector::index_mut(v, 10usize.wrapping_add(i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        479,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    // Pop one element.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + iadded - 1".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    483,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    SmallVector::pop_back(v, 1);
    expect_eq_4!(gtest_ar, _gtest_ar, t, t_2, a, &(10 + 2 - 1), &SmallVector::size(v));
    expect_le_2!(gtest_ar, _gtest_ar, t, t_2, a, &(10 + 2 - 1), &SmallVector::capacity(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + iadded - 2".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 2 - 2),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    487,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Pop the remaining elements that were added.
    SmallVector::pop_back(v, 2 - 1);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.size()".as_ptr(),
            &10,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    491,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_3!(gtest_ar, _gtest_ar, t, t_2, a, &10, &SmallVector::capacity(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back()".as_ptr(),
            &raw const isize_,
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    493,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Pop all elements.
    SmallVector::pop_back(v, 10);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    497,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_4!(gtest_ar, _gtest_ar, t, t_2, a, &10, &SmallVector::capacity(v));
    expect_true!(t, t_2, a, SmallVector::empty(v));
    expect_eq!(gtest_ar, _gtest_ar, t, t_2, a, &SmallVector::begin_mut(v), &SmallVector::end_mut(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"v.rbegin()".as_ptr(),
            c"v.rend()".as_ptr(),
            &SmallVector::rbegin_mut(v),
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    501,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn test_push_pop_trivial_17() {
    let isize_: i32 = 17;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        <SmallVector<i32, 10>>::push_back(v, 1000i32.wrapping_add(i));
        expect_eq_3!(
            gtest_ar,
            _gtest_ar,
            t,
            t_2,
            a,
            &17usize.wrapping_add(i as usize).wrapping_add(1),
            &SmallVector::size(v)
        );
        expect_le!(
            gtest_ar,
            _gtest_ar,
            t,
            t_2,
            a,
            &17usize.wrapping_add(i as usize).wrapping_add(1),
            &SmallVector::capacity(v)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000 + i".as_ptr(),
                c"v[size + i]".as_ptr(),
                &1000i32.wrapping_add(i),
                SmallVector::index_mut(v, 17usize.wrapping_add(i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        479,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    // Pop one element.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + iadded - 1".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    483,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    SmallVector::pop_back(v, 1);
    expect_eq_4!(gtest_ar, _gtest_ar, t, t_2, a, &(17 + 2 - 1), &SmallVector::size(v));
    expect_le_2!(gtest_ar, _gtest_ar, t, t_2, a, &(17 + 2 - 1), &SmallVector::capacity(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + iadded - 2".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 2 - 2),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    487,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Pop the remaining elements that were added.
    SmallVector::pop_back(v, 2 - 1);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.size()".as_ptr(),
            &17,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    491,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_3!(gtest_ar, _gtest_ar, t, t_2, a, &17, &SmallVector::capacity(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back()".as_ptr(),
            &raw const isize_,
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    493,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Pop all elements.
    SmallVector::pop_back(v, 17);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    497,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_4!(gtest_ar, _gtest_ar, t, t_2, a, &17, &SmallVector::capacity(v));
    expect_true!(t, t_2, a, SmallVector::empty(v));
    expect_eq!(gtest_ar, _gtest_ar, t, t_2, a, &SmallVector::begin_mut(v), &SmallVector::end_mut(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"v.rbegin()".as_ptr(),
            c"v.rend()".as_ptr(),
            &SmallVector::rbegin_mut(v),
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    501,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn test_emplace_pop_trivial_10() {
    let isize_: i32 = 10;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        SmallVector::emplace_back(v, &mut 1000i32.wrapping_add(i));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, _>(
                &raw mut gtest_ar,
                c"size + i + 1".as_ptr(),
                c"v.size()".as_ptr(),
                &10usize.wrapping_add(i as usize).wrapping_add(1),
                &SmallVector::size(v),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        526,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"size + i + 1".as_ptr(),
                c"v.capacity()".as_ptr(),
                &10usize.wrapping_add(i as usize).wrapping_add(1),
                &SmallVector::capacity(v),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        527,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000 + i".as_ptr(),
                c"v[size + i]".as_ptr(),
                &1000i32.wrapping_add(i),
                SmallVector::index_mut(v, 10usize.wrapping_add(i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        528,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    // Pop one element.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + iadded - 1".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    532,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    SmallVector::pop_back(v, 1);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + added - 1".as_ptr(),
            c"v.size()".as_ptr(),
            &(10 + 2 - 1),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    534,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + added - 1".as_ptr(),
            c"v.capacity()".as_ptr(),
            &(10 + 2 - 1),
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    535,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + iadded - 2".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 2 - 2),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    536,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Pop the remaining elements that were added.
    SmallVector::pop_back(v, 2 - 1);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.size()".as_ptr(),
            &10,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    540,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.capacity()".as_ptr(),
            &10,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    541,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back()".as_ptr(),
            &raw const isize_,
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    542,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Pop all elements.
    SmallVector::pop_back(v, 10);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    546,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.capacity()".as_ptr(),
            &10,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    547,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_true_2!(t, t_2, a, SmallVector::empty(v));
    expect_eq_2!(gtest_ar, _gtest_ar, t, t_2, a, &SmallVector::begin_mut(v), &SmallVector::end_mut(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"v.rbegin()".as_ptr(),
            c"v.rend()".as_ptr(),
            &SmallVector::rbegin_mut(v),
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    550,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn test_emplace_pop_trivial_17() {
    let isize_: i32 = 17;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        SmallVector::emplace_back(v, &mut 1000i32.wrapping_add(i));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, _>(
                &raw mut gtest_ar,
                c"size + i + 1".as_ptr(),
                c"v.size()".as_ptr(),
                &17usize.wrapping_add(i as usize).wrapping_add(1),
                &SmallVector::size(v),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        526,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_le_usize(
                &raw mut gtest_ar,
                c"size + i + 1".as_ptr(),
                c"v.capacity()".as_ptr(),
                &17usize.wrapping_add(i as usize).wrapping_add(1),
                &SmallVector::capacity(v),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        527,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000 + i".as_ptr(),
                c"v[size + i]".as_ptr(),
                &1000i32.wrapping_add(i),
                SmallVector::index_mut(v, 17usize.wrapping_add(i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        528,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    // Pop one element.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + iadded - 1".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    532,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    SmallVector::pop_back(v, 1);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + added - 1".as_ptr(),
            c"v.size()".as_ptr(),
            &(17 + 2 - 1),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    534,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + added - 1".as_ptr(),
            c"v.capacity()".as_ptr(),
            &(17 + 2 - 1),
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    535,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + iadded - 2".as_ptr(),
            c"v.back()".as_ptr(),
            &(1000 + 2 - 2),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    536,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Pop the remaining elements that were added.
    SmallVector::pop_back(v, 2 - 1);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.size()".as_ptr(),
            &17,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    540,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.capacity()".as_ptr(),
            &17,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    541,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back()".as_ptr(),
            &raw const isize_,
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    542,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Pop all elements.
    SmallVector::pop_back(v, 17);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    546,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.capacity()".as_ptr(),
            &17,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    547,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_true_2!(t, t_2, a, SmallVector::empty(v));
    expect_eq_2!(gtest_ar, _gtest_ar, t, t_2, a, &SmallVector::begin_mut(v), &SmallVector::end_mut(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"v.rbegin()".as_ptr(),
            c"v.rend()".as_ptr(),
            &SmallVector::rbegin_mut(v),
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    550,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn test_insert_simple_trivial() {
    let ipos: i32 = 0;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    SmallVector::insert(v, SmallVector::begin_mut(v).add(0), &1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + 1".as_ptr(),
            c"v.size()".as_ptr(),
            &1,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    573,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + 1".as_ptr(),
            c"v.capacity()".as_ptr(),
            &1,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    574,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        575,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000".as_ptr(),
            c"v[pos]".as_ptr(),
            &1000,
            SmallVector::index_mut(v, 0),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    576,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut i: i32 = 0 + 1;
    while i < 0 + 1 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"v[i]".as_ptr(),
                &raw const i,
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        577,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn test_insert_multiple_trivial() {
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    SmallVector::insert_usize(v, SmallVector::begin_mut(v).add(0), 2, &1000);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.size()".as_ptr(),
            &(0 + 2),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    607,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.capacity()".as_ptr(),
            &(0 + 2),
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    608,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        609,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in ipos..0 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"v[i]".as_ptr(),
                &1000,
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        610,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in 0 + 2..0i32 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i - iadded + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &i.wrapping_sub(iadded).wrapping_add(1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        612,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn test_insert_list_trivial() {
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    SmallVector::insert_as(v, SmallVector::begin_mut(v).add(0), make_int_list_2());
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.size()".as_ptr(),
            &(0 + 2),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    649,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.capacity()".as_ptr(),
            &(0 + 2),
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    650,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in ipos..0 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000 + i - ipos".as_ptr(),
                c"v[i]".as_ptr(),
                &1000i32.wrapping_add(i).wrapping_sub(ipos),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in 0 + 2..0i32 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i - iadded + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &i.wrapping_sub(iadded).wrapping_add(1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        654,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn test_insert_iter_trivial() {
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    rt::scoped!(vector<i32, allocator<i32>>, vec = vector::from_initializer_list(make_int_list_2()));
    SmallVector::insert_with_end(
        v,
        SmallVector::begin_mut(v).add(0),
        vector::begin_mut(&raw mut vec),
        vector::end_mut(&raw mut vec),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.size()".as_ptr(),
            &(0 + 2),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    692,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.capacity()".as_ptr(),
            &(0 + 2),
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    693,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        694,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in ipos..0 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000 + i - ipos".as_ptr(),
                c"v[i]".as_ptr(),
                &1000i32.wrapping_add(i).wrapping_sub(ipos),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        695,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in 0 + 2..0i32 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i - iadded + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &i.wrapping_sub(iadded).wrapping_add(1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        697,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn test_erase_trivial() {
    let ipos: i32 = 0;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = SmallVector::capacity(v);
    SmallVector::<i32, 0, i8>::erase_erase_start(v, SmallVector::begin_mut(v).add(0), SmallVector::end_mut(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"pos".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    733,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    734,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        735,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub unsafe fn test_erase_range_trivial_0() {
    let ipos: i32 = 0;
    let idist: i32 = 0;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = SmallVector::capacity(v);
    let p = SmallVector::<i32, 0, i8>::erase_erase_start(
        v,
        SmallVector::begin_mut(v).add(0),
        SmallVector::begin_mut(v).add(0).offset(idist as isize),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size - dist".as_ptr(),
            c"v.size()".as_ptr(),
            &(0 - 0),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    800,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    801,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v.begin() + pos".as_ptr(),
            c"p".as_ptr(),
            &SmallVector::begin_mut(v).add(0),
            &raw const p,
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    802,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    if p < SmallVector::end_mut(v) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"ipos + idist + 1".as_ptr(),
                c"*p".as_ptr(),
                &ipos.wrapping_add(idist).wrapping_add(1),
                p,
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        803,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    let mut i = ipos;
    while i < SmallVector::size(v) as i32 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1 + idist".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1).wrapping_add(idist),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        806,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i += 1;
    }
}

pub unsafe fn test_erase_range_trivial_10() {
    let ipos: i32 = 7;
    let idist: i32 = 1;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    let real_capacity = SmallVector::capacity(v);
    let p = <SmallVector<i32, 10>>::erase_erase_start(
        v,
        SmallVector::begin_mut(v).add(7),
        SmallVector::begin_mut(v).add(7).offset(idist as isize),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size - dist".as_ptr(),
            c"v.size()".as_ptr(),
            &(10 - 1),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    800,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    801,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v.begin() + pos".as_ptr(),
            c"p".as_ptr(),
            &SmallVector::begin_mut(v).add(7),
            &raw const p,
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    802,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    if p < SmallVector::end_mut(v) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"ipos + idist + 1".as_ptr(),
                c"*p".as_ptr(),
                &ipos.wrapping_add(idist).wrapping_add(1),
                p,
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        803,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    let mut i = ipos;
    while i < SmallVector::size(v) as i32 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1 + idist".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1).wrapping_add(idist),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        806,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i += 1;
    }
}

pub unsafe fn test_erase_range_trivial_17() {
    let ipos: i32 = 17;
    let idist: i32 = 0;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = SmallVector::capacity(v);
    let p = <SmallVector<i32, 10>>::erase_erase_start(
        v,
        SmallVector::begin_mut(v).add(17),
        SmallVector::begin_mut(v).add(17).offset(idist as isize),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size - dist".as_ptr(),
            c"v.size()".as_ptr(),
            &(17 - 0),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    800,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    801,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v.begin() + pos".as_ptr(),
            c"p".as_ptr(),
            &SmallVector::begin_mut(v).add(17),
            &raw const p,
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    802,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    if p < SmallVector::end_mut(v) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"ipos + idist + 1".as_ptr(),
                c"*p".as_ptr(),
                &ipos.wrapping_add(idist).wrapping_add(1),
                p,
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        803,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    let mut i = ipos;
    while i < SmallVector::size(v) as i32 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1 + idist".as_ptr(),
                c"v[i]".as_ptr(),
                &(i + 1).wrapping_add(idist),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        806,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i += 1;
    }
}

pub unsafe fn test_clear_trivial_0() {
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = SmallVector::capacity(v);
    SmallVector::clear(v);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    954,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    955,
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
                assertion_result: AssertionResult::from_bool_2(SmallVector::empty(v)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    956,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"v.empty()".as_ptr(),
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
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v.begin()".as_ptr(),
            c"v.end()".as_ptr(),
            &SmallVector::begin_mut(v),
            &SmallVector::end_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    957,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"v.rbegin()".as_ptr(),
            c"v.rend()".as_ptr(),
            &SmallVector::rbegin_mut(v),
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    958,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn test_clear_trivial_10() {
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = SmallVector::capacity(v);
    SmallVector::clear(v);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    954,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    955,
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
                assertion_result: AssertionResult::from_bool_2(SmallVector::empty(v)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    956,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"v.empty()".as_ptr(),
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
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v.begin()".as_ptr(),
            c"v.end()".as_ptr(),
            &SmallVector::begin_mut(v),
            &SmallVector::end_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    957,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"v.rbegin()".as_ptr(),
            c"v.rend()".as_ptr(),
            &SmallVector::rbegin_mut(v),
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    958,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

/// A class representing non-trivial object, that count the total number of
/// constructor, destructor, and assignment operator calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonTrivial {
    pub constructed: bool,
    pub value: i32,
}

impl NonTrivial {
    #[inline]
    pub unsafe fn new() -> Self {
        let this = Self { constructed: true, value: 0 };
        let p = array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::DefaultConstructor as usize);
        *p = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn with_val(val: i32) -> Self {
        let this = Self { constructed: true, value: val };
        let p = array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::ExplicitConstructor as usize);
        *p = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn new_copy(src: *const Self) -> Self {
        let this = Self { constructed: true, value: *Self::value(src) };
        let p = array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::CopyConstructor as usize);
        *p = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn new_move(src: *mut Self) -> Self {
        let this = Self { constructed: true, value: *Self::value(src) };
        (*src).value = 0;
        let p = array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::MoveConstructor as usize);
        *p = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2((*this).constructed),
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
                        string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                        1012,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"constructed_".as_ptr(),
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
        let p = array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::Destructor as usize);
        *p = (*p).wrapping_add(1);
        (*this).constructed = false;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, src: *const Self) -> *mut Self {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2((*this).constructed),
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
                        string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                        1018,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"constructed_".as_ptr(),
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
        (*this).value = *Self::value(src);
        let p = array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::CopyAssignment as usize);
        *p = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, src: *mut Self) -> *mut Self {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2((*this).constructed),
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
                        string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                        1025,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"constructed_".as_ptr(),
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
        (*this).value = *Self::value(src);
        (*src).value = 0;
        let p = array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::MoveAssignment as usize);
        *p = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> *const i32 {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool_2((*this).constructed),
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
                        string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                        1039,
                        string::to_basic_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"constructed_".as_ptr(),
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
        &raw const (*this).value
    }

    #[inline]
    pub unsafe fn reset_counters() {
        for i in 0..CounterType::Size as i32 {
            *array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), i as usize) = 0;
        }
    }

    #[inline]
    pub unsafe fn get_counter(i: CounterType) -> i32 {
        match i {
            CounterType::Size => {
                (*array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::DefaultConstructor as usize))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::ExplicitConstructor as usize,
                    ))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::CopyConstructor as usize,
                    ))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::MoveConstructor as usize,
                    ))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::Destructor as usize,
                    ))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::CopyAssignment as usize,
                    ))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::MoveAssignment as usize,
                    ))
            }
            CounterType::Constructor => {
                (*array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::DefaultConstructor as usize))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::ExplicitConstructor as usize,
                    ))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::CopyConstructor as usize,
                    ))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::MoveConstructor as usize,
                    ))
            }
            CounterType::Assignment => {
                (*array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), CounterType::CopyAssignment as usize))
                    .wrapping_add(*array::<i32, 7>::index_mut(
                        NON_TRIVIAL_COUNTER.p(),
                        CounterType::MoveAssignment as usize,
                    ))
            }
            _ => {
                let _cmp = cmp_lt_impl_counter_type(i, CounterType::Size);
                rt::check!(_cmp, v8_fatal, c"i < kSize");
                *array::<i32, 7>::index_mut(NON_TRIVIAL_COUNTER.p(), i as usize)
            }
        }
    }
}

#[inline]
pub unsafe fn eq(x: *const NonTrivial, y: *const NonTrivial) -> bool { *NonTrivial::value(x) == *NonTrivial::value(y) }

impl rt::Destroy for NonTrivial {
    #[inline(always)]
    unsafe fn destroy(this: *mut NonTrivial) { NonTrivial::destroy(this) }
}

pub static NON_TRIVIAL_COUNTER: rt::Global<array<i32, 7>> = rt::Global::zeroed();

pub unsafe fn make_non_trivial_array_impl_10(ret: *mut array<NonTrivial, 10>, s: integer_sequence_10<i32>) {
    *ret = array::<NonTrivial, 10> {
        __elems: [
            NonTrivial::with_val(1),
            NonTrivial::with_val(1 + 1),
            NonTrivial::with_val(1 + 2),
            NonTrivial::with_val(1 + 3),
            NonTrivial::with_val(1 + 4),
            NonTrivial::with_val(1 + 5),
            NonTrivial::with_val(1 + 6),
            NonTrivial::with_val(1 + 7),
            NonTrivial::with_val(1 + 8),
            NonTrivial::with_val(1 + 9),
        ],
    };
}

pub unsafe fn make_non_trivial_array_impl_14(ret: *mut array<NonTrivial, 14>, s: integer_sequence_14) {
    *ret = array::<NonTrivial, 14> {
        __elems: [
            NonTrivial::with_val(0),
            NonTrivial::with_val(0 + 1),
            NonTrivial::with_val(0 + 2),
            NonTrivial::with_val(0 + 3),
            NonTrivial::with_val(0 + 4),
            NonTrivial::with_val(0 + 5),
            NonTrivial::with_val(0 + 6),
            NonTrivial::with_val(0 + 7),
            NonTrivial::with_val(0 + 8),
            NonTrivial::with_val(0 + 9),
            NonTrivial::with_val(0 + 10),
            NonTrivial::with_val(0 + 11),
            NonTrivial::with_val(0 + 12),
            NonTrivial::with_val(0 + 13),
        ],
    };
}

pub unsafe fn make_non_trivial_array_impl_15(ret: *mut array<NonTrivial, 15>, s: integer_sequence_15) {
    *ret = array::<NonTrivial, 15> {
        __elems: [
            NonTrivial::with_val(0),
            NonTrivial::with_val(0 + 1),
            NonTrivial::with_val(0 + 2),
            NonTrivial::with_val(0 + 3),
            NonTrivial::with_val(0 + 4),
            NonTrivial::with_val(0 + 5),
            NonTrivial::with_val(0 + 6),
            NonTrivial::with_val(0 + 7),
            NonTrivial::with_val(0 + 8),
            NonTrivial::with_val(0 + 9),
            NonTrivial::with_val(0 + 10),
            NonTrivial::with_val(0 + 11),
            NonTrivial::with_val(0 + 12),
            NonTrivial::with_val(0 + 13),
            NonTrivial::with_val(0 + 14),
        ],
    };
}

pub unsafe fn make_non_trivial_array_impl_19(ret: *mut array<NonTrivial, 19>, s: integer_sequence_19<i32>) {
    *(&raw mut (*ret).__elems as *mut NonTrivial) = NonTrivial::with_val(0);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(1) = NonTrivial::with_val(0 + 1);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(2) = NonTrivial::with_val(0 + 2);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(3) = NonTrivial::with_val(0 + 3);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(4) = NonTrivial::with_val(0 + 4);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(5) = NonTrivial::with_val(0 + 5);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(6) = NonTrivial::with_val(0 + 6);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(7) = NonTrivial::with_val(0 + 7);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(8) = NonTrivial::with_val(0 + 8);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(9) = NonTrivial::with_val(0 + 9);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(10) = NonTrivial::with_val(0 + 10);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(11) = NonTrivial::with_val(0 + 11);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(12) = NonTrivial::with_val(0 + 12);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(13) = NonTrivial::with_val(0 + 13);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(14) = NonTrivial::with_val(0 + 14);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(15) = NonTrivial::with_val(0 + 15);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(16) = NonTrivial::with_val(0 + 16);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(17) = NonTrivial::with_val(0 + 17);
    *(&raw mut (*ret).__elems as *mut NonTrivial).add(18) = NonTrivial::with_val(0 + 18);
}

pub unsafe fn make_non_trivial_array_impl_3(ret: *mut array<NonTrivial, 3>, s: integer_sequence<i32>) {
    *ret = array::<NonTrivial, 3> {
        __elems: [NonTrivial::with_val(1000), NonTrivial::with_val(1000 + 1), NonTrivial::with_val(1000 + 2)],
    };
}

pub unsafe fn make_non_trivial_array_impl_4(ret: *mut array<NonTrivial, 4>, s: integer_sequence_4<i32>) {
    *ret = array::<NonTrivial, 4> {
        __elems: [
            NonTrivial::with_val(1000),
            NonTrivial::with_val(1000 + 1),
            NonTrivial::with_val(1000 + 2),
            NonTrivial::with_val(1000 + 3),
        ],
    };
}

pub unsafe fn make_non_trivial_array_impl_9(ret: *mut array<NonTrivial, 9>, s: integer_sequence_9<i32>) {
    *ret = array::<NonTrivial, 9> {
        __elems: [
            NonTrivial::with_val(0),
            NonTrivial::with_val(0 + 1),
            NonTrivial::with_val(0 + 2),
            NonTrivial::with_val(0 + 3),
            NonTrivial::with_val(0 + 4),
            NonTrivial::with_val(0 + 5),
            NonTrivial::with_val(0 + 6),
            NonTrivial::with_val(0 + 7),
            NonTrivial::with_val(0 + 8),
        ],
    };
}

#[inline]
pub unsafe fn make_non_trivial_array_10(ret: *mut array<NonTrivial, 10>) {
    make_non_trivial_array_impl_10(ret, rt::zeroed!(integer_sequence_10<i32>));
}

#[inline]
pub unsafe fn make_non_trivial_array_14(ret: *mut array<NonTrivial, 14>) {
    make_non_trivial_array_impl_14(ret, rt::zeroed!(integer_sequence_14));
}

#[inline]
pub unsafe fn make_non_trivial_array_15(ret: *mut array<NonTrivial, 15>) {
    make_non_trivial_array_impl_15(ret, rt::zeroed!(integer_sequence_15));
}

#[inline]
pub unsafe fn make_non_trivial_array_19(ret: *mut array<NonTrivial, 19>) {
    make_non_trivial_array_impl_19(ret, rt::zeroed!(integer_sequence_19<i32>));
}

#[inline]
pub unsafe fn make_non_trivial_array_3(ret: *mut array<NonTrivial, 3>) {
    make_non_trivial_array_impl_3(ret, rt::zeroed!(integer_sequence<i32>));
}

#[inline]
pub unsafe fn make_non_trivial_array_4(ret: *mut array<NonTrivial, 4>) {
    make_non_trivial_array_impl_4(ret, rt::zeroed!(integer_sequence_4<i32>));
}

#[inline]
pub unsafe fn make_non_trivial_array_9(ret: *mut array<NonTrivial, 9>) {
    make_non_trivial_array_impl_9(ret, rt::zeroed!(integer_sequence_9<i32>));
}

pub unsafe fn test_assign_non_trivial_0_() {
    let src_isize: i32 = 0;
    let trg_isize: i32 = 0;
    let mut arr_src = make_non_trivial_array();
    let mut arr_trg = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    SmallVector::assign_i32(trg, src);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"src.size()".as_ptr(),
            &0,
            &SmallVector::size(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1374,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_2!(&0, &SmallVector::capacity(src));
    expect_true_3!(true == SmallVector::empty(src));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.size()".as_ptr(),
            &0,
            &SmallVector::size(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1377,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_3!(&0, &SmallVector::capacity(trg));
    expect_le_4!(&0, &SmallVector::capacity(trg));
    expect_true_4!((src_isize == 0) == SmallVector::empty(trg));
    let mut i: i32 = 0;
    while i < src_isize {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"src[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(src, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"trg[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(trg, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"src_isize".as_ptr(),
            c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kCopyAssignment)".as_ptr(),
            &raw const src_isize,
            &NonTrivial::get_counter(CounterType::CopyConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"std::min(src_isize, trg_isize)".as_ptr(),
            c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
            min(&raw const src_isize, &raw const trg_isize),
            &NonTrivial::get_counter(CounterType::CopyAssignment),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1390,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"trg_isize".as_ptr(),
            c"ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)".as_ptr(),
            &raw const trg_isize,
            &NonTrivial::get_counter(CounterType::Destructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1393,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(&raw mut gtest_ar, c"ElementType::GetCounter(kAll)".as_ptr(), c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)".as_ptr(), &NonTrivial::get_counter(CounterType::ALL), &NonTrivial::get_counter(CounterType::CopyConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment)));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1397,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_assign_non_trivial_17_() {
    let src_isize: i32 = 0;
    let trg_isize: i32 = 17;
    let mut arr_src = make_non_trivial_array();
    rt::object!(array<NonTrivial, 17>, arr_trg = make_non_trivial_array_17::<1000>());
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of(arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    SmallVector::assign_i32(trg, src);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"src.size()".as_ptr(),
            &0,
            &SmallVector::size(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1374,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_2!(&0, &SmallVector::capacity(src));
    expect_true_3!(true == SmallVector::empty(src));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.size()".as_ptr(),
            &0,
            &SmallVector::size(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1377,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_3!(&0, &SmallVector::capacity(trg));
    expect_le_4!(&0, &SmallVector::capacity(trg));
    expect_true_4!((src_isize == 0) == SmallVector::empty(trg));
    let mut i: i32 = 0;
    while i < src_isize {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"src[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(src, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"trg[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(trg, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"src_isize".as_ptr(),
            c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kCopyAssignment)".as_ptr(),
            &raw const src_isize,
            &NonTrivial::get_counter(CounterType::CopyConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"std::min(src_isize, trg_isize)".as_ptr(),
            c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
            min(&raw const src_isize, &raw const trg_isize),
            &NonTrivial::get_counter(CounterType::CopyAssignment),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1390,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"trg_isize".as_ptr(),
            c"ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)".as_ptr(),
            &raw const trg_isize,
            &NonTrivial::get_counter(CounterType::Destructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1393,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(&raw mut gtest_ar, c"ElementType::GetCounter(kAll)".as_ptr(), c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)".as_ptr(), &NonTrivial::get_counter(CounterType::ALL), &NonTrivial::get_counter(CounterType::CopyConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment)));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1397,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_assign_non_trivial_17() {
    let src_isize: i32 = 17;
    let trg_isize: i32 = 0;
    rt::object!(array<NonTrivial, 17>, arr_src = make_non_trivial_array_17::<0>());
    let mut arr_trg = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of(arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    SmallVector::assign_i32(trg, src);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"src.size()".as_ptr(),
            &17,
            &SmallVector::size(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1374,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_2!(&0, &SmallVector::capacity(src));
    expect_true_3!(false == SmallVector::empty(src));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.size()".as_ptr(),
            &17,
            &SmallVector::size(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1377,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    expect_le_3!(&17, &SmallVector::capacity(trg));
    expect_le_4!(&0, &SmallVector::capacity(trg));
    expect_true_4!((src_isize == 0) == SmallVector::empty(trg));
    let mut i: i32 = 0;
    while i < src_isize {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"src[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(src, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"trg[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(trg, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"src_isize".as_ptr(),
            c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kCopyAssignment)".as_ptr(),
            &raw const src_isize,
            &NonTrivial::get_counter(CounterType::CopyConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1387,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"trg_isize".as_ptr(),
            c"ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)".as_ptr(),
            &raw const trg_isize,
            &NonTrivial::get_counter(CounterType::Destructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1393,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(&raw mut gtest_ar, c"ElementType::GetCounter(kAll)".as_ptr(), c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)".as_ptr(), &NonTrivial::get_counter(CounterType::ALL), &NonTrivial::get_counter(CounterType::CopyConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment)));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1397,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_move_assign_non_trivial_0_() {
    let src_isize: i32 = 0;
    let trg_isize: i32 = 0;
    let mut arr_src = make_non_trivial_array();
    let mut arr_trg = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    SmallVector::assign_move_i32::<{ INLINE_SIZE_0 }>(trg, src);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"src.size()".as_ptr(),
            &0,
            &SmallVector::size(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1438,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"src.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1439,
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
                assertion_result: AssertionResult::from_bool_2(SmallVector::empty(src)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    1440,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"src.empty()".as_ptr(),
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
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.size()".as_ptr(),
            &0,
            &SmallVector::size(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1441,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1442,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1443,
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
                assertion_result: AssertionResult::from_bool_2(true == SmallVector::empty(trg)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    1444,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(src_size == 0) == trg.empty()".as_ptr(),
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
    let mut i: i32 = 0;
    while i < src_isize {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"trg[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(trg, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"src_isize".as_ptr(),
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kMoveAssignment)".as_ptr(),
            &raw const src_isize,
            &NonTrivial::get_counter(CounterType::MoveConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1452,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"std::min(src_isize, trg_isize)".as_ptr(),
            c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
            min(&raw const src_isize, &raw const trg_isize),
            &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1454,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"std::max(src_isize, trg_isize)".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            max(&raw const src_isize, &raw const trg_isize),
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1456,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(&raw mut gtest_ar, c"ElementType::GetCounter(kAll)".as_ptr(), c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kMoveAssignment)".as_ptr(), &NonTrivial::get_counter(CounterType::ALL), &NonTrivial::get_counter(CounterType::MoveConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment)));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1465,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_move_assign_non_trivial_17_() {
    let src_isize: i32 = 0;
    let trg_isize: i32 = 17;
    let mut arr_src = make_non_trivial_array();
    rt::object!(array<NonTrivial, 17>, arr_trg = make_non_trivial_array_17::<1000>());
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of(arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    SmallVector::assign_move_i32::<{ INLINE_SIZE_0 }>(trg, src);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"src.size()".as_ptr(),
            &0,
            &SmallVector::size(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1438,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"src.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1439,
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
                assertion_result: AssertionResult::from_bool_2(SmallVector::empty(src)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    1440,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"src.empty()".as_ptr(),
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
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.size()".as_ptr(),
            &0,
            &SmallVector::size(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1441,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1442,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1443,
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
                assertion_result: AssertionResult::from_bool_2(true == SmallVector::empty(trg)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    1444,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(src_size == 0) == trg.empty()".as_ptr(),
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
    let mut i: i32 = 0;
    while i < src_isize {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"trg[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(trg, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"src_isize".as_ptr(),
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kMoveAssignment)".as_ptr(),
            &raw const src_isize,
            &NonTrivial::get_counter(CounterType::MoveConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1452,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"std::min(src_isize, trg_isize)".as_ptr(),
            c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
            min(&raw const src_isize, &raw const trg_isize),
            &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1454,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"std::max(src_isize, trg_isize)".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            max(&raw const src_isize, &raw const trg_isize),
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1456,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(&raw mut gtest_ar, c"ElementType::GetCounter(kAll)".as_ptr(), c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kMoveAssignment)".as_ptr(), &NonTrivial::get_counter(CounterType::ALL), &NonTrivial::get_counter(CounterType::MoveConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment)));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1465,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_move_assign_non_trivial_17() {
    let src_isize: i32 = 17;
    let trg_isize: i32 = 0;
    rt::object!(array<NonTrivial, 17>, arr_src = make_non_trivial_array_17::<0>());
    let mut arr_trg = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of(arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    SmallVector::assign_move_i32::<{ INLINE_SIZE_0 }>(trg, src);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"src.size()".as_ptr(),
            &0,
            &SmallVector::size(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1438,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"src.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(src),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1439,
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
                assertion_result: AssertionResult::from_bool_2(SmallVector::empty(src)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    1440,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"src.empty()".as_ptr(),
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
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.size()".as_ptr(),
            &17,
            &SmallVector::size(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1441,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"src_size".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &17,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1442,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"capacity".as_ptr(),
            c"trg.capacity()".as_ptr(),
            &0,
            &SmallVector::capacity(trg),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1443,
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
                assertion_result: AssertionResult::from_bool_2(false == SmallVector::empty(trg)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    1444,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"(src_size == 0) == trg.empty()".as_ptr(),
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
    let mut i: i32 = 0;
    while i < src_isize {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"trg[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(trg, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1446,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"0".as_ptr(),
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kMoveAssignment)".as_ptr(),
            &0,
            &NonTrivial::get_counter(CounterType::MoveConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1459,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"trg_isize".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            &raw const trg_isize,
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1460,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(&raw mut gtest_ar, c"ElementType::GetCounter(kAll)".as_ptr(), c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kMoveAssignment)".as_ptr(), &NonTrivial::get_counter(CounterType::ALL), &NonTrivial::get_counter(CounterType::MoveConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment)));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1465,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_iterators_non_trivial() {
    let isize_: i32 = 2;
    let mut arr = rt::room!(array<NonTrivial, 2>);
    make_non_trivial_array_2::<1>(&raw mut arr);
    let _arr = rt::guard(&raw mut arr);
    rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of(&raw mut arr)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Forward.
    let mut it = SmallVector::begin_mut(v);
    for i in 0..isize_ {
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_5(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"v.front()".as_ptr(),
                    it,
                    SmallVector::front(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            1504,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 2 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_5(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"v.back()".as_ptr(),
                    it,
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            1505,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v[i]".as_ptr(),
                it,
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1506,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v.at(i)".as_ptr(),
                it,
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1507,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"it->value()".as_ptr(),
                c"i + 1".as_ptr(),
                NonTrivial::value(it),
                &(i + 1),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1508,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        it = it.add(1);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"it".as_ptr(),
            c"v.end()".as_ptr(),
            &raw const it,
            &SmallVector::end_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1511,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut i: i32 = 2 - 1;
    while i >= 0 {
        it = it.sub(1);
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_5(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"v.front()".as_ptr(),
                    it,
                    SmallVector::front(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            1514,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 2 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_5(
                    &raw mut gtest_ar,
                    c"*it".as_ptr(),
                    c"v.back()".as_ptr(),
                    it,
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            1515,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v[i]".as_ptr(),
                it,
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1516,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"v.at(i)".as_ptr(),
                it,
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1517,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"it->value()".as_ptr(),
                c"i + 1".as_ptr(),
                NonTrivial::value(it),
                &i.wrapping_add(1),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1518,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i -= 1;
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"it".as_ptr(),
            c"v.begin()".as_ptr(),
            &raw const it,
            &SmallVector::begin_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1520,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"0".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &0,
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1522,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // Reverse.
    let mut rit = SmallVector::rbegin_mut(v);
    let mut i: i32 = 2 - 1;
    while i >= 0 {
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_5(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.front()".as_ptr(),
                    rit.deref(),
                    SmallVector::front(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            1528,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 2 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_5(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.back()".as_ptr(),
                    rit.deref(),
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            1529,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v[i]".as_ptr(),
                rit.deref(),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1530,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v.at(i)".as_ptr(),
                rit.deref(),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1531,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"rit->value()".as_ptr(),
                c"i + 1".as_ptr(),
                NonTrivial::value(rit.arrow_i32()),
                &i.wrapping_add(1),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1532,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        reverse_iterator::<*mut NonTrivial>::inc_2(&raw mut rit);
        i -= 1;
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"rit".as_ptr(),
            c"v.rend()".as_ptr(),
            &raw const rit,
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1535,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..isize_ {
        reverse_iterator::<*mut NonTrivial>::dec(&raw mut rit);
        if i == 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_5(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.front()".as_ptr(),
                    rit.deref(),
                    SmallVector::front(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            1538,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        if i == 2 - 1 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_5(
                    &raw mut gtest_ar,
                    c"*rit".as_ptr(),
                    c"v.back()".as_ptr(),
                    rit.deref(),
                    SmallVector::back_mut(v),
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
                            c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                            1539,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v[i]".as_ptr(),
                rit.deref(),
                SmallVector::index_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1540,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"*rit".as_ptr(),
                c"v.at(i)".as_ptr(),
                rit.deref(),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1541,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"rit->value()".as_ptr(),
                c"i + 1".as_ptr(),
                NonTrivial::value(rit.arrow_i32()),
                &(i + 1),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1542,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"rit".as_ptr(),
            c"v.rbegin()".as_ptr(),
            &raw const rit,
            &SmallVector::rbegin_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1544,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"0".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &0,
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1546,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    // For loops.
    let mut s: i32 = 0;
    for at_1 in rt::each(SmallVector::begin_mut(v), SmallVector::end_mut(v)) {
        rt::scoped!(NonTrivial, x = NonTrivial::new_copy(at_1));
        s = s.wrapping_add(*NonTrivial::value(&raw const x));
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"isize * (isize + 1) / 2".as_ptr(),
            c"s".as_ptr(),
            &(2 * 3 / 2),
            &raw const s,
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1552,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"ElementType::GetCounter(kCopyConstructor)".as_ptr(),
            &raw const isize_,
            &NonTrivial::get_counter(CounterType::CopyConstructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1554,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            &raw const isize_,
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1555,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2 * isize".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &(2 * 2),
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1556,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
    let mut s: i32 = 0;
    for x in rt::each(SmallVector::begin_mut(v), SmallVector::end_mut(v)) {
        s = s.wrapping_add(*NonTrivial::value(x));
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"isize * (isize + 1) / 2".as_ptr(),
            c"s".as_ptr(),
            &(2 * 3 / 2),
            &raw const s,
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1561,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"0".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &0,
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1563,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for x in rt::each(SmallVector::begin_mut(v), SmallVector::end_mut(v)) {
        NonTrivial::assign_move(x, &mut rt::scoped(NonTrivial::with_val((*NonTrivial::value(x)).wrapping_add(1000))).0);
    }
    for i in 0..isize_ {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1001".as_ptr(),
                c"v[i].value()".as_ptr(),
                &i.wrapping_add(1001),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1566,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"ElementType::GetCounter(kExplicitConstructor)".as_ptr(),
            &raw const isize_,
            &NonTrivial::get_counter(CounterType::ExplicitConstructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1568,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
            &raw const isize_,
            &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1569,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            &raw const isize_,
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1570,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"3 * isize".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &(3 * 2),
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1571,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
}

pub unsafe fn test_accessors_non_trivial() {
    let isize_: i32 = 2;
    let mut arr = rt::room!(array<NonTrivial, 2>);
    make_non_trivial_array_2::<1>(&raw mut arr);
    let _arr = rt::guard(&raw mut arr);
    rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of(&raw mut arr)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Front.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_5(
            &raw mut gtest_ar,
            c"v[0]".as_ptr(),
            c"v.front()".as_ptr(),
            SmallVector::index_mut(v, 0),
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1594,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1".as_ptr(),
            c"v.front().value()".as_ptr(),
            &1,
            NonTrivial::value(SmallVector::front(v)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1595,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        rt::temp!(t, NonTrivial);
        *t.p() = NonTrivial::with_val((*NonTrivial::value(SmallVector::front(v))).wrapping_add(1000));
        let a = t.live();
        NonTrivial::assign_move(SmallVector::front(v), a);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_5(
            &raw mut gtest_ar,
            c"v[0]".as_ptr(),
            c"v.front()".as_ptr(),
            SmallVector::index_mut(v, 0),
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1597,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1001".as_ptr(),
            c"v.front().value()".as_ptr(),
            &1001,
            NonTrivial::value(SmallVector::front(v)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1598,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        rt::temp!(t, NonTrivial);
        *t.p() = NonTrivial::with_val((*NonTrivial::value(SmallVector::front(v))).wrapping_sub(1000));
        let a = t.live();
        NonTrivial::assign_move(SmallVector::front(v), a);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_5(
            &raw mut gtest_ar,
            c"v[0]".as_ptr(),
            c"v.front()".as_ptr(),
            SmallVector::index_mut(v, 0),
            SmallVector::front(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1600,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1".as_ptr(),
            c"v.front().value()".as_ptr(),
            &1,
            NonTrivial::value(SmallVector::front(v)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1601,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2".as_ptr(),
            c"ElementType::GetCounter(kExplicitConstructor)".as_ptr(),
            &2,
            &NonTrivial::get_counter(CounterType::ExplicitConstructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1603,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2".as_ptr(),
            c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
            &2,
            &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1604,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            &2,
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1605,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"6".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &6,
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1606,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
    // Back.
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_5(
            &raw mut gtest_ar,
            c"v[size - 1]".as_ptr(),
            c"v.back()".as_ptr(),
            SmallVector::index_mut(v, 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1611,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back().value()".as_ptr(),
            &raw const isize_,
            NonTrivial::value(SmallVector::back_mut(v)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1612,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        rt::temp!(t, NonTrivial);
        *t.p() = NonTrivial::with_val((*NonTrivial::value(SmallVector::back_mut(v))).wrapping_add(1000));
        let a = t.live();
        NonTrivial::assign_move(SmallVector::back_mut(v), a);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_5(
            &raw mut gtest_ar,
            c"v[size - 1]".as_ptr(),
            c"v.back()".as_ptr(),
            SmallVector::index_mut(v, 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1614,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000 + isize".as_ptr(),
            c"v.back().value()".as_ptr(),
            &(1000 + 2),
            NonTrivial::value(SmallVector::back_mut(v)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1615,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        rt::temp!(t, NonTrivial);
        *t.p() = NonTrivial::with_val((*NonTrivial::value(SmallVector::back_mut(v))).wrapping_sub(1000));
        let a = t.live();
        NonTrivial::assign_move(SmallVector::back_mut(v), a);
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_5(
            &raw mut gtest_ar,
            c"v[size - 1]".as_ptr(),
            c"v.back()".as_ptr(),
            SmallVector::index_mut(v, 2 - 1),
            SmallVector::back_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1617,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"v.back().value()".as_ptr(),
            &raw const isize_,
            NonTrivial::value(SmallVector::back_mut(v)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1618,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2".as_ptr(),
            c"ElementType::GetCounter(kExplicitConstructor)".as_ptr(),
            &2,
            &NonTrivial::get_counter(CounterType::ExplicitConstructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1620,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2".as_ptr(),
            c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
            &2,
            &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1621,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            &2,
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1622,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"6".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &6,
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1623,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
    // At, operator[].
    for i in 0..isize_ {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"v[i]".as_ptr(),
                c"v.at(i)".as_ptr(),
                SmallVector::index_mut(v, i as usize),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1629,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v.at(i).value()".as_ptr(),
                &(i + 1),
                NonTrivial::value(SmallVector::at_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1630,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, NonTrivial);
            *t.p() = NonTrivial::with_val((*NonTrivial::value(SmallVector::at_mut(v, i as usize))).wrapping_add(1000));
            let a = t.live();
            NonTrivial::assign_move(SmallVector::at_mut(v, i as usize), a);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"v[i]".as_ptr(),
                c"v.at(i)".as_ptr(),
                SmallVector::index_mut(v, i as usize),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1632,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1001".as_ptr(),
                c"v.at(i).value()".as_ptr(),
                &i.wrapping_add(1001),
                NonTrivial::value(SmallVector::at_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1633,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::temp!(t, NonTrivial);
            *t.p() = NonTrivial::with_val((*NonTrivial::value(SmallVector::at_mut(v, i as usize))).wrapping_sub(1000));
            let a = t.live();
            NonTrivial::assign_move(SmallVector::at_mut(v, i as usize), a);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_5(
                &raw mut gtest_ar,
                c"v[i]".as_ptr(),
                c"v.at(i)".as_ptr(),
                SmallVector::index_mut(v, i as usize),
                SmallVector::at_mut(v, i as usize),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1635,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v.at(i).value()".as_ptr(),
                &(i + 1),
                NonTrivial::value(SmallVector::at_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1636,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2 * isize".as_ptr(),
            c"ElementType::GetCounter(kExplicitConstructor)".as_ptr(),
            &(2 * 2),
            &NonTrivial::get_counter(CounterType::ExplicitConstructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1639,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2 * isize".as_ptr(),
            c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
            &(2 * 2),
            &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1640,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"2 * isize".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            &(2 * 2),
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1641,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"6 * isize".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &(6 * 2),
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1642,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_insert_simple_non_trivial() {
    let isize_: i32 = 0;
    let ipos: i32 = 0;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = SmallVector::capacity(v);
    NonTrivial::reset_counters();
    SmallVector::insert_i32(v, SmallVector::begin_mut(v).add(0), &rt::scoped(NonTrivial::with_val(1000)).0);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + 1".as_ptr(),
            c"v.size()".as_ptr(),
            &1,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1811,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + 1".as_ptr(),
            c"v.capacity()".as_ptr(),
            &1,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1812,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &(i + 1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1813,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"1000".as_ptr(),
            c"v[pos].value()".as_ptr(),
            &1000,
            NonTrivial::value(SmallVector::index_mut(v, 0)),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1814,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut i: i32 = 0 + 1;
    while i < 0 + 1 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i".as_ptr(),
                c"v[i].value()".as_ptr(),
                &raw const i,
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    if 0 + 1 <= real_capacity {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kDefaultConstructor)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::DefaultConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1818,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kExplicitConstructor)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::ExplicitConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1819,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::CopyAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1820,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos".as_ptr(),
                c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
                &(0 - 0),
                &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1821,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kDestructor)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::Destructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1822,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos + 4".as_ptr(),
                c"ElementType::GetCounter(kAll)".as_ptr(),
                &(0 - 0 + 4),
                &NonTrivial::get_counter(CounterType::ALL),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1823,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    } else {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kDefaultConstructor)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::DefaultConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1825,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kExplicitConstructor)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::ExplicitConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1826,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"isize".as_ptr(),
                c"ElementType::GetCounter(kMoveConstructor)".as_ptr(),
                &raw const isize_,
                &NonTrivial::get_counter(CounterType::MoveConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1827,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::CopyAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1828,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos".as_ptr(),
                c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
                &(0 - 0),
                &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1829,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"isize + 1".as_ptr(),
                c"ElementType::GetCounter(kDestructor)".as_ptr(),
                &isize_.wrapping_add(1),
                &NonTrivial::get_counter(CounterType::Destructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1830,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"3 * isize - ipos + 4".as_ptr(),
                c"ElementType::GetCounter(kAll)".as_ptr(),
                &(3 * 0 - 0 + 4),
                &NonTrivial::get_counter(CounterType::ALL),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1831,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_insert_multiple_non_trivial() {
    let isize_: i32 = 0;
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = SmallVector::capacity(v);
    NonTrivial::reset_counters();
    SmallVector::insert_usize_i32(v, SmallVector::begin_mut(v).add(0), 2, &rt::scoped(NonTrivial::with_val(1000)).0);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.size()".as_ptr(),
            &(0 + 2),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1868,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.capacity()".as_ptr(),
            &(0 + 2),
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1869,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &(i + 1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in ipos..0 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000".as_ptr(),
                c"v[i].value()".as_ptr(),
                &1000,
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in 0 + 2..0i32 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i - iadded + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &i.wrapping_sub(iadded).wrapping_add(1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1873,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    if 0 + 2 <= real_capacity {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kDefaultConstructor)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::DefaultConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1877,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kExplicitConstructor)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::ExplicitConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1878,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::CopyAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1879,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos".as_ptr(),
                c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
                &(0 - 0),
                &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1880,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kDestructor)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::Destructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1881,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos + 2 * iadded + 2".as_ptr(),
                c"ElementType::GetCounter(kAll)".as_ptr(),
                &(0 - 0 + 2 * 2 + 2),
                &NonTrivial::get_counter(CounterType::ALL),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1882,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    } else {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kDefaultConstructor)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::DefaultConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1884,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"ElementType::GetCounter(kExplicitConstructor)".as_ptr(),
                &1,
                &NonTrivial::get_counter(CounterType::ExplicitConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1885,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"isize".as_ptr(),
                c"ElementType::GetCounter(kMoveConstructor)".as_ptr(),
                &raw const isize_,
                &NonTrivial::get_counter(CounterType::MoveConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1886,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::CopyAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1887,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos".as_ptr(),
                c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
                &(0 - 0),
                &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1888,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"isize + 1".as_ptr(),
                c"ElementType::GetCounter(kDestructor)".as_ptr(),
                &isize_.wrapping_add(1),
                &NonTrivial::get_counter(CounterType::Destructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1889,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"3 * isize - ipos + 2 * iadded + 2".as_ptr(),
                c"ElementType::GetCounter(kAll)".as_ptr(),
                &(3 * 0 - 0 + 2 * 2 + 2),
                &NonTrivial::get_counter(CounterType::ALL),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1890,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_insert_list_non_trivial() {
    let isize_: i32 = 0;
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = SmallVector::capacity(v);
    rt::temp!(t, [NonTrivial; 2]);
    *t.p() = [NonTrivial::with_val(1000), NonTrivial::with_val(1001)];
    let v2 = initializer_list::<NonTrivial>::of(t.live());
    rt::temp!(t_2, [NonTrivial; 3]);
    *t_2.p() = [NonTrivial::with_val(1000), NonTrivial::with_val(1001), NonTrivial::with_val(1002)];
    let v3 = initializer_list::<NonTrivial>::of(t_2.live());
    rt::temp!(t_3, [NonTrivial; 4]);
    *t_3.p() = [
        NonTrivial::with_val(1000),
        NonTrivial::with_val(1001),
        NonTrivial::with_val(1002),
        NonTrivial::with_val(1003),
    ];
    let v4 = initializer_list::<NonTrivial>::of(t_3.live());
    NonTrivial::reset_counters();
    match 2usize {
        2 => {
            SmallVector::insert_as_i32(v, SmallVector::begin_mut(v).add(0), v2);
        }
        3 => {
            SmallVector::insert_as_i32(v, SmallVector::begin_mut(v).add(0), v3);
        }
        4 => {
            SmallVector::insert_as_i32(v, SmallVector::begin_mut(v).add(0), v4);
        }
        _ => {
            unreachable!();
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.size()".as_ptr(),
            &(0 + 2),
            &SmallVector::size(v),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_4, Message);
                rt::temp!(t_5, AssertHelper);
                Message::construct(t_4.p());
                let a = t_4.live() as *const Message;
                AssertHelper::construct(
                    t_5.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1950,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_5.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.capacity()".as_ptr(),
            &(0 + 2),
            &SmallVector::capacity(v),
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_4, Message);
                rt::temp!(t_5, AssertHelper);
                Message::construct(t_4.p());
                let a = t_4.live() as *const Message;
                AssertHelper::construct(
                    t_5.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    1951,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_5.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &(i + 1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1952,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
    }
    for i in ipos..0 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000 + i - ipos".as_ptr(),
                c"v[i].value()".as_ptr(),
                &1000i32.wrapping_add(i).wrapping_sub(ipos),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1954,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
    }
    for i in 0 + 2..0i32 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i - iadded + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &i.wrapping_sub(iadded).wrapping_add(1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1957,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
    }
    if 0 + 2 <= real_capacity {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kDefaultConstructor)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::DefaultConstructor),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1961,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::CopyAssignment),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1962,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos".as_ptr(),
                c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
                &(0 - 0),
                &NonTrivial::get_counter(CounterType::MoveAssignment),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1963,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos + 2 * iadded".as_ptr(),
                c"ElementType::GetCounter(kAll)".as_ptr(),
                &(0 - 0 + 2 * 2),
                &NonTrivial::get_counter(CounterType::ALL),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1964,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
    } else {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kDefaultConstructor)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::DefaultConstructor),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1966,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"isize".as_ptr(),
                c"ElementType::GetCounter(kMoveConstructor)".as_ptr(),
                &raw const isize_,
                &NonTrivial::get_counter(CounterType::MoveConstructor),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1967,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::CopyAssignment),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1968,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos".as_ptr(),
                c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
                &(0 - 0),
                &NonTrivial::get_counter(CounterType::MoveAssignment),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1969,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"isize".as_ptr(),
                c"ElementType::GetCounter(kDestructor)".as_ptr(),
                &raw const isize_,
                &NonTrivial::get_counter(CounterType::Destructor),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1970,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"3 * isize - ipos + 2 * iadded".as_ptr(),
                c"ElementType::GetCounter(kAll)".as_ptr(),
                &(3 * 0 - 0 + 2 * 2),
                &NonTrivial::get_counter(CounterType::ALL),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::construct(t_4.p());
                    let a = t_4.live() as *const Message;
                    AssertHelper::construct(
                        t_5.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        1971,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_5.live(), a);
                }
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_insert_iter_non_trivial() {
    let isize_: i32 = 0;
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = SmallVector::capacity(v);
    let mut append = rt::room!(array<NonTrivial, 2>);
    make_non_trivial_array_2::<1000>(&raw mut append);
    let _append = rt::guard(&raw mut append);
    NonTrivial::reset_counters();
    SmallVector::insert_with_end_i32(
        v,
        SmallVector::begin_mut(v).add(0),
        array::begin_mut(&raw mut append),
        array::end_mut(&raw mut append),
    );
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.size()".as_ptr(),
            &(0 + 2),
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2015,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_le_usize(
            &raw mut gtest_ar,
            c"size + added".as_ptr(),
            c"v.capacity()".as_ptr(),
            &(0 + 2),
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2016,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &(i + 1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2017,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in ipos..0 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"1000 + i - ipos".as_ptr(),
                c"v[i].value()".as_ptr(),
                &1000i32.wrapping_add(i).wrapping_sub(ipos),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2019,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    for i in 0 + 2..0i32 + 2 {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i - iadded + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &i.wrapping_sub(iadded).wrapping_add(1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2022,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    if 0 + 2 <= real_capacity {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kDefaultConstructor)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::DefaultConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2026,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::CopyAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2027,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos".as_ptr(),
                c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
                &(0 - 0),
                &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2028,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos + 2 * iadded".as_ptr(),
                c"ElementType::GetCounter(kAll)".as_ptr(),
                &(0 - 0 + 2 * 2),
                &NonTrivial::get_counter(CounterType::ALL),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2029,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    } else {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kDefaultConstructor)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::DefaultConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2031,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"isize".as_ptr(),
                c"ElementType::GetCounter(kMoveConstructor)".as_ptr(),
                &raw const isize_,
                &NonTrivial::get_counter(CounterType::MoveConstructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2032,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"iadded".as_ptr(),
                c"ElementType::GetCounter(kCopyAssignment)".as_ptr(),
                &raw const iadded,
                &NonTrivial::get_counter(CounterType::CopyAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2033,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"isize - ipos".as_ptr(),
                c"ElementType::GetCounter(kMoveAssignment)".as_ptr(),
                &(0 - 0),
                &NonTrivial::get_counter(CounterType::MoveAssignment),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2034,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"isize".as_ptr(),
                c"ElementType::GetCounter(kDestructor)".as_ptr(),
                &raw const isize_,
                &NonTrivial::get_counter(CounterType::Destructor),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2035,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, _>(
                &raw mut gtest_ar,
                c"3 * isize - ipos + 2 * iadded".as_ptr(),
                c"ElementType::GetCounter(kAll)".as_ptr(),
                &(3 * 0 - 0 + 2 * 2),
                &NonTrivial::get_counter(CounterType::ALL),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2036,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_erase_non_trivial() {
    let ipos: i32 = 0;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = SmallVector::capacity(v);
    NonTrivial::reset_counters();
    SmallVector::<NonTrivial, 0, i8>::erase_erase_start(v, SmallVector::begin_mut(v).add(0), SmallVector::end_mut(v));
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"pos".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2078,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2079,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..ipos {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &(i + 1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2080,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"isize - ipos".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            &(0 - 0),
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2082,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"isize - ipos".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &(0 - 0),
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2083,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_clear_non_trivial() {
    let isize_: i32 = 0;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = SmallVector::capacity(v);
    NonTrivial::reset_counters();
    SmallVector::clear_2(v);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"0UL".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2308,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2309,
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
                assertion_result: AssertionResult::from_bool_2(SmallVector::empty(v)),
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
                    string_view::of(c"../../test/unittests/base/small-vector-unittest.cc"),
                    2310,
                    string::to_basic_string_view({
                        get_bool_assertion_failure_message(
                            t_2.p(),
                            &raw const gtest_are_.assertion_result,
                            c"v.empty()".as_ptr(),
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
        EqHelper::compare(
            &raw mut gtest_ar,
            c"v.begin()".as_ptr(),
            c"v.end()".as_ptr(),
            &SmallVector::begin_mut(v),
            &SmallVector::end_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2311,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare_reverse_iterator(
            &raw mut gtest_ar,
            c"v.rbegin()".as_ptr(),
            c"v.rend()".as_ptr(),
            &SmallVector::rbegin_mut(v),
            &SmallVector::rend_mut(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2312,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"ElementType::GetCounter(kDestructor)".as_ptr(),
            &raw const isize_,
            &NonTrivial::get_counter(CounterType::Destructor),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2314,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"isize".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &raw const isize_,
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2315,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_no_assign() {
    let isize_: i32 = 0;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::<NonTrivial, *const NonTrivial>::from_value(vector_of_array_ref_2(&raw mut arr)), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = SmallVector::capacity(v);
    NonTrivial::reset_counters();
    copy_assign(v, v);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2351,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2352,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..isize_ {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &(i + 1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2353,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"0".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &0,
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2355,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
    move_assign::<_, _, { INLINE_SIZE_0 }>(v, v);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<usize, _>(
            &raw mut gtest_ar,
            c"size".as_ptr(),
            c"v.size()".as_ptr(),
            &0,
            &SmallVector::size(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2360,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare(
            &raw mut gtest_ar,
            c"real_capacity".as_ptr(),
            c"v.capacity()".as_ptr(),
            &raw const real_capacity,
            &SmallVector::capacity(v),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2361,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    for i in 0..isize_ {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare(
                &raw mut gtest_ar,
                c"i + 1".as_ptr(),
                c"v[i].value()".as_ptr(),
                &(i + 1),
                NonTrivial::value(SmallVector::index_mut(v, i as usize)),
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
                        c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                        2362,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::compare::<i32, _>(
            &raw mut gtest_ar,
            c"0".as_ptr(),
            c"ElementType::GetCounter(kAll)".as_ptr(),
            &0,
            &NonTrivial::get_counter(CounterType::ALL),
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
                    c"../../test/unittests/base/small-vector-unittest.cc".as_ptr(),
                    2364,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    NonTrivial::reset_counters();
}
