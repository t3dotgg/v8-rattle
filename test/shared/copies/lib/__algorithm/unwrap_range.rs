//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::src::copies::lib::__algorithm::unwrap_iter::__rewrap_iter_i8_ptr_i8_ptr_65e7;
use crate::src::copies::lib::__vector::vector::__Cr_vector_u16_afb8d;
use crate::test_::shared::copies::lib::__algorithm::unwrap_iter::__unwrap_iter_d44e;
use crate::test_::shared::copies::lib::__utility::pair::pair_b09d;

#[inline]
pub unsafe fn __unwrap_range_fdef(
    __first: *const __Cr_vector_u16_afb8d,
    __last: *const __Cr_vector_u16_afb8d,
) -> pair_b09d {
    pair_b09d::new_f4e5(__unwrap_iter_d44e(__first), __unwrap_iter_d44e(__last))
}

#[inline]
pub unsafe fn __rewrap_range_i8_ptr_i8_ptr_i8_ptr(__orig_iter: *mut i8, __iter: *mut i8) -> *mut i8 {
    __rewrap_iter_i8_ptr_i8_ptr_65e7(__orig_iter, __iter)
}
