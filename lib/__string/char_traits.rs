//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/char_traits.h

use crate::imports::{__hash_memory, __libcpp_verbose_abort_87ddb};
use crate::lib::__algorithm::fill_n::fill_n_T_usize_T_67;
use crate::lib::__algorithm::find_end::__Cr___find_end_classic_T_T_T_T_fn_ref_185_96353;
use crate::lib::__algorithm::find_first_of::__find_first_of_ce;
use crate::lib::__functional::identity::__identity;
use crate::lib::__string::constexpr_c_functions::{
    __Cr___constexpr_memmove_T_T___element_count_207_60101, __constexpr_memchr_i8_ptr, __constexpr_strlen,
};
use crate::lib::__utility::is_pointer_in_range::__is_pointer_in_range;
use crate::lib::cwchar::{
    __Cr___constexpr_wcslen_i32_ptr_b79f3, __Cr___constexpr_wcslen_i32_ptr_d0ccd, __constexpr_wmemchr_i32_ptr,
    __constexpr_wmemcmp,
};
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::__string::constexpr_c_functions::__constexpr_strlen_u8;
#[cfg(feature = "v8")]
use crate::src::copies::lib::__algorithm::find::__find_const_u16_u16___identity_0;

// The Standard does not define the base template for char_traits because it is impossible to provide
// a correct definition for arbitrary character types. Instead, it requires implementations to provide
// specializations for predefined character types like `char`, `wchar_t` and others. We provide this as
// exposition-only to document what members a char_traits specialization should provide:
// {
// using char_type  = _CharT;
// using int_type   = ...;
// using off_type   = ...;
// using pos_type   = ...;
// using state_type = ...;
//
// static void assign(char_type&, const char_type&);
// static bool eq(char_type, char_type);
// static bool lt(char_type, char_type);
//
// static int              compare(const char_type*, const char_type*, size_t);
// static size_t           length(const char_type*);
// static const char_type* find(const char_type*, size_t, const char_type&);
// static char_type*       move(char_type*, const char_type*, size_t);
// static char_type*       copy(char_type*, const char_type*, size_t);
// static char_type*       assign(char_type*, size_t, char_type);
//
// static int_type  not_eof(int_type);
// static char_type to_char_type(int_type);
// static int_type  to_int_type(char_type);
// static bool      eq_int_type(int_type, int_type);
// static int_type  eof();
// };

// char_traits<char>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct char_traits_i8 {
    pub _empty: u8,
}

impl char_traits_i8 {
    #[inline]
    pub unsafe fn __Cr_assign_i8_ref_i8_ref_88412(__c1: *mut i8, __c2: i8) { *__c1 = __c2; }

    #[inline]
    pub unsafe fn __Cr_assign_i8_ref_i8_ref_875d9(__c1: *mut i8, __c2: i8) { *__c1 = __c2; }

    /// TODO: Make this _LIBCPP_HIDE_FROM_ABI
    #[inline]
    pub unsafe fn __Cr_eq_i8_i8_630e5(__c1: i8, __c2: i8) -> bool { __c1 == __c2 }

    #[inline]
    pub unsafe fn __Cr_eq_i8_i8_c43fb(__c1: i8, __c2: i8) -> bool { __c1 == __c2 }

    #[inline]
    pub unsafe fn lt(__c1: i8, __c2: i8) -> bool { (__c1 as u8) < __c2 as u8 }

    /// __constexpr_memcmp requires a trivially lexicographically comparable type, but char is not when char is a signed
    /// type
    #[inline]
    pub unsafe fn __Cr_compare_i8_ptr_i8_ptr_usize_13fc9(__lhs: *const i8, __rhs: *const i8, __count: usize) -> i32 {
        rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, __count)
    }

    #[inline]
    pub unsafe fn __Cr_compare_i8_ptr_i8_ptr_usize_8b086(__lhs: *const i8, __rhs: *const i8, __count: usize) -> i32 {
        rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, __count)
    }

    #[inline]
    pub unsafe fn __Cr_length_i8_ptr_3c4ac(__s: *const i8) -> usize { __constexpr_strlen(__s) }

    #[inline]
    pub unsafe fn __Cr_length_i8_ptr_e0c70(__s: *const i8) -> usize { __constexpr_strlen(__s) }

    #[inline]
    pub unsafe fn __Cr_find_i8_ptr_usize_i8_ref_2a19d(__s: *const i8, __n: usize, __a: i8) -> *const i8 {
        __constexpr_memchr_i8_ptr(__s, __a, __n)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_find_i8_ptr_usize_i8_ref_e4922(__s: *const i8, __n: usize, __a: i8) -> *const i8 {
        __constexpr_memchr_i8_ptr(__s, __a, __n)
    }

    #[inline]
    pub unsafe fn __Cr_move__i8_ptr_i8_ptr_usize_3f7cf(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 {
        __Cr___constexpr_memmove_T_T___element_count_207_60101::<i8>(__s1, __s2, __n)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_move__i8_ptr_i8_ptr_usize_1df7a(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 {
        __Cr___constexpr_memmove_T_T___element_count_207_60101::<i8>(__s1, __s2, __n)
    }

    #[inline]
    pub unsafe fn __Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 {
        rt::check!(!__is_pointer_in_range::<i8>(__s1, __s1.add(__n), __s2), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"char_traits.h:148: libc++ Hardening assertion !std::__is_pointer_in_range(__s1, __s1 + __n, __s2) failed: char_traits::copy: source and destination ranges overlap\n".as_ptr()));
        __Cr___constexpr_memmove_T_T___element_count_207_60101::<i8>(__s1, __s2, __n);
        __s1
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_copy_i8_ptr_i8_ptr_usize_78697(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 {
        rt::check!(!__is_pointer_in_range::<i8>(__s1, __s1.add(__n), __s2), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"char_traits.h:148: libc++ Hardening assertion !std::__is_pointer_in_range(__s1, __s1 + __n, __s2) failed: char_traits::copy: source and destination ranges overlap\n".as_ptr()));
        __Cr___constexpr_memmove_T_T___element_count_207_60101::<i8>(__s1, __s2, __n);
        __s1
    }

    #[inline]
    pub unsafe fn assign_i8_ptr(__s: *mut i8, __n: usize, __a: i8) -> *mut i8 {
        fill_n_T_usize_T_67::<i8>(__s, __n, &raw const __a);
        __s
    }

    #[inline]
    pub unsafe fn __Cr_to_char_type_i32_461b8(__c: i32) -> i8 { __c as i8 }

    #[inline]
    pub unsafe fn __Cr_to_char_type_i32_060d1(__c: i32) -> i8 { __c as i8 }

    #[inline]
    pub unsafe fn __Cr_to_int_type_i8_0f5b0(__c: i8) -> i32 { __c as u8 as i32 }

    #[inline]
    pub unsafe fn __Cr_to_int_type_i8_ce7f6(__c: i8) -> i32 { __c as u8 as i32 }

    #[inline]
    pub unsafe fn __Cr_eq_int_type_i32_i32_c2e18(__c1: i32, __c2: i32) -> bool { __c1 == __c2 }

    #[inline]
    pub unsafe fn __Cr_eq_int_type_i32_i32_71830(__c1: i32, __c2: i32) -> bool { __c1 == __c2 }

    #[inline]
    pub unsafe fn __Cr_eof_28de6() -> i32 { -1 }

    #[inline]
    pub unsafe fn __Cr_eof_ddc83() -> i32 { -1 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __char_traits_base<_CharT, _IntT> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_CharT, _IntT)>,
}

impl<_CharT: Copy, _IntT: Copy> __char_traits_base<_CharT, _IntT> {
    #[inline]
    pub unsafe fn assign(__lhs: *mut _CharT, __rhs: _CharT) { *__lhs = __rhs; }

    #[inline]
    pub unsafe fn copy(__dest: *mut _CharT, __src: *const _CharT, __n: usize) -> *mut _CharT {
        rt::check!(!__is_pointer_in_range::<_CharT>(__dest, __dest.add(__n), __src), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"char_traits.h:213: libc++ Hardening assertion !std::__is_pointer_in_range(__dest, __dest + __n, __src) failed: char_traits::copy: source and destination ranges overlap\n".as_ptr()));
        __Cr___constexpr_memmove_T_T___element_count_207_60101::<_CharT>(__dest, __src, __n)
    }
}

impl __char_traits_base<i32, u32> {
    #[inline]
    pub unsafe fn eq(__lhs: i32, __rhs: i32) -> bool { __lhs == __rhs }

    #[inline]
    pub unsafe fn move_(__dest: *mut i32, __src: *const i32, __n: usize) -> *mut i32 {
        __Cr___constexpr_memmove_T_T___element_count_207_60101::<i32>(__dest, __src, __n)
    }

    #[inline]
    pub unsafe fn assign_i32_ptr(__str: *mut i32, __n: usize, __fill_char: i32) -> *mut i32 {
        fill_n_T_usize_T_67::<i32>(__str, __n, &raw const __fill_char);
        __str
    }
}

// char_traits<wchar_t>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct char_traits_i32 {
    pub _empty: u8,
}

impl char_traits_i32 {
    #[inline]
    pub unsafe fn compare(__s1: *const i32, __s2: *const i32, __n: usize) -> i32 {
        if __n == 0 {
            return 0;
        }
        __constexpr_wmemcmp(__s1, __s2, __n)
    }

    #[inline]
    pub unsafe fn __Cr_length_i32_ptr_27660(__s: *const i32) -> usize { __Cr___constexpr_wcslen_i32_ptr_d0ccd(__s) }

    #[inline]
    pub unsafe fn __Cr_length_i32_ptr_47f49(__s: *const i32) -> usize { __Cr___constexpr_wcslen_i32_ptr_b79f3(__s) }

    #[inline]
    pub unsafe fn find(__s: *const i32, __n: usize, __a: i32) -> *const i32 {
        __constexpr_wmemchr_i32_ptr(__s, __a, __n)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct char_traits_u8 {
    pub _empty: u8,
}

impl char_traits_u8 {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn length(__str: *const u8) -> usize { __constexpr_strlen_u8(__str) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct char_traits_u16 {
    pub _empty: u8,
}

impl char_traits_u16 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find(__s: *const u16, __n: usize, __a: u16) -> *const u16 {
        let proj = rt::room!(__identity);
        let match_ = __find_const_u16_u16___identity_0(__s, __s.add(__n), __a, proj);
        if match_ == __s.add(__n) {
            return std::ptr::null::<u16>();
        }
        match_
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn compare(mut __s1: *const u16, mut __s2: *const u16, mut __n: usize) -> i32 {
        while __n != 0 {
            if __char_traits_base::<u16, u16>::lt(*__s1, *__s2) {
                return -1;
            }
            if __char_traits_base::<u16, u16>::lt(*__s2, *__s1) {
                return 1;
            }
            __n = __n.wrapping_sub(1);
            __s1 = __s1.add(1);
            __s2 = __s2.add(1);
        }
        0
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn length(mut __s: *const u16) -> usize {
        let mut len: usize = 0;
        while !__char_traits_base::<u16, u16>::eq_u16(*__s, 0) {
            len = len.wrapping_add(1);
            __s = __s.add(1);
        }
        len
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct char_traits_u32 {
    pub _empty: u8,
}

impl char_traits_u32 {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn length(mut __s: *const u32) -> usize {
        let mut len: usize = 0;
        while !__char_traits_base::<u32, u32>::eq_u32(*__s, 0) {
            len = len.wrapping_add(1);
            __s = __s.add(1);
        }
        len
    }
}

// helper fns for basic_string and string_view

/// __str_find
#[inline]
pub unsafe fn __str_find_i8_usize_ff0a(__p: *const i8, __sz: usize, __c: i8, __pos: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    let r: *const i8 =
        char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_2a19d(__p.add(__pos), __sz.wrapping_sub(__pos), __c);
    if r.is_null() {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_i32_usize_5cdc(__p: *const i32, __sz: usize, __c: i32, __pos: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    let r: *const i32 = char_traits_i32::find(__p.add(__pos), __sz.wrapping_sub(__pos), __c);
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
        __first1 = char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_2a19d(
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
        if char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_13fc9(__first1, __first2, len2 as usize) == 0 {
            return __first1;
        }
        __first1 = __first1.add(1);
    }
}

#[inline]
pub unsafe fn __search_substring_i32_char_traits_i32(
    mut __first1: *const i32,
    __last1: *const i32,
    __first2: *const i32,
    __last2: *const i32,
) -> *const i32 {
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
        __first1 = char_traits_i32::find(__first1, len1.wrapping_sub(len2).wrapping_add(1) as usize, f2);
        if __first1.is_null() {
            return __last1;
        }
        // It is faster to compare from the first byte of __first1 even if we
        // already know that it matches the first byte of __first2: this is because
        // __first2 is most likely aligned, as it is user's "pattern" string, and
        // __first1 + 1 is most likely not aligned, as the match is in the middle of
        // the string.
        if char_traits_i32::compare(__first1, __first2, len2 as usize) == 0 {
            return __first1;
        }
        __first1 = __first1.add(1);
    }
}

#[inline]
pub unsafe fn __str_find_i8_usize_dccf(__p: *const i8, __sz: usize, __s: *const i8, __pos: usize, __n: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    // There is nothing to search, just return __pos.
    if __n == 0 {
        return __pos;
    }
    let r: *const i8 = __search_substring_i8_char_traits_i8(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_i32_usize_638e(
    __p: *const i32,
    __sz: usize,
    __s: *const i32,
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
    let r: *const i32 = __search_substring_i32_char_traits_i32(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

// __str_rfind

#[inline]
pub unsafe fn __str_rfind_i8_usize_b88c(__p: *const i8, __sz: usize, __c: i8, mut __pos: usize) -> usize {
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
        if char_traits_i8::__Cr_eq_i8_i8_630e5(*ps, __c) {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_rfind_i32_usize_4eea(__p: *const i32, __sz: usize, __c: i32, mut __pos: usize) -> usize {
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
        if __char_traits_base::<i32, u32>::eq(*ps, __c) {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_rfind_i8_usize_d1f7(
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
    let r: *const i8 = __Cr___find_end_classic_T_T_T_T_fn_ref_185_96353::<i8>(
        __p,
        __p.add(__pos),
        __s,
        __s.add(__n),
        Some(char_traits_i8::__Cr_eq_i8_i8_630e5),
    );
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_rfind_i32_usize_8905(
    __p: *const i32,
    __sz: usize,
    __s: *const i32,
    mut __pos: usize,
    __n: usize,
) -> usize {
    __pos = __pos.min(__sz);
    if __n < __sz.wrapping_sub(__pos) {
        __pos = __pos.wrapping_add(__n);
    } else {
        __pos = __sz;
    }
    let r: *const i32 = __Cr___find_end_classic_T_T_T_T_fn_ref_185_96353::<i32>(
        __p,
        __p.add(__pos),
        __s,
        __s.add(__n),
        Some(__char_traits_base::<i32, u32>::eq),
    );
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

/// __str_find_first_of
#[inline]
pub unsafe fn __str_find_first_of_i8_usize_d8af(
    __p: *const i8,
    __sz: usize,
    __s: *const i8,
    __pos: usize,
    __n: usize,
) -> usize {
    if __pos >= __sz || __n == 0 {
        return usize::MAX;
    }
    let r: *const i8 = __find_first_of_ce::<i8>(
        __p.add(__pos),
        __p.add(__sz),
        __s,
        __s.add(__n),
        Some(char_traits_i8::__Cr_eq_i8_i8_630e5),
    );
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_first_of_i32_usize_95a8(
    __p: *const i32,
    __sz: usize,
    __s: *const i32,
    __pos: usize,
    __n: usize,
) -> usize {
    if __pos >= __sz || __n == 0 {
        return usize::MAX;
    }
    let r: *const i32 = __find_first_of_ce::<i32>(
        __p.add(__pos),
        __p.add(__sz),
        __s,
        __s.add(__n),
        Some(__char_traits_base::<i32, u32>::eq),
    );
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

/// __str_find_last_of
#[inline]
pub unsafe fn __str_find_last_of_i8_usize_29d4(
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
        let mut ps = __p.add(__pos);
        while ps != __p {
            ps = ps.sub(1);
            let r: *const i8 = char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_2a19d(__s, __n, *ps);
            if !r.is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_find_last_of_i32_usize_9eeb(
    __p: *const i32,
    __sz: usize,
    __s: *const i32,
    mut __pos: usize,
    __n: usize,
) -> usize {
    if __n != 0 {
        if __pos < __sz {
            __pos = __pos.wrapping_add(1);
        } else {
            __pos = __sz;
        }
        let mut ps = __p.add(__pos);
        while ps != __p {
            ps = ps.sub(1);
            let r: *const i32 = char_traits_i32::find(__s, __n, *ps);
            if !r.is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
        }
    }
    usize::MAX
}

/// __str_find_first_not_of
#[inline]
pub unsafe fn __str_find_first_not_of_i8_usize_7c14(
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
            if char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_2a19d(__s, __n, *ps).is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
            ps = ps.add(1);
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_find_first_not_of_i32_usize_5821(
    __p: *const i32,
    __sz: usize,
    __s: *const i32,
    __pos: usize,
    __n: usize,
) -> usize {
    if __pos < __sz {
        let pe = __p.add(__sz);
        let mut ps = __p.add(__pos);
        while ps != pe {
            if char_traits_i32::find(__s, __n, *ps).is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
            ps = ps.add(1);
        }
    }
    usize::MAX
}

/// __str_find_last_not_of
#[inline]
pub unsafe fn __str_find_last_not_of_i8_usize_838a(
    __p: *const i8,
    __sz: usize,
    __s: *const i8,
    mut __pos: usize,
    __n: usize,
) -> usize {
    if __pos < __sz {
        __pos = __pos.wrapping_add(1);
    } else {
        __pos = __sz;
    }
    let mut ps = __p.add(__pos);
    while ps != __p {
        ps = ps.sub(1);
        if char_traits_i8::__Cr_find_i8_ptr_usize_i8_ref_2a19d(__s, __n, *ps).is_null() {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_find_last_not_of_i32_usize_52ed(
    __p: *const i32,
    __sz: usize,
    __s: *const i32,
    mut __pos: usize,
    __n: usize,
) -> usize {
    if __pos < __sz {
        __pos = __pos.wrapping_add(1);
    } else {
        __pos = __sz;
    }
    let mut ps = __p.add(__pos);
    while ps != __p {
        ps = ps.sub(1);
        if char_traits_i32::find(__s, __n, *ps).is_null() {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __do_string_hash(__p: *const i8, __e: *const i8) -> usize {
    __hash_memory(__p as *const rt::c_void, (rt::ptr_diff(__e, __p) as usize).wrapping_mul(size_of::<i8>()))
}
