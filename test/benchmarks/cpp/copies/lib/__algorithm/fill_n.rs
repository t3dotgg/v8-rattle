//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/fill_n.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__vector::vector::vector_ElementOfImplCorpusType;

// fill_n isn't specialized for std::memset, because the compiler already optimizes the loop to a call to std::memset.

#[inline]
pub unsafe fn __fill_n_7417(
    mut __first: back_insert_iterator<vector_ElementOfImplCorpusType>,
    mut __n: i32,
    __value: *const usize,
) -> back_insert_iterator<vector_ElementOfImplCorpusType> {
    while __n > 0 {
        back_insert_iterator::<vector_ElementOfImplCorpusType>::op_assign_usize_ref(
            back_insert_iterator::<vector_ElementOfImplCorpusType>::op_deref(&raw mut __first),
            *__value,
        );
        __n = __n.wrapping_sub(1);
    }
    __first
}

#[inline]
pub unsafe fn fill_n_3afc(
    __first: back_insert_iterator<vector_ElementOfImplCorpusType>,
    __n: i32,
    __value: *const usize,
) -> back_insert_iterator<vector_ElementOfImplCorpusType> {
    __fill_n_7417(__first, __n, __value)
}
