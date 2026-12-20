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

// __str_find_last_of
#[inline]
pub unsafe fn __str_find_last_of_i8_usize_ac27(
    __p: *const i8,
    __sz: usize,
    __s: *const i8,
    mut __pos: usize,
    __n: usize,
) -> usize {
    if __n != 0 {
        if __pos < __sz {
            __pos = __pos.wrapping_add(1);
        } else {
            __pos = __sz;
        }
        let mut ps: *const i8 = __p.add(__pos);
        while ps != __p {
            ps = ps.sub(1);
            let r = char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_e4922(__s, __n, *ps);
            if !r.is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_find_last_not_of_i8_usize_2c3e(__p: *const i8, __sz: usize, __c: i8, mut __pos: usize) -> usize {
    if __pos < __sz {
        __pos = __pos.wrapping_add(1);
    } else {
        __pos = __sz;
    }
    let mut ps: *const i8 = __p.add(__pos);
    while ps != __p {
        ps = ps.sub(1);
        if !char_traits_i8::__Cr_eq_i8_i8_c43fb(*ps, __c) {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}
