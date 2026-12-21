// Copyright (C) 1991-2020 Free Software Foundation, Inc.
// This file is part of the GNU C Library.
//
// The GNU C Library is free software; you can redistribute it and/or
// modify it under the terms of the GNU Lesser General Public
// License as published by the Free Software Foundation; either
// version 2.1 of the License, or (at your option) any later version.
//
// The GNU C Library is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
// Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with the GNU C Library; if not, see
// <https://www.gnu.org/licenses/>.
//
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/string.h, third_party/libc++/src/include/__string/char_traits.h, third_party/libc++/src/include/__string/constexpr_c_functions.h, third_party/libc++/src/include/string

use std::marker::PhantomData;
use crate::imports;
use crate::imports::{__hash_memory, __libcpp_verbose_abort};
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::iterator;
use crate::lib::algorithm::{__find_end_classic, __find_first_of_ce, __find_identity_const, fill_n};
use crate::lib::compare::strong_ordering;
use crate::lib::cwchar::{__constexpr_wcslen, __constexpr_wcslen_2, __constexpr_wmemchr_i32, __constexpr_wmemcmp};
use crate::lib::functional::__identity;
use crate::lib::iterator::{Distance, __wrap_iter, distance, eq_wrap_iter, istreambuf_iterator, sub_wrap_iter};
use crate::lib::memory::{
    __allocate_at_least_i32, __allocate_at_least_i8, __allocation_result, __to_address, allocator, allocator_traits,
    pointer_traits,
};
use crate::lib::stdexcept::{__throw_length_error, __throw_out_of_range};
use crate::lib::string_view::{__assume_valid, basic_string_view, cmp_i8, string_view, u16string_view, wstring_view};
use crate::lib::type_traits::false_type;
use crate::lib::utility::{
    __element_count, __exception_guard_exceptions, __exception_guard_noexceptions, __is_pointer_in_range,
    __make_exception_guard, __make_scope_guard, __scope_guard, __uninitialized_tag, swap_mut,
};
use crate::src::base::logging::EqWithValue;
use crate::test_::unittests::parser::scanner_streams_unittest::Length;
use crate::third_party::libc__::src::src::string::Resize;
#[cfg(feature = "v8")]
use crate::src::copies::lib::string::__str_rfind_u16;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn memchr_mut(__s: Ptr<rt::c_void>, __c: i32, __n: usize) -> Ptr<rt::c_void> { rt::memchr(__s, __c, __n) }

#[inline(always)]
pub unsafe fn memchr(__s: Ptr<rt::c_void>, __c: i32, __n: usize) -> Ptr<rt::c_void> { rt::memchr(__s, __c, __n) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn strchr(__s: Ptr<i8>, __c: i32) -> Ptr<i8> { Ptr::new(imports::strchr(__s.raw(), __c)) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn strchr_str(__s: Ptr<i8>, __c: i32) -> Ptr<i8> { Ptr::new(imports::strchr(__s.raw(), __c)) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn strrchr(__s: Ptr<i8>, __c: i32) -> Ptr<i8> { Ptr::new(imports::strrchr(__s.raw(), __c)) }

#[cfg(feature = "testing")]
#[inline(always)]
pub unsafe fn strrchr_str(__s: Ptr<i8>, __c: i32) -> Ptr<i8> { Ptr::new(imports::strrchr(__s.raw(), __c)) }

#[cfg(feature = "tests")]
#[inline(always)]
pub unsafe fn strstr(__haystack: Ptr<i8>, __needle: Ptr<i8>) -> Ptr<i8> {
    Ptr::new(imports::strstr(__haystack.raw(), __needle.raw()))
}

#[cfg(feature = "testing")]
#[inline(always)]
pub unsafe fn strstr_str(__haystack: Ptr<i8>, __needle: Ptr<i8>) -> Ptr<i8> {
    Ptr::new(imports::strstr(__haystack.raw(), __needle.raw()))
}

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
pub struct CharTraitsI8 {
    pub _empty: u8,
}

impl CharTraitsI8 {
    #[inline]
    pub unsafe fn assign(__c1: Ptr<i8>, __c2: i8) { *__c1.m() = __c2; }

    #[inline]
    pub unsafe fn assign_2(__c1: Ptr<i8>, __c2: i8) { *__c1.m() = __c2; }

    /// TODO: Make this _LIBCPP_HIDE_FROM_ABI
    #[inline]
    pub unsafe fn eq(__c1: i8, __c2: i8) -> bool { __c1 == __c2 }

    #[inline]
    pub unsafe fn eq_2(__c1: i8, __c2: i8) -> bool { __c1 == __c2 }

    #[inline]
    pub unsafe fn lt(__c1: i8, __c2: i8) -> bool { (__c1 as u8) < __c2 as u8 }

    /// __constexpr_memcmp requires a trivially lexicographically comparable type, but char is not when char is a signed
    /// type
    #[inline]
    pub unsafe fn compare(__lhs: Ptr<i8>, __rhs: Ptr<i8>, __count: usize) -> i32 {
        rt::memcmp(__lhs.cast::<rt::c_void>(), __rhs.cast::<rt::c_void>(), __count)
    }

    #[inline]
    pub unsafe fn compare_2(__lhs: Ptr<i8>, __rhs: Ptr<i8>, __count: usize) -> i32 {
        rt::memcmp(__lhs.cast::<rt::c_void>(), __rhs.cast::<rt::c_void>(), __count)
    }

    #[inline]
    pub unsafe fn length(__s: Ptr<i8>) -> usize { __constexpr_strlen(__s) }

    #[inline]
    pub unsafe fn length_2(__s: Ptr<i8>) -> usize { __constexpr_strlen(__s) }

    #[inline]
    pub unsafe fn find(__s: Ptr<i8>, __n: usize, __a: i8) -> Ptr<i8> { __constexpr_memchr(__s, __a, __n) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_2(__s: Ptr<i8>, __n: usize, __a: i8) -> Ptr<i8> { __constexpr_memchr(__s, __a, __n) }

    #[inline]
    pub unsafe fn move_(__s1: Ptr<i8>, __s2: Ptr<i8>, __n: usize) -> Ptr<i8> { __constexpr_memmove(__s1, __s2, __n) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn move__2(__s1: Ptr<i8>, __s2: Ptr<i8>, __n: usize) -> Ptr<i8> { __constexpr_memmove(__s1, __s2, __n) }

    #[inline]
    pub unsafe fn copy(__s1: Ptr<i8>, __s2: Ptr<i8>, __n: usize) -> Ptr<i8> {
        rt::check!(!__is_pointer_in_range(__s1, __s1.add(__n), __s2), __libcpp_verbose_abort(c"%s".as_ptr(), c"char_traits.h:148: libc++ Hardening assertion !std::__is_pointer_in_range(__s1, __s1 + __n, __s2) failed: char_traits::copy: source and destination ranges overlap\n".as_ptr() as *mut i8));
        __constexpr_memmove(__s1, __s2, __n);
        __s1
    }

    #[inline]
    pub unsafe fn copy_2(__s1: Ptr<i8>, __s2: Ptr<i8>, __n: usize) -> Ptr<i8> {
        rt::check!(!__is_pointer_in_range(__s1, __s1.add(__n), __s2), __libcpp_verbose_abort(c"%s".as_ptr(), c"char_traits.h:148: libc++ Hardening assertion !std::__is_pointer_in_range(__s1, __s1 + __n, __s2) failed: char_traits::copy: source and destination ranges overlap\n".as_ptr() as *mut i8));
        __constexpr_memmove(__s1, __s2, __n);
        __s1
    }

    #[inline]
    pub unsafe fn assign_ptr(__s: Ptr<i8>, __n: usize, __a: i8) -> Ptr<i8> {
        fill_n(__s, __n, __a.p());
        __s
    }

    #[inline]
    pub unsafe fn to_char_type(__c: i32) -> i8 { __c as i8 }

    #[inline]
    pub unsafe fn to_char_type_2(__c: i32) -> i8 { __c as i8 }

    #[inline]
    pub unsafe fn to_int_type(__c: i8) -> i32 { __c as u8 as i32 }

    #[inline]
    pub unsafe fn to_int_type_2(__c: i8) -> i32 { __c as u8 as i32 }

    #[inline]
    pub unsafe fn eq_int_type(__c1: i32, __c2: i32) -> bool { __c1 == __c2 }

    #[inline]
    pub unsafe fn eq_int_type_2(__c1: i32, __c2: i32) -> bool { __c1 == __c2 }

    #[inline]
    pub unsafe fn eof() -> i32 { -1 }

    #[inline]
    pub unsafe fn eof_2() -> i32 { -1 }
}

rt::forward!(CharTraitsI8 as Eq<i8>: eq(__c1: i8, __c2: i8) -> bool = Self::eq_2);
rt::forward!(CharTraitsI8 as Compare<i8>: compare(__lhs: Ptr<i8>, __rhs: Ptr<i8>, __count: usize) -> i32 = Self::compare_2);
rt::forward!(CharTraitsI8 as Length<i8>: length(__s: Ptr<i8>) -> usize = Self::length_2);
#[cfg(feature = "v8")]
rt::forward!(CharTraitsI8 as Find<i8>: find(__s: Ptr<i8>, __n: usize, __a: i8) -> Ptr<i8> = Self::find_2);
rt::forward!(CharTraitsI8 as Move<i8>: move_(__s1: Ptr<i8>, __s2: Ptr<i8>, __n: usize) -> Ptr<i8> = Self::move_);
rt::forward!(CharTraitsI8 as Assign<i8>: assign(__s: Ptr<i8>, __n: usize, __a: i8) -> Ptr<i8> = Self::assign_ptr);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __char_traits_base<_CharT, _IntT> {
    pub _empty: u8,
    pub _of: PhantomData<(_CharT, _IntT)>,
}

impl<_CharT: Copy, _IntT: Copy> __char_traits_base<_CharT, _IntT> {
    #[inline]
    pub unsafe fn assign(__lhs: Ptr<_CharT>, __rhs: _CharT) { *__lhs.m() = __rhs; }

    #[inline]
    pub unsafe fn copy(__dest: Ptr<_CharT>, __src: Ptr<_CharT>, __n: usize) -> Ptr<_CharT> {
        rt::check!(!__is_pointer_in_range(__dest, __dest.add(__n), __src), __libcpp_verbose_abort(c"%s".as_ptr(), c"char_traits.h:213: libc++ Hardening assertion !std::__is_pointer_in_range(__dest, __dest + __n, __src) failed: char_traits::copy: source and destination ranges overlap\n".as_ptr() as *mut i8));
        __constexpr_memmove(__dest, __src, __n)
    }
}

impl __char_traits_base<i32, u32> {
    #[inline]
    pub unsafe fn eq(__lhs: i32, __rhs: i32) -> bool { __lhs == __rhs }

    #[inline]
    pub unsafe fn move_(__dest: Ptr<i32>, __src: Ptr<i32>, __n: usize) -> Ptr<i32> {
        __constexpr_memmove(__dest, __src, __n)
    }

    #[inline]
    pub unsafe fn assign_i32(__str: Ptr<i32>, __n: usize, __fill_char: i32) -> Ptr<i32> {
        fill_n(__str, __n, __fill_char.p());
        __str
    }
}

rt::forward!(__char_traits_base<i32, u32> as Eq<i32>: eq(__lhs: i32, __rhs: i32) -> bool = Self::eq);
rt::forward!(__char_traits_base<i32, u32> as Move<i32>: move_(__dest: Ptr<i32>, __src: Ptr<i32>, __n: usize) -> Ptr<i32> = Self::move_);
rt::forward!(__char_traits_base<i32, u32> as Assign<i32>: assign(__str: Ptr<i32>, __n: usize, __fill_char: i32) -> Ptr<i32> = Self::assign_i32);

// char_traits<wchar_t>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharTraitsI32 {
    pub _empty: u8,
}

impl CharTraitsI32 {
    #[inline]
    pub unsafe fn compare(__s1: Ptr<i32>, __s2: Ptr<i32>, __n: usize) -> i32 {
        if __n == 0 {
            return 0;
        }
        __constexpr_wmemcmp(__s1, __s2, __n)
    }

    #[inline]
    pub unsafe fn length(__s: Ptr<i32>) -> usize { __constexpr_wcslen(__s) }

    #[inline]
    pub unsafe fn length_2(__s: Ptr<i32>) -> usize { __constexpr_wcslen_2(__s) }

    #[inline]
    pub unsafe fn find(__s: Ptr<i32>, __n: usize, __a: i32) -> Ptr<i32> { __constexpr_wmemchr_i32(__s, __a, __n) }
}

rt::forward!(CharTraitsI32 as Compare<i32>: compare(__s1: Ptr<i32>, __s2: Ptr<i32>, __n: usize) -> i32 = Self::compare);
rt::forward!(CharTraitsI32 as Length<i32>: length(__s: Ptr<i32>) -> usize = Self::length);
rt::forward!(CharTraitsI32 as Find<i32>: find(__s: Ptr<i32>, __n: usize, __a: i32) -> Ptr<i32> = Self::find);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharTraitsU8 {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl CharTraitsU8 {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn length(__str: Ptr<u8>) -> usize {
        crate::test_::common::copies::lib::string::__constexpr_strlen(__str)
    }
}

#[cfg(feature = "testing")]
rt::forward!(CharTraitsU8 as Length<u8>: length(__str: Ptr<u8>) -> usize = Self::length);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharTraitsU16 {
    pub _empty: u8,
}

impl CharTraitsU16 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find(__s: Ptr<u16>, __n: usize, __a: u16) -> Ptr<u16> {
        let proj = rt::room!(__identity);
        let match_ = __find_identity_const(__s, __s.add(__n), __a, proj);
        if match_ == __s.add(__n) {
            return Ptr::null();
        }
        match_
    }
}

#[cfg(feature = "v8")]
rt::forward!(CharTraitsU16 as Find<u16>: find(__s: Ptr<u16>, __n: usize, __a: u16) -> Ptr<u16> = Self::find);

impl CharTraitsU16 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn compare(mut __s1: Ptr<u16>, mut __s2: Ptr<u16>, mut __n: usize) -> i32 {
        while __n != 0 {
            if __char_traits_base::<u16, u16>::lt(*__s1, *__s2) {
                return -1;
            }
            if __char_traits_base::<u16, u16>::lt(*__s2, *__s1) {
                return 1;
            }
            __n -= 1;
            __s1 = __s1.add(1);
            __s2 = __s2.add(1);
        }
        0
    }
}

#[cfg(feature = "v8")]
rt::forward!(CharTraitsU16 as Compare<u16>: compare(__s1: Ptr<u16>, __s2: Ptr<u16>, __n: usize) -> i32 = Self::compare);

impl CharTraitsU16 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn length(mut __s: Ptr<u16>) -> usize {
        let mut len: usize = 0;
        while !__char_traits_base::<u16, u16>::eq(*__s, 0) {
            len = len.wrapping_add(1);
            __s = __s.add(1);
        }
        len
    }
}

#[cfg(feature = "v8")]
rt::forward!(CharTraitsU16 as Length<u16>: length(__s: Ptr<u16>) -> usize = Self::length);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharTraitsU32 {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl CharTraitsU32 {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn length(mut __s: Ptr<u32>) -> usize {
        let mut len: usize = 0;
        while !__char_traits_base::<u32, u32>::eq(*__s, 0) {
            len = len.wrapping_add(1);
            __s = __s.add(1);
        }
        len
    }
}

#[cfg(feature = "testing")]
rt::forward!(CharTraitsU32 as Length<u32>: length(__s: Ptr<u32>) -> usize = Self::length);

pub trait Find<T>: Sized {
    unsafe fn find(__s: Ptr<T>, __n: usize, __a: T) -> Ptr<T>;
}

// helper fns for basic_string and string_view

/// __str_find
#[inline]
pub unsafe fn __str_find_i8(__p: Ptr<i8>, __sz: usize, __c: i8, __pos: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    let r: Ptr<i8> = CharTraitsI8::find(__p.add(__pos), __sz.wrapping_sub(__pos), __c);
    if r.is_null() {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find<_CharT: Copy, _Traits: Copy>(__p: Ptr<_CharT>, __sz: usize, __c: _CharT, __pos: usize) -> usize
where
    _Traits: Find<_CharT>,
{
    if __pos > __sz {
        return usize::MAX;
    }
    let r = <_Traits as Find<_CharT>>::find(__p.add(__pos), __sz.wrapping_sub(__pos), __c);
    if r.is_null() {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_i32(__p: Ptr<i32>, __sz: usize, __c: i32, __pos: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    let r: Ptr<i32> = CharTraitsI32::find(__p.add(__pos), __sz.wrapping_sub(__pos), __c);
    if r.is_null() {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

rt::forward!(Ptr<i8> as StrFind<i8, CharTraitsI8>: __str_find(__p: Self, __sz: usize, __c: i8, __pos: usize) -> usize = __str_find_i8);
rt::forward!(Ptr<i32> as StrFind<i32, CharTraitsI32>: __str_find(__p: Self, __sz: usize, __c: i32, __pos: usize) -> usize = __str_find_i32);

pub trait Compare<T>: Sized {
    unsafe fn compare(__s1: Ptr<T>, __s2: Ptr<T>, __n: usize) -> i32;
}

#[inline]
pub unsafe fn __search_substring_i8(
    mut __first1: Ptr<i8>,
    __last1: Ptr<i8>,
    __first2: Ptr<i8>,
    __last2: Ptr<i8>,
) -> Ptr<i8> {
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
        __first1 = CharTraitsI8::find(__first1, len1.wrapping_sub(len2).wrapping_add(1) as usize, f2);
        if __first1.is_null() {
            return __last1;
        }
        // It is faster to compare from the first byte of __first1 even if we
        // already know that it matches the first byte of __first2: this is because
        // __first2 is most likely aligned, as it is user's "pattern" string, and
        // __first1 + 1 is most likely not aligned, as the match is in the middle of
        // the string.
        if CharTraitsI8::compare(__first1, __first2, len2 as usize) == 0 {
            return __first1;
        }
        __first1 = __first1.add(1);
    }
}

#[inline]
pub unsafe fn __search_substring<_CharT: Copy, _Traits: Copy>(
    mut __first1: Ptr<_CharT>,
    __last1: Ptr<_CharT>,
    __first2: Ptr<_CharT>,
    __last2: Ptr<_CharT>,
) -> Ptr<_CharT>
where
    _Traits: Find<_CharT> + Compare<_CharT>,
{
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
        __first1 = <_Traits as Find<_CharT>>::find(__first1, len1.wrapping_sub(len2).wrapping_add(1) as usize, f2);
        if __first1.is_null() {
            return __last1;
        }
        // It is faster to compare from the first byte of __first1 even if we
        // already know that it matches the first byte of __first2: this is because
        // __first2 is most likely aligned, as it is user's "pattern" string, and
        // __first1 + 1 is most likely not aligned, as the match is in the middle of
        // the string.
        if <_Traits as Compare<_CharT>>::compare(__first1, __first2, len2 as usize) == 0 {
            return __first1;
        }
        __first1 = __first1.add(1);
    }
}

#[inline]
pub unsafe fn __str_find_with_n_i8(__p: Ptr<i8>, __sz: usize, __s: Ptr<i8>, __pos: usize, __n: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    // There is nothing to search, just return __pos.
    if __n == 0 {
        return __pos;
    }
    let r: Ptr<i8> = __search_substring_i8(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_with_n<_CharT: Copy, _Traits: Copy>(
    __p: Ptr<_CharT>,
    __sz: usize,
    __s: Ptr<_CharT>,
    __pos: usize,
    __n: usize,
) -> usize
where
    _Traits: Find<_CharT> + Compare<_CharT>,
{
    if __pos > __sz {
        return usize::MAX;
    }
    // There is nothing to search, just return __pos.
    if __n == 0 {
        return __pos;
    }
    let r = __search_substring::<_, _Traits>(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_with_n_i32(__p: Ptr<i32>, __sz: usize, __s: Ptr<i32>, __pos: usize, __n: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    // There is nothing to search, just return __pos.
    if __n == 0 {
        return __pos;
    }
    let r: Ptr<i32> = __search_substring::<_, CharTraitsI32>(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

rt::forward!(Ptr<i8> as StrFindWithValue<CharTraitsI8>: __str_find(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_find_with_n_i8);
rt::forward!(Ptr<i32> as StrFindWithValue<CharTraitsI32>: __str_find(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_find_with_n_i32);

pub trait Eq<T>: Sized {
    unsafe fn eq(__lhs: T, __rhs: T) -> bool;
}

// __str_rfind

#[inline]
pub unsafe fn __str_rfind_i8(__p: Ptr<i8>, __sz: usize, __c: i8, mut __pos: usize) -> usize {
    if __sz < 1 {
        return usize::MAX;
    }
    if __pos < __sz {
        __pos += 1;
    } else {
        __pos = __sz;
    }
    let mut ps = __p.add(__pos);
    while ps != __p {
        ps = ps.sub(1);
        if CharTraitsI8::eq(*ps, __c) {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_rfind<_CharT: Copy, T: Copy>(__p: Ptr<_CharT>, __sz: usize, __c: _CharT, mut __pos: usize) -> usize
where
    T: Eq<_CharT>,
{
    if __sz < 1 {
        return usize::MAX;
    }
    if __pos < __sz {
        __pos += 1;
    } else {
        __pos = __sz;
    }
    let mut ps = __p.add(__pos);
    while ps != __p {
        ps = ps.sub(1);
        if <T as Eq<_CharT>>::eq(*ps, __c) {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_rfind_with_n_i8(__p: Ptr<i8>, __sz: usize, __s: Ptr<i8>, mut __pos: usize, __n: usize) -> usize {
    __pos = __pos.min(__sz);
    if __n < __sz.wrapping_sub(__pos) {
        __pos = __pos.wrapping_add(__n);
    } else {
        __pos = __sz;
    }
    let r: Ptr<i8> = __find_end_classic(__p, __p.add(__pos), __s, __s.add(__n), Some(CharTraitsI8::eq));
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_rfind_with_n_i32(__p: Ptr<i32>, __sz: usize, __s: Ptr<i32>, mut __pos: usize, __n: usize) -> usize {
    __pos = __pos.min(__sz);
    if __n < __sz.wrapping_sub(__pos) {
        __pos = __pos.wrapping_add(__n);
    } else {
        __pos = __sz;
    }
    let r: Ptr<i32> =
        __find_end_classic(__p, __p.add(__pos), __s, __s.add(__n), Some(__char_traits_base::<i32, u32>::eq));
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

rt::forward!(Ptr<i8> as StrRfind<CharTraitsI8>: __str_rfind(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_rfind_with_n_i8);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u16> as StrRfind<CharTraitsU16>: __str_rfind(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_rfind_u16);
rt::forward!(Ptr<i32> as StrRfind<CharTraitsI32>: __str_rfind(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_rfind_with_n_i32);

/// __str_find_first_of
#[inline]
pub unsafe fn __str_find_first_of_i8(__p: Ptr<i8>, __sz: usize, __s: Ptr<i8>, __pos: usize, __n: usize) -> usize {
    if __pos >= __sz || __n == 0 {
        return usize::MAX;
    }
    let r: Ptr<i8> = __find_first_of_ce(__p.add(__pos), __p.add(__sz), __s, __s.add(__n), Some(CharTraitsI8::eq));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_first_of_i32(__p: Ptr<i32>, __sz: usize, __s: Ptr<i32>, __pos: usize, __n: usize) -> usize {
    if __pos >= __sz || __n == 0 {
        return usize::MAX;
    }
    let r: Ptr<i32> =
        __find_first_of_ce(__p.add(__pos), __p.add(__sz), __s, __s.add(__n), Some(__char_traits_base::<i32, u32>::eq));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

rt::forward!(Ptr<i8> as StrFindFirstOf<CharTraitsI8>: __str_find_first_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_find_first_of_i8);
rt::forward!(Ptr<i32> as StrFindFirstOf<CharTraitsI32>: __str_find_first_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_find_first_of_i32);

/// __str_find_last_of
#[inline]
pub unsafe fn __str_find_last_of_i8(__p: Ptr<i8>, __sz: usize, __s: Ptr<i8>, mut __pos: usize, __n: usize) -> usize {
    if __n != 0 {
        if __pos < __sz {
            __pos += 1;
        } else {
            __pos = __sz;
        }
        let mut ps = __p.add(__pos);
        while ps != __p {
            ps = ps.sub(1);
            let r: Ptr<i8> = CharTraitsI8::find(__s, __n, *ps);
            if !r.is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_find_last_of_i32(__p: Ptr<i32>, __sz: usize, __s: Ptr<i32>, mut __pos: usize, __n: usize) -> usize {
    if __n != 0 {
        if __pos < __sz {
            __pos += 1;
        } else {
            __pos = __sz;
        }
        let mut ps = __p.add(__pos);
        while ps != __p {
            ps = ps.sub(1);
            let r: Ptr<i32> = CharTraitsI32::find(__s, __n, *ps);
            if !r.is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
        }
    }
    usize::MAX
}

rt::forward!(Ptr<i8> as StrFindLastOf<CharTraitsI8>: __str_find_last_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_find_last_of_i8);
rt::forward!(Ptr<i32> as StrFindLastOf<CharTraitsI32>: __str_find_last_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_find_last_of_i32);

/// __str_find_first_not_of
#[inline]
pub unsafe fn __str_find_first_not_of_i8(__p: Ptr<i8>, __sz: usize, __s: Ptr<i8>, __pos: usize, __n: usize) -> usize {
    if __pos < __sz {
        let pe = __p.add(__sz);
        let mut ps = __p.add(__pos);
        while ps != pe {
            if CharTraitsI8::find(__s, __n, *ps).is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
            ps = ps.add(1);
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_find_first_not_of<_CharT: Copy, _Traits: Copy>(
    __p: Ptr<_CharT>,
    __sz: usize,
    __s: Ptr<_CharT>,
    __pos: usize,
    __n: usize,
) -> usize
where
    _Traits: Find<_CharT>,
{
    if __pos < __sz {
        let pe = __p.add(__sz);
        let mut ps = __p.add(__pos);
        while ps != pe {
            if <_Traits as Find<_CharT>>::find(__s, __n, *ps).is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
            ps = ps.add(1);
        }
    }
    usize::MAX
}

/// __str_find_last_not_of
#[inline]
pub unsafe fn __str_find_last_not_of_i8(
    __p: Ptr<i8>,
    __sz: usize,
    __s: Ptr<i8>,
    mut __pos: usize,
    __n: usize,
) -> usize {
    if __pos < __sz {
        __pos += 1;
    } else {
        __pos = __sz;
    }
    let mut ps = __p.add(__pos);
    while ps != __p {
        ps = ps.sub(1);
        if CharTraitsI8::find(__s, __n, *ps).is_null() {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_find_last_not_of_i32(
    __p: Ptr<i32>,
    __sz: usize,
    __s: Ptr<i32>,
    mut __pos: usize,
    __n: usize,
) -> usize {
    if __pos < __sz {
        __pos += 1;
    } else {
        __pos = __sz;
    }
    let mut ps = __p.add(__pos);
    while ps != __p {
        ps = ps.sub(1);
        if CharTraitsI32::find(__s, __n, *ps).is_null() {
            return rt::ptr_diff(ps, __p) as usize;
        }
    }
    usize::MAX
}

rt::forward!(Ptr<i8> as StrFindLastNotOf<CharTraitsI8>: __str_find_last_not_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_find_last_not_of_i8);
rt::forward!(Ptr<i32> as StrFindLastNotOf<CharTraitsI32>: __str_find_last_not_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize = __str_find_last_not_of_i32);

#[inline]
pub unsafe fn __do_string_hash(__p: Ptr<i8>, __e: Ptr<i8>) -> usize {
    __hash_memory(__p.raw() as *const rt::c_void, (rt::ptr_diff(__e, __p) as usize).wrapping_mul(size_of::<i8>()))
}

#[inline]
pub unsafe fn __constexpr_strlen(__str: Ptr<i8>) -> usize {
    // GCC currently doesn't support __builtin_strlen for heap-allocated memory during constant evaluation.
    // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=70816
    rt::strlen(__str)
}

/// Because of __is_trivially_equality_comparable_v we know that comparing the object representations is equivalent
/// to a std::memcmp(...) == 0. Since we have multiple objects contiguously in memory, we can call memcmp once instead
/// of invoking it on every object individually.
#[inline]
pub unsafe fn __constexpr_memcmp_equal<_Tp: Copy>(__lhs: Ptr<_Tp>, __rhs: Ptr<_Tp>, __n: __element_count) -> bool {
    let count = __n;
    rt::memcmp(__lhs.cast::<rt::c_void>(), __rhs.cast::<rt::c_void>(), count.wrapping_mul(size_of::<_Tp>())) == 0
}

#[inline]
pub unsafe fn __constexpr_memchr(__str: Ptr<i8>, mut __value: i8, __count: usize) -> Ptr<i8> {
    let value_buffer: i8 = __value.p().read_unaligned();
    rt::memchr(__str.cast::<rt::c_void>(), value_buffer as i32, __count).cast()
}

#[inline]
pub unsafe fn __constexpr_memchr_const<_Tp: Copy>(__str: Ptr<_Tp>, mut __value: _Tp, __count: usize) -> Ptr<_Tp> {
    let value_buffer: i8 = __value.p().cast::<i8>().read_unaligned();
    rt::memchr(__str.cast::<rt::c_void>(), value_buffer as i32, __count).cast()
}

#[inline]
pub unsafe fn __constexpr_memmove<_Tp: Copy, _Up: Copy>(
    __dest: Ptr<_Tp>,
    __src: Ptr<_Up>,
    __n: __element_count,
) -> Ptr<_Tp> {
    let count = __n;
    rt::memmove(__dest.cast::<rt::c_void>(), __src.cast::<rt::c_void>(), count.wrapping_mul(size_of::<_Tp>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ptr<_Tp: Copy, const N: usize>(
    __dest: Ptr<_Tp>,
    __src: Ptr<_Tp>,
    __n: __element_count,
) -> Ptr<_Tp> {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest.cast::<rt::c_void>(),
            __src.cast::<rt::c_void>(),
            (count - 1).wrapping_mul(size_of::<_Tp>()).wrapping_add(N),
        );
    }
    __dest
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_size_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __init_with_sentinel_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __padding<const PADDING_SIZE: usize> {
    pub __padding: [i8; PADDING_SIZE],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string<_CharT, _Traits = CharTraitsI8, T = BasicStringShortI8> {
    pub __rep: basic_string_rep<_CharT, _Traits, T>,
    pub _of: PhantomData<(_Traits, T)>,
}

pub type string = basic_string<i8>;

pub type u16string = basic_string<u16, CharTraitsU16, basic_string_short<u16, CharTraitsU16, 11, 1>>;

pub type wstring = basic_string<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_long<_CharT, _Traits = CharTraitsI8> {
    pub __data: Ptr<_CharT>,
    pub __size: usize,
    pub bits: u64,
    pub _of: PhantomData<_Traits>,
}

impl<_CharT: Copy, _Traits: Copy> basic_string_long<_CharT, _Traits> {
    #[inline(always)]
    pub unsafe fn __cap(&self) -> usize { rt::bits_get(&raw const self.bits, 0, 63) as usize }

    #[inline(always)]
    pub unsafe fn set___cap(&self, value: usize) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 63, value as u64)
    }

    #[inline(always)]
    pub unsafe fn __is_long(&self) -> usize { rt::bits_get(&raw const self.bits, 63, 1) as usize }

    #[inline(always)]
    pub unsafe fn set___is_long(&self, value: usize) {
        rt::bits_set((&raw const self.bits).cast_mut(), 63, 1, value as u64)
    }
}

impl<_CharT: Copy, _Traits: Copy> basic_string_long<_CharT, _Traits> {
    #[inline]
    pub unsafe fn new(__alloc: __allocation_result<Ptr<_CharT>>, __size: usize) -> Self {
        let this = Self { __data: __alloc.ptr, __size, bits: 0, _of: PhantomData };
        this.set___cap(__alloc.count);
        this.set___is_long(true as usize);
        this
    }
}

pub type BasicStringEnumI8 = u32;
impl string {
    pub const MIN_CAP: BasicStringEnumI8 = if (size_of::<basic_string_long<i8>>() - 1) / size_of::<i8>() > 2 {
        ((size_of::<basic_string_long<i8>>() - 1) / size_of::<i8>()) as u32
    } else {
        2
    };
}

pub type BasicStringEnumI32 = u32;
impl wstring {
    pub const MIN_CAP: BasicStringEnumI32 =
        if (size_of::<basic_string_long<i32, CharTraitsI32>>() - 1) / size_of::<i32>() > 2 {
            ((size_of::<basic_string_long<i32, CharTraitsI32>>() - 1) / size_of::<i32>()) as u32
        } else {
            2
        };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicStringShortI8 {
    pub __data: [i8; 23],
    pub bits: u8,
}

impl BasicStringShortI8 {
    #[inline(always)]
    pub unsafe fn __size(&self) -> u8 { rt::bits_get(&raw const self.bits, 0, 7) as u8 }

    #[inline(always)]
    pub unsafe fn set___size(&self, value: u8) { rt::bits_set((&raw const self.bits).cast_mut(), 0, 7, value as u8) }

    #[inline(always)]
    pub unsafe fn __is_long(&self) -> u8 { rt::bits_get(&raw const self.bits, 7, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set___is_long(&self, value: u8) { rt::bits_set((&raw const self.bits).cast_mut(), 7, 1, value as u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_short<_CharT, _Traits, const N: usize, const M: usize> {
    pub __data: [_CharT; N],
    pub __padding: __padding<M>,
    pub bits: u8,
    pub _of: PhantomData<_Traits>,
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> basic_string_short<_CharT, _Traits, N, M> {
    #[inline(always)]
    pub unsafe fn __size(&self) -> u8 { rt::bits_get(&raw const self.bits, 0, 7) as u8 }

    #[inline(always)]
    pub unsafe fn set___size(&self, value: u8) { rt::bits_set((&raw const self.bits).cast_mut(), 0, 7, value as u8) }

    #[inline(always)]
    pub unsafe fn __is_long(&self) -> u8 { rt::bits_get(&raw const self.bits, 7, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set___is_long(&self, value: u8) { rt::bits_set((&raw const self.bits).cast_mut(), 7, 1, value as u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_rep<_CharT, _Traits = CharTraitsI8, T = BasicStringShortI8> {
    pub __l: basic_string_long<_CharT, _Traits>,
    pub _of: PhantomData<(_Traits, T)>,
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string_rep<_CharT, _Traits, T> {
    #[inline(always)]
    pub unsafe fn __s(&self) -> Ptr<T> { Ptr::new(&raw const self.__l as *mut T) }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string_rep<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn new(__r: T) -> Self {
        let this = Self { __l: rt::room::<basic_string_long<_CharT, _Traits>>(), _of: PhantomData };
        *this.__s().m() = __r;
        this
    }

    #[inline]
    pub unsafe fn from_basic_string___long(__r: basic_string_long<_CharT, _Traits>) -> Self {
        Self { __l: __r, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn from___uninitialized_tag(p1: __uninitialized_tag) -> Self {
        Self { __l: rt::room::<basic_string_long<_CharT, _Traits>>(), _of: PhantomData }
    }
}

/// annotate the string with its size() at scope exit. The string has to be in a valid state at that point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __annotate_new_size<_CharT, _Traits = CharTraitsI8, T = BasicStringShortI8> {
    pub __str: Ptr<basic_string<_CharT, _Traits, T>>,
    pub _of: PhantomData<(_Traits, T)>,
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> __annotate_new_size<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn new(__str: Ptr<basic_string<_CharT, _Traits, T>>) -> Self { Self { __str, _of: PhantomData } }
}

/// Disable ASan annotations and enable them again when going out of scope. It is assumed that the string is in a valid
/// state at that point, so `size()` can be called safely.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __annotation_guard<_CharT, _Traits = CharTraitsI8, T = BasicStringShortI8> {
    pub __str: Ptr<basic_string<_CharT, _Traits, T>>,
    pub _of: PhantomData<(_Traits, T)>,
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> __annotation_guard<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn new(__str: Ptr<basic_string<_CharT, _Traits, T>>) -> Self { Self { __str, _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> rt::Destroy for __annotation_guard<_CharT, _Traits, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __annotation_guard<_CharT, _Traits, T>) {
        __annotation_guard::<_CharT, _Traits, T>::destroy(&*this)
    }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string<_CharT, _Traits, T> {
    /// Construct a string with the given allocator and enough storage to hold `__size` characters, but
    /// don't initialize the characters. The contents of the string, including the null terminator, must be
    /// initialized separately.
    #[inline]
    pub unsafe fn with___uninitialized_size_tag<const N: u32>(
        p1: __uninitialized_size_tag,
        __size: usize,
        __a: allocator<_CharT>,
    ) -> Self
    where
        Self: InitInternalBuffer<_CharT, N>,
    {
        let this = Self { __rep: rt::room::<basic_string_rep<_CharT, _Traits, T>>(), _of: PhantomData };
        <Self as InitInternalBuffer<_CharT, N>>::__init_internal_buffer(&this, __size);
        this
    }

    #[inline]
    pub unsafe fn __make_iterator(&self, __p: Ptr<_CharT>) -> __wrap_iter<Ptr<_CharT>> { __wrap_iter::with_value(__p) }

    #[inline]
    pub unsafe fn __make_const_iterator(&self, __p: Ptr<_CharT>) -> __wrap_iter<Ptr<_CharT>> {
        __wrap_iter::with_value(__p)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { __rep: rt::zeroed::<basic_string_rep<_CharT, _Traits, T>>(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(__str: Ptr<Self>) -> Self
    where
        Self: IsLong + InitCopyCtorExternal<_CharT>,
    {
        let mut this = Self { __rep: rt::room::<basic_string_rep<_CharT, _Traits, T>>(), _of: PhantomData };
        _ = allocator_traits::select_on_container_copy_construction(allocator::<_CharT> {
            _empty: 0,
            _of: PhantomData,
        });
        if !<Self as IsLong>::__is_long(&__str) {
            this.__rep = __str.__rep;
        } else {
            <Self as InitCopyCtorExternal<_CharT>>::__init_copy_ctor_external(
                &this,
                __str.__get_long_pointer(),
                __str.__get_long_size(),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn new_move(__str: Ptr<Self>) -> Self
    where
        Self: IsLong,
    {
        let this = Self { __rep: __str.__rep, _of: PhantomData };
        __str.m().__rep = rt::zeroed::<basic_string_rep<_CharT, _Traits, T>>();
        if !<Self as IsLong>::__is_long(&this) {}
        this
    }

    #[inline]
    pub unsafe fn with_value_and_n(__s: Ptr<_CharT>, __n: usize, __a: allocator<_CharT>) -> Self
    where
        Self: InitWithValue<_CharT>,
    {
        let this = Self { __rep: rt::room::<basic_string_rep<_CharT, _Traits, T>>(), _of: PhantomData };
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1024: libc++ Hardening assertion __n == 0 || __s != nullptr failed: basic_string(const char*, n, allocator) detected nullptr\n".as_ptr() as *mut i8));
        <Self as InitWithValue<_CharT>>::__init(&this, __s, __n);
        this
    }

    #[inline]
    pub unsafe fn with_first<_InputIterator: Copy>(
        __first: _InputIterator,
        __last: _InputIterator,
        __a: allocator<_CharT>,
    ) -> Self
    where
        Self: Init<_InputIterator>,
    {
        let this = Self { __rep: rt::room::<basic_string_rep<_CharT, _Traits, T>>(), _of: PhantomData };
        <Self as Init<_InputIterator>>::__init(&this, __first, __last);
        this
    }

    /// TODO(boomanaiden154): Once we mark this in destructors as dead on return,
    /// we can use a normal call to __reset_internal_buffer and remove the extra
    /// __rep constructor.
    #[inline]
    pub unsafe fn destroy(&self)
    where
        Self: ResetInternalBuffer<_CharT, _Traits, T>,
    {
        <Self as ResetInternalBuffer<_CharT, _Traits, T>>::__reset_internal_buffer(
            self,
            basic_string_rep::<_CharT, _Traits, T>::from___uninitialized_tag(rt::zeroed!(__uninitialized_tag)),
        );
    }

    #[inline]
    pub unsafe fn to_basic_string_view(&self) -> basic_string_view<_CharT, _Traits>
    where
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        basic_string_view::with___assume_valid(
            rt::zeroed::<__assume_valid<_CharT, _Traits>>(),
            self.data(),
            self.size(),
        )
    }

    #[inline]
    pub unsafe fn assign_move(&self, __str: Ptr<Self>) -> Ptr<Self>
    where
        Self: MoveAssign,
    {
        <Self as MoveAssign>::__move_assign(self, __str, rt::zeroed!(false_type));
        self.p()
    }

    #[inline]
    pub unsafe fn begin_mut(&self) -> __wrap_iter<Ptr<_CharT>>
    where
        Self: IsLong + GetShortPointer_2<_CharT>,
    {
        self.__make_iterator(self.__get_pointer_mut())
    }

    #[inline]
    pub unsafe fn begin(&self) -> __wrap_iter<Ptr<_CharT>>
    where
        Self: IsLong + GetShortPointer<_CharT>,
    {
        self.__make_const_iterator(self.__get_pointer())
    }

    #[inline]
    pub unsafe fn end(&self) -> __wrap_iter<Ptr<_CharT>>
    where
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        self.__make_const_iterator(self.__get_pointer().add(self.size()))
    }

    #[inline]
    pub unsafe fn size(&self) -> usize
    where
        Self: IsLong + GetShortSize,
    {
        if <Self as IsLong>::__is_long(self) {
            self.__get_long_size()
        } else {
            <Self as GetShortSize>::__get_short_size(self)
        }
    }

    #[inline]
    pub unsafe fn length(&self) -> usize
    where
        Self: IsLong + GetShortSize,
    {
        self.size()
    }

    #[inline]
    pub unsafe fn max_size(&self) -> usize {
        let m: usize = allocator_traits::<allocator<_CharT>>::max_size::<_, _CharT>(allocator::<_CharT> {
            _empty: 0,
            _of: PhantomData,
        });
        if m <= usize::MAX / 2 {
            let res = m.wrapping_sub(16);
            // When the __endian_factor == 2, our string representation assumes that the capacity
            // (including the null terminator) is always even, so we have to make sure the lowest bit isn't set when the
            // string grows to max_size()
            // We have to allocate space for the null terminator, but max_size() doesn't include it.
            res.wrapping_sub(1)
        } else {
            let uses_lsb = false;
            if uses_lsb { m.wrapping_sub(16).wrapping_sub(1) } else { (m / 2).wrapping_sub(16).wrapping_sub(1) }
        }
    }

    #[inline]
    pub unsafe fn capacity<const N: u32>(&self) -> usize
    where
        Self: IsLong,
    {
        (if <Self as IsLong>::__is_long(self) { self.__get_long_cap() } else { N as usize }).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool
    where
        Self: IsLong + GetShortSize,
    {
        self.size() == 0
    }

    #[inline]
    pub unsafe fn index(&self, __pos: usize) -> Ptr<_CharT>
    where
        Self: IsLong + GetShortSize + GetShortPointer<_CharT>,
    {
        rt::check!(
            __pos <= self.size(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1268: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n".as_ptr()
                    as *mut i8
            )
        );
        self.data().add(__pos)
    }

    #[inline]
    pub unsafe fn index_mut(&self, __pos: usize) -> Ptr<_CharT>
    where
        Self: IsLong + GetShortSize + GetShortPointer_2<_CharT>,
    {
        rt::check!(
            __pos <= self.size(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1277: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n".as_ptr()
                    as *mut i8
            )
        );
        self.__get_pointer_mut().add(__pos)
    }

    #[inline]
    pub unsafe fn add_assign(&self, __str: Ptr<Self>) -> Ptr<Self>
    where
        Self: AppendStr<_CharT> + IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        self.append(__str)
    }

    #[inline]
    pub unsafe fn add_assign_2(&self, __s: Ptr<_CharT>) -> Ptr<Self>
    where
        Self: Append<_CharT>,
    {
        <Self as Append<_CharT>>::append(self, __s)
    }

    #[inline]
    pub unsafe fn append(&self, __str: Ptr<Self>) -> Ptr<Self>
    where
        Self: AppendStr<_CharT> + IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        <Self as AppendStr<_CharT>>::append(self, __str.data(), __str.size())
    }

    // [string.ops]
    // ------------

    #[inline]
    pub unsafe fn c_str(&self) -> Ptr<_CharT>
    where
        Self: IsLong + GetShortPointer<_CharT>,
    {
        self.data()
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<_CharT>
    where
        Self: IsLong + GetShortPointer<_CharT>,
    {
        self.__get_pointer()
    }

    #[inline]
    pub unsafe fn data_mut(&self) -> Ptr<_CharT>
    where
        Self: IsLong + GetShortPointer_2<_CharT>,
    {
        self.__get_pointer_mut()
    }

    #[inline]
    pub unsafe fn __data(&self) -> Ptr<_CharT>
    where
        Self: IsLong + GetShortPointer_2<_CharT>,
    {
        self.__get_pointer_mut()
    }

    #[inline]
    pub unsafe fn get_allocator(&self) -> allocator<_CharT> { allocator::<_CharT> { _empty: 0, _of: PhantomData } }

    // find

    #[inline]
    pub unsafe fn find(&self, __str: Ptr<Self>, __pos: usize) -> usize
    where
        Ptr<_CharT>: StrFindWithValue<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        self.find_with_n(__str.data(), __pos, __str.size())
    }

    #[inline]
    pub unsafe fn find_with_n(&self, __s: Ptr<_CharT>, __pos: usize, __n: usize) -> usize
    where
        Ptr<_CharT>: StrFindWithValue<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr() as *mut i8));
        <Ptr<_CharT> as StrFindWithValue<_Traits>>::__str_find(self.data(), self.size(), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_2(&self, __c: _CharT, __pos: usize) -> usize
    where
        Ptr<_CharT>: StrFind<_CharT, _Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        <Ptr<_CharT> as StrFind<_CharT, _Traits>>::__str_find(self.data(), self.size(), __c, __pos)
    }

    // rfind

    #[inline]
    pub unsafe fn rfind(&self, __str: Ptr<Self>, __pos: usize) -> usize
    where
        Ptr<_CharT>: StrRfind<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        self.rfind_with_n(__str.data(), __pos, __str.size())
    }

    #[inline]
    pub unsafe fn rfind_with_n(&self, __s: Ptr<_CharT>, __pos: usize, __n: usize) -> usize
    where
        Ptr<_CharT>: StrRfind<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1789: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::rfind(): received nullptr\n".as_ptr() as *mut i8));
        <Ptr<_CharT> as StrRfind<_Traits>>::__str_rfind(self.data(), self.size(), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_first_of_value(&self, __s: Ptr<_CharT>, __pos: usize, __n: usize) -> usize
    where
        Ptr<_CharT>: StrFindFirstOf<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1821: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_of(): received nullptr\n".as_ptr() as *mut i8));
        <Ptr<_CharT> as StrFindFirstOf<_Traits>>::__str_find_first_of(self.data(), self.size(), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_last_of_value(&self, __s: Ptr<_CharT>, __pos: usize, __n: usize) -> usize
    where
        Ptr<_CharT>: StrFindLastOf<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1853: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_of(): received nullptr\n".as_ptr() as *mut i8));
        <Ptr<_CharT> as StrFindLastOf<_Traits>>::__str_find_last_of(self.data(), self.size(), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_last_not_of_value(&self, __s: Ptr<_CharT>, __pos: usize, __n: usize) -> usize
    where
        Ptr<_CharT>: StrFindLastNotOf<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1917: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_not_of(): received nullptr\n".as_ptr() as *mut i8));
        <Ptr<_CharT> as StrFindLastNotOf<_Traits>>::__str_find_last_not_of(self.data(), self.size(), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn compare_usize_str(
        &self,
        __pos1: usize,
        __n1: usize,
        __str: Ptr<Self>,
        __pos2: usize,
        __n2: usize,
    ) -> i32
    where
        Self: CompareWithPos1<_CharT, _Traits, basic_string_view<_CharT, _Traits>>
            + IsLong
            + GetShortPointer<_CharT>
            + GetShortSize,
    {
        <Self as CompareWithPos1<_CharT, _Traits, basic_string_view<_CharT, _Traits>>>::compare(
            self,
            __pos1,
            __n1,
            __str.to_basic_string_view(),
            __pos2,
            __n2,
        )
    }

    #[inline]
    pub unsafe fn __fits_in_sso<const N: u32>(__sz: usize) -> bool { __sz < N as usize }

    #[inline]
    pub unsafe fn __set_long_size(&self, __s: usize) { self.m().__rep.__l.__size = __s; }

    #[inline]
    pub unsafe fn __get_long_size(&self) -> usize { self.__rep.__l.__size }

    #[inline]
    pub unsafe fn __set_size(&self, __s: usize)
    where
        Self: IsLong + SetShortSize,
    {
        if <Self as IsLong>::__is_long(self) {
            self.__set_long_size(__s);
        } else {
            <Self as SetShortSize>::__set_short_size(self, __s);
        }
    }

    #[inline]
    pub unsafe fn __get_long_cap(&self) -> usize { self.__rep.__l.__cap() }

    #[inline]
    pub unsafe fn __get_long_pointer_mut(&self) -> Ptr<_CharT> { self.__rep.__l.__data }

    #[inline]
    pub unsafe fn __get_long_pointer(&self) -> Ptr<_CharT> { self.__rep.__l.__data }

    #[inline]
    pub unsafe fn __get_pointer_mut(&self) -> Ptr<_CharT>
    where
        Self: IsLong + GetShortPointer_2<_CharT>,
    {
        if <Self as IsLong>::__is_long(self) {
            self.__get_long_pointer_mut()
        } else {
            <Self as GetShortPointer_2<_CharT>>::__get_short_pointer(self)
        }
    }

    #[inline]
    pub unsafe fn __get_pointer(&self) -> Ptr<_CharT>
    where
        Self: IsLong + GetShortPointer<_CharT>,
    {
        if <Self as IsLong>::__is_long(self) {
            self.__get_long_pointer()
        } else {
            <Self as GetShortPointer<_CharT>>::__get_short_pointer(self)
        }
    }

    /// Replace the current buffer with __new_rep. Deallocate the old long buffer if it exists.
    #[inline]
    pub unsafe fn __reset_internal_buffer(&self, __new_rep: basic_string_rep<_CharT, _Traits, T>)
    where
        Self: IsLong,
    {
        if <Self as IsLong>::__is_long(self) {
            allocator_traits::<allocator<_CharT>>::deallocate_2(
                self.__rep.p().cast(),
                self.__get_long_pointer_mut(),
                self.__get_long_cap(),
            );
        }
        self.m().__rep = __new_rep;
    }

    #[inline]
    pub unsafe fn __align_it<const A: usize>(__s: usize) -> usize { __s.wrapping_add(A - 1) & !(A - 1) }

    /// This makes sure that we're using a capacity with some extra alignment, since allocators almost always over-align
    /// the allocations anyways, improving memory usage. More importantly, this ensures that the lowest bit is never set
    /// if __endian_factor == 2, allowing us to store whether we're in the long string inside the lowest bit.
    #[inline]
    pub unsafe fn __align_allocation_size<const N: usize, const M: u32>(__size: usize) -> usize {
        let mut guess: usize = Self::__align_it::<N>(__size.wrapping_add(1));
        if guess == (M as i32 + 1) as usize {
            guess = guess.wrapping_add(1);
        }
        guess
    }

    #[inline]
    pub unsafe fn __erase_to_end(&self, __pos: usize)
    where
        Self: NullTerminateAt<_CharT> + IsLong + GetShortPointer_2<_CharT>,
    {
        <Self as NullTerminateAt<_CharT>>::__null_terminate_at(self, self.__data(), __pos);
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(&self, __str: Ptr<Self>) {
        self.__move_assign_alloc_with_true_type(__str, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_with_true_type(&self, __c: Ptr<Self>, p2: false_type) {}

    #[inline]
    pub unsafe fn __init_last<_ForwardIterator: Copy>(&self, __first: _ForwardIterator, __last: _ForwardIterator)
    where
        _ForwardIterator: Distance,
        Self: InitWithSize<_ForwardIterator>,
    {
        let sz = distance(__first, __last) as usize;
        <Self as InitWithSize<_ForwardIterator>>::__init_with_size(self, __first, __last, sz);
    }

    #[inline(never)]
    pub unsafe fn __assign_external_with_n<const N: u32, U: Copy>(&self, __s: Ptr<_CharT>, __n: usize) -> Ptr<Self>
    where
        Self: IsLong + GetShortSize + GetShortPointer_2<_CharT> + NullTerminateAt<_CharT> + GrowByAndReplace<_CharT>,
        U: Move<_CharT>,
    {
        let cap: usize = self.capacity::<N>();
        let size: usize = self.size();
        if cap >= __n {
            let p: Ptr<_CharT> = self.__data();
            <U as Move<_CharT>>::move_(p, __s, __n);
            <Self as NullTerminateAt<_CharT>>::__null_terminate_at(self, p, __n)
        } else {
            <Self as GrowByAndReplace<_CharT>>::__grow_by_and_replace(
                self,
                cap,
                __n.wrapping_sub(cap),
                size,
                0,
                size,
                __n,
                __s,
            );
            self.p()
        }
    }

    #[inline]
    pub unsafe fn assign_value<const N: u32, U: Copy>(&self, __s: Ptr<_CharT>, __n: usize) -> Ptr<Self>
    where
        Self: IsLong + GetShortSize + GetShortPointer_2<_CharT> + NullTerminateAt<_CharT> + GrowByAndReplace<_CharT>,
        U: Move<_CharT>,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:2771: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::assign received nullptr\n".as_ptr() as *mut i8));
        self.__assign_external_with_n::<N, U>(__s, __n)
    }

    #[inline]
    pub unsafe fn assign_usize<const N: u32, U: Copy>(&self, __n: usize, __c: _CharT) -> Ptr<Self>
    where
        Self: IsLong + GetShortSize + GrowByWithoutReplace + GetShortPointer_2<_CharT> + NullTerminateAt<_CharT>,
        U: Assign<_CharT>,
    {
        let cap: usize = self.capacity::<N>();
        let old_size: usize = self.size();
        if cap < __n {
            <Self as GrowByWithoutReplace>::__grow_by_without_replace(
                self,
                cap,
                __n.wrapping_sub(cap),
                old_size,
                0,
                old_size,
                0,
            );
        }
        let p: Ptr<_CharT> = self.__data();
        <U as Assign<_CharT>>::assign(p, __n, __c);
        <Self as NullTerminateAt<_CharT>>::__null_terminate_at(self, p, __n)
    }

    // erase

    /// __erase_external_with_move is invoked for erase() invocations where
    /// `n ~= npos`, likely requiring memory moves on the string data.
    /// 'externally instantiated' erase() implementation, called when __n != npos.
    /// Does not check __pos against size()
    #[inline(never)]
    pub unsafe fn __erase_external_with_move<U: Copy>(&self, __pos: usize, mut __n: usize)
    where
        Self: IsLong + GetShortSize + GetShortPointer_2<_CharT> + NullTerminateAt<_CharT>,
        U: Move<_CharT>,
    {
        if __n == 0 {
            return;
        }
        let sz: usize = self.size();
        let p: Ptr<_CharT> = self.__data();
        __n = __n.min(sz.wrapping_sub(__pos));
        let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n);
        if n_move != 0 {
            <U as Move<_CharT>>::move_(p.add(__pos), p.add(__pos).add(__n), n_move);
        }
        <Self as NullTerminateAt<_CharT>>::__null_terminate_at(self, p, sz.wrapping_sub(__n));
    }

    #[inline]
    pub unsafe fn resize_with_value(&self, __n: usize, __c: _CharT)
    where
        Self: IsLong + GetShortSize + AppendWithN<_CharT> + NullTerminateAt<_CharT> + GetShortPointer_2<_CharT>,
    {
        let sz: usize = self.size();
        if __n > sz {
            <Self as AppendWithN<_CharT>>::append(self, __n.wrapping_sub(sz), __c);
        } else {
            self.__erase_to_end(__n);
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn with___init_with_sentinel_tag<_Iter: Copy>(
        p1: __init_with_sentinel_tag,
        __first: _Iter,
        __last: _Iter,
        __a: allocator<i8>,
    ) -> Self
    where
        Self: InitWithSentinel<_Iter>,
    {
        let this = Self { __rep: rt::room!(basic_string_rep<i8>), _of: PhantomData };
        <Self as InitWithSentinel<_Iter>>::__init_with_sentinel(&this, __first, __last);
        this
    }

    #[inline]
    pub unsafe fn with_first_i8<_InputIterator: Copy>(
        __first: _InputIterator,
        __last: _InputIterator,
        __a: allocator<i8>,
    ) -> Self
    where
        __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>: rt::Destroy,
        _InputIterator: Distance,
        Self: CopyNonOverlappingRange<_InputIterator>,
    {
        let this = Self { __rep: rt::room!(basic_string_rep<i8>), _of: PhantomData };
        this.__init_last_2(__first, __last);
        this
    }

    #[inline]
    pub unsafe fn assign_str_wrap_iter<T: Copy>(
        &self,
        __first: __wrap_iter<Ptr<T>>,
        __last: __wrap_iter<Ptr<T>>,
    ) -> Ptr<Self>
    where
        Self: AssignTrivial<T, __wrap_iter<Ptr<T>>>,
    {
        let n = distance(__first, __last) as usize;
        <Self as AssignTrivial<T, __wrap_iter<Ptr<T>>>>::__assign_trivial(self, __first, __last, n);
        self.p()
    }

    #[inline]
    pub unsafe fn insert_str<_ForwardIterator: Copy>(
        &self,
        __pos: __wrap_iter<Ptr<i8>>,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> __wrap_iter<Ptr<i8>>
    where
        _ForwardIterator: Distance,
        Self: InsertWithSize<_ForwardIterator>,
    {
        let n = distance(__first, __last) as usize;
        <Self as InsertWithSize<_ForwardIterator>>::__insert_with_size(self, __pos, __first, __last, n)
    }

    /// Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range(__first: Ptr<i8>, __last: Ptr<i8>, __dest: Ptr<i8>) -> Ptr<i8> {
        CharTraitsI8::copy(__dest, __first, rt::ptr_diff(__last, __first) as usize);
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_wrap_iter(
        __first: __wrap_iter<Ptr<u8>>,
        __last: __wrap_iter<Ptr<u8>>,
        mut __dest: Ptr<i8>,
    ) -> Ptr<i8> {
        while !eq_wrap_iter(__first, __last) {
            CharTraitsI8::assign_2(__dest, *__first.deref() as i8);
            __dest = __dest.add(1);
            __first.inc();
        }
        __dest
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_from_safe_copy<_ForwardIterator: Copy>(
        &self,
        __n: usize,
        __ip: usize,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> __wrap_iter<Ptr<i8>>
    where
        Self: CopyNonOverlappingRange<_ForwardIterator>,
    {
        let mut sz = self.size();
        let cap = self.capacity::<{ string::MIN_CAP }>();
        let p: Ptr<i8>;
        if cap.wrapping_sub(sz) >= __n {
            p = self.__data();
            let n_move = sz.wrapping_sub(__ip);
            if n_move != 0 {
                CharTraitsI8::move__2(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            self.__grow_by_without_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __ip, 0, __n);
            p = self.__get_long_pointer_mut();
        }
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        CharTraitsI8::assign_2(p.add(sz), 0);
        <Self as CopyNonOverlappingRange<_ForwardIterator>>::__copy_non_overlapping_range(__first, __last, p.add(__ip));
        self.begin_mut().add(__ip as isize)
    }

    #[inline]
    pub unsafe fn __addr_in_range<_Tp: Copy>(&self, __v: Ptr<_Tp>) -> bool
    where
        Ptr<i8>: IsPointerInRange<_Tp>,
    {
        <Ptr<i8> as IsPointerInRange<_Tp>>::__is_pointer_in_range(self.data(), self.data().add(self.size()).add(1), __v)
    }

    #[inline]
    pub unsafe fn __init_with_sentinel(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>) {
        self.m().__rep = rt::zeroed!(basic_string_rep<i8>);
        rt::local!(__exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<Ptr<i8>>>>, mut guard = __make_exception_guard::<InitWithSentinelClosure<__wrap_iter<Ptr<i8>>>, __exception_guard_noexceptions<InitWithSentinelClosure<__wrap_iter<Ptr<i8>>>>>(InitWithSentinelClosure::<__wrap_iter<Ptr<i8>>> { this_: self.p(), _of: PhantomData }));
        while !eq_wrap_iter(__first, __last) {
            self.push_back(*__first.deref());
            __first.inc();
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __init_last_2<_ForwardIterator: Copy>(&self, __first: _ForwardIterator, __last: _ForwardIterator)
    where
        __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, _ForwardIterator>>: rt::Destroy,
        _ForwardIterator: Distance,
        Self: CopyNonOverlappingRange<_ForwardIterator>,
    {
        let sz = distance(__first, __last) as usize;
        self.__init_with_size_2(__first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init_with_size_2<_InputIterator: Copy>(
        &self,
        __first: _InputIterator,
        __last: _InputIterator,
        __sz: usize,
    ) where
        __exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>: rt::Destroy,
        Self: CopyNonOverlappingRange<_InputIterator>,
    {
        let p: Ptr<i8> = self.__init_internal_buffer_i8(__sz);
        let mut guard =
            rt::room::<__exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>>();
        __make_exception_guard(
            guard.p(),
            InitWithSizeClosure::<i8, CharTraitsI8, _InputIterator, BasicStringShortI8> {
                this_: self.p(),
                _of: PhantomData,
            },
        );
        let _guard = rt::guard(guard.p());
        let end: Ptr<i8> =
            <Self as CopyNonOverlappingRange<_InputIterator>>::__copy_non_overlapping_range(__first, __last, p);
        CharTraitsI8::assign(end, 0);
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __init_with_size<_InputIterator: Copy>(
        &self,
        __first: _InputIterator,
        __last: _InputIterator,
        __sz: usize,
    ) where
        Self: CopyNonOverlappingRange<_InputIterator>,
    {
        let p = self.__init_internal_buffer_i8(__sz);
        rt::local!(__exception_guard_noexceptions<InitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>, mut guard = __make_exception_guard::<InitWithSizeClosure<i8, CharTraitsI8, _InputIterator>, __exception_guard_noexceptions<InitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>>(InitWithSizeClosure::<i8, CharTraitsI8, _InputIterator, BasicStringShortI8> { this_: self.p(), _of: PhantomData }));
        let end = <Self as CopyNonOverlappingRange<_InputIterator>>::__copy_non_overlapping_range(__first, __last, p);
        CharTraitsI8::assign_2(end, 0);
        guard.__complete();
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_with_size<T: Copy>(
        &self,
        __pos: __wrap_iter<Ptr<i8>>,
        __first: __wrap_iter<Ptr<T>>,
        __last: __wrap_iter<Ptr<T>>,
        __n: usize,
    ) -> __wrap_iter<Ptr<i8>>
    where
        Ptr<i8>: IsPointerInRange<T>,
        Self: CopyNonOverlappingRange<__wrap_iter<Ptr<T>>> + InitWithSentinel<__wrap_iter<Ptr<T>>>,
    {
        let ip = sub_wrap_iter(__pos, self.begin_mut()) as usize;
        if __n == 0 {
            return self.begin_mut().add(ip as isize);
        }
        if !self.__addr_in_range(__first.deref()) {
            self.__insert_from_safe_copy(__n, ip, __first, __last)
        } else {
            rt::scoped!(
                Self,
                temp = Self::with___init_with_sentinel_tag(
                    rt::zeroed!(__init_with_sentinel_tag),
                    __first,
                    __last,
                    allocator::<i8> { _empty: 0, _of: PhantomData }
                )
            );
            self.__insert_from_safe_copy_str(__n, ip, temp.begin(), temp.end())
        }
    }
}

pub const BASIC_STRING_NPOS: usize = usize::MAX;

impl string {
    #[inline]
    pub unsafe fn with_i8(__a: allocator<i8>) -> Self {
        Self { __rep: rt::zeroed!(basic_string_rep<i8>), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn with_value(__s: Ptr<i8>, __a: allocator<i8>) -> Self {
        let this = Self { __rep: rt::room!(basic_string_rep<i8>), _of: PhantomData };
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr() as *mut i8));
        this.__init(__s, CharTraitsI8::length(__s));
        this
    }

    #[inline]
    pub unsafe fn with_n(__n: usize, __c: i8, __a: allocator<i8>) -> Self {
        let this = Self { __rep: rt::room!(basic_string_rep<i8>), _of: PhantomData };
        rt::ok!(this.__init_usize(__n, __c));
        this
    }

    #[inline]
    pub unsafe fn with_str_str(__str: Ptr<Self>, __pos: usize, __n: usize, __a: allocator<i8>) -> Self {
        let this = Self { __rep: rt::room!(basic_string_rep<i8>), _of: PhantomData };
        let str_sz: usize = __str.size();
        if __pos > str_sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        this.__init(__str.data().add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
        this
    }

    #[inline]
    pub unsafe fn with_string_view(__t: string_view, __a: allocator<i8>) -> Self {
        let this = Self { __rep: rt::room!(basic_string_rep<i8>), _of: PhantomData };
        let sv = __t;
        this.__init(sv.data(), sv.size());
        this
    }

    #[inline]
    pub unsafe fn with_first_str(__first: Ptr<i8>, __last: Ptr<i8>, __a: allocator<i8>) -> Self {
        let this = Self { __rep: rt::room!(basic_string_rep<i8>), _of: PhantomData };
        rt::ok!(this.__init_last_str(__first, __last));
        this
    }

    #[inline]
    pub unsafe fn assign_str_2(&self, __s: Ptr<i8>) -> Ptr<Self> { self.assign_str(__s) }

    #[inline]
    pub unsafe fn end_mut(&self) -> __wrap_iter<Ptr<i8>> {
        self.__make_iterator(self.__get_pointer_mut().add(self.size()))
    }

    #[inline]
    pub unsafe fn resize(&self, __n: usize) { self.resize_with_value(__n, 0); }

    #[inline]
    pub unsafe fn add_assign_i8(&self, __c: i8) -> Ptr<Self> {
        self.push_back(__c);
        self.p()
    }

    #[inline]
    pub unsafe fn append_with_last_str(&self, __first: Ptr<i8>, __last: Ptr<i8>) -> Ptr<Self> {
        let sz: usize = self.size();
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let n = distance(__first, __last) as usize;
        if n == 0 {
            return self.p();
        }
        if !self.__addr_in_range(__first) {
            if cap.wrapping_sub(sz) < n {
                rt::ok!(self.__grow_by_without_replace(cap, sz.wrapping_add(n).wrapping_sub(cap), sz, sz, 0, 0));
            }
            let end: Ptr<i8> = Self::__copy_non_overlapping_range(__first, __last, self.__data().add(sz));
            CharTraitsI8::assign(end, 0);
            self.__set_size(sz.wrapping_add(n));
            self.p()
        } else {
            rt::scoped!(
                Self,
                temp = rt::ok!(Self::with_first_str(__first, __last, allocator::<i8> { _empty: 0, _of: PhantomData }))
            );
            rt::ok!(self.append_with_n(temp.data(), temp.size()))
        }
    }

    #[inline]
    pub unsafe fn back_mut(&self) -> Ptr<i8> {
        rt::check!(
            !self.empty(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1410: libc++ Hardening assertion !empty() failed: string::back(): string is empty\n".as_ptr()
                    as *mut i8
            )
        );
        self.__get_pointer_mut().add(self.size()).sub(1)
    }

    #[inline]
    pub unsafe fn replace(&self, __pos1: usize, __n1: usize, __str: Ptr<Self>) -> Ptr<Self> {
        self.replace_value_with_n2(__pos1, __n1, __str.data(), __str.size())
    }

    #[inline]
    pub unsafe fn substr(&self, ret: Ptr<Self>, __pos: usize, __n: usize) {
        *ret.m() = rt::ok!(Self::with_str_str(self.p(), __pos, __n, rt::zeroed!(allocator<i8>)));
    }

    #[inline]
    pub unsafe fn find_str(&self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1764: libc++ Hardening assertion __s != nullptr failed: string::find(): received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.find_with_n(__s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn rfind_str(&self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1795: libc++ Hardening assertion __s != nullptr failed: string::rfind(): received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.rfind_with_n(__s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn rfind_2(&self, __c: i8, __pos: usize) -> usize {
        __str_rfind_i8(self.data(), self.size(), __c, __pos)
    }

    #[inline]
    pub unsafe fn find_first_of(&self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1827: libc++ Hardening assertion __s != nullptr failed: string::find_first_of(): received nullptr\n".as_ptr() as *mut i8));
        self.find_first_of_value(__s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn find_first_not_of_value(&self, __s: Ptr<i8>, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1885: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr() as *mut i8));
        __str_find_first_not_of_i8(self.data(), self.size(), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_first_not_of(&self, __s: Ptr<i8>, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1891: libc++ Hardening assertion __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr() as *mut i8));
        self.find_first_not_of_value(__s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn compare_usize(&self, __pos1: usize, __n1: usize, __str: Ptr<Self>) -> i32 {
        self.compare_usize_value_with_n2(__pos1, __n1, __str.data(), __str.size())
    }

    #[inline]
    pub unsafe fn compare_usize_value_with_pos2(
        &self,
        __pos1: usize,
        __n1: usize,
        __t: string_view,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        let sv = __t;
        self.to_basic_string_view().substr(__pos1, __n1).compare_i8(sv.substr(__pos2, __n2))
    }

    #[inline]
    pub unsafe fn compare_value(&self, __s: Ptr<i8>) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1983: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.compare_usize_value_with_n2(0, usize::MAX, __s, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn compare_usize_value(&self, __pos1: usize, __n1: usize, __s: Ptr<i8>) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1989: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.compare_usize_value_with_n2(__pos1, __n1, __s, CharTraitsI8::length(__s))
    }

    // starts_with

    #[inline]
    pub unsafe fn starts_with(&self, __sv: string_view) -> bool {
        string_view::with___assume_valid(rt::zeroed!(__assume_valid<i8>), self.data(), self.size()).starts_with(__sv)
    }

    #[inline]
    pub unsafe fn starts_with_str(&self, __s: Ptr<i8>) -> bool { self.starts_with(string_view::from_value_i8(__s)) }

    #[inline]
    pub unsafe fn __is_long_i8(&self) -> bool { self.__rep.__s().__is_long() != 0 }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_i8(
        __first: __wrap_iter<Ptr<i8>>,
        __last: __wrap_iter<Ptr<i8>>,
        __dest: Ptr<i8>,
    ) -> Ptr<i8> {
        CharTraitsI8::copy(__dest, __to_address(__first), sub_wrap_iter(__last, __first) as usize);
        __dest.offset(sub_wrap_iter(__last, __first))
    }

    // internal buffer accessors
    // -------------------------

    #[inline]
    pub unsafe fn __set_short_size_i8(&self, __s: usize) {
        self.__rep.__s().set___size(__s as u8);
        self.__rep.__s().set___is_long(false as u8);
    }

    #[inline]
    pub unsafe fn __get_short_size_i8(&self) -> usize { self.__rep.__s().__size() as usize }

    #[inline]
    pub unsafe fn __get_short_pointer_mut_i8(&self) -> Ptr<i8> {
        pointer_traits::pointer_to(self.__rep.__s().__data[0].p())
    }

    #[inline]
    pub unsafe fn __get_short_pointer_i8(&self) -> Ptr<i8> {
        pointer_traits::pointer_to(self.__rep.__s().__data[0].p())
    }

    // Internal buffer management
    // --------------------------
    //
    // These functions are only responsible for managing the buffer itself, not the value inside the buffer. As such,
    // none of these facilities ensure that there is a null terminator at `data()[size()]`.

    /// Allocate a buffer of __capacity size with __alloc and return it
    #[inline]
    pub unsafe fn __allocate_long_buffer_with_min_capacity(
        __alloc: Ptr<allocator<i8>>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<i8> {
        let buffer: __allocation_result<Ptr<i8>> = rt::ok!(__allocate_at_least_i8(
            __alloc,
            Self::__align_allocation_size::<16, { Self::MIN_CAP }>(__min_capacity)
        ));
        basic_string_long::new(buffer, __size)
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer_i8(__alloc: Ptr<allocator<i8>>, __size: usize) -> basic_string_long<i8> {
        rt::ok!(Self::__allocate_long_buffer_with_min_capacity(__alloc, __size, __size))
    }

    /// Initialize the internal buffer to hold __size elements
    /// The elements and null terminator have to be set by the caller
    #[inline]
    pub unsafe fn __init_internal_buffer_i8(&self, __size: usize) -> Ptr<i8> {
        if __size > self.max_size() {
            {
                Self::__throw_length_error();
                return rt::nothing();
            };
        }
        if Self::__fits_in_sso::<{ Self::MIN_CAP }>(__size) {
            self.__set_short_size_i8(__size);
            self.__get_short_pointer_mut_i8()
        } else {
            self.m().__rep.__l = rt::ok!(Self::__allocate_long_buffer_i8(self.__rep.p().cast(), __size));
            self.__get_long_pointer_mut()
        }
    }

    #[inline]
    pub unsafe fn __get_amortized_growth_capacity(&self, __required_capacity: usize) -> usize {
        let max_size: usize = self.max_size();
        if __required_capacity > max_size {
            {
                Self::__throw_length_error();
                return rt::nothing();
            };
        }
        let current_cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __null_terminate_at(&self, __p: Ptr<i8>, __newsz: usize) -> Ptr<Self> {
        self.__set_size(__newsz);
        CharTraitsI8::assign(__p.add(__newsz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn __throw_length_error() {
        {
            __throw_length_error(c"basic_string".p());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __throw_out_of_range() {
        {
            __throw_out_of_range(c"basic_string".p());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __init(&self, __s: Ptr<i8>, __sz: usize) {
        let p: Ptr<i8> = self.__init_internal_buffer_i8(__sz);
        CharTraitsI8::copy(p, __s, __sz);
        CharTraitsI8::assign(p.add(__sz), 0);
    }

    /// Slow path for the (inlined) copy constructor for 'long' strings.
    /// Always externally instantiated and not inlined.
    /// Requires that __s is zero terminated.
    /// The main reason for this function to exist is because for unstable, we
    /// want to allow inlining of the copy constructor. However, we don't want
    /// to call the __init() functions as those are marked as inline which may
    /// result in over-aggressive inlining by the compiler, where our aim is
    /// to only inline the fast path code directly in the ctor.
    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external(&self, __s: Ptr<i8>, __sz: usize) {
        let p: Ptr<i8> = self.__init_internal_buffer_i8(__sz);
        CharTraitsI8::copy(p, __s, __sz.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn __init_usize(&self, __n: usize, __c: i8) {
        let p: Ptr<i8> = rt::ok!(self.__init_internal_buffer_i8(__n));
        CharTraitsI8::assign_ptr(p, __n, __c);
        CharTraitsI8::assign(p.add(__n), 0);
    }

    #[inline]
    pub unsafe fn __init_i8(&self, __first: istreambuf_iterator, __last: istreambuf_iterator) {
        self.__init_with_sentinel_i8(__first, __last);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_i8(&self, __first: istreambuf_iterator, __last: istreambuf_iterator) {
        self.m().__rep = rt::zeroed!(basic_string_rep<i8>);
        let mut guard = rt::room!(__exception_guard_exceptions<InitWithSentinelClosure<istreambuf_iterator>>);
        __make_exception_guard(
            guard.p(),
            InitWithSentinelClosure::<istreambuf_iterator> { this_: self.p(), _of: PhantomData },
        );
        let _guard = rt::guard(guard.p());
        while !iterator::eq(__first.p(), __last.p()) {
            self.push_back(__first.deref());
            __first.inc();
        }
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __init_last_str(&self, __first: Ptr<i8>, __last: Ptr<i8>) {
        let sz = distance(__first, __last) as usize;
        rt::ok!(self.__init_with_size_str(__first, __last, sz));
    }

    #[inline]
    pub unsafe fn __init_with_size_str(&self, __first: Ptr<i8>, __last: Ptr<i8>, __sz: usize) {
        let p: Ptr<i8> = rt::ok!(self.__init_internal_buffer_i8(__sz));
        let mut guard = rt::room!(__exception_guard_exceptions<InitWithSizeClosure<i8, CharTraitsI8, Ptr<i8>>>);
        __make_exception_guard(
            guard.p(),
            InitWithSizeClosure::<i8, CharTraitsI8, Ptr<i8>, BasicStringShortI8> { this_: self.p(), _of: PhantomData },
        );
        let _guard = rt::guard(guard.p());
        let end: Ptr<i8> = Self::__copy_non_overlapping_range(__first, __last, p);
        CharTraitsI8::assign(end, 0);
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __grow_by_and_replace(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: Ptr<i8>,
    ) {
        let mut buffer: basic_string_long<i8> = rt::ok!(Self::__allocate_long_buffer_with_min_capacity(
            self.__rep.p().cast(),
            0,
            rt::ok!(self.__get_amortized_growth_capacity(__old_cap.wrapping_add(__delta_cap)))
        ));
        let old_p: Ptr<i8> = self.__data();
        let mut guard = rt::room!(__scope_guard<__annotate_new_size<i8>>);
        __make_scope_guard::<__annotate_new_size<i8>>(guard.p(), __annotate_new_size::new(self.p()));
        if __n_copy != 0 {
            CharTraitsI8::copy(buffer.__data, old_p, __n_copy);
        }
        if __n_add != 0 {
            CharTraitsI8::copy(buffer.__data.add(__n_copy), __p_new_stuff, __n_add);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            CharTraitsI8::copy(buffer.__data.add(__n_copy).add(__n_add), old_p.add(__n_copy).add(__n_del), sec_cp_sz);
        }
        buffer.__size = __n_copy.wrapping_add(__n_add).wrapping_add(sec_cp_sz);
        CharTraitsI8::assign(buffer.__data.add(buffer.__size), 0);
        self.__reset_internal_buffer(<basic_string_rep<i8>>::from_basic_string___long(buffer));
    }

    /// __grow_by is deprecated because it does not set the size. It may not update the size when the size is changed, and it
    /// may also not set the size at all when the string was short initially. This leads to unpredictable size value. It is
    /// not removed or changed to avoid breaking the ABI.
    #[inline]
    pub unsafe fn __grow_by(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer: basic_string_long<i8> = rt::ok!(Self::__allocate_long_buffer_with_min_capacity(
            self.__rep.p().cast(),
            0,
            rt::ok!(self.__get_amortized_growth_capacity(__old_cap.wrapping_add(__delta_cap)))
        ));
        let old_p: Ptr<i8> = self.__data();
        if __n_copy != 0 {
            CharTraitsI8::copy(buffer.__data, old_p, __n_copy);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            CharTraitsI8::copy(buffer.__data.add(__n_copy).add(__n_add), old_p.add(__n_copy).add(__n_del), sec_cp_sz);
        }
        // This is -1 to make sure the caller sets the size properly, since old versions of this function didn't set the size
        // at all.
        buffer.__size = usize::MAX;
        self.__reset_internal_buffer(<basic_string_rep<i8>>::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn __grow_by_without_replace(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut guard = rt::room!(__scope_guard<__annotate_new_size<i8>>);
        __make_scope_guard::<__annotate_new_size<i8>>(guard.p(), __annotate_new_size::new(self.p()));
        rt::ok!(self.__grow_by(__old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add));
        // Due to the ABI of __grow_by we have to set the size after calling it.
        self.__set_long_size(__old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }

    /// __assign_no_alias is invoked for assignment operations where we
    /// have proof that the input does not alias the current instance.
    /// For example, operator=(basic_string) performs a 'self' check.
    #[inline(never)]
    pub unsafe fn __assign_no_alias_i8_no___is_short(&self, __s: Ptr<i8>, __n: usize) -> Ptr<Self> {
        let cap: usize = self.__get_long_cap();
        let size: usize = self.__get_long_size();
        if __n >= cap {
            self.__grow_by_and_replace(
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return self.p();
        }
        let mut guard = rt::room!(__scope_guard<__annotate_new_size<i8>>);
        __make_scope_guard::<__annotate_new_size<i8>>(guard.p(), __annotate_new_size::new(self.p()));
        let p: Ptr<i8> = self.__get_long_pointer_mut();
        self.__set_long_size(__n);
        CharTraitsI8::copy(p, __s, __n);
        CharTraitsI8::assign(p.add(__n), 0);
        self.p()
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_i8_is_short(&self, __s: Ptr<i8>, __n: usize) -> Ptr<Self> {
        let cap: usize = 23;
        let size: usize = self.__get_short_size_i8();
        if __n >= cap {
            self.__grow_by_and_replace(
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return self.p();
        }
        let mut guard = rt::room!(__scope_guard<__annotate_new_size<i8>>);
        __make_scope_guard::<__annotate_new_size<i8>>(guard.p(), __annotate_new_size::new(self.p()));
        let p: Ptr<i8> = self.__get_short_pointer_mut_i8();
        self.__set_short_size_i8(__n);
        CharTraitsI8::copy(p, __s, __n);
        CharTraitsI8::assign(p.add(__n), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value_2(&self, __c: i8) -> Ptr<Self> {
        let mut p: Ptr<i8>;
        if self.__is_long_i8() {
            p = self.__get_long_pointer_mut();
            self.__set_long_size(1);
        } else {
            p = self.__get_short_pointer_mut_i8();
            self.__set_short_size_i8(1);
        }
        CharTraitsI8::assign(p, __c);
        p = p.add(1);
        CharTraitsI8::assign(p, 0);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_str_str_2(&self, __str: Ptr<Self>) -> Ptr<Self> {
        if self.p() == __str {
            return self.p();
        }
        if self.__is_long_i8() {
            return self.__assign_no_alias_i8_no___is_short(__str.data(), __str.size());
        }
        if __str.__is_long_i8() {
            return self.__assign_no_alias_i8_is_short(__str.data(), __str.size());
        }
        let mut guard = rt::room!(__scope_guard<__annotate_new_size<i8>>);
        __make_scope_guard::<__annotate_new_size<i8>>(guard.p(), __annotate_new_size::new(self.p()));
        self.m().__rep = __str.__rep;
        self.p()
    }

    #[inline]
    pub unsafe fn __move_assign(&self, __str: Ptr<Self>, p2: false_type) {
        if self.__is_long_i8() {
            self.__reset_internal_buffer(<basic_string_rep<i8>>::new(rt::zeroed!(BasicStringShortI8)));
        }
        let str_was_short: bool = !__str.__is_long_i8();
        self.__move_assign_alloc(__str);
        self.m().__rep = __str.__rep;
        __str.__set_short_size_i8(0);
        CharTraitsI8::assign(__str.__get_short_pointer_mut_i8().add(0), 0);
        if !(str_was_short && self.p() != __str) {
            // ASan annotations: was long, so object memory is unpoisoned as new.
            // Or is same as *this, and __annotate_delete() was called.
        }
        // ASan annotations: Guard against `std::string s; s = std::move(s);`
        // You can find more here: https://en.cppreference.com/w/cpp/utility/move
        // Quote: "Unless otherwise specified, all standard library objects that have been moved
        // from are placed in a "valid but unspecified state", meaning the object's class
        // invariants hold (so functions without preconditions, such as the assignment operator,
        // can be safely used on the object after it was moved from):"
        // Quote: "v = std::move(v); // the value of v is unspecified"
        if !self.__is_long_i8() && __str != self.p() {
            // If it is long string, delete was never called on original __str's buffer.
        }
    }

    #[inline]
    pub unsafe fn assign_str_str(&self, __str: Ptr<Self>, __pos: usize, __n: usize) -> Ptr<Self> {
        let sz: usize = __str.size();
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        self.assign_value::<{ Self::MIN_CAP }, CharTraitsI8>(__str.data().add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }

    #[inline(never)]
    pub unsafe fn __assign_external(&self, __s: Ptr<i8>) -> Ptr<Self> {
        self.__assign_external_with_n::<{ Self::MIN_CAP }, CharTraitsI8>(__s, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn assign_str(&self, __s: Ptr<i8>) -> Ptr<Self> {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:2955: libc++ Hardening assertion __s != nullptr failed: string::assign received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.__assign_external(__s)
    }

    // append

    #[inline]
    pub unsafe fn append_with_n(&self, __s: Ptr<i8>, __n: usize) -> Ptr<Self> {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr() as *mut i8));
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let mut sz: usize = self.size();
        if cap.wrapping_sub(sz) < __n {
            rt::ok!(self.__grow_by_and_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, __n, __s));
            return self.p();
        }
        if __n == 0 {
            return self.p();
        }
        let p: Ptr<i8> = self.__data();
        CharTraitsI8::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        CharTraitsI8::assign(p.add(sz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn append_usize(&self, __n: usize, __c: i8) -> Ptr<Self> {
        if __n == 0 {
            return self.p();
        }
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let mut sz: usize = self.size();
        if cap.wrapping_sub(sz) < __n {
            self.__grow_by_without_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, 0);
        }
        let p: Ptr<i8> = self.__data();
        CharTraitsI8::assign_ptr(p.add(sz), __n, __c);
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        CharTraitsI8::assign(p.add(sz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn push_back(&self, __c: i8) {
        let mut is_short: bool = !self.__is_long_i8();
        let cap: usize;
        let sz: usize;
        if is_short {
            cap = (Self::MIN_CAP as i32 - 1) as usize;
            sz = self.__get_short_size_i8();
        } else {
            cap = self.__get_long_cap().wrapping_sub(1);
            sz = self.__get_long_size();
        }
        if sz == cap {
            self.__grow_by_without_replace(cap, 1, sz, sz, 0, 0);
            is_short = false; // the string is always long after __grow_by
        }
        let mut p: Ptr<i8>;
        if is_short {
            p = self.__get_short_pointer_mut_i8().add(sz);
            self.__set_short_size_i8(sz.wrapping_add(1));
        } else {
            p = self.__get_long_pointer_mut().add(sz);
            self.__set_long_size(sz.wrapping_add(1));
        }
        CharTraitsI8::assign(p, __c);
        p = p.add(1);
        CharTraitsI8::assign(p, 0);
    }

    #[inline]
    pub unsafe fn append_with_pos(&self, __str: Ptr<Self>, __pos: usize, __n: usize) -> Ptr<Self> {
        let sz: usize = __str.size();
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        self.append_with_n(__str.data().add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }

    #[inline]
    pub unsafe fn append_i8(&self, __s: Ptr<i8>) -> Ptr<Self> {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3045: libc++ Hardening assertion __s != nullptr failed: string::append received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.append_with_n(__s, CharTraitsI8::length(__s))
    }

    // insert

    #[inline]
    pub unsafe fn insert_value_with_n(&self, __pos: usize, mut __s: Ptr<i8>, __n: usize) -> Ptr<Self> {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3061: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::insert received nullptr\n".as_ptr() as *mut i8));
        let mut sz: usize = self.size();
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        if cap.wrapping_sub(sz) < __n {
            self.__grow_by_and_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n, __s);
            return self.p();
        }
        if __n == 0 {
            return self.p();
        }
        let p: Ptr<i8> = self.__data();
        let n_move = sz.wrapping_sub(__pos);
        if n_move != 0 {
            if __is_pointer_in_range(p.add(__pos), p.add(sz), __s) {
                __s = __s.add(__n);
            }
            CharTraitsI8::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
        }
        CharTraitsI8::move_(p.add(__pos), __s, __n);
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        CharTraitsI8::assign(p.add(sz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn insert_usize(&self, __pos: usize, __n: usize, __c: i8) -> Ptr<Self> {
        let mut sz: usize = self.size();
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        if __n == 0 {
            return self.p();
        }
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let p: Ptr<i8>;
        if cap.wrapping_sub(sz) >= __n {
            p = self.__data();
            let n_move = sz.wrapping_sub(__pos);
            if n_move != 0 {
                CharTraitsI8::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
            }
        } else {
            self.__grow_by_without_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n);
            p = self.__get_long_pointer_mut();
        }
        CharTraitsI8::assign_ptr(p.add(__pos), __n, __c);
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        CharTraitsI8::assign(p.add(sz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn insert_str_usize(&self, __pos1: usize, __str: Ptr<Self>, __pos2: usize, __n: usize) -> Ptr<Self> {
        let str_sz: usize = __str.size();
        if __pos2 > str_sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        self.insert_value_with_n(__pos1, __str.data().add(__pos2), __n.min(str_sz.wrapping_sub(__pos2)))
    }

    #[inline]
    pub unsafe fn insert_value(&self, __pos: usize, __s: Ptr<i8>) -> Ptr<Self> {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3149: libc++ Hardening assertion __s != nullptr failed: string::insert received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.insert_value_with_n(__pos, __s, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn insert_wrap_iter(&self, __pos: __wrap_iter<Ptr<i8>>, __c: i8) -> __wrap_iter<Ptr<i8>> {
        let ip = sub_wrap_iter(__pos, self.begin_mut()) as usize;
        let mut sz: usize = self.size();
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let p: Ptr<i8>;
        if cap == sz {
            self.__grow_by_without_replace(cap, 1, sz, ip, 0, 1);
            p = self.__get_long_pointer_mut();
        } else {
            p = self.__data();
            let n_move = sz.wrapping_sub(ip);
            if n_move != 0 {
                CharTraitsI8::move_(p.add(ip).add(1), p.add(ip), n_move);
            }
        }
        CharTraitsI8::assign(p.add(ip), __c);
        sz = sz.wrapping_add(1);
        CharTraitsI8::assign(p.add(sz), 0);
        self.__set_size(sz);
        self.begin_mut().add(ip as isize)
    }

    // replace

    #[inline]
    pub unsafe fn replace_value_with_n2(
        &self,
        mut __pos: usize,
        mut __n1: usize,
        mut __s: Ptr<i8>,
        mut __n2: usize,
    ) -> Ptr<Self> {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3183: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::replace received nullptr\n".as_ptr() as *mut i8));
        let sz: usize = self.size();
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        if cap.wrapping_sub(sz).wrapping_add(__n1) < __n2 {
            self.__grow_by_and_replace(
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
                __s,
            );
            return self.p();
        }
        let p: Ptr<i8> = self.__data();
        if __n1 != __n2 {
            let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
            if n_move != 0 {
                if __n1 > __n2 {
                    CharTraitsI8::move_(p.add(__pos), __s, __n2);
                    CharTraitsI8::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                    return self.__null_terminate_at(p, sz.wrapping_add(__n2.wrapping_sub(__n1)));
                }
                if __is_pointer_in_range(p.add(__pos).add(1), p.add(sz), __s) {
                    if p.add(__pos).add(__n1) <= __s {
                        __s = __s.add(__n2.wrapping_sub(__n1));
                    } else {
                        // __p + __pos < __s < __p + __pos + __n1
                        CharTraitsI8::move_(p.add(__pos), __s, __n1);
                        __pos = __pos.wrapping_add(__n1);
                        __s = __s.add(__n2);
                        __n2 = __n2.wrapping_sub(__n1);
                        __n1 = 0;
                    }
                }
                CharTraitsI8::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
            }
        }
        CharTraitsI8::move_(p.add(__pos), __s, __n2);
        self.__null_terminate_at(p, sz.wrapping_add(__n2.wrapping_sub(__n1)))
    }

    #[inline]
    pub unsafe fn replace_usize(&self, __pos: usize, mut __n1: usize, __n2: usize, __c: i8) -> Ptr<Self> {
        let sz: usize = self.size();
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let p: Ptr<i8>;
        if cap.wrapping_sub(sz).wrapping_add(__n1) >= __n2 {
            p = self.__data();
            if __n1 != __n2 {
                let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
                if n_move != 0 {
                    CharTraitsI8::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                }
            }
        } else {
            self.__grow_by_without_replace(
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
            );
            p = self.__get_long_pointer_mut();
        }
        CharTraitsI8::assign_ptr(p.add(__pos), __n2, __c);
        self.__null_terminate_at(p, sz.wrapping_sub(__n1.wrapping_sub(__n2)))
    }

    #[inline]
    pub unsafe fn replace_str(
        &self,
        __pos1: usize,
        __n1: usize,
        __str: Ptr<Self>,
        __pos2: usize,
        __n2: usize,
    ) -> Ptr<Self> {
        let str_sz: usize = __str.size();
        if __pos2 > str_sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        self.replace_value_with_n2(__pos1, __n1, __str.data().add(__pos2), __n2.min(str_sz.wrapping_sub(__pos2)))
    }

    #[inline]
    pub unsafe fn replace_value(&self, __pos: usize, __n1: usize, __s: Ptr<i8>) -> Ptr<Self> {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3262: libc++ Hardening assertion __s != nullptr failed: string::replace received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.replace_value_with_n2(__pos, __n1, __s, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn erase_usize(&self, __pos: usize, __n: usize) -> Ptr<Self> {
        if __pos > self.size() {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        if __n == usize::MAX {
            self.__erase_to_end(__pos);
        } else {
            self.__erase_external_with_move::<CharTraitsI8>(__pos, __n);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn pop_back(&self) {
        rt::check!(!self.empty(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3321: libc++ Hardening assertion !empty() failed: string::pop_back(): string is already empty\n".as_ptr() as *mut i8));
        self.__erase_to_end(self.size().wrapping_sub(1));
    }

    #[inline]
    pub unsafe fn clear(&self) {
        let old_size: usize;
        if self.__is_long_i8() {
            old_size = self.__get_long_size();
            CharTraitsI8::assign(self.__get_long_pointer_mut(), 0);
            self.__set_long_size(0);
        } else {
            old_size = self.__get_short_size_i8();
            CharTraitsI8::assign(self.__get_short_pointer_mut_i8(), 0);
            self.__set_short_size_i8(0);
        }
    }

    #[inline]
    pub unsafe fn reserve(&self, __requested_capacity: usize) {
        if __requested_capacity > self.max_size() {
            {
                Self::__throw_length_error();
                return rt::nothing();
            };
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= self.capacity::<{ Self::MIN_CAP }>() {
            return;
        }
        let _g = rt::scoped(__annotation_guard::new(self.p()));
        let buffer: basic_string_long<i8> =
            Self::__allocate_long_buffer_with_min_capacity(self.__rep.p().cast(), self.size(), __requested_capacity);
        CharTraitsI8::copy(buffer.__data, self.data_mut(), buffer.__size.wrapping_add(1));
        self.__reset_internal_buffer(<basic_string_rep<i8>>::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn at(&self, __n: usize) -> Ptr<i8> {
        if __n >= self.size() {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        self.index(__n)
    }

    #[inline]
    pub unsafe fn at_mut(&self, __n: usize) -> Ptr<i8> {
        if __n >= self.size() {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        self.index_mut(__n)
    }

    #[inline]
    pub unsafe fn copy(&self, __s: Ptr<i8>, __n: usize, __pos: usize) -> usize {
        let sz: usize = self.size();
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        let rlen = __n.min(sz.wrapping_sub(__pos));
        CharTraitsI8::copy(__s, self.data().add(__pos), rlen);
        rlen
    }

    #[inline]
    pub unsafe fn swap(&self, __str: Ptr<Self>) {
        if !self.__is_long_i8() {}
        if self.p() != __str && !__str.__is_long_i8() {}
        swap_mut(self.__rep.p(), __str.__rep.p());
        if !self.__is_long_i8() {}
        if self.p() != __str && !__str.__is_long_i8() {}
    }

    // compare

    #[inline]
    pub unsafe fn compare_usize_value_with_n2(&self, __pos1: usize, __n1: usize, __s: Ptr<i8>, __n2: usize) -> i32 {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3466: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::compare(): received nullptr\n".as_ptr() as *mut i8));
        let sz: usize = self.size();
        if __pos1 > sz || __n2 == usize::MAX {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        let rlen = __n1.min(sz.wrapping_sub(__pos1));
        let mut r: i32 = CharTraitsI8::compare(self.data().add(__pos1), __s, rlen.min(__n2));
        if r == 0 {
            if rlen < __n2 {
                r = -1;
            } else if rlen > __n2 {
                r = 1;
            }
        }
        r
    }
}

impl wstring {
    #[inline]
    pub unsafe fn with_n(__n: usize, __c: i32, __a: allocator<i32>) -> Self {
        let this = Self { __rep: rt::room!(BasicStringRepI32), _of: PhantomData };
        this.__init_usize(__n, __c);
        this
    }

    #[inline]
    pub unsafe fn with_str_str(__str: Ptr<Self>, __pos: usize, __n: usize, __a: allocator<i32>) -> Self {
        let this = Self { __rep: rt::room!(BasicStringRepI32), _of: PhantomData };
        let str_sz: usize = __str.size();
        if __pos > str_sz {
            Self::__throw_out_of_range();
        }
        this.__init(__str.data().add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
        this
    }

    #[inline]
    pub unsafe fn resize(&self, __n: usize) { self.resize_with_value(__n, 0); }

    #[inline]
    pub unsafe fn rfind_2(&self, __c: i32, __pos: usize) -> usize {
        __str_rfind::<_, __char_traits_base<i32, u32>>(self.data(), self.size(), __c, __pos)
    }

    #[inline]
    pub unsafe fn find_first_not_of_value(&self, __s: Ptr<i32>, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1885: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr() as *mut i8));
        __str_find_first_not_of::<_, CharTraitsI32>(self.data(), self.size(), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn compare_usize_value_with_pos2(
        &self,
        __pos1: usize,
        __n1: usize,
        __t: wstring_view,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        let sv = __t;
        self.to_basic_string_view().substr(__pos1, __n1).compare_i32(sv.substr(__pos2, __n2))
    }

    #[inline]
    pub unsafe fn compare_value(&self, __s: Ptr<i32>) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1983: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.compare_usize_value_with_n2(0, usize::MAX, __s, CharTraitsI32::length(__s))
    }

    #[inline]
    pub unsafe fn compare_usize_value(&self, __pos1: usize, __n1: usize, __s: Ptr<i32>) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1989: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.compare_usize_value_with_n2(__pos1, __n1, __s, CharTraitsI32::length(__s))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range(
        mut __first: Ptr<i8>,
        __last: Ptr<i8>,
        mut __dest: Ptr<i32>,
    ) -> Ptr<i32> {
        while __first != __last {
            __char_traits_base::<i32, u32>::assign(__dest, *__first as i32);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer_with_min_capacity(
        __alloc: Ptr<allocator<i32>>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<i32, CharTraitsI32> {
        let buffer: __allocation_result<Ptr<i32>> =
            __allocate_at_least_i32(__alloc, Self::__align_allocation_size::<4, { Self::MIN_CAP }>(__min_capacity));
        basic_string_long::new(buffer, __size)
    }

    #[inline]
    pub unsafe fn __get_amortized_growth_capacity(&self, __required_capacity: usize) -> usize {
        let max_size: usize = self.max_size();
        if __required_capacity > max_size {
            Self::__throw_length_error();
        }
        let current_cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __null_terminate_at(&self, __p: Ptr<i32>, __newsz: usize) -> Ptr<Self> {
        self.__set_size(__newsz);
        __char_traits_base::<i32, u32>::assign(__p.add(__newsz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! {
        {
            __throw_length_error(c"basic_string".p());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! {
        {
            __throw_out_of_range(c"basic_string".p());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __init(&self, __s: Ptr<i32>, __sz: usize) {
        let p: Ptr<i32> = self.__init_internal_buffer::<{ Self::MIN_CAP }>(__sz);
        __char_traits_base::<i32, u32>::copy(p, __s, __sz);
        __char_traits_base::<i32, u32>::assign(p.add(__sz), 0);
    }

    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external(&self, __s: Ptr<i32>, __sz: usize) {
        let p: Ptr<i32> = self.__init_internal_buffer::<{ Self::MIN_CAP }>(__sz);
        __char_traits_base::<i32, u32>::copy(p, __s, __sz.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn __init_usize(&self, __n: usize, __c: i32) {
        let p: Ptr<i32> = self.__init_internal_buffer::<{ Self::MIN_CAP }>(__n);
        __char_traits_base::<i32, u32>::assign_i32(p, __n, __c);
        __char_traits_base::<i32, u32>::assign(p.add(__n), 0);
    }

    #[inline]
    pub unsafe fn __init_with_size(&self, __first: Ptr<i8>, __last: Ptr<i8>, __sz: usize) {
        let p: Ptr<i32> = self.__init_internal_buffer::<{ Self::MIN_CAP }>(__sz);
        let mut guard = rt::room!(__exception_guard_exceptions<InitWithSizeClosureI8>);
        __make_exception_guard(guard.p(), InitWithSizeClosureI8 { this_: self.p(), _of: PhantomData });
        let _guard = rt::guard(guard.p());
        let end: Ptr<i32> = Self::__copy_non_overlapping_range(__first, __last, p);
        __char_traits_base::<i32, u32>::assign(end, 0);
        guard.__complete();
    }

    #[inline]
    pub unsafe fn __grow_by_and_replace(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: Ptr<i32>,
    ) {
        let mut buffer: basic_string_long<i32, CharTraitsI32> = Self::__allocate_long_buffer_with_min_capacity(
            self.__rep.p().cast(),
            0,
            self.__get_amortized_growth_capacity(__old_cap.wrapping_add(__delta_cap)),
        );
        let old_p: Ptr<i32> = self.__data();
        let mut guard = rt::room!(__scope_guard<AnnotateNewSizeI32>);
        __make_scope_guard::<AnnotateNewSizeI32>(guard.p(), AnnotateNewSizeI32::new(self.p()));
        if __n_copy != 0 {
            __char_traits_base::<i32, u32>::copy(buffer.__data, old_p, __n_copy);
        }
        if __n_add != 0 {
            __char_traits_base::<i32, u32>::copy(buffer.__data.add(__n_copy), __p_new_stuff, __n_add);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base::<i32, u32>::copy(
                buffer.__data.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        buffer.__size = __n_copy.wrapping_add(__n_add).wrapping_add(sec_cp_sz);
        __char_traits_base::<i32, u32>::assign(buffer.__data.add(buffer.__size), 0);
        self.__reset_internal_buffer(BasicStringRepI32::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn __grow_by(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer: basic_string_long<i32, CharTraitsI32> = Self::__allocate_long_buffer_with_min_capacity(
            self.__rep.p().cast(),
            0,
            self.__get_amortized_growth_capacity(__old_cap.wrapping_add(__delta_cap)),
        );
        let old_p: Ptr<i32> = self.__data();
        if __n_copy != 0 {
            __char_traits_base::<i32, u32>::copy(buffer.__data, old_p, __n_copy);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base::<i32, u32>::copy(
                buffer.__data.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        // This is -1 to make sure the caller sets the size properly, since old versions of this function didn't set the size
        // at all.
        buffer.__size = usize::MAX;
        self.__reset_internal_buffer(BasicStringRepI32::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn __grow_by_without_replace(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut guard = rt::room!(__scope_guard<AnnotateNewSizeI32>);
        __make_scope_guard::<AnnotateNewSizeI32>(guard.p(), AnnotateNewSizeI32::new(self.p()));
        self.__grow_by(__old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add);
        // Due to the ABI of __grow_by we have to set the size after calling it.
        self.__set_long_size(__old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_i32_no___is_short(&self, __s: Ptr<i32>, __n: usize) -> Ptr<Self> {
        let cap: usize = self.__get_long_cap();
        let size: usize = self.__get_long_size();
        if __n >= cap {
            self.__grow_by_and_replace(
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return self.p();
        }
        let mut guard = rt::room!(__scope_guard<AnnotateNewSizeI32>);
        __make_scope_guard::<AnnotateNewSizeI32>(guard.p(), AnnotateNewSizeI32::new(self.p()));
        let p: Ptr<i32> = self.__get_long_pointer_mut();
        self.__set_long_size(__n);
        __char_traits_base::<i32, u32>::copy(p, __s, __n);
        __char_traits_base::<i32, u32>::assign(p.add(__n), 0);
        self.p()
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_i32_is_short(&self, __s: Ptr<i32>, __n: usize) -> Ptr<Self> {
        let cap: usize = 5;
        let size: usize = self.__get_short_size();
        if __n >= cap {
            self.__grow_by_and_replace(
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return self.p();
        }
        let mut guard = rt::room!(__scope_guard<AnnotateNewSizeI32>);
        __make_scope_guard::<AnnotateNewSizeI32>(guard.p(), AnnotateNewSizeI32::new(self.p()));
        let p: Ptr<i32> = self.__get_short_pointer_mut();
        self.__set_short_size(__n);
        __char_traits_base::<i32, u32>::copy(p, __s, __n);
        __char_traits_base::<i32, u32>::assign(p.add(__n), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_value_2(&self, __c: i32) -> Ptr<Self> {
        let mut p: Ptr<i32>;
        if self.__is_long() {
            p = self.__get_long_pointer_mut();
            self.__set_long_size(1);
        } else {
            p = self.__get_short_pointer_mut();
            self.__set_short_size(1);
        }
        __char_traits_base::<i32, u32>::assign(p, __c);
        p = p.add(1);
        __char_traits_base::<i32, u32>::assign(p, 0);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_str_str(&self, __str: Ptr<Self>, __pos: usize, __n: usize) -> Ptr<Self> {
        let sz: usize = __str.size();
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        self.assign_value::<{ Self::MIN_CAP }, __char_traits_base<i32, u32>>(
            __str.data().add(__pos),
            __n.min(sz.wrapping_sub(__pos)),
        )
    }

    #[inline(never)]
    pub unsafe fn __assign_external(&self, __s: Ptr<i32>) -> Ptr<Self> {
        self.__assign_external_with_n::<{ Self::MIN_CAP }, __char_traits_base<i32, u32>>(
            __s,
            CharTraitsI32::length(__s),
        )
    }

    #[inline]
    pub unsafe fn append_with_n(&self, __s: Ptr<i32>, __n: usize) -> Ptr<Self> {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr() as *mut i8));
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let mut sz: usize = self.size();
        if cap.wrapping_sub(sz) < __n {
            self.__grow_by_and_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, __n, __s);
            return self.p();
        }
        if __n == 0 {
            return self.p();
        }
        let p: Ptr<i32> = self.__data();
        __char_traits_base::<i32, u32>::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn append_usize(&self, __n: usize, __c: i32) -> Ptr<Self> {
        if __n == 0 {
            return self.p();
        }
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let mut sz: usize = self.size();
        if cap.wrapping_sub(sz) < __n {
            self.__grow_by_without_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, 0);
        }
        let p: Ptr<i32> = self.__data();
        __char_traits_base::<i32, u32>::assign_i32(p.add(sz), __n, __c);
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn push_back(&self, __c: i32) {
        let mut is_short: bool = !self.__is_long();
        let cap: usize;
        let sz: usize;
        if is_short {
            cap = (Self::MIN_CAP as i32 - 1) as usize;
            sz = self.__get_short_size();
        } else {
            cap = self.__get_long_cap().wrapping_sub(1);
            sz = self.__get_long_size();
        }
        if sz == cap {
            self.__grow_by_without_replace(cap, 1, sz, sz, 0, 0);
            is_short = false; // the string is always long after __grow_by
        }
        let mut p: Ptr<i32>;
        if is_short {
            p = self.__get_short_pointer_mut().add(sz);
            self.__set_short_size(sz.wrapping_add(1));
        } else {
            p = self.__get_long_pointer_mut().add(sz);
            self.__set_long_size(sz.wrapping_add(1));
        }
        __char_traits_base::<i32, u32>::assign(p, __c);
        p = p.add(1);
        __char_traits_base::<i32, u32>::assign(p, 0);
    }

    #[inline]
    pub unsafe fn append_with_pos(&self, __str: Ptr<Self>, __pos: usize, __n: usize) -> Ptr<Self> {
        let sz: usize = __str.size();
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        self.append_with_n(__str.data().add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }

    #[inline]
    pub unsafe fn insert_value_with_n(&self, __pos: usize, mut __s: Ptr<i32>, __n: usize) -> Ptr<Self> {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3061: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::insert received nullptr\n".as_ptr() as *mut i8));
        let mut sz: usize = self.size();
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        if cap.wrapping_sub(sz) < __n {
            self.__grow_by_and_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n, __s);
            return self.p();
        }
        if __n == 0 {
            return self.p();
        }
        let p: Ptr<i32> = self.__data();
        let n_move = sz.wrapping_sub(__pos);
        if n_move != 0 {
            if __is_pointer_in_range(p.add(__pos), p.add(sz), __s) {
                __s = __s.add(__n);
            }
            __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
        }
        __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n);
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn insert_usize(&self, __pos: usize, __n: usize, __c: i32) -> Ptr<Self> {
        let mut sz: usize = self.size();
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        if __n == 0 {
            return self.p();
        }
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let p: Ptr<i32>;
        if cap.wrapping_sub(sz) >= __n {
            p = self.__data();
            let n_move = sz.wrapping_sub(__pos);
            if n_move != 0 {
                __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
            }
        } else {
            self.__grow_by_without_replace(cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n);
            p = self.__get_long_pointer_mut();
        }
        __char_traits_base::<i32, u32>::assign_i32(p.add(__pos), __n, __c);
        sz = sz.wrapping_add(__n);
        self.__set_size(sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        self.p()
    }

    #[inline]
    pub unsafe fn insert_str_usize(&self, __pos1: usize, __str: Ptr<Self>, __pos2: usize, __n: usize) -> Ptr<Self> {
        let str_sz: usize = __str.size();
        if __pos2 > str_sz {
            Self::__throw_out_of_range();
        }
        self.insert_value_with_n(__pos1, __str.data().add(__pos2), __n.min(str_sz.wrapping_sub(__pos2)))
    }

    #[inline]
    pub unsafe fn insert_value(&self, __pos: usize, __s: Ptr<i32>) -> Ptr<Self> {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3149: libc++ Hardening assertion __s != nullptr failed: string::insert received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.insert_value_with_n(__pos, __s, CharTraitsI32::length(__s))
    }

    #[inline]
    pub unsafe fn insert_wrap_iter(&self, __pos: __wrap_iter<Ptr<i32>>, __c: i32) -> __wrap_iter<Ptr<i32>> {
        let ip = sub_wrap_iter(__pos, self.begin_mut()) as usize;
        let mut sz: usize = self.size();
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let p: Ptr<i32>;
        if cap == sz {
            self.__grow_by_without_replace(cap, 1, sz, ip, 0, 1);
            p = self.__get_long_pointer_mut();
        } else {
            p = self.__data();
            let n_move = sz.wrapping_sub(ip);
            if n_move != 0 {
                __char_traits_base::<i32, u32>::move_(p.add(ip).add(1), p.add(ip), n_move);
            }
        }
        __char_traits_base::<i32, u32>::assign(p.add(ip), __c);
        sz = sz.wrapping_add(1);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        self.__set_size(sz);
        self.begin_mut().add(ip as isize)
    }

    #[inline]
    pub unsafe fn replace_value_with_n2(
        &self,
        mut __pos: usize,
        mut __n1: usize,
        mut __s: Ptr<i32>,
        mut __n2: usize,
    ) -> Ptr<Self> {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3183: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::replace received nullptr\n".as_ptr() as *mut i8));
        let sz: usize = self.size();
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        if cap.wrapping_sub(sz).wrapping_add(__n1) < __n2 {
            self.__grow_by_and_replace(
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
                __s,
            );
            return self.p();
        }
        let p: Ptr<i32> = self.__data();
        if __n1 != __n2 {
            let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
            if n_move != 0 {
                if __n1 > __n2 {
                    __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n2);
                    __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                    return self.__null_terminate_at(p, sz.wrapping_add(__n2.wrapping_sub(__n1)));
                }
                if __is_pointer_in_range(p.add(__pos).add(1), p.add(sz), __s) {
                    if p.add(__pos).add(__n1) <= __s {
                        __s = __s.add(__n2.wrapping_sub(__n1));
                    } else {
                        // __p + __pos < __s < __p + __pos + __n1
                        __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n1);
                        __pos = __pos.wrapping_add(__n1);
                        __s = __s.add(__n2);
                        __n2 = __n2.wrapping_sub(__n1);
                        __n1 = 0;
                    }
                }
                __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
            }
        }
        __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n2);
        self.__null_terminate_at(p, sz.wrapping_add(__n2.wrapping_sub(__n1)))
    }

    #[inline]
    pub unsafe fn replace_usize(&self, __pos: usize, mut __n1: usize, __n2: usize, __c: i32) -> Ptr<Self> {
        let sz: usize = self.size();
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = self.capacity::<{ Self::MIN_CAP }>();
        let p: Ptr<i32>;
        if cap.wrapping_sub(sz).wrapping_add(__n1) >= __n2 {
            p = self.__data();
            if __n1 != __n2 {
                let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
                if n_move != 0 {
                    __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                }
            }
        } else {
            self.__grow_by_without_replace(
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
            );
            p = self.__get_long_pointer_mut();
        }
        __char_traits_base::<i32, u32>::assign_i32(p.add(__pos), __n2, __c);
        self.__null_terminate_at(p, sz.wrapping_sub(__n1.wrapping_sub(__n2)))
    }

    #[inline]
    pub unsafe fn replace_str(
        &self,
        __pos1: usize,
        __n1: usize,
        __str: Ptr<Self>,
        __pos2: usize,
        __n2: usize,
    ) -> Ptr<Self> {
        let str_sz: usize = __str.size();
        if __pos2 > str_sz {
            Self::__throw_out_of_range();
        }
        self.replace_value_with_n2(__pos1, __n1, __str.data().add(__pos2), __n2.min(str_sz.wrapping_sub(__pos2)))
    }

    #[inline]
    pub unsafe fn replace_value(&self, __pos: usize, __n1: usize, __s: Ptr<i32>) -> Ptr<Self> {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3262: libc++ Hardening assertion __s != nullptr failed: string::replace received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        self.replace_value_with_n2(__pos, __n1, __s, CharTraitsI32::length(__s))
    }

    #[inline]
    pub unsafe fn reserve(&self, __requested_capacity: usize) {
        if __requested_capacity > self.max_size() {
            Self::__throw_length_error();
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= self.capacity::<{ Self::MIN_CAP }>() {
            return;
        }
        let _g = rt::scoped(AnnotationGuardI32::new(self.p()));
        let buffer: basic_string_long<i32, CharTraitsI32> =
            Self::__allocate_long_buffer_with_min_capacity(self.__rep.p().cast(), self.size(), __requested_capacity);
        __char_traits_base::<i32, u32>::copy(buffer.__data, self.data_mut(), buffer.__size.wrapping_add(1));
        self.__reset_internal_buffer(BasicStringRepI32::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn at(&self, __n: usize) -> Ptr<i32> {
        if __n >= self.size() {
            Self::__throw_out_of_range();
        }
        self.index(__n)
    }

    #[inline]
    pub unsafe fn at_mut(&self, __n: usize) -> Ptr<i32> {
        if __n >= self.size() {
            Self::__throw_out_of_range();
        }
        self.index_mut(__n)
    }

    #[inline]
    pub unsafe fn copy(&self, __s: Ptr<i32>, __n: usize, __pos: usize) -> usize {
        let sz: usize = self.size();
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        let rlen = __n.min(sz.wrapping_sub(__pos));
        __char_traits_base::<i32, u32>::copy(__s, self.data().add(__pos), rlen);
        rlen
    }

    #[inline]
    pub unsafe fn compare_usize_value_with_n2(&self, __pos1: usize, __n1: usize, __s: Ptr<i32>, __n2: usize) -> i32 {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3466: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::compare(): received nullptr\n".as_ptr() as *mut i8));
        let sz: usize = self.size();
        if __pos1 > sz || __n2 == usize::MAX {
            Self::__throw_out_of_range();
        }
        let rlen = __n1.min(sz.wrapping_sub(__pos1));
        let mut r: i32 = CharTraitsI32::compare(self.data().add(__pos1), __s, rlen.min(__n2));
        if r == 0 {
            if rlen < __n2 {
                r = -1;
            } else if rlen > __n2 {
                r = 1;
            }
        }
        r
    }
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize>
    basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline]
    pub unsafe fn __is_long(&self) -> bool { self.__rep.__s().__is_long() != 0 }

    #[inline]
    pub unsafe fn __set_short_size(&self, __s: usize) {
        self.__rep.__s().set___size(__s as u8);
        self.__rep.__s().set___is_long(false as u8);
    }

    #[inline]
    pub unsafe fn __get_short_size(&self) -> usize { self.__rep.__s().__size() as usize }

    #[inline]
    pub unsafe fn __get_short_pointer_mut(&self) -> Ptr<_CharT> {
        pointer_traits::pointer_to(self.__rep.__s().__data[0].p())
    }

    #[inline]
    pub unsafe fn __get_short_pointer(&self) -> Ptr<_CharT> {
        pointer_traits::pointer_to(self.__rep.__s().__data[0].p())
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer(
        __alloc: Ptr<allocator<_CharT>>,
        __size: usize,
    ) -> basic_string_long<_CharT, _Traits>
    where
        Self: AllocateLongBuffer<_CharT, _Traits>,
    {
        <Self as AllocateLongBuffer<_CharT, _Traits>>::__allocate_long_buffer(__alloc, __size, __size)
    }

    #[inline]
    pub unsafe fn __init_internal_buffer<const K: u32>(&self, __size: usize) -> Ptr<_CharT>
    where
        Self: MaxSize + ThrowLengthError + AllocateLongBuffer<_CharT, _Traits>,
    {
        if __size > <Self as MaxSize>::max_size(self) {
            <Self as ThrowLengthError>::__throw_length_error();
        }
        if Self::__fits_in_sso::<K>(__size) {
            self.__set_short_size(__size);
            self.__get_short_pointer_mut()
        } else {
            self.m().__rep.__l = Self::__allocate_long_buffer(self.__rep.p().cast(), __size);
            self.__get_long_pointer_mut()
        }
    }

    #[inline]
    pub unsafe fn append_2(&self, __s: Ptr<_CharT>) -> Ptr<Self>
    where
        Self: AppendStr<_CharT>,
        _Traits: Length<_CharT>,
    {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3045: libc++ Hardening assertion __s != nullptr failed: string::append received nullptr\n"
                    .as_ptr() as *mut i8
            )
        );
        <Self as AppendStr<_CharT>>::append(self, __s, <_Traits as Length<_CharT>>::length(__s))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitWithSentinelClosure<_InputIterator> {
    pub this_: Ptr<string>,
    pub _of: PhantomData<_InputIterator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitWithSizeClosure<_CharT, _Traits, _InputIterator, T = BasicStringShortI8> {
    pub this_: Ptr<basic_string<_CharT, _Traits, T>>,
    pub _of: PhantomData<(_Traits, _InputIterator, T)>,
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> rt::Destroy for basic_string<_CharT, _Traits, T>
where
    basic_string<_CharT, _Traits, T>: ResetInternalBuffer<_CharT, _Traits, T>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_string<_CharT, _Traits, T>) {
        basic_string::<_CharT, _Traits, T>::destroy(&*this)
    }
}

pub type BasicStringRepU16 = basic_string_rep<u16, CharTraitsU16, basic_string_short<u16, CharTraitsU16, 11, 1>>;

pub type BasicStringRepI32 = basic_string_rep<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>>;

pub type AnnotateNewSizeU16 = __annotate_new_size<u16, CharTraitsU16, basic_string_short<u16, CharTraitsU16, 11, 1>>;

pub type AnnotateNewSizeI32 = __annotate_new_size<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>>;

pub trait InitInternalBuffer<_CharT, const N: u32>: Sized {
    unsafe fn __init_internal_buffer(&self, __size: usize) -> Ptr<_CharT>;
}

pub trait InitWithSentinel<_InputIterator>: Sized {
    unsafe fn __init_with_sentinel(&self, __first: _InputIterator, __last: _InputIterator);
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> New for basic_string<_CharT, _Traits, T> {
    #[inline(always)]
    unsafe fn new() -> Self { basic_string::<_CharT, _Traits, T>::new() }
}

pub trait IsLong: Sized {
    unsafe fn __is_long(&self) -> bool;
}

pub trait InitCopyCtorExternal<_CharT>: Sized {
    unsafe fn __init_copy_ctor_external(&self, __s: Ptr<_CharT>, __sz: usize);
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> NewWithZone<Ptr<basic_string<_CharT, _Traits, T>>, false, (), (), (), false>
    for basic_string<_CharT, _Traits, T>
where
    Self: IsLong,
{
    #[inline(always)]
    unsafe fn new(__str: Ptr<basic_string<_CharT, _Traits, T>>) -> Self {
        basic_string::<_CharT, _Traits, T>::new_move(__str)
    }
}

pub trait InitWithValue<_CharT>: Sized {
    unsafe fn __init(&self, __s: Ptr<_CharT>, __sz: usize);
}

pub trait Init<_ForwardIterator>: Sized {
    unsafe fn __init(&self, __first: _ForwardIterator, __last: _ForwardIterator);
}

pub trait ResetInternalBuffer<_CharT, _Traits, T>: Sized {
    unsafe fn __reset_internal_buffer(&self, __new_rep: basic_string_rep<_CharT, _Traits, T>);
}

pub trait MoveAssign: Sized {
    unsafe fn __move_assign(&self, __str: Ptr<Self>, p2: false_type);
}

pub trait GetShortSize: Sized {
    unsafe fn __get_short_size(&self) -> usize;
}

rt::forward!(string as MaxSize: max_size(&self) -> usize = Self::max_size);
rt::forward!(wstring as MaxSize: max_size(&self) -> usize = Self::max_size);
#[cfg(feature = "v8")]
rt::forward!(u16string as MaxSize: max_size(&self) -> usize = Self::max_size_u16);
rt::forward!(string as Resize: resize(&self, __n: usize) = Self::resize);
rt::forward!(wstring as Resize: resize(&self, __n: usize) = Self::resize);

pub trait Append<_CharT>: Sized {
    unsafe fn append(&self, __s: Ptr<_CharT>) -> Ptr<Self>;
}

pub trait AppendStr<_CharT>: Sized {
    unsafe fn append(&self, __s: Ptr<_CharT>, __n: usize) -> Ptr<Self>;
}

pub trait AssignTrivial<T, _Iterator>: Sized {
    unsafe fn __assign_trivial(&self, __first: _Iterator, __last: _Iterator, __n: usize);
}

pub trait InsertWithSize<_Iterator>: Sized {
    unsafe fn __insert_with_size(
        &self,
        __pos: __wrap_iter<Ptr<i8>>,
        __first: _Iterator,
        __last: _Iterator,
        __n: usize,
    ) -> __wrap_iter<Ptr<i8>>;
}

pub trait StrFindWithValue<_Traits>: Sized {
    unsafe fn __str_find(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

pub trait StrFind<_CharT, _Traits>: Sized {
    unsafe fn __str_find(__p: Self, __sz: usize, __c: _CharT, __pos: usize) -> usize;
}

pub trait StrRfind<_Traits>: Sized {
    unsafe fn __str_rfind(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

pub trait StrFindFirstOf<_Traits>: Sized {
    unsafe fn __str_find_first_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

pub trait StrFindLastOf<_Traits>: Sized {
    unsafe fn __str_find_last_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

pub trait StrFindLastNotOf<_Traits>: Sized {
    unsafe fn __str_find_last_not_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

pub trait CompareWithPos1<_CharT, _Traits, _Tp>: Sized {
    unsafe fn compare(&self, __pos1: usize, __n1: usize, __t: _Tp, __pos2: usize, __n2: usize) -> i32;
}

rt::forward!(string as CompareWithPos1<i8, CharTraitsI8, string_view>: compare(&self, __pos1: usize, __n1: usize, __t: string_view, __pos2: usize, __n2: usize) -> i32 = Self::compare_usize_value_with_pos2);
rt::forward!(wstring as CompareWithPos1<i32, CharTraitsI32, wstring_view>: compare(&self, __pos1: usize, __n1: usize, __t: wstring_view, __pos2: usize, __n2: usize) -> i32 = Self::compare_usize_value_with_pos2);
rt::forward!(string as IsLong: __is_long(&self) -> bool = Self::__is_long_i8);

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> IsLong
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __is_long(&self) -> bool {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__is_long(self)
    }
}

impl CopyNonOverlappingRange<Ptr<i8>> for string {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(__first: Ptr<i8>, __last: Ptr<i8>, __dest: Ptr<i8>) -> Ptr<i8> {
        string::__copy_non_overlapping_range(__first, __last, __dest)
    }
}

#[cfg(feature = "v8")]
rt::forward!(string as CopyNonOverlappingRange<Ptr<u8>>: __copy_non_overlapping_range(__first: Ptr<u8>, __last: Ptr<u8>, __dest: Ptr<i8>) -> Ptr<i8> = Self::__copy_non_overlapping_range_str);
rt::forward!(string as CopyNonOverlappingRange<__wrap_iter<Ptr<i8>>>: __copy_non_overlapping_range(__first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>, __dest: Ptr<i8>) -> Ptr<i8> = Self::__copy_non_overlapping_range_i8);
#[cfg(feature = "unittests")]
rt::forward!(string as CopyNonOverlappingRange<__wrap_iter<Ptr<i16>>>: __copy_non_overlapping_range(__first: __wrap_iter<Ptr<i16>>, __last: __wrap_iter<Ptr<i16>>, __dest: Ptr<i8>) -> Ptr<i8> = Self::__copy_non_overlapping_range_i16);

impl CopyNonOverlappingRange<__wrap_iter<Ptr<u8>>> for string {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(
        __first: __wrap_iter<Ptr<u8>>,
        __last: __wrap_iter<Ptr<u8>>,
        __dest: Ptr<i8>,
    ) -> Ptr<i8> {
        string::__copy_non_overlapping_range_wrap_iter(__first, __last, __dest)
    }
}

#[cfg(feature = "v8")]
rt::forward!(u16string as CopyNonOverlappingRangeStr<u16, Ptr<u16>>: __copy_non_overlapping_range(__first: Ptr<u16>, __last: Ptr<u16>, __dest: Ptr<u16>) -> Ptr<u16> = Self::__copy_non_overlapping_range);
#[cfg(feature = "v8")]
rt::forward!(u16string as CopyNonOverlappingRangeStr<i8, Ptr<i8>>: __copy_non_overlapping_range(__first: Ptr<i8>, __last: Ptr<i8>, __dest: Ptr<u16>) -> Ptr<u16> = Self::__copy_non_overlapping_range_str);

pub trait CopyNonOverlappingRange<_ForwardIter>: Sized {
    unsafe fn __copy_non_overlapping_range(__first: _ForwardIter, __last: _ForwardIter, __dest: Ptr<i8>) -> Ptr<i8>;
}

rt::forward!(string as SetShortSize: __set_short_size(&self, __s: usize) = Self::__set_short_size_i8);

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> SetShortSize
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __set_short_size(&self, __s: usize) {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__set_short_size(self, __s)
    }
}

rt::forward!(string as GetShortSize: __get_short_size(&self) -> usize = Self::__get_short_size_i8);

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> GetShortSize
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __get_short_size(&self) -> usize {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__get_short_size(self)
    }
}

pub trait SetShortSize: Sized {
    unsafe fn __set_short_size(&self, __s: usize);
}

rt::forward!(string as GetShortPointer_2<i8>: __get_short_pointer(&self) -> Ptr<i8> = Self::__get_short_pointer_mut_i8);

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> GetShortPointer_2<_CharT>
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __get_short_pointer(&self) -> Ptr<_CharT> {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__get_short_pointer_mut(self)
    }
}

rt::forward!(string as GetShortPointer<i8>: __get_short_pointer(&self) -> Ptr<i8> = Self::__get_short_pointer_i8);

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> GetShortPointer<_CharT>
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __get_short_pointer(&self) -> Ptr<_CharT> {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__get_short_pointer(self)
    }
}

pub trait GetShortPointer_2<_CharT>: Sized {
    unsafe fn __get_short_pointer(&self) -> Ptr<_CharT>;
}

pub trait GetShortPointer<_CharT>: Sized {
    unsafe fn __get_short_pointer(&self) -> Ptr<_CharT>;
}

#[cfg(feature = "v8")]
rt::forward!(u16string as AllocateLongBuffer<u16, CharTraitsU16>: __allocate_long_buffer(__alloc: Ptr<allocator<u16>>, __size: usize, __min_capacity: usize) -> basic_string_long<u16, CharTraitsU16> = Self::__allocate_long_buffer_with_min_capacity);
rt::forward!(wstring as AllocateLongBuffer<i32, CharTraitsI32>: __allocate_long_buffer(__alloc: Ptr<allocator<i32>>, __size: usize, __min_capacity: usize) -> basic_string_long<i32, CharTraitsI32> = Self::__allocate_long_buffer_with_min_capacity);

pub trait AllocateLongBuffer<_CharT, _Traits>: Sized {
    unsafe fn __allocate_long_buffer(
        __alloc: Ptr<allocator<_CharT>>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<_CharT, _Traits>;
}

rt::forward!(string as ResetInternalBuffer<i8, CharTraitsI8, BasicStringShortI8>: __reset_internal_buffer(&self, __new_rep: basic_string_rep<i8>) = Self::__reset_internal_buffer);
rt::forward!(wstring as ResetInternalBuffer<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>>: __reset_internal_buffer(&self, __new_rep: BasicStringRepI32) = Self::__reset_internal_buffer);
#[cfg(feature = "v8")]
rt::forward!(u16string as ResetInternalBuffer<u16, CharTraitsU16, basic_string_short<u16, CharTraitsU16, 11, 1>>: __reset_internal_buffer(&self, __new_rep: BasicStringRepU16) = Self::__reset_internal_buffer_u16);

pub trait MaxSize: Sized {
    unsafe fn max_size(&self) -> usize;
}

pub trait ThrowLengthError: Sized {
    unsafe fn __throw_length_error() -> !;
}

rt::forward!(string as InitInternalBuffer<i8, 0>: __init_internal_buffer(&self, __size: usize) -> Ptr<i8> = Self::__init_internal_buffer_i8);

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize, const K: u32> InitInternalBuffer<_CharT, K>
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
where
    Self: MaxSize + ThrowLengthError + AllocateLongBuffer<_CharT, _Traits>,
{
    #[inline(always)]
    unsafe fn __init_internal_buffer(&self, __size: usize) -> Ptr<_CharT> {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__init_internal_buffer::<K>(
            self, __size,
        )
    }
}

pub type AnnotationGuardU16 = __annotation_guard<u16, CharTraitsU16, basic_string_short<u16, CharTraitsU16, 11, 1>>;

pub type AnnotationGuardI32 = __annotation_guard<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>>;

pub trait NullTerminateAt<_CharT>: Sized {
    unsafe fn __null_terminate_at(&self, __p: Ptr<_CharT>, __newsz: usize) -> Ptr<Self>;
}

rt::forward!(string as NullTerminateAt<i8>: __null_terminate_at(&self, __p: Ptr<i8>, __newsz: usize) -> Ptr<string> = Self::__null_terminate_at);
rt::forward!(wstring as NullTerminateAt<i32>: __null_terminate_at(&self, __p: Ptr<i32>, __newsz: usize) -> Ptr<wstring> = Self::__null_terminate_at);

pub trait IsPointerInRange<_Up>: Sized {
    unsafe fn __is_pointer_in_range(__begin: Self, __end: Self, __ptr: Ptr<_Up>) -> bool;
}

#[cfg(feature = "v8")]
rt::forward!(u16string as ThrowLengthError: __throw_length_error() -> ! = Self::__throw_length_error);
rt::forward!(wstring as ThrowLengthError: __throw_length_error() -> ! = Self::__throw_length_error);
rt::forward!(string as InitWithValue<i8>: __init(&self, __s: Ptr<i8>, __sz: usize) = Self::__init);
#[cfg(feature = "v8")]
rt::forward!(u16string as InitWithValue<u16>: __init(&self, __s: Ptr<u16>, __sz: usize) = Self::__init);
rt::forward!(string as InitCopyCtorExternal<i8>: __init_copy_ctor_external(&self, __s: Ptr<i8>, __sz: usize) = Self::__init_copy_ctor_external);
#[cfg(feature = "v8")]
rt::forward!(u16string as InitCopyCtorExternal<u16>: __init_copy_ctor_external(&self, __s: Ptr<u16>, __sz: usize) = Self::__init_copy_ctor_external);
rt::forward!(string as Init<istreambuf_iterator>: __init(&self, __first: istreambuf_iterator, __last: istreambuf_iterator) = Self::__init_i8);
#[cfg(feature = "v8")]
rt::forward!(string as InitWithSentinel<Ptr<i8>>: __init_with_sentinel(&self, __first: Ptr<i8>, __last: Ptr<i8>) = Self::__init_with_sentinel_str);

impl InitWithSentinel<__wrap_iter<Ptr<i8>>> for string {
    #[inline(always)]
    unsafe fn __init_with_sentinel(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>) {
        string::__init_with_sentinel(self, __first, __last)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(string as InitWithSentinel<__wrap_iter<Ptr<i16>>>: __init_with_sentinel(&self, __first: __wrap_iter<Ptr<i16>>, __last: __wrap_iter<Ptr<i16>>) = Self::__init_with_sentinel_i16);
#[cfg(feature = "v8")]
rt::forward!(string as InitWithSentinel<__wrap_iter<Ptr<u8>>>: __init_with_sentinel(&self, __first: __wrap_iter<Ptr<u8>>, __last: __wrap_iter<Ptr<u8>>) = Self::__init_with_sentinel_str_wrap_iter);

impl InitWithSentinelClosure<istreambuf_iterator> {
    #[inline]
    pub unsafe fn call(&self) {
        self.this_.__reset_internal_buffer(<basic_string_rep<i8>>::new(rt::zeroed!(BasicStringShortI8)));
    }
}

pub trait InitWithSize<_InputIterator>: Sized {
    unsafe fn __init_with_size(&self, __first: _InputIterator, __last: _InputIterator, __sz: usize);
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Init<Ptr<T>> for basic_string<U, V, W>
where
    Self: InitWithSize<Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __init(&self, __first: Ptr<T>, __last: Ptr<T>) {
        basic_string::<U, V, W>::__init_last::<Ptr<T>>(self, __first, __last)
    }
}

impl<T: Copy> Init<__wrap_iter<Ptr<T>>> for string
where
    Self: InitWithSize<__wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn __init(&self, __first: __wrap_iter<Ptr<T>>, __last: __wrap_iter<Ptr<T>>) {
        string::__init_last::<__wrap_iter<Ptr<T>>>(self, __first, __last)
    }
}

pub trait CopyNonOverlappingRangeStr<T, _ForwardIter>: Sized {
    unsafe fn __copy_non_overlapping_range(__first: _ForwardIter, __last: _ForwardIter, __dest: Ptr<u16>) -> Ptr<u16>;
}

impl u16string {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size<T: Copy>(&self, __first: Ptr<T>, __last: Ptr<T>, __sz: usize)
    where
        Self: CopyNonOverlappingRangeStr<T, Ptr<T>>,
    {
        let p = self.__init_internal_buffer::<{ u16string::MIN_CAP }>(__sz);
        rt::local!(__exception_guard_noexceptions<InitWithSizeClosure<u16, CharTraitsU16, Ptr<T>, basic_string_short<u16, CharTraitsU16, 11, 1>>>, mut guard = __make_exception_guard::<InitWithSizeClosure<u16, CharTraitsU16, Ptr<T>, basic_string_short<u16, CharTraitsU16, 11, 1>>, __exception_guard_noexceptions<InitWithSizeClosure<u16, CharTraitsU16, Ptr<T>, basic_string_short<u16, CharTraitsU16, 11, 1>>>>(InitWithSizeClosure::<u16, CharTraitsU16, Ptr<T>, basic_string_short<u16, CharTraitsU16, 11, 1>> { this_: self.p(), _of: PhantomData }));
        let end = <Self as CopyNonOverlappingRangeStr<T, Ptr<T>>>::__copy_non_overlapping_range(__first, __last, p);
        __char_traits_base::<u16, u16>::assign(end, 0);
        guard.__complete();
    }
}

#[cfg(feature = "v8")]
rt::forward!(string as InitWithSize<Ptr<u8>>: __init_with_size(&self, __first: Ptr<u8>, __last: Ptr<u8>, __sz: usize) = Self::__init_with_size::<Ptr<u8>>);

impl InitWithSize<__wrap_iter<Ptr<u8>>> for string {
    #[inline(always)]
    unsafe fn __init_with_size(&self, __first: __wrap_iter<Ptr<u8>>, __last: __wrap_iter<Ptr<u8>>, __sz: usize) {
        string::__init_with_size::<__wrap_iter<Ptr<u8>>>(self, __first, __last, __sz)
    }
}

#[cfg(feature = "v8")]
rt::forward!(string as InitWithSize<__wrap_iter<Ptr<i8>>>: __init_with_size(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>, __sz: usize) = Self::__init_with_size_str_wrap_iter);

#[cfg(feature = "v8")]
impl<T: Copy> InitWithSize<Ptr<T>> for u16string
where
    Self: CopyNonOverlappingRangeStr<T, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn __init_with_size(&self, __first: Ptr<T>, __last: Ptr<T>, __sz: usize) {
        u16string::__init_with_size::<T>(self, __first, __last, __sz)
    }
}

rt::forward!(wstring as InitWithSize<Ptr<i8>>: __init_with_size(&self, __first: Ptr<i8>, __last: Ptr<i8>, __sz: usize) = Self::__init_with_size);

impl<_CharT: Copy, _Traits: Copy, _InputIterator: Copy, T: Copy>
    InitWithSizeClosure<_CharT, _Traits, _InputIterator, T>
{
    #[inline]
    pub unsafe fn call(&self)
    where
        basic_string<_CharT, _Traits, T>: IsLong,
    {
        self.this_.__reset_internal_buffer(basic_string_rep::<_CharT, _Traits, T>::new(rt::zeroed::<T>()));
    }
}

pub type InitWithSizeClosureI8 =
    InitWithSizeClosure<i32, CharTraitsI32, Ptr<i8>, basic_string_short<i32, CharTraitsI32, 5, 3>>;

pub type InitWithSizeClosureU16 =
    InitWithSizeClosure<u16, CharTraitsU16, Ptr<u16>, basic_string_short<u16, CharTraitsU16, 11, 1>>;

pub type InitWithSizeClosureStr =
    InitWithSizeClosure<u16, CharTraitsU16, Ptr<i8>, basic_string_short<u16, CharTraitsU16, 11, 1>>;

rt::forward!(string as GrowByAndReplace<i8>: __grow_by_and_replace(&self, __old_cap: usize, __delta_cap: usize, __old_sz: usize, __n_copy: usize, __n_del: usize, __n_add: usize, __p_new_stuff: Ptr<i8>) = Self::__grow_by_and_replace);
rt::forward!(wstring as GrowByAndReplace<i32>: __grow_by_and_replace(&self, __old_cap: usize, __delta_cap: usize, __old_sz: usize, __n_copy: usize, __n_del: usize, __n_add: usize, __p_new_stuff: Ptr<i32>) = Self::__grow_by_and_replace);
rt::forward!(string as GrowByWithoutReplace: __grow_by_without_replace(&self, __old_cap: usize, __delta_cap: usize, __old_sz: usize, __n_copy: usize, __n_del: usize, __n_add: usize) = Self::__grow_by_without_replace);
rt::forward!(wstring as GrowByWithoutReplace: __grow_by_without_replace(&self, __old_cap: usize, __delta_cap: usize, __old_sz: usize, __n_copy: usize, __n_del: usize, __n_add: usize) = Self::__grow_by_without_replace);

pub trait Move<T>: Sized {
    unsafe fn move_(__dest: Ptr<T>, __src: Ptr<T>, __n: usize) -> Ptr<T>;
}

pub trait GrowByAndReplace<_CharT>: Sized {
    unsafe fn __grow_by_and_replace(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: Ptr<_CharT>,
    );
}

pub trait Assign<T>: Sized {
    unsafe fn assign(__str: Ptr<T>, __n: usize, __fill_char: T) -> Ptr<T>;
}

pub trait GrowByWithoutReplace: Sized {
    unsafe fn __grow_by_without_replace(
        &self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    );
}

rt::forward!(string as MoveAssign: __move_assign(&self, __str: Ptr<string>, p2: false_type) = Self::__move_assign);
#[cfg(feature = "v8")]
rt::forward!(u16string as MoveAssign: __move_assign(&self, __str: Ptr<u16string>, p2: false_type) = Self::__move_assign);
#[cfg(feature = "unittests")]
rt::forward!(string as AssignTrivial<i8, __wrap_iter<Ptr<i8>>>: __assign_trivial(&self, __first: __wrap_iter<Ptr<i8>>, __last: __wrap_iter<Ptr<i8>>, __n: usize) = Self::__assign_trivial);
#[cfg(feature = "unittests")]
rt::forward!(string as AssignTrivial<u8, __wrap_iter<Ptr<u8>>>: __assign_trivial(&self, __first: __wrap_iter<Ptr<u8>>, __last: __wrap_iter<Ptr<u8>>, __n: usize) = Self::__assign_trivial_2);
rt::forward!(string as AppendStr<i8>: append(&self, __s: Ptr<i8>, __n: usize) -> Ptr<string> = Self::append_with_n);
#[cfg(feature = "v8")]
rt::forward!(u16string as AppendStr<u16>: append(&self, __s: Ptr<u16>, __n: usize) -> Ptr<u16string> = Self::append_with_n);
rt::forward!(wstring as AppendStr<i32>: append(&self, __s: Ptr<i32>, __n: usize) -> Ptr<wstring> = Self::append_with_n);
rt::forward!(string as AppendWithN<i8>: append(&self, __n: usize, __c: i8) -> Ptr<string> = Self::append_usize);
rt::forward!(wstring as AppendWithN<i32>: append(&self, __n: usize, __c: i32) -> Ptr<wstring> = Self::append_usize);
rt::forward!(string as Append<i8>: append(&self, __s: Ptr<i8>) -> Ptr<string> = Self::append_i8);

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> Append<_CharT>
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
where
    Self: AppendStr<_CharT>,
    _Traits: Length<_CharT>,
{
    #[inline(always)]
    unsafe fn append(
        &self,
        __s: Ptr<_CharT>,
    ) -> Ptr<basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>> {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::append_2(self, __s)
    }
}

#[cfg(feature = "v8")]
rt::forward!(string as InsertWithSize<Ptr<i8>>: __insert_with_size(&self, __pos: __wrap_iter<Ptr<i8>>, __first: Ptr<i8>, __last: Ptr<i8>, __n: usize) -> __wrap_iter<Ptr<i8>> = Self::__insert_with_size_2);

#[cfg(feature = "v8")]
impl<T: Copy> InsertWithSize<__wrap_iter<Ptr<T>>> for string
where
    Ptr<i8>: IsPointerInRange<T>,
    Self: CopyNonOverlappingRange<__wrap_iter<Ptr<T>>> + InitWithSentinel<__wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn __insert_with_size(
        &self,
        __pos: __wrap_iter<Ptr<i8>>,
        __first: __wrap_iter<Ptr<T>>,
        __last: __wrap_iter<Ptr<T>>,
        __n: usize,
    ) -> __wrap_iter<Ptr<i8>> {
        string::__insert_with_size::<T>(self, __pos, __first, __last, __n)
    }
}

pub trait AppendWithN<_CharT>: Sized {
    unsafe fn append(&self, __n: usize, __c: _CharT) -> Ptr<Self>;
}

// operator==

#[inline]
pub unsafe fn eq(__lhs: Ptr<string>, __rhs: Ptr<string>) -> bool {
    let lhs_sz: usize = __lhs.size();
    lhs_sz == __rhs.size() && CharTraitsI8::compare(__lhs.data(), __rhs.data(), lhs_sz) == 0
}

rt::forward!(Ptr<string> as EqWithValue<Ptr<string>, i8, CharTraitsI8, allocator<i8>>: eq(__lhs: Self, __rhs: Self) -> bool = eq);

#[inline]
pub unsafe fn eq_str(__lhs: Ptr<string>, __rhs: Ptr<i8>) -> bool {
    rt::check!(!__rhs.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3510: libc++ Hardening assertion __rhs != nullptr failed: operator==(basic_string, char*): received nullptr\n".as_ptr() as *mut i8));
    let rhs_len: usize = CharTraitsI8::length(__rhs);
    if rhs_len != __lhs.size() {
        return false;
    }
    rt::ok!(__lhs.compare_usize_value_with_n2(0, usize::MAX, __rhs, rhs_len), rt::uncaught()) == 0
}

rt::forward!(Ptr<string> as EqWithValue<Ptr<i8>, i8, CharTraitsI8, allocator<i8>>: eq(__lhs: Self, __rhs: Ptr<i8>) -> bool = eq_str);

#[inline]
pub unsafe fn cmp(__lhs: Ptr<string>, __rhs: Ptr<string>) -> strong_ordering {
    cmp_i8(__lhs.to_basic_string_view(), __rhs.to_basic_string_view())
}

#[inline]
pub unsafe fn cmp_str(__lhs: Ptr<string>, __rhs: Ptr<i8>) -> strong_ordering {
    cmp_i8(__lhs.to_basic_string_view(), string_view::from_value_i8(__rhs))
}

// basic_string

// operator +

#[inline]
pub unsafe fn __concatenate_strings(
    ret: Ptr<string>,
    __alloc: allocator<i8>,
    __str1: string_view,
    __str2: string_view,
) {
    *ret.m() = string::with___uninitialized_size_tag::<0>(
        rt::zeroed!(__uninitialized_size_tag),
        __str1.size().wrapping_add(__str2.size()),
        allocator_traits::select_on_container_copy_construction(__alloc),
    );
    let _r = rt::guard(ret);
    let ptr: Ptr<i8> = ret.__data();
    CharTraitsI8::copy(ptr, __str1.data(), __str1.size());
    CharTraitsI8::copy(ptr.add(__str1.size()), __str2.data(), __str2.size());
    CharTraitsI8::assign(ptr.add(__str1.size().wrapping_add(__str2.size())), 0);
    core::mem::forget(_r);
}

rt::forward!(Ptr<string> as ConcatenateStrings<i8, CharTraitsI8, allocator<i8>>: __concatenate_strings(ret: Self, __alloc: allocator<i8>, __str1: string_view, __str2: string_view) = __concatenate_strings);
#[cfg(feature = "v8")]
rt::forward!(Ptr<u16string> as ConcatenateStrings<u16, CharTraitsU16, allocator<u16>>: __concatenate_strings(ret: Self, __alloc: allocator<u16>, __str1: u16string_view, __str2: u16string_view) = crate::src::copies::lib::string::__concatenate_strings);

pub trait ConcatenateStrings<_CharT, _Traits, _Allocator>: Sized {
    unsafe fn __concatenate_strings(
        ret: Self,
        __alloc: _Allocator,
        __str1: basic_string_view<_CharT, _Traits>,
        __str2: basic_string_view<_CharT, _Traits>,
    );
}

#[inline]
pub unsafe fn add<_CharT: Copy, _Traits: Copy, T: Copy>(
    ret: Ptr<basic_string<_CharT, _Traits, T>>,
    __lhs: Ptr<basic_string<_CharT, _Traits, T>>,
    __rhs: Ptr<basic_string<_CharT, _Traits, T>>,
) where
    Ptr<basic_string<_CharT, _Traits, T>>: ConcatenateStrings<_CharT, _Traits, allocator<_CharT>>,
    basic_string<_CharT, _Traits, T>: IsLong + GetShortPointer<_CharT> + GetShortSize,
{
    <Ptr<basic_string<_CharT, _Traits, T>> as ConcatenateStrings<_CharT, _Traits, allocator<_CharT>>>::__concatenate_strings(ret, __lhs.get_allocator(), __lhs.to_basic_string_view(), __rhs.to_basic_string_view());
}

#[inline]
pub unsafe fn add_str_copy(ret: Ptr<string>, __lhs: Ptr<i8>, __rhs: Ptr<string>) {
    __concatenate_strings(ret, __rhs.get_allocator(), string_view::from_value_i8(__lhs), __rhs.to_basic_string_view());
}

#[inline]
pub unsafe fn add_string_copy(ret: Ptr<string>, __lhs: Ptr<string>, __rhs: Ptr<i8>) {
    __concatenate_strings(ret, __lhs.get_allocator(), __lhs.to_basic_string_view(), string_view::from_value_i8(__rhs));
}

#[inline]
pub unsafe fn add_string_string_copy(ret: Ptr<string>, __lhs: Ptr<string>, __rhs: Ptr<string>) {
    *ret.m() = string::new_move(__lhs.append(__rhs));
}

#[inline]
pub unsafe fn add_string_string(ret: Ptr<string>, __lhs: Ptr<string>, __rhs: Ptr<string>) {
    *ret.m() = string::new_move(__lhs.append(__rhs));
}

#[inline]
pub unsafe fn add_str(ret: Ptr<string>, __lhs: Ptr<i8>, __rhs: Ptr<string>) {
    *ret.m() = string::new_move(__rhs.insert_value(0, __lhs));
}

#[inline]
pub unsafe fn add_string(ret: Ptr<string>, __lhs: Ptr<string>, __rhs: Ptr<i8>) {
    *ret.m() = string::new_move(__lhs.append_i8(__rhs));
}

// swap

#[inline]
pub unsafe fn swap(__lhs: Ptr<string>, __rhs: Ptr<string>) { __lhs.swap(__rhs); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __string_hash {
    pub _empty: u8,
}

impl __string_hash {
    #[inline]
    pub unsafe fn call(self, __val: Ptr<string>) -> usize {
        __do_string_hash(__val.data(), __val.data().add(__val.size()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashBasicString {
    pub _empty: u8,
}

rt::derives!(HashBasicString as __string_hash);

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn lits(ret: Ptr<string>, __str: Ptr<i8>, __len: usize) {
    *ret.m() = string::with_value_and_n(__str, __len, rt::zeroed!(allocator<i8>));
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/lib/string.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
