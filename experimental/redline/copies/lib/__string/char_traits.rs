//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/char_traits.h

use crate::imports::__hash_memory;
use crate::lib::__string::char_traits::char_traits_i8;

// __str_find_first_not_of
#[inline]
pub unsafe fn __str_find_first_not_of_i8_usize_e1df(
    __p: *const i8,
    __sz: usize,
    __s: *const i8,
    __pos: usize,
    __n: usize,
) -> usize {
    if __pos < __sz {
        let pe: *const i8 = __p.add(__sz);
        let mut ps: *const i8 = __p.add(__pos);
        while ps != pe {
            if char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_e4922(__s, __n, *ps).is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
            ps = ps.add(1);
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __do_string_hash_const_i8_ptr(__p: *const i8, __e: *const i8) -> usize {
    __hash_memory(__p as *const rt::c_void, (rt::ptr_diff(__e, __p) as usize).wrapping_mul(size_of::<i8>()))
}
