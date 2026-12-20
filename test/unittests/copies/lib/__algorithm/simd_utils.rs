//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/simd_utils.h

use crate::lib::__algorithm::simd_utils::__load_vector_Lambda;
use crate::src::copies::lib::__utility::integer_sequence::integer_sequence_usize_0_1_2_3_4_5e86;

/// This isn't inlined without always_inline when loading chars.
#[inline(always)]
pub unsafe fn __load_vector_i8x32_i8_ptr(__iter: *mut i8) -> rt::Vector<i8, 32> {
    __load_vector_Lambda::<rt::Vector<i8, 32>, *mut i8>::call_0_1_2_3_4_5_6_7_7b21(
        &__load_vector_Lambda::<rt::Vector<i8, 32>, *mut i8> { __iter, _of: std::marker::PhantomData },
        integer_sequence_usize_0_1_2_3_4_5e86 { _empty: 0 },
    )
}

impl __load_vector_Lambda<rt::Vector<i8, 32>, *mut i8> {
    #[inline(always)]
    pub unsafe fn call_0_1_2_3_4_5_6_7_7b21(
        this: *const Self,
        p1: integer_sequence_usize_0_1_2_3_4_5e86,
    ) -> rt::Vector<i8, 32> {
        rt::vector::of([
            *(*this).__iter.add(0),
            *(*this).__iter.add(1),
            *(*this).__iter.add(2),
            *(*this).__iter.add(3),
            *(*this).__iter.add(4),
            *(*this).__iter.add(5),
            *(*this).__iter.add(6),
            *(*this).__iter.add(7),
            *(*this).__iter.add(8),
            *(*this).__iter.add(9),
            *(*this).__iter.add(10),
            *(*this).__iter.add(11),
            *(*this).__iter.add(12),
            *(*this).__iter.add(13),
            *(*this).__iter.add(14),
            *(*this).__iter.add(15),
            *(*this).__iter.add(16),
            *(*this).__iter.add(17),
            *(*this).__iter.add(18),
            *(*this).__iter.add(19),
            *(*this).__iter.add(20),
            *(*this).__iter.add(21),
            *(*this).__iter.add(22),
            *(*this).__iter.add(23),
            *(*this).__iter.add(24),
            *(*this).__iter.add(25),
            *(*this).__iter.add(26),
            *(*this).__iter.add(27),
            *(*this).__iter.add(28),
            *(*this).__iter.add(29),
            *(*this).__iter.add(30),
            *(*this).__iter.add(31),
        ])
    }
}
