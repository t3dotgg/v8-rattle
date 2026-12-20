//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::lib::__algorithm::unwrap_iter::__Cr___unwrap_iter_T_62_5a597;
use crate::lib::variant::variant_37e9;
use crate::test_::unittests::copies::lib::__utility::pair::pair_12d1;

// __unwrap_range and __rewrap_range are used to unwrap ranges which may have different iterator and sentinel types.
// __unwrap_iter and __rewrap_iter don't work for this, because they assume that the iterator and sentinel have
// the same type. __unwrap_range tries to get two iterators and then forward to __unwrap_iter.

#[inline]
pub unsafe fn __unwrap_range_c56b(__first: *const variant_37e9, __last: *const variant_37e9) -> pair_12d1 {
    pair_12d1::new_648e(
        __Cr___unwrap_iter_T_62_5a597::<*const variant_37e9>(__first),
        __Cr___unwrap_iter_T_62_5a597::<*const variant_37e9>(__last),
    )
}
