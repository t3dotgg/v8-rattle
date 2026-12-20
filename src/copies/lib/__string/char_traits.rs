//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/char_traits.h

use crate::lib::__algorithm::find_end::__Cr___find_end_classic_T_T_T_T_fn_ref_185_a724b;
use crate::lib::__string::char_traits::{__char_traits_base, char_traits_i8, char_traits_u16};

impl __char_traits_base<u16, u16> {
    #[inline]
    pub unsafe fn eq_u16(__lhs: u16, __rhs: u16) -> bool { __lhs == __rhs }

    #[inline]
    pub unsafe fn lt(__lhs: u16, __rhs: u16) -> bool { __lhs < __rhs }
}

// helper fns for basic_string and string_view

/// __str_find
#[inline]
pub unsafe fn __str_find_i8_usize_d1d0(__p: *const i8, __sz: usize, __c: i8, __pos: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    let r = char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_e4922(__p.add(__pos), __sz.wrapping_sub(__pos), __c);
    if r.is_null() {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_u16_usize_4540(__p: *const u16, __sz: usize, __c: u16, __pos: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    let r = char_traits_u16::find(__p.add(__pos), __sz.wrapping_sub(__pos), __c);
    if r.is_null() {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __search_substring_i8_char_traits_i8(
    mut __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    __last2: *const i8,
) -> *const i8 {
    // Take advantage of knowing source and pattern lengths.
    // Stop short when source is smaller than pattern.
    let len2: isize = rt::ptr_diff(__last2, __first2);
    if len2 == 0 {
        return __first1;
    }
    let mut len1: isize = rt::ptr_diff(__last1, __first1);
    if len1 < len2 {
        return __last1;
    }
    // First element of __first2 is loop invariant.
    let f2 = *__first2;
    loop {
        len1 = rt::ptr_diff(__last1, __first1);
        // Check whether __first1 still has at least __len2 bytes.
        if len1 < len2 {
            return __last1;
        }
        // Find __f2 the first byte matching in __first1.
        __first1 = char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_e4922(
            __first1,
            len1.wrapping_sub(len2).wrapping_add(1) as usize,
            f2,
        );
        if __first1.is_null() {
            return __last1;
        }
        // It is faster to compare from the first byte of __first1 even if we
        // already know that it matches the first byte of __first2: this is because
        // __first2 is most likely aligned, as it is user's "pattern" string, and
        // __first1 + 1 is most likely not aligned, as the match is in the middle of
        // the string.
        if char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_8b086(__first1, __first2, len2 as usize) == 0 {
            return __first1;
        }
        __first1 = __first1.add(1);
    }
}

#[inline]
pub unsafe fn __search_substring_u16_char_traits_u16(
    mut __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    __last2: *const u16,
) -> *const u16 {
    // Take advantage of knowing source and pattern lengths.
    // Stop short when source is smaller than pattern.
    let len2: isize = rt::ptr_diff(__last2, __first2);
    if len2 == 0 {
        return __first1;
    }
    let mut len1: isize = rt::ptr_diff(__last1, __first1);
    if len1 < len2 {
        return __last1;
    }
    // First element of __first2 is loop invariant.
    let f2 = *__first2;
    loop {
        len1 = rt::ptr_diff(__last1, __first1);
        // Check whether __first1 still has at least __len2 bytes.
        if len1 < len2 {
            return __last1;
        }
        // Find __f2 the first byte matching in __first1.
        __first1 = char_traits_u16::find(__first1, len1.wrapping_sub(len2).wrapping_add(1) as usize, f2);
        if __first1.is_null() {
            return __last1;
        }
        // It is faster to compare from the first byte of __first1 even if we
        // already know that it matches the first byte of __first2: this is because
        // __first2 is most likely aligned, as it is user's "pattern" string, and
        // __first1 + 1 is most likely not aligned, as the match is in the middle of
        // the string.
        if char_traits_u16::compare(__first1, __first2, len2 as usize) == 0 {
            return __first1;
        }
        __first1 = __first1.add(1);
    }
}

#[inline]
pub unsafe fn __str_find_i8_usize_26d2(__p: *const i8, __sz: usize, __s: *const i8, __pos: usize, __n: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    // There is nothing to search, just return __pos.
    if __n == 0 {
        return __pos;
    }
    let r = __search_substring_i8_char_traits_i8(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_u16_usize_8b8f(
    __p: *const u16,
    __sz: usize,
    __s: *const u16,
    __pos: usize,
    __n: usize,
) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    // There is nothing to search, just return __pos.
    if __n == 0 {
        return __pos;
    }
    let r = __search_substring_u16_char_traits_u16(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

// __str_rfind

#[inline]
pub unsafe fn __str_rfind_i8_usize_4210(__p: *const i8, __sz: usize, __c: i8, mut __pos: usize) -> usize {
    if __sz < 1 {
        return usize::MAX;
    }
    if __pos < __sz {
        __pos = __pos.wrapping_add(1);
    } else {
        __pos = __sz;
    }
    let mut ps = __p.add(__pos);
    while ps != __p {
        ps = ps.sub(1);
        if char_traits_i8::__Cr_eq_i8_i8_c43fb(*ps, __c) {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_rfind_i8_usize_bf41(
    __p: *const i8,
    __sz: usize,
    __s: *const i8,
    mut __pos: usize,
    __n: usize,
) -> usize {
    __pos = __pos.min(__sz);
    if __n < __sz.wrapping_sub(__pos) {
        __pos = __pos.wrapping_add(__n);
    } else {
        __pos = __sz;
    }
    let r = __Cr___find_end_classic_T_T_T_T_fn_ref_185_a724b::<i8>(
        __p,
        __p.add(__pos),
        __s,
        __s.add(__n),
        Some(char_traits_i8::__Cr_eq_i8_i8_c43fb),
    );
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_rfind_u16_usize_7807(
    __p: *const u16,
    __sz: usize,
    __s: *const u16,
    mut __pos: usize,
    __n: usize,
) -> usize {
    __pos = __pos.min(__sz);
    if __n < __sz.wrapping_sub(__pos) {
        __pos = __pos.wrapping_add(__n);
    } else {
        __pos = __sz;
    }
    let r = __Cr___find_end_classic_T_T_T_T_fn_ref_185_a724b::<u16>(
        __p,
        __p.add(__pos),
        __s,
        __s.add(__n),
        Some(__char_traits_base::<u16, u16>::eq_u16),
    );
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}
