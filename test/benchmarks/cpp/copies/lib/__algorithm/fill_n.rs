//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill_n.h

use crate::lib::__utility::convert_to_integral::__convert_to_integral;
use crate::test_::common::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_usize;

#[inline]
pub unsafe fn __fill_n_7417(
    mut __first: back_insert_iterator_vector_usize,
    mut __n: i32,
    __value: *const usize,
) -> back_insert_iterator_vector_usize {
    while __n > 0 {
        back_insert_iterator_vector_usize::op_assign(
            back_insert_iterator_vector_usize::op_deref(&raw mut __first),
            __value,
        );
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn fill_n_3afc(
    __first: back_insert_iterator_vector_usize,
    __n: i32,
    __value: *const usize,
) -> back_insert_iterator_vector_usize {
    __fill_n_7417(__first, __convert_to_integral(__n), __value)
}
