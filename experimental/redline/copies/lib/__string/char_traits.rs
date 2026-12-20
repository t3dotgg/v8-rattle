//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/char_traits.h

use crate::lib::__string::char_traits::char_traits_i8;

/// __str_find_first_not_of
#[inline]
pub unsafe fn __str_find_first_not_of_i8_usize_e1df(
    __p: *const i8,
    __sz: usize,
    __s: *const i8,
    __pos: usize,
    __n: usize,
) -> usize {
    if __pos < __sz {
        let pe = __p.add(__sz);
        let mut ps = __p.add(__pos);
        while ps != pe {
            if char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_e4922(__s, __n, *ps).is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
            ps = ps.add(1);
        }
    }
    usize::MAX
}
