// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/small-vector-unittest.cc

use crate::lib::algorithm::{max, min};
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::utility::{
    integer_sequence, integer_sequence_10, integer_sequence_19, integer_sequence_2, integer_sequence_3,
    integer_sequence_4, integer_sequence_5, integer_sequence_7, integer_sequence_9,
};
use crate::lib::vector::vector;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::{vector_of_3, vector_of_array};
use crate::src::copies::base::small_vector::INLINE_SIZE_10;
use crate::test_::unittests::base::small_vector_unittest::{
    CounterType, copy_assign, make_int_list, make_non_trivial_array, make_non_trivial_array_17,
    make_non_trivial_array_2, move_assign,
};
use crate::test_::unittests::copies::lib::utility::{integer_sequence_14, integer_sequence_15, integer_sequence_17};
use crate::test_::unittests::copies::src::base::small_vector::INLINE_SIZE_0;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, expect_eq, expect_eq_2, expect_eq_4, expect_eq_6, expect_le, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn make_int_list_impl_0_(s: integer_sequence<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_0_.p()
}

pub unsafe fn make_int_list_impl_1000_(s: integer_sequence<i32>) -> initializer_list<i32> {
    *MAKE_INT_LIST_IMPL_RESULT_1000_.p()
}

pub unsafe fn make_int_list_impl_1_(s: integer_sequence<i32>) -> initializer_list<i32> {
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

pub unsafe fn make_int_list_impl_3(s: integer_sequence_3<i32>) -> initializer_list<i32> {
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
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_3__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_9: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_9_VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_1007_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_1007__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_4: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_4_VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_17_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_17__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_15: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_15_VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_18_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_18__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_14: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_14_VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_1002_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_1002__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_7_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_7__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_19: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_19_VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_3: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_3_VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_5_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_5__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_1017_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_1017__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_10: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_10_VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_1005_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_1005__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_8_: rt::Global<initializer_list<i32>> =
    rt::Global::new(initializer_list::<i32>::of(MAKE_INT_LIST_IMPL_RESULT_8__VALUE.p().raw()));

pub static MAKE_INT_LIST_IMPL_RESULT_0_: rt::Global<initializer_list<i32>> = rt::Global::zeroed();

pub static MAKE_INT_LIST_IMPL_RESULT_1000_: rt::Global<initializer_list<i32>> = rt::Global::zeroed();

pub static MAKE_INT_LIST_IMPL_RESULT_1_: rt::Global<initializer_list<i32>> = rt::Global::zeroed();

#[inline]
pub unsafe fn make_int_list_1000_() -> initializer_list<i32> {
    make_int_list_impl_1000_(rt::zeroed!(integer_sequence<i32>))
}

#[inline]
pub unsafe fn make_int_list_1_() -> initializer_list<i32> { make_int_list_impl_1_(rt::zeroed!(integer_sequence<i32>)) }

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
    trg.assign(src);
    expect_eq!(
        Ptr::to(&mut 7),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"src_size",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        205
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        206
    );
    expect_true!(
        false == src.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == src.empty()",
        207
    );
    expect_eq!(
        Ptr::to(&mut 7),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        208
    );
    expect_le!(
        Ptr::to(&mut 7),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        209
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        210
    );
    expect_true!(
        false == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        211
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"src[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                213
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                214
            );
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn test_move_assign_trivial() {
    let src_isize: i32 = 7;
    rt::object!(SmallVector<i32, 0, i8>, src = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list::<integer_sequence_7<i32>>(), rt::zeroed!(allocator<i32>)));
    rt::object!(SmallVector<i32, 0, i8>, trg = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_5(), rt::zeroed!(allocator<i32>)));
    trg.assign_move(src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"0UL",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        247
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        usize,
        usize,
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        248
    );
    expect_true!(src.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"src.empty()", 249);
    expect_eq!(
        Ptr::to(&mut 7),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        250
    );
    expect_le!(
        Ptr::to(&mut 7),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        251
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        252
    );
    expect_true!(
        false == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        253
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"trg[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                255
            );
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn test_iterators_trivial_17() {
    let isize_: i32 = 17;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    // Forward.
    {
        let mut it = v.begin_mut();
        for i in 0..isize_ {
            if i == 0 {
                expect_eq_2!(
                    it,
                    v.front(),
                    i32,
                    i32,
                    c"*it",
                    c"v.front()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    348
                );
            }
            if i == 17 - 1 {
                expect_eq_2!(
                    it,
                    v.back_mut(),
                    i32,
                    i32,
                    c"*it",
                    c"v.back()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    349
                );
            }
            expect_eq!(
                it,
                v.index_mut(i as usize),
                i32,
                i32,
                c"*it",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                350
            );
            expect_eq!(
                it,
                v.at_mut(i as usize),
                i32,
                i32,
                c"*it",
                c"v.at(i)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                351
            );
            expect_eq!(
                it,
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"*it",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                352
            );
            it = it.add(1);
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"it".p(), c"v.end()".p(), it.p(), Ptr::to(&mut v.end_mut())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        355,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut i: i32 = 17 - 1;
        while i >= 0 {
            {
                it = it.sub(1);
                if i == 0 {
                    expect_eq_2!(
                        it,
                        v.front(),
                        i32,
                        i32,
                        c"*it",
                        c"v.front()",
                        c"../../test/unittests/base/small-vector-unittest.cc",
                        358
                    );
                }
                if i == 17 - 1 {
                    expect_eq_2!(
                        it,
                        v.back_mut(),
                        i32,
                        i32,
                        c"*it",
                        c"v.back()",
                        c"../../test/unittests/base/small-vector-unittest.cc",
                        359
                    );
                }
                expect_eq!(
                    it,
                    v.index_mut(i as usize),
                    i32,
                    i32,
                    c"*it",
                    c"v[i]",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    360
                );
                expect_eq!(
                    it,
                    v.at_mut(i as usize),
                    i32,
                    i32,
                    c"*it",
                    c"v.at(i)",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    361
                );
                expect_eq_2!(
                    it,
                    Ptr::to(&mut i.wrapping_add(1)),
                    i32,
                    i32,
                    c"*it",
                    c"i + 1",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    362
                );
            }
            i -= 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"it".p(), c"v.begin()".p(), it.p(), Ptr::to(&mut v.begin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    364,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Reverse.
    {
        let rit = v.rbegin_mut();
        let mut i: i32 = 17 - 1;
        while i >= 0 {
            if i == 0 {
                expect_eq_2!(
                    rit.deref(),
                    v.front(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.front()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    371
                );
            }
            if i == 17 - 1 {
                expect_eq_2!(
                    rit.deref(),
                    v.back_mut(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.back()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    372
                );
            }
            expect_eq!(
                rit.deref(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                373
            );
            expect_eq!(
                rit.deref(),
                v.at_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v.at(i)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                374
            );
            expect_eq!(
                rit.deref(),
                Ptr::to(&mut i.wrapping_add(1)),
                i32,
                i32,
                c"*rit",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                375
            );
            rit.inc();
            i -= 1;
        }
        expect_eq_6!(rit.p(), Ptr::to(&mut v.rend_mut()), i32, 378);
        for i in 0..isize_ {
            rit.dec();
            if i == 0 {
                expect_eq_2!(
                    rit.deref(),
                    v.front(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.front()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    381
                );
            }
            if i == 17 - 1 {
                expect_eq_2!(
                    rit.deref(),
                    v.back_mut(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.back()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    382
                );
            }
            expect_eq!(
                rit.deref(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                383
            );
            expect_eq!(
                rit.deref(),
                v.at_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v.at(i)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                384
            );
            expect_eq_2!(
                rit.deref(),
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"*rit",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                385
            );
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"rit".p(), c"v.rbegin()".p(), rit.p(), Ptr::to(&mut v.rbegin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    387,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // For loops.
    let mut s: i32 = 0;
    for x in rt::values(v.begin_mut(), v.end_mut()) {
        s = s.wrapping_add(x);
    }
    expect_eq!(
        Ptr::to(&mut (17 * 18 / 2)),
        s.p(),
        i32,
        i32,
        c"isize * (isize + 1) / 2",
        c"s",
        c"../../test/unittests/base/small-vector-unittest.cc",
        394
    );
    s = 0;
    for x in rt::each(v.begin_mut(), v.end_mut()) {
        s = s.wrapping_add(*x);
    }
    expect_eq!(
        Ptr::to(&mut (17 * 18 / 2)),
        s.p(),
        i32,
        i32,
        c"isize * (isize + 1) / 2",
        c"s",
        c"../../test/unittests/base/small-vector-unittest.cc",
        397
    );
    for x in rt::each(v.begin_mut(), v.end_mut()) {
        *x.m() = (*x).wrapping_add(1000);
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1001",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            399
        );
    }
}

pub unsafe fn test_iterators_trivial_2() {
    let isize_: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_2<i32>>(), rt::zeroed!(allocator<i32>)));
    // Forward.
    {
        let mut it = v.begin_mut();
        for i in 0..isize_ {
            if i == 0 {
                expect_eq_2!(
                    it,
                    v.front(),
                    i32,
                    i32,
                    c"*it",
                    c"v.front()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    348
                );
            }
            if i == 2 - 1 {
                expect_eq_2!(
                    it,
                    v.back_mut(),
                    i32,
                    i32,
                    c"*it",
                    c"v.back()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    349
                );
            }
            expect_eq!(
                it,
                v.index_mut(i as usize),
                i32,
                i32,
                c"*it",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                350
            );
            expect_eq!(
                it,
                v.at_mut(i as usize),
                i32,
                i32,
                c"*it",
                c"v.at(i)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                351
            );
            expect_eq!(
                it,
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"*it",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                352
            );
            it = it.add(1);
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"it".p(), c"v.end()".p(), it.p(), Ptr::to(&mut v.end_mut())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        355,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut i: i32 = 2 - 1;
        while i >= 0 {
            {
                it = it.sub(1);
                if i == 0 {
                    expect_eq_2!(
                        it,
                        v.front(),
                        i32,
                        i32,
                        c"*it",
                        c"v.front()",
                        c"../../test/unittests/base/small-vector-unittest.cc",
                        358
                    );
                }
                if i == 2 - 1 {
                    expect_eq_2!(
                        it,
                        v.back_mut(),
                        i32,
                        i32,
                        c"*it",
                        c"v.back()",
                        c"../../test/unittests/base/small-vector-unittest.cc",
                        359
                    );
                }
                expect_eq!(
                    it,
                    v.index_mut(i as usize),
                    i32,
                    i32,
                    c"*it",
                    c"v[i]",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    360
                );
                expect_eq!(
                    it,
                    v.at_mut(i as usize),
                    i32,
                    i32,
                    c"*it",
                    c"v.at(i)",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    361
                );
                expect_eq_2!(
                    it,
                    Ptr::to(&mut i.wrapping_add(1)),
                    i32,
                    i32,
                    c"*it",
                    c"i + 1",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    362
                );
            }
            i -= 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"it".p(), c"v.begin()".p(), it.p(), Ptr::to(&mut v.begin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    364,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Reverse.
    {
        let rit = v.rbegin_mut();
        let mut i: i32 = 2 - 1;
        while i >= 0 {
            if i == 0 {
                expect_eq_2!(
                    rit.deref(),
                    v.front(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.front()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    371
                );
            }
            if i == 2 - 1 {
                expect_eq_2!(
                    rit.deref(),
                    v.back_mut(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.back()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    372
                );
            }
            expect_eq!(
                rit.deref(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                373
            );
            expect_eq!(
                rit.deref(),
                v.at_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v.at(i)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                374
            );
            expect_eq!(
                rit.deref(),
                Ptr::to(&mut i.wrapping_add(1)),
                i32,
                i32,
                c"*rit",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                375
            );
            rit.inc();
            i -= 1;
        }
        expect_eq_6!(rit.p(), Ptr::to(&mut v.rend_mut()), i32, 378);
        for i in 0..isize_ {
            rit.dec();
            if i == 0 {
                expect_eq_2!(
                    rit.deref(),
                    v.front(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.front()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    381
                );
            }
            if i == 2 - 1 {
                expect_eq_2!(
                    rit.deref(),
                    v.back_mut(),
                    i32,
                    i32,
                    c"*rit",
                    c"v.back()",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    382
                );
            }
            expect_eq!(
                rit.deref(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                383
            );
            expect_eq!(
                rit.deref(),
                v.at_mut(i as usize),
                i32,
                i32,
                c"*rit",
                c"v.at(i)",
                c"../../test/unittests/base/small-vector-unittest.cc",
                384
            );
            expect_eq_2!(
                rit.deref(),
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"*rit",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                385
            );
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"rit".p(), c"v.rbegin()".p(), rit.p(), Ptr::to(&mut v.rbegin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    387,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // For loops.
    let mut s: i32 = 0;
    for x in rt::values(v.begin_mut(), v.end_mut()) {
        s = s.wrapping_add(x);
    }
    expect_eq!(
        Ptr::to(&mut (2 * 3 / 2)),
        s.p(),
        i32,
        i32,
        c"isize * (isize + 1) / 2",
        c"s",
        c"../../test/unittests/base/small-vector-unittest.cc",
        394
    );
    s = 0;
    for x in rt::each(v.begin_mut(), v.end_mut()) {
        s = s.wrapping_add(*x);
    }
    expect_eq!(
        Ptr::to(&mut (2 * 3 / 2)),
        s.p(),
        i32,
        i32,
        c"isize * (isize + 1) / 2",
        c"s",
        c"../../test/unittests/base/small-vector-unittest.cc",
        397
    );
    for x in rt::each(v.begin_mut(), v.end_mut()) {
        *x.m() = (*x).wrapping_add(1000);
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1001",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            399
        );
    }
}

pub unsafe fn test_accessors_trivial_17() {
    let isize_: i32 = 17;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    // Front.
    {
        expect_eq!(
            v.index_mut(0),
            v.front(),
            i32,
            i32,
            c"v[0]",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            421
        );
        expect_eq!(
            Ptr::to(&mut 1),
            v.front(),
            i32,
            i32,
            c"1",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            422
        );
        let p = v.front();
        *p.m() = (*p).wrapping_add(1000);
        expect_eq!(
            v.index_mut(0),
            v.front(),
            i32,
            i32,
            c"v[0]",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            424
        );
        expect_eq!(
            Ptr::to(&mut 1001),
            v.front(),
            i32,
            i32,
            c"1001",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            425
        );
        let p_2 = v.front();
        *p_2.m() = (*p_2).wrapping_sub(1000);
        expect_eq!(
            v.index_mut(0),
            v.front(),
            i32,
            i32,
            c"v[0]",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            427
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            v.front(),
            i32,
            i32,
            c"1",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            428
        );
    }
    // Back.
    {
        expect_eq!(
            v.index_mut(17 - 1),
            v.back_mut(),
            i32,
            i32,
            c"v[size - 1]",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            433
        );
        expect_eq!(
            isize_.p(),
            v.back_mut(),
            i32,
            i32,
            c"isize",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            434
        );
        let p = v.back_mut();
        *p.m() = (*p).wrapping_add(1000);
        expect_eq!(
            v.index_mut(17 - 1),
            v.back_mut(),
            i32,
            i32,
            c"v[size - 1]",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            436
        );
        expect_eq!(
            Ptr::to(&mut (1000 + 17)),
            v.back_mut(),
            i32,
            i32,
            c"1000 + isize",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            437
        );
        let p_2 = v.back_mut();
        *p_2.m() = (*p_2).wrapping_sub(1000);
        expect_eq!(
            v.index_mut(17 - 1),
            v.back_mut(),
            i32,
            i32,
            c"v[size - 1]",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            439
        );
        expect_eq_2!(
            isize_.p(),
            v.back_mut(),
            i32,
            i32,
            c"isize",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            440
        );
    }
    // At, operator[].
    for i in 0..isize_ {
        expect_eq!(
            v.index_mut(i as usize),
            v.at_mut(i as usize),
            i32,
            i32,
            c"v[i]",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            446
        );
        expect_eq!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            447
        );
        let p = v.at_mut(i as usize);
        *p.m() = (*p).wrapping_add(1000);
        expect_eq!(
            v.index_mut(i as usize),
            v.at_mut(i as usize),
            i32,
            i32,
            c"v[i]",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            449
        );
        expect_eq!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.at_mut(i as usize),
            i32,
            i32,
            c"i + 1001",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            450
        );
        let p_2 = v.at_mut(i as usize);
        *p_2.m() = (*p_2).wrapping_sub(1000);
        expect_eq!(
            v.index_mut(i as usize),
            v.at_mut(i as usize),
            i32,
            i32,
            c"v[i]",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            452
        );
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            453
        );
    }
}

pub unsafe fn test_accessors_trivial_2() {
    let isize_: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_2<i32>>(), rt::zeroed!(allocator<i32>)));
    // Front.
    {
        expect_eq!(
            v.index_mut(0),
            v.front(),
            i32,
            i32,
            c"v[0]",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            421
        );
        expect_eq!(
            Ptr::to(&mut 1),
            v.front(),
            i32,
            i32,
            c"1",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            422
        );
        let p = v.front();
        *p.m() = (*p).wrapping_add(1000);
        expect_eq!(
            v.index_mut(0),
            v.front(),
            i32,
            i32,
            c"v[0]",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            424
        );
        expect_eq!(
            Ptr::to(&mut 1001),
            v.front(),
            i32,
            i32,
            c"1001",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            425
        );
        let p_2 = v.front();
        *p_2.m() = (*p_2).wrapping_sub(1000);
        expect_eq!(
            v.index_mut(0),
            v.front(),
            i32,
            i32,
            c"v[0]",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            427
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            v.front(),
            i32,
            i32,
            c"1",
            c"v.front()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            428
        );
    }
    // Back.
    {
        expect_eq!(
            v.index_mut(2 - 1),
            v.back_mut(),
            i32,
            i32,
            c"v[size - 1]",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            433
        );
        expect_eq!(
            isize_.p(),
            v.back_mut(),
            i32,
            i32,
            c"isize",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            434
        );
        let p = v.back_mut();
        *p.m() = (*p).wrapping_add(1000);
        expect_eq!(
            v.index_mut(2 - 1),
            v.back_mut(),
            i32,
            i32,
            c"v[size - 1]",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            436
        );
        expect_eq!(
            Ptr::to(&mut (1000 + 2)),
            v.back_mut(),
            i32,
            i32,
            c"1000 + isize",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            437
        );
        let p_2 = v.back_mut();
        *p_2.m() = (*p_2).wrapping_sub(1000);
        expect_eq!(
            v.index_mut(2 - 1),
            v.back_mut(),
            i32,
            i32,
            c"v[size - 1]",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            439
        );
        expect_eq_2!(
            isize_.p(),
            v.back_mut(),
            i32,
            i32,
            c"isize",
            c"v.back()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            440
        );
    }
    // At, operator[].
    for i in 0..isize_ {
        expect_eq!(
            v.index_mut(i as usize),
            v.at_mut(i as usize),
            i32,
            i32,
            c"v[i]",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            446
        );
        expect_eq!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            447
        );
        let p = v.at_mut(i as usize);
        *p.m() = (*p).wrapping_add(1000);
        expect_eq!(
            v.index_mut(i as usize),
            v.at_mut(i as usize),
            i32,
            i32,
            c"v[i]",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            449
        );
        expect_eq!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.at_mut(i as usize),
            i32,
            i32,
            c"i + 1001",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            450
        );
        let p_2 = v.at_mut(i as usize);
        *p_2.m() = (*p_2).wrapping_sub(1000);
        expect_eq!(
            v.index_mut(i as usize),
            v.at_mut(i as usize),
            i32,
            i32,
            c"v[i]",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            452
        );
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v.at(i)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            453
        );
    }
}

pub unsafe fn test_push_pop_trivial_10() {
    let isize_: i32 = 10;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        v.push_back(1000i32.wrapping_add(i));
        expect_eq!(
            Ptr::to(&mut 10usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            477
        );
        expect_le!(
            Ptr::to(&mut 10usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            478
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i]".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(10usize.wrapping_add(i as usize))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    479,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop one element.
    expect_eq!(
        Ptr::to(&mut (1000 + 2 - 1)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 1",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        483
    );
    v.pop_back(1);
    expect_eq!(
        Ptr::to(&mut (10 + 2 - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        485
    );
    expect_le!(
        Ptr::to(&mut (10 + 2 - 1)),
        Ptr::to(&mut v.capacity()),
        c"size + added - 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        486
    );
    expect_eq!(
        Ptr::to(&mut (1000 + 2 - 2)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 2",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        487
    );
    // Pop the remaining elements that were added.
    v.pop_back(2 - 1);
    expect_eq!(
        Ptr::to(&mut 10),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        491
    );
    expect_le!(
        Ptr::to(&mut 10),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        492
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back()".p(), isize_.p(), v.back_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    493,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop all elements.
    v.pop_back(10);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        497
    );
    expect_le!(
        Ptr::to(&mut 10),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        498
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 499);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    500,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                501,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn test_push_pop_trivial_17() {
    let isize_: i32 = 17;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        v.push_back(1000i32.wrapping_add(i));
        expect_eq!(
            Ptr::to(&mut 17usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            477
        );
        expect_le!(
            Ptr::to(&mut 17usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            478
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i]".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(17usize.wrapping_add(i as usize))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    479,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop one element.
    expect_eq!(
        Ptr::to(&mut (1000 + 2 - 1)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 1",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        483
    );
    v.pop_back(1);
    expect_eq!(
        Ptr::to(&mut (17 + 2 - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        485
    );
    expect_le!(
        Ptr::to(&mut (17 + 2 - 1)),
        Ptr::to(&mut v.capacity()),
        c"size + added - 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        486
    );
    expect_eq!(
        Ptr::to(&mut (1000 + 2 - 2)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 2",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        487
    );
    // Pop the remaining elements that were added.
    v.pop_back(2 - 1);
    expect_eq!(
        Ptr::to(&mut 17),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        491
    );
    expect_le!(
        Ptr::to(&mut 17),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        492
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back()".p(), isize_.p(), v.back_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    493,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop all elements.
    v.pop_back(17);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        497
    );
    expect_le!(
        Ptr::to(&mut 17),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        498
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 499);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    500,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                501,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn test_emplace_pop_trivial_10() {
    let isize_: i32 = 10;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        v.emplace_back(Ptr::to(&mut 1000i32.wrapping_add(i)));
        expect_eq!(
            Ptr::to(&mut 10usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            526
        );
        expect_le!(
            Ptr::to(&mut 10usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            527
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i]".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(10usize.wrapping_add(i as usize))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    528,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop one element.
    expect_eq!(
        Ptr::to(&mut (1000 + 2 - 1)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 1",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        532
    );
    v.pop_back(1);
    expect_eq!(
        Ptr::to(&mut (10 + 2 - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        534
    );
    expect_le!(
        Ptr::to(&mut (10 + 2 - 1)),
        Ptr::to(&mut v.capacity()),
        c"size + added - 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        535
    );
    expect_eq!(
        Ptr::to(&mut (1000 + 2 - 2)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 2",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        536
    );
    // Pop the remaining elements that were added.
    v.pop_back(2 - 1);
    expect_eq!(
        Ptr::to(&mut 10),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        540
    );
    expect_le!(
        Ptr::to(&mut 10),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        541
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back()".p(), isize_.p(), v.back_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    542,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop all elements.
    v.pop_back(10);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        546
    );
    expect_le!(
        Ptr::to(&mut 10),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        547
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 548);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    549,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                550,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn test_emplace_pop_trivial_17() {
    let isize_: i32 = 17;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    // Push a few elements.
    for i in 0..iadded {
        v.emplace_back(Ptr::to(&mut 1000i32.wrapping_add(i)));
        expect_eq!(
            Ptr::to(&mut 17usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"size + i + 1",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            526
        );
        expect_le!(
            Ptr::to(&mut 17usize.wrapping_add(i as usize).wrapping_add(1)),
            Ptr::to(&mut v.capacity()),
            c"size + i + 1",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            527
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"1000 + i".p(), c"v[size + i]".p(), Ptr::to(&mut 1000i32.wrapping_add(i)), v.index_mut(17usize.wrapping_add(i as usize))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    528,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop one element.
    expect_eq!(
        Ptr::to(&mut (1000 + 2 - 1)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 1",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        532
    );
    v.pop_back(1);
    expect_eq!(
        Ptr::to(&mut (17 + 2 - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added - 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        534
    );
    expect_le!(
        Ptr::to(&mut (17 + 2 - 1)),
        Ptr::to(&mut v.capacity()),
        c"size + added - 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        535
    );
    expect_eq!(
        Ptr::to(&mut (1000 + 2 - 2)),
        v.back_mut(),
        i32,
        i32,
        c"1000 + iadded - 2",
        c"v.back()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        536
    );
    // Pop the remaining elements that were added.
    v.pop_back(2 - 1);
    expect_eq!(
        Ptr::to(&mut 17),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        540
    );
    expect_le!(
        Ptr::to(&mut 17),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        541
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<i32, i32, ()>(c"isize".p(), c"v.back()".p(), isize_.p(), v.back_mut()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    542,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    // Pop all elements.
    v.pop_back(17);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        546
    );
    expect_le!(
        Ptr::to(&mut 17),
        Ptr::to(&mut v.capacity()),
        c"size",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        547
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 548);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    549,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                550,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn test_insert_simple_trivial() {
    let ipos: i32 = 0;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    v.insert(v.begin_mut().add(0), Ptr::to(&mut 1000));
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        573
    );
    expect_le!(
        Ptr::to(&mut 1),
        Ptr::to(&mut v.capacity()),
        c"size + 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        574
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            575
        );
    }
    expect_eq!(
        Ptr::to(&mut 1000),
        v.index_mut(0),
        i32,
        i32,
        c"1000",
        c"v[pos]",
        c"../../test/unittests/base/small-vector-unittest.cc",
        576
    );
    let mut i: i32 = 0 + 1;
    while i < 0 + 1 {
        {
            expect_eq_2!(
                i.p(),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                577
            );
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn test_insert_multiple_trivial() {
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    v.insert_usize(v.begin_mut().add(0), 2, Ptr::to(&mut 1000));
    expect_eq!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        607
    );
    expect_le!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        608
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            609
        );
    }
    for i in ipos..0 + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            610
        );
    }
    for i in 0 + 2..0i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            612
        );
    }
}

pub unsafe fn test_insert_list_trivial() {
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    v.insert_as(v.begin_mut().add(0), make_int_list_2());
    expect_eq!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        649
    );
    expect_le!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        650
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            651
        );
    }
    for i in ipos..0 + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            652
        );
    }
    for i in 0 + 2..0i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            654
        );
    }
}

pub unsafe fn test_insert_iter_trivial() {
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    rt::scoped!(vector<i32, allocator<i32>>, vec = vector::from_initializer_list(make_int_list_2()));
    v.insert_with_end(v.begin_mut().add(0), vec.begin_mut(), vec.end_mut());
    expect_eq!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        692
    );
    expect_le!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        693
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            694
        );
    }
    for i in ipos..0 + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            695
        );
    }
    for i in 0 + 2..0i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            697
        );
    }
}

pub unsafe fn test_erase_trivial() {
    let ipos: i32 = 0;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.erase_erase_start(v.begin_mut().add(0), v.end_mut());
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"pos",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        733
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        734
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            735
        );
    }
}

pub unsafe fn test_erase_range_trivial_0() {
    let ipos: i32 = 0;
    let idist: i32 = 0;
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase_erase_start(v.begin_mut().add(0), v.begin_mut().add(0).offset(idist as isize));
    expect_eq!(
        Ptr::to(&mut (0 - 0)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - dist",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        800
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        801
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(0)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    802,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut ipos.wrapping_add(idist).wrapping_add(1)),
            p,
            i32,
            i32,
            c"ipos + idist + 1",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            803
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            804
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1).wrapping_add(idist)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1 + idist",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                806
            );
        }
        i += 1;
    }
}

pub unsafe fn test_erase_range_trivial_10() {
    let ipos: i32 = 7;
    let idist: i32 = 1;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list::<integer_sequence_10<i32>>(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase_erase_start(v.begin_mut().add(7), v.begin_mut().add(7).offset(idist as isize));
    expect_eq!(
        Ptr::to(&mut (10 - 1)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - dist",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        800
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        801
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(7)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    802,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut ipos.wrapping_add(idist).wrapping_add(1)),
            p,
            i32,
            i32,
            c"ipos + idist + 1",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            803
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            804
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1).wrapping_add(idist)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1 + idist",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                806
            );
        }
        i += 1;
    }
}

pub unsafe fn test_erase_range_trivial_17() {
    let ipos: i32 = 17;
    let idist: i32 = 0;
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    let p = v.erase_erase_start(v.begin_mut().add(17), v.begin_mut().add(17).offset(idist as isize));
    expect_eq!(
        Ptr::to(&mut (17 - 0)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size - dist",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        800
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        801
    );
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin() + pos".p(), c"p".p(), Ptr::to(&mut v.begin_mut().add(17)), p.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    802,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    if p < v.end_mut() {
        expect_eq_2!(
            Ptr::to(&mut ipos.wrapping_add(idist).wrapping_add(1)),
            p,
            i32,
            i32,
            c"ipos + idist + 1",
            c"*p",
            c"../../test/unittests/base/small-vector-unittest.cc",
            803
        );
    }
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize),
            i32,
            i32,
            c"i + 1",
            c"v[i]",
            c"../../test/unittests/base/small-vector-unittest.cc",
            804
        );
    }
    let mut i = ipos;
    while i < v.size() as i32 {
        {
            expect_eq_2!(
                Ptr::to(&mut (i + 1).wrapping_add(idist)),
                v.index_mut(i as usize),
                i32,
                i32,
                c"i + 1 + idist",
                c"v[i]",
                c"../../test/unittests/base/small-vector-unittest.cc",
                806
            );
        }
        i += 1;
    }
}

pub unsafe fn test_clear_trivial_0() {
    rt::object!(SmallVector<i32, 0, i8>, v = SmallVector::<i32, 0, i8>::construct_with_init::<{ INLINE_SIZE_0 }>(make_int_list_1_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.clear();
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        954
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        955
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 956);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    957,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                958,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
    }
}

pub unsafe fn test_clear_trivial_10() {
    rt::object!(SmallVector<i32, 10>, v = <SmallVector<i32, 10>>::construct_with_init::<{ INLINE_SIZE_10 }>(make_int_list_18_(), rt::zeroed!(allocator<i32>)));
    let real_capacity = v.capacity();
    v.clear();
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"0UL",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        954
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        955
    );
    expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 956);
    {
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<i32>, Ptr<i32>, ()>(c"v.begin()".p(), c"v.end()".p(), Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    957,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<i32>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
    if !gtest_ar.to_bool() {
        rt::object!(t = Message::construct());
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::NonFatalFailure,
                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                958,
                gtest_ar.failure_message()
            )
        );
        t_2.assign(t);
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
        let p = NON_TRIVIAL_COUNTER.p().index_mut(CounterType::DefaultConstructor as usize);
        *p.m() = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn with_val(val: i32) -> Self {
        let this = Self { constructed: true, value: val };
        let p = NON_TRIVIAL_COUNTER.p().index_mut(CounterType::ExplicitConstructor as usize);
        *p.m() = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn new_copy(src: Ptr<Self>) -> Self {
        let this = Self { constructed: true, value: *src.value() };
        let p = NON_TRIVIAL_COUNTER.p().index_mut(CounterType::CopyConstructor as usize);
        *p.m() = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn new_move(src: Ptr<Self>) -> Self {
        let this = Self { constructed: true, value: *src.value() };
        src.m().value = 0;
        let p = NON_TRIVIAL_COUNTER.p().index_mut(CounterType::MoveConstructor as usize);
        *p.m() = (*p).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        expect_true!(self.constructed, c"../../test/unittests/base/small-vector-unittest.cc", c"constructed_", 1012);
        let p = NON_TRIVIAL_COUNTER.p().index_mut(CounterType::Destructor as usize);
        *p.m() = (*p).wrapping_add(1);
        self.m().constructed = false;
    }

    #[inline]
    pub unsafe fn assign(&self, src: Ptr<Self>) -> Ptr<Self> {
        expect_true!(self.constructed, c"../../test/unittests/base/small-vector-unittest.cc", c"constructed_", 1018);
        self.m().value = *src.value();
        let p = NON_TRIVIAL_COUNTER.p().index_mut(CounterType::CopyAssignment as usize);
        *p.m() = (*p).wrapping_add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, src: Ptr<Self>) -> Ptr<Self> {
        expect_true!(self.constructed, c"../../test/unittests/base/small-vector-unittest.cc", c"constructed_", 1025);
        self.m().value = *src.value();
        src.m().value = 0;
        let p = NON_TRIVIAL_COUNTER.p().index_mut(CounterType::MoveAssignment as usize);
        *p.m() = (*p).wrapping_add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<i32> {
        expect_true!(self.constructed, c"../../test/unittests/base/small-vector-unittest.cc", c"constructed_", 1039);
        self.value.p()
    }

    #[inline]
    pub unsafe fn reset_counters() {
        for i in 0..CounterType::Size as i32 {
            *NON_TRIVIAL_COUNTER.p().index_mut(i as usize).m() = 0;
        }
    }

    #[inline]
    pub unsafe fn get_counter(i: CounterType) -> i32 {
        match i {
            CounterType::Size => (*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::DefaultConstructor as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::ExplicitConstructor as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::CopyConstructor as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::MoveConstructor as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::Destructor as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::CopyAssignment as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::MoveAssignment as usize)),
            CounterType::Constructor => (*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::DefaultConstructor as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::ExplicitConstructor as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::CopyConstructor as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::MoveConstructor as usize)),
            CounterType::Assignment => (*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::CopyAssignment as usize))
                .wrapping_add(*NON_TRIVIAL_COUNTER.p().index_mut(CounterType::MoveAssignment as usize)),
            _ => {
                let _cmp = (i as i32) < CounterType::Size as i32;
                rt::check!(_cmp, v8_fatal, c"i < kSize");
                *NON_TRIVIAL_COUNTER.p().index_mut(i as usize)
            }
        }
    }
}

#[inline]
pub unsafe fn eq(x: Ptr<NonTrivial>, y: Ptr<NonTrivial>) -> bool { *x.value() == *y.value() }

impl rt::Destroy for NonTrivial {
    #[inline(always)]
    unsafe fn destroy(this: *mut NonTrivial) { NonTrivial::destroy(&*this) }
}

pub static NON_TRIVIAL_COUNTER: rt::Global<array<i32, 7>> = rt::Global::zeroed();

pub unsafe fn make_non_trivial_array_impl_10(ret: Ptr<array<NonTrivial, 10>>, s: integer_sequence_10<i32>) {
    *ret.m() = array::<NonTrivial, 10> {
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

pub unsafe fn make_non_trivial_array_impl_14(ret: Ptr<array<NonTrivial, 14>>, s: integer_sequence_14) {
    *ret.m() = array::<NonTrivial, 14> {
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

pub unsafe fn make_non_trivial_array_impl_15(ret: Ptr<array<NonTrivial, 15>>, s: integer_sequence_15) {
    *ret.m() = array::<NonTrivial, 15> {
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

pub unsafe fn make_non_trivial_array_impl_19(ret: Ptr<array<NonTrivial, 19>>, s: integer_sequence_19<i32>) {
    *ret.__elems.p().cast::<NonTrivial>().m() = NonTrivial::with_val(0);
    *ret.__elems.p().cast::<NonTrivial>().add(1).m() = NonTrivial::with_val(0 + 1);
    *ret.__elems.p().cast::<NonTrivial>().add(2).m() = NonTrivial::with_val(0 + 2);
    *ret.__elems.p().cast::<NonTrivial>().add(3).m() = NonTrivial::with_val(0 + 3);
    *ret.__elems.p().cast::<NonTrivial>().add(4).m() = NonTrivial::with_val(0 + 4);
    *ret.__elems.p().cast::<NonTrivial>().add(5).m() = NonTrivial::with_val(0 + 5);
    *ret.__elems.p().cast::<NonTrivial>().add(6).m() = NonTrivial::with_val(0 + 6);
    *ret.__elems.p().cast::<NonTrivial>().add(7).m() = NonTrivial::with_val(0 + 7);
    *ret.__elems.p().cast::<NonTrivial>().add(8).m() = NonTrivial::with_val(0 + 8);
    *ret.__elems.p().cast::<NonTrivial>().add(9).m() = NonTrivial::with_val(0 + 9);
    *ret.__elems.p().cast::<NonTrivial>().add(10).m() = NonTrivial::with_val(0 + 10);
    *ret.__elems.p().cast::<NonTrivial>().add(11).m() = NonTrivial::with_val(0 + 11);
    *ret.__elems.p().cast::<NonTrivial>().add(12).m() = NonTrivial::with_val(0 + 12);
    *ret.__elems.p().cast::<NonTrivial>().add(13).m() = NonTrivial::with_val(0 + 13);
    *ret.__elems.p().cast::<NonTrivial>().add(14).m() = NonTrivial::with_val(0 + 14);
    *ret.__elems.p().cast::<NonTrivial>().add(15).m() = NonTrivial::with_val(0 + 15);
    *ret.__elems.p().cast::<NonTrivial>().add(16).m() = NonTrivial::with_val(0 + 16);
    *ret.__elems.p().cast::<NonTrivial>().add(17).m() = NonTrivial::with_val(0 + 17);
    *ret.__elems.p().cast::<NonTrivial>().add(18).m() = NonTrivial::with_val(0 + 18);
}

pub unsafe fn make_non_trivial_array_impl_3(ret: Ptr<array<NonTrivial, 3>>, s: integer_sequence_3<i32>) {
    *ret.m() = array::<NonTrivial, 3> {
        __elems: [NonTrivial::with_val(1000), NonTrivial::with_val(1000 + 1), NonTrivial::with_val(1000 + 2)],
    };
}

pub unsafe fn make_non_trivial_array_impl_4(ret: Ptr<array<NonTrivial, 4>>, s: integer_sequence_4<i32>) {
    *ret.m() = array::<NonTrivial, 4> {
        __elems: [
            NonTrivial::with_val(1000),
            NonTrivial::with_val(1000 + 1),
            NonTrivial::with_val(1000 + 2),
            NonTrivial::with_val(1000 + 3),
        ],
    };
}

pub unsafe fn make_non_trivial_array_impl_9(ret: Ptr<array<NonTrivial, 9>>, s: integer_sequence_9<i32>) {
    *ret.m() = array::<NonTrivial, 9> {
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
pub unsafe fn make_non_trivial_array_10(ret: Ptr<array<NonTrivial, 10>>) {
    make_non_trivial_array_impl_10(ret, rt::zeroed!(integer_sequence_10<i32>));
}

#[inline]
pub unsafe fn make_non_trivial_array_14(ret: Ptr<array<NonTrivial, 14>>) {
    make_non_trivial_array_impl_14(ret, rt::zeroed!(integer_sequence_14));
}

#[inline]
pub unsafe fn make_non_trivial_array_15(ret: Ptr<array<NonTrivial, 15>>) {
    make_non_trivial_array_impl_15(ret, rt::zeroed!(integer_sequence_15));
}

#[inline]
pub unsafe fn make_non_trivial_array_19(ret: Ptr<array<NonTrivial, 19>>) {
    make_non_trivial_array_impl_19(ret, rt::zeroed!(integer_sequence_19<i32>));
}

#[inline]
pub unsafe fn make_non_trivial_array_3(ret: Ptr<array<NonTrivial, 3>>) {
    make_non_trivial_array_impl_3(ret, rt::zeroed!(integer_sequence_3<i32>));
}

#[inline]
pub unsafe fn make_non_trivial_array_4(ret: Ptr<array<NonTrivial, 4>>) {
    make_non_trivial_array_impl_4(ret, rt::zeroed!(integer_sequence_4<i32>));
}

#[inline]
pub unsafe fn make_non_trivial_array_9(ret: Ptr<array<NonTrivial, 9>>) {
    make_non_trivial_array_impl_9(ret, rt::zeroed!(integer_sequence_9<i32>));
}

pub unsafe fn test_assign_non_trivial_0_() {
    let src_isize: i32 = 0;
    let trg_isize: i32 = 0;
    let mut arr_src = make_non_trivial_array();
    let mut arr_trg = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr_src.p())), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr_trg.p())), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_i32(src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"src_size",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1374
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1375
    );
    expect_true!(
        true == src.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == src.empty()",
        1376
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1377
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1378
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1379
    );
    expect_true!(
        (src_isize == 0) == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_isize == 0) == trg.empty()",
        1380
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"src[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1382
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1383
            );
        }
        i = i.wrapping_add(1);
    }
    expect_eq!(
        src_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::CopyConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"src_isize",
        c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1387
    );
    {
        expect_eq_2!(
            min(src_isize.p(), trg_isize.p()),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"std::min(src_isize, trg_isize)",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1390
        );
    }
    expect_eq!(
        trg_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::Destructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"trg_isize",
        c"ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1393
    );
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1397);
    NonTrivial::reset_counters();
}

pub unsafe fn test_assign_non_trivial_17_() {
    let src_isize: i32 = 0;
    let trg_isize: i32 = 17;
    let mut arr_src = make_non_trivial_array();
    rt::object!(array<NonTrivial, 17>, arr_trg = make_non_trivial_array_17::<1000>());
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr_src.p())), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_array(arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_i32(src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"src_size",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1374
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1375
    );
    expect_true!(
        true == src.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == src.empty()",
        1376
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1377
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1378
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1379
    );
    expect_true!(
        (src_isize == 0) == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_isize == 0) == trg.empty()",
        1380
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"src[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1382
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1383
            );
        }
        i = i.wrapping_add(1);
    }
    expect_eq!(
        src_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::CopyConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"src_isize",
        c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1387
    );
    {
        expect_eq_2!(
            min(src_isize.p(), trg_isize.p()),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"std::min(src_isize, trg_isize)",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1390
        );
    }
    expect_eq!(
        trg_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::Destructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"trg_isize",
        c"ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1393
    );
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1397);
    NonTrivial::reset_counters();
}

pub unsafe fn test_assign_non_trivial_17() {
    let src_isize: i32 = 17;
    let trg_isize: i32 = 0;
    rt::object!(array<NonTrivial, 17>, arr_src = make_non_trivial_array_17::<0>());
    let mut arr_trg = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_array(arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr_trg.p())), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_i32(src);
    expect_eq!(
        Ptr::to(&mut 17),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"src_size",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1374
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1375
    );
    expect_true!(
        false == src.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == src.empty()",
        1376
    );
    expect_eq!(
        Ptr::to(&mut 17),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1377
    );
    expect_le!(
        Ptr::to(&mut 17),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1378
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1379
    );
    expect_true!(
        (src_isize == 0) == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_isize == 0) == trg.empty()",
        1380
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq!(
                i.p(),
                src.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"src[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1382
            );
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1383
            );
        }
        i = i.wrapping_add(1);
    }
    expect_eq!(
        src_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::CopyConstructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"src_isize",
        c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1387
    );
    expect_eq!(
        trg_isize.p(),
        Ptr::to(
            &mut NonTrivial::get_counter(CounterType::Destructor)
                .wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))
        ),
        i32,
        i32,
        c"trg_isize",
        c"ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1393
    );
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::CopyAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kCopyConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kCopyAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1397);
    NonTrivial::reset_counters();
}

pub unsafe fn test_move_assign_non_trivial_0_() {
    let src_isize: i32 = 0;
    let trg_isize: i32 = 0;
    let mut arr_src = make_non_trivial_array();
    let mut arr_trg = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr_src.p())), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr_trg.p())), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_move_i32::<{ INLINE_SIZE_0 }>(src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"0UL",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1438
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        usize,
        usize,
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1439
    );
    expect_true!(src.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"src.empty()", 1440);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1441
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1442
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1443
    );
    expect_true!(
        true == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        1444
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1446
            );
        }
        i = i.wrapping_add(1);
    }
    {
        expect_eq!(
            src_isize.p(),
            Ptr::to(
                &mut NonTrivial::get_counter(CounterType::MoveConstructor)
                    .wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))
            ),
            i32,
            i32,
            c"src_isize",
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1452
        );
        expect_eq!(
            min(src_isize.p(), trg_isize.p()),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"std::min(src_isize, trg_isize)",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1454
        );
        expect_eq_2!(
            max(src_isize.p(), trg_isize.p()),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"std::max(src_isize, trg_isize)",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1456
        );
    }
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kMoveAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1465);
    NonTrivial::reset_counters();
}

pub unsafe fn test_move_assign_non_trivial_17_() {
    let src_isize: i32 = 0;
    let trg_isize: i32 = 17;
    let mut arr_src = make_non_trivial_array();
    rt::object!(array<NonTrivial, 17>, arr_trg = make_non_trivial_array_17::<1000>());
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr_src.p())), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_array(arr_trg)), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_move_i32::<{ INLINE_SIZE_0 }>(src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"0UL",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1438
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        usize,
        usize,
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1439
    );
    expect_true!(src.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"src.empty()", 1440);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1441
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1442
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1443
    );
    expect_true!(
        true == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        1444
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1446
            );
        }
        i = i.wrapping_add(1);
    }
    {
        expect_eq!(
            src_isize.p(),
            Ptr::to(
                &mut NonTrivial::get_counter(CounterType::MoveConstructor)
                    .wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))
            ),
            i32,
            i32,
            c"src_isize",
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1452
        );
        expect_eq!(
            min(src_isize.p(), trg_isize.p()),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"std::min(src_isize, trg_isize)",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1454
        );
        expect_eq_2!(
            max(src_isize.p(), trg_isize.p()),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"std::max(src_isize, trg_isize)",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1456
        );
    }
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kMoveAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1465);
    NonTrivial::reset_counters();
}

pub unsafe fn test_move_assign_non_trivial_17() {
    let src_isize: i32 = 17;
    let trg_isize: i32 = 0;
    rt::object!(array<NonTrivial, 17>, arr_src = make_non_trivial_array_17::<0>());
    let mut arr_trg = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, src = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_array(arr_src)), rt::zeroed!(allocator<NonTrivial>)));
    rt::object!(SmallVector<NonTrivial, 0, i8>, trg = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr_trg.p())), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    trg.assign_move_i32::<{ INLINE_SIZE_0 }>(src);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.size()),
        usize,
        usize,
        c"0UL",
        c"src.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1438
    );
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut src.capacity()),
        usize,
        usize,
        c"capacity",
        c"src.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1439
    );
    expect_true!(src.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"src.empty()", 1440);
    expect_eq!(
        Ptr::to(&mut 17),
        Ptr::to(&mut trg.size()),
        usize,
        usize,
        c"src_size",
        c"trg.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1441
    );
    expect_le!(
        Ptr::to(&mut 17),
        Ptr::to(&mut trg.capacity()),
        c"src_size",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1442
    );
    expect_le!(
        Ptr::to(&mut 0),
        Ptr::to(&mut trg.capacity()),
        c"capacity",
        c"trg.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1443
    );
    expect_true!(
        false == trg.empty(),
        c"../../test/unittests/base/small-vector-unittest.cc",
        c"(src_size == 0) == trg.empty()",
        1444
    );
    let mut i: i32 = 0;
    while i < src_isize {
        {
            expect_eq_2!(
                i.p(),
                trg.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"trg[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1446
            );
        }
        i = i.wrapping_add(1);
    }
    {
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(
                &mut NonTrivial::get_counter(CounterType::MoveConstructor)
                    .wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))
            ),
            i32,
            i32,
            c"0",
            c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1459
        );
        expect_eq_2!(
            trg_isize.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"trg_isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1460
        );
    }
    expect_eq!(Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)), Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor).wrapping_add(NonTrivial::get_counter(CounterType::Destructor)).wrapping_add(NonTrivial::get_counter(CounterType::MoveAssignment))), i32, i32, c"ElementType::GetCounter(kAll)", c"ElementType::GetCounter(kMoveConstructor) + ElementType::GetCounter(kDestructor) + ElementType::GetCounter(kMoveAssignment)", c"../../test/unittests/base/small-vector-unittest.cc", 1465);
    NonTrivial::reset_counters();
}

pub unsafe fn test_iterators_non_trivial() {
    let isize_: i32 = 2;
    rt::object!(array<NonTrivial, 2>, mut arr = make_non_trivial_array_2::<1>());
    rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Forward.
    {
        let mut it = v.begin_mut();
        for i in 0..isize_ {
            if i == 0 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.front()".p(), it, v.front()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1504,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            if i == 2 - 1 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.back()".p(), it, v.back_mut()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1505,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v[i]".p(), it, v.index_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1506,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.at(i)".p(), it, v.at_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1507,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                it.value(),
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"it->value()",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1508
            );
            it = it.add(1);
        }
        expect_eq_4!(it.p(), Ptr::to(&mut v.end_mut()), c"it", 1511);
        let mut i: i32 = 2 - 1;
        while i >= 0 {
            {
                it = it.sub(1);
                if i == 0 {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.front()".p(), it, v.front()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                                1514,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                if i == 2 - 1 {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.back()".p(), it, v.back_mut()));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                                1515,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v[i]".p(), it, v.index_mut(i as usize)));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                                1516,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*it".p(), c"v.at(i)".p(), it, v.at_mut(i as usize)));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/small-vector-unittest.cc".p(),
                                1517,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                expect_eq_2!(
                    it.value(),
                    Ptr::to(&mut i.wrapping_add(1)),
                    i32,
                    i32,
                    c"it->value()",
                    c"i + 1",
                    c"../../test/unittests/base/small-vector-unittest.cc",
                    1518
                );
            }
            i -= 1;
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<NonTrivial>, Ptr<NonTrivial>, ()>(c"it".p(), c"v.begin()".p(), it.p(), Ptr::to(&mut v.begin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1520,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1522
    );
    // Reverse.
    {
        let rit = v.rbegin_mut();
        let mut i: i32 = 2 - 1;
        while i >= 0 {
            if i == 0 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.front()".p(), rit.deref(), v.front()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1528,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            if i == 2 - 1 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.back()".p(), rit.deref(), v.back_mut()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1529,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v[i]".p(), rit.deref(), v.index_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1530,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.at(i)".p(), rit.deref(), v.at_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1531,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq!(
                rit.arrow().value(),
                Ptr::to(&mut i.wrapping_add(1)),
                i32,
                i32,
                c"rit->value()",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1532
            );
            rit.inc();
            i -= 1;
        }
        expect_eq_6!(rit.p(), Ptr::to(&mut v.rend_mut()), NonTrivial, 1535);
        for i in 0..isize_ {
            rit.dec();
            if i == 0 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.front()".p(), rit.deref(), v.front()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1538,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            if i == 2 - 1 {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.back()".p(), rit.deref(), v.back_mut()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1539,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v[i]".p(), rit.deref(), v.index_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1540,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"*rit".p(), c"v.at(i)".p(), rit.deref(), v.at_mut(i as usize)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/small-vector-unittest.cc".p(),
                            1541,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_2!(
                rit.arrow().value(),
                Ptr::to(&mut (i + 1)),
                i32,
                i32,
                c"rit->value()",
                c"i + 1",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1542
            );
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"rit".p(), c"v.rbegin()".p(), rit.p(), Ptr::to(&mut v.rbegin_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    1544,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1546
    );
    // For loops.
    {
        let mut s: i32 = 0;
        for at_1 in rt::each(v.begin_mut(), v.end_mut()) {
            rt::scoped!(NonTrivial, x = NonTrivial::new_copy(at_1));
            s = s.wrapping_add(*x.value());
        }
        expect_eq_2!(
            Ptr::to(&mut (2 * 3 / 2)),
            s.p(),
            i32,
            i32,
            c"isize * (isize + 1) / 2",
            c"s",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1552
        );
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyConstructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kCopyConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1554
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1555
    );
    expect_eq!(
        Ptr::to(&mut (2 * 2)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"2 * isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1556
    );
    NonTrivial::reset_counters();
    {
        let mut s: i32 = 0;
        for x in rt::each(v.begin_mut(), v.end_mut()) {
            s = s.wrapping_add(*x.value());
        }
        expect_eq_2!(
            Ptr::to(&mut (2 * 3 / 2)),
            s.p(),
            i32,
            i32,
            c"isize * (isize + 1) / 2",
            c"s",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1561
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1563
    );
    for x in rt::each(v.begin_mut(), v.end_mut()) {
        x.assign_move(Ptr::to(&mut rt::scoped(NonTrivial::with_val((*x.value()).wrapping_add(1000))).0));
    }
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1001",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1566
        );
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1568
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kMoveAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1569
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1570
    );
    expect_eq_2!(
        Ptr::to(&mut (3 * 2)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"3 * isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1571
    );
}

pub unsafe fn test_accessors_non_trivial() {
    let isize_: i32 = 2;
    rt::object!(array<NonTrivial, 2>, mut arr = make_non_trivial_array_2::<1>());
    rt::object!(SmallVector<NonTrivial, 10>, v = <SmallVector<NonTrivial, 10>>::construct_with_init_span::<{ INLINE_SIZE_10 }>(span::from_value(vector_of_array(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    NonTrivial::reset_counters();
    // Front.
    {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[0]".p(), c"v.front()".p(), v.index_mut(0), v.front()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1594,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1),
            v.front().value(),
            i32,
            i32,
            c"1",
            c"v.front().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1595
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.front().value()).wrapping_add(1000)));
            v.front().assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[0]".p(), c"v.front()".p(), v.index_mut(0), v.front()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1597,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut 1001),
            v.front().value(),
            i32,
            i32,
            c"1001",
            c"v.front().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1598
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.front().value()).wrapping_sub(1000)));
            v.front().assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[0]".p(), c"v.front()".p(), v.index_mut(0), v.front()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1600,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 1),
            v.front().value(),
            i32,
            i32,
            c"1",
            c"v.front().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1601
        );
    }
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1603
    );
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kMoveAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1604
    );
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1605
    );
    expect_eq!(
        Ptr::to(&mut 6),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"6",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1606
    );
    NonTrivial::reset_counters();
    // Back.
    {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[size - 1]".p(), c"v.back()".p(), v.index_mut(2 - 1), v.back_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1611,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            isize_.p(),
            v.back_mut().value(),
            i32,
            i32,
            c"isize",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1612
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.back_mut().value()).wrapping_add(1000)));
            v.back_mut().assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[size - 1]".p(), c"v.back()".p(), v.index_mut(2 - 1), v.back_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1614,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (1000 + 2)),
            v.back_mut().value(),
            i32,
            i32,
            c"1000 + isize",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1615
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.back_mut().value()).wrapping_sub(1000)));
            v.back_mut().assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[size - 1]".p(), c"v.back()".p(), v.index_mut(2 - 1), v.back_mut()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1617,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            isize_.p(),
            v.back_mut().value(),
            i32,
            i32,
            c"isize",
            c"v.back().value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1618
        );
    }
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1620
    );
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kMoveAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1621
    );
    expect_eq!(
        Ptr::to(&mut 2),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"2",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1622
    );
    expect_eq!(
        Ptr::to(&mut 6),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"6",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1623
    );
    NonTrivial::reset_counters();
    // At, operator[].
    for i in 0..isize_ {
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[i]".p(), c"v.at(i)".p(), v.index_mut(i as usize), v.at_mut(i as usize)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1629,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v.at(i).value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1630
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.at_mut(i as usize).value()).wrapping_add(1000)));
            v.at_mut(i as usize).assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[i]".p(), c"v.at(i)".p(), v.index_mut(i as usize), v.at_mut(i as usize)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1632,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut i.wrapping_add(1001)),
            v.at_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1001",
            c"v.at(i).value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1633
        );
        {
            rt::scoped!(NonTrivial, t = NonTrivial::with_val((*v.at_mut(i as usize).value()).wrapping_sub(1000)));
            v.at_mut(i as usize).assign_move(t.p());
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_2::<NonTrivial>(c"v[i]".p(), c"v.at(i)".p(), v.index_mut(i as usize), v.at_mut(i as usize)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/small-vector-unittest.cc".p(),
                        1635,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.at_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v.at(i).value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1636
        );
    }
    expect_eq!(
        Ptr::to(&mut (2 * 2)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
        i32,
        i32,
        c"2 * isize",
        c"ElementType::GetCounter(kExplicitConstructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1639
    );
    expect_eq!(
        Ptr::to(&mut (2 * 2)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
        i32,
        i32,
        c"2 * isize",
        c"ElementType::GetCounter(kMoveAssignment)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1640
    );
    expect_eq!(
        Ptr::to(&mut (2 * 2)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"2 * isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1641
    );
    expect_eq!(
        Ptr::to(&mut (6 * 2)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"6 * isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1642
    );
    NonTrivial::reset_counters();
}

pub unsafe fn test_insert_simple_non_trivial() {
    let isize_: i32 = 0;
    let ipos: i32 = 0;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.insert_i32(v.begin_mut().add(0), Ptr::to(&mut rt::scoped(NonTrivial::with_val(1000)).0));
    expect_eq!(
        Ptr::to(&mut 1),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + 1",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1811
    );
    expect_le!(
        Ptr::to(&mut 1),
        Ptr::to(&mut v.capacity()),
        c"size + 1",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1812
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1813
        );
    }
    expect_eq!(
        Ptr::to(&mut 1000),
        v.index_mut(0).value(),
        i32,
        i32,
        c"1000",
        c"v[pos].value()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1814
    );
    let mut i: i32 = 0 + 1;
    while i < 0 + 1 {
        {
            expect_eq_2!(
                i.p(),
                v.index_mut(i as usize).value(),
                i32,
                i32,
                c"i",
                c"v[i].value()",
                c"../../test/unittests/base/small-vector-unittest.cc",
                1815
            );
        }
        i = i.wrapping_add(1);
    }
    if 0 + 1 <= real_capacity {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1818
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1819
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1820
        );
        expect_eq!(
            Ptr::to(&mut (0 - 0)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1821
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1822
        );
        expect_eq_2!(
            Ptr::to(&mut (0 - 0 + 4)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"isize - ipos + 4",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1823
        );
    } else {
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1825
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1826
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1827
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1828
        );
        expect_eq!(
            Ptr::to(&mut (0 - 0)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1829
        );
        expect_eq!(
            Ptr::to(&mut isize_.wrapping_add(1)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize + 1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1830
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * 0 - 0 + 4)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"3 * isize - ipos + 4",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1831
        );
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_insert_multiple_non_trivial() {
    let isize_: i32 = 0;
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.insert_usize_i32(v.begin_mut().add(0), 2, Ptr::to(&mut rt::scoped(NonTrivial::with_val(1000)).0));
    expect_eq!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1868
    );
    expect_le!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1869
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1870
        );
    }
    for i in ipos..0 + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"1000",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1871
        );
    }
    for i in 0 + 2..0i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1873
        );
    }
    if 0 + 2 <= real_capacity {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1877
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1878
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1879
        );
        expect_eq!(
            Ptr::to(&mut (0 - 0)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1880
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1881
        );
        expect_eq_2!(
            Ptr::to(&mut (0 - 0 + 2 * 2 + 2)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"isize - ipos + 2 * iadded + 2",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1882
        );
    } else {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1884
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ExplicitConstructor)),
            i32,
            i32,
            c"1",
            c"ElementType::GetCounter(kExplicitConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1885
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1886
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1887
        );
        expect_eq!(
            Ptr::to(&mut (0 - 0)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1888
        );
        expect_eq!(
            Ptr::to(&mut isize_.wrapping_add(1)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize + 1",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1889
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * 0 - 0 + 2 * 2 + 2)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"3 * isize - ipos + 2 * iadded + 2",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1890
        );
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_insert_list_non_trivial() {
    let isize_: i32 = 0;
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    rt::temp!(t, [NonTrivial; 2]);
    *t.p().m() = [NonTrivial::with_val(1000), NonTrivial::with_val(1001)];
    let v2 = initializer_list::<NonTrivial>::of(t.live().raw());
    rt::temp!(t_2, [NonTrivial; 3]);
    *t_2.p().m() = [NonTrivial::with_val(1000), NonTrivial::with_val(1001), NonTrivial::with_val(1002)];
    let v3 = initializer_list::<NonTrivial>::of(t_2.live().raw());
    rt::temp!(t_3, [NonTrivial; 4]);
    *t_3.p().m() = [
        NonTrivial::with_val(1000),
        NonTrivial::with_val(1001),
        NonTrivial::with_val(1002),
        NonTrivial::with_val(1003),
    ];
    let v4 = initializer_list::<NonTrivial>::of(t_3.live().raw());
    NonTrivial::reset_counters();
    match 2usize {
        2 => {
            v.insert_as_i32(v.begin_mut().add(0), v2);
        }
        3 => {
            v.insert_as_i32(v.begin_mut().add(0), v3);
        }
        4 => {
            v.insert_as_i32(v.begin_mut().add(0), v4);
        }
        _ => {
            unreachable!();
        }
    }
    expect_eq!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1950
    );
    expect_le!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        1951
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1952
        );
    }
    for i in ipos..0 + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1954
        );
    }
    for i in 0 + 2..0i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1957
        );
    }
    if 0 + 2 <= real_capacity {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1961
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1962
        );
        expect_eq!(
            Ptr::to(&mut (0 - 0)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1963
        );
        expect_eq_2!(
            Ptr::to(&mut (0 - 0 + 2 * 2)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"isize - ipos + 2 * iadded",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1964
        );
    } else {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1966
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1967
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1968
        );
        expect_eq!(
            Ptr::to(&mut (0 - 0)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1969
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1970
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * 0 - 0 + 2 * 2)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"3 * isize - ipos + 2 * iadded",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            1971
        );
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_insert_iter_non_trivial() {
    let isize_: i32 = 0;
    let ipos: i32 = 0;
    let iadded: i32 = 2;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    rt::object!(array<NonTrivial, 2>, mut append = make_non_trivial_array_2::<1000>());
    NonTrivial::reset_counters();
    v.insert_with_end_i32(v.begin_mut().add(0), append.begin_mut(), append.end_mut());
    expect_eq!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size + added",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2015
    );
    expect_le!(
        Ptr::to(&mut (0 + 2)),
        Ptr::to(&mut v.capacity()),
        c"size + added",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2016
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2017
        );
    }
    for i in ipos..0 + 2 {
        expect_eq_2!(
            Ptr::to(&mut 1000i32.wrapping_add(i).wrapping_sub(ipos)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"1000 + i - ipos",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2019
        );
    }
    for i in 0 + 2..0i32 + 2 {
        expect_eq_2!(
            Ptr::to(&mut i.wrapping_sub(iadded).wrapping_add(1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i - iadded + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2022
        );
    }
    if 0 + 2 <= real_capacity {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2026
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2027
        );
        expect_eq!(
            Ptr::to(&mut (0 - 0)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2028
        );
        expect_eq_2!(
            Ptr::to(&mut (0 - 0 + 2 * 2)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"isize - ipos + 2 * iadded",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2029
        );
    } else {
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::DefaultConstructor)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kDefaultConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2031
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveConstructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kMoveConstructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2032
        );
        expect_eq!(
            iadded.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::CopyAssignment)),
            i32,
            i32,
            c"iadded",
            c"ElementType::GetCounter(kCopyAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2033
        );
        expect_eq!(
            Ptr::to(&mut (0 - 0)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::MoveAssignment)),
            i32,
            i32,
            c"isize - ipos",
            c"ElementType::GetCounter(kMoveAssignment)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2034
        );
        expect_eq!(
            isize_.p(),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
            i32,
            i32,
            c"isize",
            c"ElementType::GetCounter(kDestructor)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2035
        );
        expect_eq_2!(
            Ptr::to(&mut (3 * 0 - 0 + 2 * 2)),
            Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
            i32,
            i32,
            c"3 * isize - ipos + 2 * iadded",
            c"ElementType::GetCounter(kAll)",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2036
        );
    }
    NonTrivial::reset_counters();
}

pub unsafe fn test_erase_non_trivial() {
    let ipos: i32 = 0;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    v.erase_erase_start(v.begin_mut().add(0), v.end_mut());
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"pos",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2078
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2079
    );
    for i in 0..ipos {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2080
        );
    }
    expect_eq!(
        Ptr::to(&mut (0 - 0)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize - ipos",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2082
    );
    expect_eq!(
        Ptr::to(&mut (0 - 0)),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize - ipos",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2083
    );
    NonTrivial::reset_counters();
}

pub unsafe fn test_clear_non_trivial() {
    let isize_: i32 = 0;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    {
        v.clear_2();
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut v.size()),
            usize,
            usize,
            c"0UL",
            c"v.size()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2308
        );
        expect_eq!(
            real_capacity.p(),
            Ptr::to(&mut v.capacity()),
            usize,
            usize,
            c"real_capacity",
            c"v.capacity()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2309
        );
        expect_true!(v.empty(), c"../../test/unittests/base/small-vector-unittest.cc", c"v.empty()", 2310);
        expect_eq_4!(Ptr::to(&mut v.begin_mut()), Ptr::to(&mut v.end_mut()), c"v.begin()", 2311);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_reverse_iterator::<NonTrivial>(c"v.rbegin()".p(), c"v.rend()".p(), Ptr::to(&mut v.rbegin_mut()), Ptr::to(&mut v.rend_mut())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/small-vector-unittest.cc".p(),
                    2312,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::Destructor)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kDestructor)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2314
    );
    expect_eq!(
        isize_.p(),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"isize",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2315
    );
    NonTrivial::reset_counters();
}

pub unsafe fn test_no_assign() {
    let isize_: i32 = 0;
    let mut arr = make_non_trivial_array();
    rt::object!(SmallVector<NonTrivial, 0, i8>, v = SmallVector::<NonTrivial, 0, i8>::construct_with_init_span::<{ INLINE_SIZE_0 }>(span::from_value(vector_of_3(arr.p())), rt::zeroed!(allocator<NonTrivial>)));
    let real_capacity = v.capacity();
    NonTrivial::reset_counters();
    copy_assign(v, v);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2351
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2352
    );
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2353
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2355
    );
    NonTrivial::reset_counters();
    move_assign::<_, _, { INLINE_SIZE_0 }>(v, v);
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut v.size()),
        usize,
        usize,
        c"size",
        c"v.size()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2360
    );
    expect_eq!(
        real_capacity.p(),
        Ptr::to(&mut v.capacity()),
        usize,
        usize,
        c"real_capacity",
        c"v.capacity()",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2361
    );
    for i in 0..isize_ {
        expect_eq_2!(
            Ptr::to(&mut (i + 1)),
            v.index_mut(i as usize).value(),
            i32,
            i32,
            c"i + 1",
            c"v[i].value()",
            c"../../test/unittests/base/small-vector-unittest.cc",
            2362
        );
    }
    expect_eq!(
        Ptr::to(&mut 0),
        Ptr::to(&mut NonTrivial::get_counter(CounterType::ALL)),
        i32,
        i32,
        c"0",
        c"ElementType::GetCounter(kAll)",
        c"../../test/unittests/base/small-vector-unittest.cc",
        2364
    );
    NonTrivial::reset_counters();
}
