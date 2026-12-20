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

use crate::imports;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::imports::{__hash_memory, __libcpp_verbose_abort};
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::iterator;
use crate::lib::algorithm::{__find_end_classic, __find_first_of_ce, __find_ptr_4, fill_n};
use crate::lib::compare::strong_ordering;
use crate::lib::cwchar::{__constexpr_wcslen, __constexpr_wcslen_2, __constexpr_wmemchr_i32, __constexpr_wmemcmp};
use crate::lib::functional::__identity;
use crate::lib::iterator::{
    Distance, __wrap_iter, distance, distance_4, istreambuf_iterator, sub_wrap_iter_ptr_ptr___wrap_iter,
    sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::memory::{
    Call, __allocate_at_least_i32, __allocate_at_least_i8, __allocation_result, __to_address, allocator,
    allocator_traits, pointer_traits,
};
use crate::lib::stdexcept::{__throw_length_error, __throw_out_of_range};
use crate::lib::string_view::{__assume_valid, basic_string_view, cmp_i8};
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{
    __element_count, __exception_guard_exceptions, __exception_guard_noexceptions, __is_pointer_in_range,
    __is_pointer_in_range_str, __make_exception_guard, __make_scope_guard, __scope_guard, __uninitialized_tag,
    swap_ref,
};
use crate::lib::vector::{Erase, Insert_5};
use crate::src::base::small_vector::{Begin, End, PushBack};
#[cfg(feature = "testing")]
use crate::test_::common::copies::lib::string;
#[cfg(feature = "v8")]
use crate::src::copies::lib::string::__str_rfind_u16;

#[inline(always)]
pub unsafe fn memchr(__s: *mut rt::c_void, __c: i32, __n: usize) -> *mut rt::c_void { rt::memchr(__s, __c, __n) }

#[inline(always)]
pub unsafe fn memchr_2(__s: *const rt::c_void, __c: i32, __n: usize) -> *const rt::c_void { rt::memchr(__s, __c, __n) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn strchr(__s: *mut i8, __c: i32) -> *mut i8 { imports::strchr(__s, __c) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn strchr_str(__s: *const i8, __c: i32) -> *const i8 { imports::strchr(__s, __c) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn strrchr(__s: *mut i8, __c: i32) -> *mut i8 { imports::strrchr(__s, __c) }

#[cfg(feature = "testing")]
#[inline(always)]
pub unsafe fn strrchr_str(__s: *const i8, __c: i32) -> *const i8 { imports::strrchr(__s, __c) }

#[cfg(feature = "tests")]
#[inline(always)]
pub unsafe fn strstr(__haystack: *mut i8, __needle: *const i8) -> *mut i8 { imports::strstr(__haystack, __needle) }

#[cfg(feature = "testing")]
#[inline(always)]
pub unsafe fn strstr_str(__haystack: *const i8, __needle: *const i8) -> *const i8 {
    imports::strstr(__haystack, __needle)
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
    pub unsafe fn assign(__c1: *mut i8, __c2: i8) { *__c1 = __c2; }

    #[inline]
    pub unsafe fn assign_2(__c1: *mut i8, __c2: i8) { *__c1 = __c2; }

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
    pub unsafe fn compare(__lhs: *const i8, __rhs: *const i8, __count: usize) -> i32 {
        rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, __count)
    }

    #[inline]
    pub unsafe fn compare_2(__lhs: *const i8, __rhs: *const i8, __count: usize) -> i32 {
        rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, __count)
    }

    #[inline]
    pub unsafe fn length(__s: *const i8) -> usize { __constexpr_strlen(__s) }

    #[inline]
    pub unsafe fn length_2(__s: *const i8) -> usize { __constexpr_strlen(__s) }

    #[inline]
    pub unsafe fn find(__s: *const i8, __n: usize, __a: i8) -> *const i8 { __constexpr_memchr(__s, __a, __n) }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find_2(__s: *const i8, __n: usize, __a: i8) -> *const i8 { __constexpr_memchr(__s, __a, __n) }

    #[inline]
    pub unsafe fn move_(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 {
        __constexpr_memmove_const::<i8>(__s1, __s2, __n)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn move__2(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 {
        __constexpr_memmove_const::<i8>(__s1, __s2, __n)
    }

    #[inline]
    pub unsafe fn copy(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 {
        rt::check!(!__is_pointer_in_range::<i8>(__s1, __s1.add(__n), __s2), __libcpp_verbose_abort(c"%s".as_ptr(), c"char_traits.h:148: libc++ Hardening assertion !std::__is_pointer_in_range(__s1, __s1 + __n, __s2) failed: char_traits::copy: source and destination ranges overlap\n".as_ptr()));
        __constexpr_memmove_const::<i8>(__s1, __s2, __n);
        __s1
    }

    #[inline]
    pub unsafe fn copy_2(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 {
        rt::check!(!__is_pointer_in_range::<i8>(__s1, __s1.add(__n), __s2), __libcpp_verbose_abort(c"%s".as_ptr(), c"char_traits.h:148: libc++ Hardening assertion !std::__is_pointer_in_range(__s1, __s1 + __n, __s2) failed: char_traits::copy: source and destination ranges overlap\n".as_ptr()));
        __constexpr_memmove_const::<i8>(__s1, __s2, __n);
        __s1
    }

    #[inline]
    pub unsafe fn assign_ptr(__s: *mut i8, __n: usize, __a: i8) -> *mut i8 {
        fill_n::<*mut i8, usize, i8>(__s, __n, &raw const __a);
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

pub trait Eq<T>: Sized {
    unsafe fn eq(__lhs: T, __rhs: T) -> bool;
}

impl Eq<i8> for CharTraitsI8 {
    #[inline(always)]
    unsafe fn eq(__c1: i8, __c2: i8) -> bool { CharTraitsI8::eq_2(__c1, __c2) }
}

pub trait Compare<T>: Sized {
    unsafe fn compare(__s1: *const T, __s2: *const T, __n: usize) -> i32;
}

impl Compare<i8> for CharTraitsI8 {
    #[inline(always)]
    unsafe fn compare(__lhs: *const i8, __rhs: *const i8, __count: usize) -> i32 {
        CharTraitsI8::compare_2(__lhs, __rhs, __count)
    }
}

pub trait Length<T>: Sized {
    unsafe fn length(__s: *const T) -> usize;
}

impl Length<i8> for CharTraitsI8 {
    #[inline(always)]
    unsafe fn length(__s: *const i8) -> usize { CharTraitsI8::length_2(__s) }
}

pub trait Find<T>: Sized {
    unsafe fn find(__s: *const T, __n: usize, __a: T) -> *const T;
}

#[cfg(feature = "v8")]
impl Find<i8> for CharTraitsI8 {
    #[inline(always)]
    unsafe fn find(__s: *const i8, __n: usize, __a: i8) -> *const i8 { CharTraitsI8::find_2(__s, __n, __a) }
}

pub trait Move<T>: Sized {
    unsafe fn move_(__dest: *mut T, __src: *const T, __n: usize) -> *mut T;
}

impl Move<i8> for CharTraitsI8 {
    #[inline(always)]
    unsafe fn move_(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 { CharTraitsI8::move_(__s1, __s2, __n) }
}

pub trait Copy_<T>: Sized {
    unsafe fn copy(__dest: *mut T, __src: *const T, __n: usize) -> *mut T;
}

impl Copy_<i8> for CharTraitsI8 {
    #[inline(always)]
    unsafe fn copy(__s1: *mut i8, __s2: *const i8, __n: usize) -> *mut i8 { CharTraitsI8::copy(__s1, __s2, __n) }
}

pub trait Assign<T>: Sized {
    unsafe fn assign(__str: *mut T, __n: usize, __fill_char: T) -> *mut T;
}

impl Assign<i8> for CharTraitsI8 {
    #[inline(always)]
    unsafe fn assign(__s: *mut i8, __n: usize, __a: i8) -> *mut i8 { CharTraitsI8::assign_ptr(__s, __n, __a) }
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
        rt::check!(!__is_pointer_in_range::<_CharT>(__dest, __dest.add(__n), __src), __libcpp_verbose_abort(c"%s".as_ptr(), c"char_traits.h:213: libc++ Hardening assertion !std::__is_pointer_in_range(__dest, __dest + __n, __src) failed: char_traits::copy: source and destination ranges overlap\n".as_ptr()));
        __constexpr_memmove_const_ptr::<_CharT>(__dest, __src, __n)
    }
}

impl __char_traits_base<i32, u32> {
    #[inline]
    pub unsafe fn eq(__lhs: i32, __rhs: i32) -> bool { __lhs == __rhs }

    #[inline]
    pub unsafe fn move_(__dest: *mut i32, __src: *const i32, __n: usize) -> *mut i32 {
        __constexpr_memmove_const_ptr::<i32>(__dest, __src, __n)
    }

    #[inline]
    pub unsafe fn assign_i32(__str: *mut i32, __n: usize, __fill_char: i32) -> *mut i32 {
        fill_n::<*mut i32, usize, i32>(__str, __n, &raw const __fill_char);
        __str
    }
}

impl Eq<i32> for __char_traits_base<i32, u32> {
    #[inline(always)]
    unsafe fn eq(__lhs: i32, __rhs: i32) -> bool { __char_traits_base::<i32, u32>::eq(__lhs, __rhs) }
}

impl Move<i32> for __char_traits_base<i32, u32> {
    #[inline(always)]
    unsafe fn move_(__dest: *mut i32, __src: *const i32, __n: usize) -> *mut i32 {
        __char_traits_base::<i32, u32>::move_(__dest, __src, __n)
    }
}

impl<_CharT: Copy, _IntT: Copy> Copy_<_CharT> for __char_traits_base<_CharT, _IntT> {
    #[inline(always)]
    unsafe fn copy(__dest: *mut _CharT, __src: *const _CharT, __n: usize) -> *mut _CharT {
        __char_traits_base::<_CharT, _IntT>::copy(__dest, __src, __n)
    }
}

impl Assign<i32> for __char_traits_base<i32, u32> {
    #[inline(always)]
    unsafe fn assign(__str: *mut i32, __n: usize, __fill_char: i32) -> *mut i32 {
        __char_traits_base::<i32, u32>::assign_i32(__str, __n, __fill_char)
    }
}

// char_traits<wchar_t>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharTraitsI32 {
    pub _empty: u8,
}

impl CharTraitsI32 {
    #[inline]
    pub unsafe fn compare(__s1: *const i32, __s2: *const i32, __n: usize) -> i32 {
        if __n == 0 {
            return 0;
        }
        __constexpr_wmemcmp(__s1, __s2, __n)
    }

    #[inline]
    pub unsafe fn length(__s: *const i32) -> usize { __constexpr_wcslen(__s) }

    #[inline]
    pub unsafe fn length_2(__s: *const i32) -> usize { __constexpr_wcslen_2(__s) }

    #[inline]
    pub unsafe fn find(__s: *const i32, __n: usize, __a: i32) -> *const i32 { __constexpr_wmemchr_i32(__s, __a, __n) }
}

impl Compare<i32> for CharTraitsI32 {
    #[inline(always)]
    unsafe fn compare(__s1: *const i32, __s2: *const i32, __n: usize) -> i32 { CharTraitsI32::compare(__s1, __s2, __n) }
}

impl Length<i32> for CharTraitsI32 {
    #[inline(always)]
    unsafe fn length(__s: *const i32) -> usize { CharTraitsI32::length(__s) }
}

impl Find<i32> for CharTraitsI32 {
    #[inline(always)]
    unsafe fn find(__s: *const i32, __n: usize, __a: i32) -> *const i32 { CharTraitsI32::find(__s, __n, __a) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharTraitsU8 {
    pub _empty: u8,
}

impl CharTraitsU8 {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn length(__str: *const u8) -> usize { string::__constexpr_strlen(__str) }
}

#[cfg(feature = "testing")]
impl Length<u8> for CharTraitsU8 {
    #[inline(always)]
    unsafe fn length(__str: *const u8) -> usize { CharTraitsU8::length(__str) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharTraitsU16 {
    pub _empty: u8,
}

impl CharTraitsU16 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn find(__s: *const u16, __n: usize, __a: u16) -> *const u16 {
        let proj = rt::room!(__identity);
        let match_ = __find_ptr_4::<*const u16, u16>(__s, __s.add(__n), __a, proj);
        if match_ == __s.add(__n) {
            return std::ptr::null::<u16>();
        }
        match_
    }
}

#[cfg(feature = "v8")]
impl Find<u16> for CharTraitsU16 {
    #[inline(always)]
    unsafe fn find(__s: *const u16, __n: usize, __a: u16) -> *const u16 { CharTraitsU16::find(__s, __n, __a) }
}

impl CharTraitsU16 {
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
            __n -= 1;
            __s1 = __s1.add(1);
            __s2 = __s2.add(1);
        }
        0
    }
}

#[cfg(feature = "v8")]
impl Compare<u16> for CharTraitsU16 {
    #[inline(always)]
    unsafe fn compare(__s1: *const u16, __s2: *const u16, __n: usize) -> i32 { CharTraitsU16::compare(__s1, __s2, __n) }
}

impl CharTraitsU16 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn length(mut __s: *const u16) -> usize {
        let mut len: usize = 0;
        while !__char_traits_base::<u16, u16>::eq(*__s, 0) {
            len = len.wrapping_add(1);
            __s = __s.add(1);
        }
        len
    }
}

#[cfg(feature = "v8")]
impl Length<u16> for CharTraitsU16 {
    #[inline(always)]
    unsafe fn length(__s: *const u16) -> usize { CharTraitsU16::length(__s) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharTraitsU32 {
    pub _empty: u8,
}

impl CharTraitsU32 {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn length(mut __s: *const u32) -> usize {
        let mut len: usize = 0;
        while !__char_traits_base::<u32, u32>::eq(*__s, 0) {
            len = len.wrapping_add(1);
            __s = __s.add(1);
        }
        len
    }
}

#[cfg(feature = "testing")]
impl Length<u32> for CharTraitsU32 {
    #[inline(always)]
    unsafe fn length(__s: *const u32) -> usize { CharTraitsU32::length(__s) }
}

pub trait StrFind_2<_CharT, _Traits>: Sized {
    unsafe fn __str_find(__p: Self, __sz: usize, __c: _CharT, __pos: usize) -> usize;
}

// helper fns for basic_string and string_view

/// __str_find
#[inline]
pub unsafe fn __str_find_i8(__p: *const i8, __sz: usize, __c: i8, __pos: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    let r: *const i8 = CharTraitsI8::find(__p.add(__pos), __sz.wrapping_sub(__pos), __c);
    if r.is_null() {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find<_CharT: Copy, _Traits: Copy>(
    __p: *const _CharT,
    __sz: usize,
    __c: _CharT,
    __pos: usize,
) -> usize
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
pub unsafe fn __str_find_i32(__p: *const i32, __sz: usize, __c: i32, __pos: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    let r: *const i32 = CharTraitsI32::find(__p.add(__pos), __sz.wrapping_sub(__pos), __c);
    if r.is_null() {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

impl StrFind_2<i8, CharTraitsI8> for *const i8 {
    #[inline(always)]
    unsafe fn __str_find(__p: Self, __sz: usize, __c: i8, __pos: usize) -> usize {
        __str_find_i8(__p, __sz, __c, __pos)
    }
}

impl StrFind_2<i32, CharTraitsI32> for *const i32 {
    #[inline(always)]
    unsafe fn __str_find(__p: Self, __sz: usize, __c: i32, __pos: usize) -> usize {
        __str_find_i32(__p, __sz, __c, __pos)
    }
}

#[inline]
pub unsafe fn __search_substring_i8(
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
    mut __first1: *const _CharT,
    __last1: *const _CharT,
    __first2: *const _CharT,
    __last2: *const _CharT,
) -> *const _CharT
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

pub trait StrFind<_Traits>: Sized {
    unsafe fn __str_find(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

#[inline]
pub unsafe fn __str_find_with_n_i8(__p: *const i8, __sz: usize, __s: *const i8, __pos: usize, __n: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    // There is nothing to search, just return __pos.
    if __n == 0 {
        return __pos;
    }
    let r: *const i8 = __search_substring_i8(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_with_n<_CharT: Copy, _Traits: Copy>(
    __p: *const _CharT,
    __sz: usize,
    __s: *const _CharT,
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
    let r = __search_substring::<_CharT, _Traits>(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_with_n_i32(__p: *const i32, __sz: usize, __s: *const i32, __pos: usize, __n: usize) -> usize {
    if __pos > __sz {
        return usize::MAX;
    }
    // There is nothing to search, just return __pos.
    if __n == 0 {
        return __pos;
    }
    let r: *const i32 = __search_substring::<i32, CharTraitsI32>(__p.add(__pos), __p.add(__sz), __s, __s.add(__n));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

impl StrFind<CharTraitsI8> for *const i8 {
    #[inline(always)]
    unsafe fn __str_find(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_find_with_n_i8(__p, __sz, __s, __pos, __n)
    }
}

impl StrFind<CharTraitsI32> for *const i32 {
    #[inline(always)]
    unsafe fn __str_find(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_find_with_n_i32(__p, __sz, __s, __pos, __n)
    }
}

// __str_rfind

#[inline]
pub unsafe fn __str_rfind_i8(__p: *const i8, __sz: usize, __c: i8, mut __pos: usize) -> usize {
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
pub unsafe fn __str_rfind<_CharT: Copy, T: Copy>(
    __p: *const _CharT,
    __sz: usize,
    __c: _CharT,
    mut __pos: usize,
) -> usize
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

pub trait StrRfind<_Traits>: Sized {
    unsafe fn __str_rfind(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

#[inline]
pub unsafe fn __str_rfind_with_n_i8(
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
    let r: *const i8 = __find_end_classic::<i8>(__p, __p.add(__pos), __s, __s.add(__n), Some(CharTraitsI8::eq));
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_rfind_with_n_i32(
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
    let r: *const i32 =
        __find_end_classic::<i32>(__p, __p.add(__pos), __s, __s.add(__n), Some(__char_traits_base::<i32, u32>::eq));
    if __n > 0 && r == __p.add(__pos) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

impl StrRfind<CharTraitsI8> for *const i8 {
    #[inline(always)]
    unsafe fn __str_rfind(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_rfind_with_n_i8(__p, __sz, __s, __pos, __n)
    }
}

#[cfg(feature = "v8")]
impl StrRfind<CharTraitsU16> for *const u16 {
    #[inline(always)]
    unsafe fn __str_rfind(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_rfind_u16(__p, __sz, __s, __pos, __n)
    }
}

impl StrRfind<CharTraitsI32> for *const i32 {
    #[inline(always)]
    unsafe fn __str_rfind(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_rfind_with_n_i32(__p, __sz, __s, __pos, __n)
    }
}

pub trait StrFindFirstOf<_Traits>: Sized {
    unsafe fn __str_find_first_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

/// __str_find_first_of
#[inline]
pub unsafe fn __str_find_first_of_i8(__p: *const i8, __sz: usize, __s: *const i8, __pos: usize, __n: usize) -> usize {
    if __pos >= __sz || __n == 0 {
        return usize::MAX;
    }
    let r: *const i8 =
        __find_first_of_ce::<i8>(__p.add(__pos), __p.add(__sz), __s, __s.add(__n), Some(CharTraitsI8::eq));
    if r == __p.add(__sz) {
        return usize::MAX;
    }
    rt::ptr_diff(r, __p) as usize
}

#[inline]
pub unsafe fn __str_find_first_of_i32(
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

impl StrFindFirstOf<CharTraitsI8> for *const i8 {
    #[inline(always)]
    unsafe fn __str_find_first_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_find_first_of_i8(__p, __sz, __s, __pos, __n)
    }
}

impl StrFindFirstOf<CharTraitsI32> for *const i32 {
    #[inline(always)]
    unsafe fn __str_find_first_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_find_first_of_i32(__p, __sz, __s, __pos, __n)
    }
}

pub trait StrFindLastOf<_Traits>: Sized {
    unsafe fn __str_find_last_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

/// __str_find_last_of
#[inline]
pub unsafe fn __str_find_last_of_i8(
    __p: *const i8,
    __sz: usize,
    __s: *const i8,
    mut __pos: usize,
    __n: usize,
) -> usize {
    if __n != 0 {
        if __pos < __sz {
            __pos += 1;
        } else {
            __pos = __sz;
        }
        let mut ps = __p.add(__pos);
        while ps != __p {
            ps = ps.sub(1);
            let r: *const i8 = CharTraitsI8::find(__s, __n, *ps);
            if !r.is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
        }
    }
    usize::MAX
}

#[inline]
pub unsafe fn __str_find_last_of_i32(
    __p: *const i32,
    __sz: usize,
    __s: *const i32,
    mut __pos: usize,
    __n: usize,
) -> usize {
    if __n != 0 {
        if __pos < __sz {
            __pos += 1;
        } else {
            __pos = __sz;
        }
        let mut ps = __p.add(__pos);
        while ps != __p {
            ps = ps.sub(1);
            let r: *const i32 = CharTraitsI32::find(__s, __n, *ps);
            if !r.is_null() {
                return rt::ptr_diff(ps, __p) as usize;
            }
        }
    }
    usize::MAX
}

impl StrFindLastOf<CharTraitsI8> for *const i8 {
    #[inline(always)]
    unsafe fn __str_find_last_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_find_last_of_i8(__p, __sz, __s, __pos, __n)
    }
}

impl StrFindLastOf<CharTraitsI32> for *const i32 {
    #[inline(always)]
    unsafe fn __str_find_last_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_find_last_of_i32(__p, __sz, __s, __pos, __n)
    }
}

/// __str_find_first_not_of
#[inline]
pub unsafe fn __str_find_first_not_of_i8(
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
    __p: *const _CharT,
    __sz: usize,
    __s: *const _CharT,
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

pub trait StrFindLastNotOf<_Traits>: Sized {
    unsafe fn __str_find_last_not_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize;
}

/// __str_find_last_not_of
#[inline]
pub unsafe fn __str_find_last_not_of_i8(
    __p: *const i8,
    __sz: usize,
    __s: *const i8,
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
    __p: *const i32,
    __sz: usize,
    __s: *const i32,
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

impl StrFindLastNotOf<CharTraitsI8> for *const i8 {
    #[inline(always)]
    unsafe fn __str_find_last_not_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_find_last_not_of_i8(__p, __sz, __s, __pos, __n)
    }
}

impl StrFindLastNotOf<CharTraitsI32> for *const i32 {
    #[inline(always)]
    unsafe fn __str_find_last_not_of(__p: Self, __sz: usize, __s: Self, __pos: usize, __n: usize) -> usize {
        __str_find_last_not_of_i32(__p, __sz, __s, __pos, __n)
    }
}

#[inline]
pub unsafe fn __do_string_hash(__p: *const i8, __e: *const i8) -> usize {
    __hash_memory(__p as *const rt::c_void, rt::ptr_diff(__e, __p) as usize * size_of::<i8>())
}

#[inline]
pub unsafe fn __constexpr_strlen(__str: *const i8) -> usize {
    // GCC currently doesn't support __builtin_strlen for heap-allocated memory during constant evaluation.
    // https://gcc.gnu.org/bugzilla/show_bug.cgi?id=70816
    rt::strlen(__str)
}

/// Because of __is_trivially_equality_comparable_v we know that comparing the object representations is equivalent
/// to a std::memcmp(...) == 0. Since we have multiple objects contiguously in memory, we can call memcmp once instead
/// of invoking it on every object individually.
#[inline]
pub unsafe fn __constexpr_memcmp_equal_2<_Tp: Copy>(
    __lhs: *const _Tp,
    __rhs: *const _Tp,
    __n: __element_count,
) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count * size_of::<_Tp>()) == 0
}

#[inline]
pub unsafe fn __constexpr_memcmp_equal<_Tp: Copy>(__lhs: *const _Tp, __rhs: *const _Tp, __n: __element_count) -> bool {
    let count = __n;
    rt::memcmp(__lhs as *const rt::c_void, __rhs as *const rt::c_void, count.wrapping_mul(size_of::<_Tp>())) == 0
}

#[inline]
pub unsafe fn __constexpr_memchr(__str: *const i8, __value: i8, __count: usize) -> *const i8 {
    let value_buffer: i8 = (&raw const __value).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const i8
}

#[inline]
pub unsafe fn __constexpr_memchr_const<_Tp: Copy>(__str: *const _Tp, mut __value: _Tp, __count: usize) -> *const _Tp {
    let value_buffer: i8 = (&raw mut __value as *const i8).read_unaligned();
    rt::memchr(__str as *const rt::c_void, value_buffer as i32, __count) as *const _Tp
}

#[inline]
pub unsafe fn __constexpr_memmove_const_ptr<_Tp: Copy>(
    __dest: *mut _Tp,
    __src: *const _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<_Tp>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove<_Tp: Copy>(__dest: *mut _Tp, __src: *mut _Tp, __n: __element_count) -> *mut _Tp {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<_Tp>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_2<_Tp: Copy>(__dest: *mut _Tp, __src: *mut _Tp, __n: __element_count) -> *mut _Tp {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count * size_of::<_Tp>());
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_const<_Tp: Copy>(
    __dest: *mut _Tp,
    __src: *const _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count * size_of::<_Tp>());
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_const_ptr_2<_Tp: Copy, const N: usize>(
    __dest: *mut _Tp,
    __src: *const _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            (count - 1).wrapping_mul(size_of::<_Tp>()).wrapping_add(N),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_3<_Tp: Copy, const N: usize>(
    __dest: *mut _Tp,
    __src: *mut _Tp,
    __n: __element_count,
) -> *mut _Tp {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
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
    pub _of: std::marker::PhantomData<(_Traits, T)>,
}

pub type BasicStringU16 = basic_string<u16, CharTraitsU16, BasicStringShortU16>;

pub type BasicStringI32 = basic_string<i32, CharTraitsI32, BasicStringShortI32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_long<_CharT, _Traits = CharTraitsI8> {
    pub __data: *mut _CharT,
    pub __size: usize,
    pub bits: u64,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_CharT: Copy, _Traits: Copy> basic_string_long<_CharT, _Traits> {
    #[inline(always)]
    pub unsafe fn __cap(&self) -> usize { rt::bits_get(&raw const self.bits, 0, 63) as usize }

    #[inline(always)]
    pub unsafe fn set___cap(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 0, 63, value as u64) }

    #[inline(always)]
    pub unsafe fn __is_long(&self) -> usize { rt::bits_get(&raw const self.bits, 63, 1) as usize }

    #[inline(always)]
    pub unsafe fn set___is_long(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 63, 1, value as u64) }
}

impl<_CharT: Copy, _Traits: Copy> basic_string_long<_CharT, _Traits> {
    #[inline]
    pub unsafe fn new(__alloc: __allocation_result<*mut _CharT>, __size: usize) -> Self {
        let mut this = Self { __data: __alloc.ptr, __size, bits: 0, _of: std::marker::PhantomData };
        this.set___cap(__alloc.count);
        this.set___is_long(true as usize);
        this
    }
}

pub type BasicStringEnumI8 = u32;
impl basic_string<i8> {
    pub const MIN_CAP: BasicStringEnumI8 = if (size_of::<basic_string_long<i8>>() - 1) / size_of::<i8>() > 2 {
        ((size_of::<basic_string_long<i8>>() - 1) / size_of::<i8>()) as u32
    } else {
        2
    };
}

pub type BasicStringEnumI32 = u32;
impl BasicStringI32 {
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
    pub unsafe fn set___size(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 0, 7, value as u8) }

    #[inline(always)]
    pub unsafe fn __is_long(&self) -> u8 { rt::bits_get(&raw const self.bits, 7, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set___is_long(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 7, 1, value as u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_short<_CharT, _Traits, const N: usize, const M: usize> {
    pub __data: [_CharT; N],
    pub __padding: __padding<M>,
    pub bits: u8,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> basic_string_short<_CharT, _Traits, N, M> {
    #[inline(always)]
    pub unsafe fn __size(&self) -> u8 { rt::bits_get(&raw const self.bits, 0, 7) as u8 }

    #[inline(always)]
    pub unsafe fn set___size(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 0, 7, value as u8) }

    #[inline(always)]
    pub unsafe fn __is_long(&self) -> u8 { rt::bits_get(&raw const self.bits, 7, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set___is_long(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 7, 1, value as u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_rep<_CharT, _Traits = CharTraitsI8, T = BasicStringShortI8> {
    pub __l: basic_string_long<_CharT, _Traits>,
    pub _of: std::marker::PhantomData<(_Traits, T)>,
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string_rep<_CharT, _Traits, T> {
    #[inline(always)]
    pub unsafe fn __s(&self) -> *mut T { &raw const self.__l as *mut T }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string_rep<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn new(__r: T) -> Self {
        let mut this = Self { __l: rt::room::<basic_string_long<_CharT, _Traits>>(), _of: std::marker::PhantomData };
        *this.__s() = __r;
        this
    }

    #[inline]
    pub unsafe fn from_basic_string___long(__r: basic_string_long<_CharT, _Traits>) -> Self {
        Self { __l: __r, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from___uninitialized_tag(p1: __uninitialized_tag) -> Self {
        Self { __l: rt::room::<basic_string_long<_CharT, _Traits>>(), _of: std::marker::PhantomData }
    }
}

/// annotate the string with its size() at scope exit. The string has to be in a valid state at that point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_annotate_new_size<_CharT, _Traits = CharTraitsI8, T = BasicStringShortI8> {
    pub __str: *mut basic_string<_CharT, _Traits, T>,
    pub _of: std::marker::PhantomData<(_Traits, T)>,
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string_annotate_new_size<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn new(__str: *mut basic_string<_CharT, _Traits, T>) -> Self {
        Self { __str, _of: std::marker::PhantomData }
    }
}

/// Disable ASan annotations and enable them again when going out of scope. It is assumed that the string is in a valid
/// state at that point, so `size()` can be called safely.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string_annotation_guard<_CharT, _Traits = CharTraitsI8, T = BasicStringShortI8> {
    pub __str: *mut basic_string<_CharT, _Traits, T>,
    pub _of: std::marker::PhantomData<(_Traits, T)>,
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string_annotation_guard<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __str: *mut basic_string<_CharT, _Traits, T>) { (*this).__str = __str; }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> rt::Destroy for basic_string_annotation_guard<_CharT, _Traits, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_string_annotation_guard<_CharT, _Traits, T>) {
        basic_string_annotation_guard::<_CharT, _Traits, T>::destroy(this)
    }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string<_CharT, _Traits, T> {
    /// Construct a string with the given allocator and enough storage to hold `__size` characters, but
    /// don't initialize the characters. The contents of the string, including the null terminator, must be
    /// initialized separately.
    #[inline]
    pub unsafe fn construct_with___uninitialized_size_tag<const N: u32>(
        this: *mut Self,
        p1: __uninitialized_size_tag,
        __size: usize,
        __a: allocator<_CharT>,
    ) where
        Self: InitInternalBuffer<_CharT, N>,
    {
        <Self as InitInternalBuffer<_CharT, N>>::__init_internal_buffer(this, __size);
    }

    #[inline]
    pub unsafe fn __make_iterator(this: *mut Self, __p: *mut _CharT) -> __wrap_iter<*mut _CharT> {
        __wrap_iter::<*mut _CharT>::with_x(__p)
    }

    #[inline]
    pub unsafe fn __make_const_iterator(this: *const Self, __p: *const _CharT) -> __wrap_iter<*const _CharT> {
        __wrap_iter::<*const _CharT>::with_x(__p)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).__rep = rt::zeroed::<basic_string_rep<_CharT, _Traits, T>>(); }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, __str: *const Self)
    where
        Self: IsLong + InitCopyCtorExternal<_CharT>,
    {
        _ = allocator_traits::<allocator<_CharT>>::select_on_container_copy_construction(allocator::<_CharT> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        if !<Self as IsLong>::__is_long(__str) {
            (*this).__rep = (*__str).__rep;
        } else {
            <Self as InitCopyCtorExternal<_CharT>>::__init_copy_ctor_external(
                this,
                Self::__get_long_pointer_const(__str),
                Self::__get_long_size(__str),
            );
        }
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, __str: *mut Self)
    where
        Self: IsLong,
    {
        (*this).__rep = (*__str).__rep;
        (*__str).__rep = rt::zeroed::<basic_string_rep<_CharT, _Traits, T>>();
        if !<Self as IsLong>::__is_long(this) {}
    }

    #[inline]
    pub unsafe fn construct_with_s_and_n(this: *mut Self, __s: *const _CharT, __n: usize, __a: allocator<_CharT>)
    where
        Self: Init<_CharT>,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1024: libc++ Hardening assertion __n == 0 || __s != nullptr failed: basic_string(const char*, n, allocator) detected nullptr\n".as_ptr()));
        <Self as Init<_CharT>>::__init(this, __s, __n);
    }

    #[inline]
    pub unsafe fn construct_with_first<_InputIterator: Copy, U: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __a: allocator<_CharT>,
    ) where
        _InputIterator: Distance,
        Self: InitWithSize<_InputIterator, U>,
    {
        Self::__init_last::<_InputIterator, U>(this, __first, __last);
    }

    /// TODO(boomanaiden154): Once we mark this in destructors as dead on return,
    /// we can use a normal call to __reset_internal_buffer and remove the extra
    /// __rep constructor.
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: IsLong,
    {
        Self::__reset_internal_buffer(
            this,
            basic_string_rep::<_CharT, _Traits, T>::from___uninitialized_tag(rt::zeroed!(__uninitialized_tag)),
        );
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __str: *mut Self) -> *mut Self
    where
        Self: MoveAssign,
    {
        <Self as MoveAssign>::__move_assign(this, __str, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _CharT>
    where
        Self: IsLong + GetShortPointer_2<_CharT>,
    {
        Self::__make_iterator(this, Self::__get_pointer(this))
    }

    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter<*const _CharT>
    where
        Self: IsLong + GetShortPointer<_CharT>,
    {
        Self::__make_const_iterator(this, Self::__get_pointer_const(this))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter<*const _CharT>
    where
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        Self::__make_const_iterator(this, Self::__get_pointer_const(this).add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize
    where
        Self: IsLong + GetShortSize,
    {
        if <Self as IsLong>::__is_long(this) {
            Self::__get_long_size(this)
        } else {
            <Self as GetShortSize>::__get_short_size(this)
        }
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize
    where
        Self: IsLong + GetShortSize,
    {
        Self::size(this)
    }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        let m: usize =
            allocator_traits::<allocator<_CharT>>::max_size::<allocator<_CharT>, _CharT>(allocator::<_CharT> {
                _empty: 0,
                _of: std::marker::PhantomData,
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
    pub unsafe fn capacity<const N: u32>(this: *const Self) -> usize
    where
        Self: IsLong,
    {
        (if <Self as IsLong>::__is_long(this) { Self::__get_long_cap(this) } else { N as usize }).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool
    where
        Self: IsLong + GetShortSize,
    {
        Self::size(this) == 0
    }

    #[inline]
    pub unsafe fn index(this: *const Self, __pos: usize) -> *const _CharT
    where
        Self: IsLong + GetShortSize + GetShortPointer<_CharT>,
    {
        rt::check!(
            __pos <= Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1268: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::data(this).add(__pos)
    }

    #[inline]
    pub unsafe fn index_mut(this: *mut Self, __pos: usize) -> *mut _CharT
    where
        Self: IsLong + GetShortSize + GetShortPointer_2<_CharT>,
    {
        rt::check!(
            __pos <= Self::size(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1277: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::__get_pointer(this).add(__pos)
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, __str: *const Self) -> *mut Self
    where
        Self: Append<_CharT> + IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        Self::append(this, __str)
    }

    #[inline]
    pub unsafe fn add_assign_2(this: *mut Self, __s: *const _CharT) -> *mut Self
    where
        Self: Append_3<_CharT>,
    {
        <Self as Append_3<_CharT>>::append(this, __s)
    }

    #[inline]
    pub unsafe fn append(this: *mut Self, __str: *const Self) -> *mut Self
    where
        Self: Append<_CharT> + IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        <Self as Append<_CharT>>::append(this, Self::data(__str), Self::size(__str))
    }

    // [string.ops]
    // ------------

    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const _CharT
    where
        Self: IsLong + GetShortPointer<_CharT>,
    {
        Self::data(this)
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const _CharT
    where
        Self: IsLong + GetShortPointer<_CharT>,
    {
        Self::__get_pointer_const(this)
    }

    #[inline]
    pub unsafe fn data_mut(this: *mut Self) -> *mut _CharT
    where
        Self: IsLong + GetShortPointer_2<_CharT>,
    {
        Self::__get_pointer(this)
    }

    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut _CharT
    where
        Self: IsLong + GetShortPointer_2<_CharT>,
    {
        Self::__get_pointer(this)
    }

    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> allocator<_CharT> {
        allocator::<_CharT> { _empty: 0, _of: std::marker::PhantomData }
    }

    // find

    #[inline]
    pub unsafe fn find(this: *const Self, __str: *const Self, __pos: usize) -> usize
    where
        *const _CharT: StrFind<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        Self::find_with_n(this, Self::data(__str), __pos, Self::size(__str))
    }

    #[inline]
    pub unsafe fn find_with_n(this: *const Self, __s: *const _CharT, __pos: usize, __n: usize) -> usize
    where
        *const _CharT: StrFind<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr()));
        <*const _CharT as StrFind<_Traits>>::__str_find(Self::data(this), Self::size(this), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_2(this: *const Self, __c: _CharT, __pos: usize) -> usize
    where
        *const _CharT: StrFind_2<_CharT, _Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        <*const _CharT as StrFind_2<_CharT, _Traits>>::__str_find(Self::data(this), Self::size(this), __c, __pos)
    }

    // rfind

    #[inline]
    pub unsafe fn rfind(this: *const Self, __str: *const Self, __pos: usize) -> usize
    where
        *const _CharT: StrRfind<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        Self::rfind_with_n(this, Self::data(__str), __pos, Self::size(__str))
    }

    #[inline]
    pub unsafe fn rfind_with_n(this: *const Self, __s: *const _CharT, __pos: usize, __n: usize) -> usize
    where
        *const _CharT: StrRfind<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1789: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::rfind(): received nullptr\n".as_ptr()));
        <*const _CharT as StrRfind<_Traits>>::__str_rfind(Self::data(this), Self::size(this), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_first_of_s(this: *const Self, __s: *const _CharT, __pos: usize, __n: usize) -> usize
    where
        *const _CharT: StrFindFirstOf<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1821: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_of(): received nullptr\n".as_ptr()));
        <*const _CharT as StrFindFirstOf<_Traits>>::__str_find_first_of(
            Self::data(this),
            Self::size(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn find_last_of_s(this: *const Self, __s: *const _CharT, __pos: usize, __n: usize) -> usize
    where
        *const _CharT: StrFindLastOf<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1853: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_of(): received nullptr\n".as_ptr()));
        <*const _CharT as StrFindLastOf<_Traits>>::__str_find_last_of(
            Self::data(this),
            Self::size(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn find_last_not_of_s(this: *const Self, __s: *const _CharT, __pos: usize, __n: usize) -> usize
    where
        *const _CharT: StrFindLastNotOf<_Traits>,
        Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1917: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_not_of(): received nullptr\n".as_ptr()));
        <*const _CharT as StrFindLastNotOf<_Traits>>::__str_find_last_not_of(
            Self::data(this),
            Self::size(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn __fits_in_sso<const N: u32>(__sz: usize) -> bool { __sz < N as usize }

    /// Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range<U: Copy>(
        __first: *mut _CharT,
        __last: *mut _CharT,
        __dest: *mut _CharT,
    ) -> *mut _CharT
    where
        U: Copy_<_CharT>,
    {
        <U as Copy_<_CharT>>::copy(__dest, __first, rt::ptr_diff(__last, __first) as usize);
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __set_long_size(this: *mut Self, __s: usize) { (*this).__rep.__l.__size = __s; }

    #[inline]
    pub unsafe fn __get_long_size(this: *const Self) -> usize { (*this).__rep.__l.__size }

    #[inline]
    pub unsafe fn __set_size(this: *mut Self, __s: usize)
    where
        Self: IsLong + SetShortSize,
    {
        if <Self as IsLong>::__is_long(this) {
            Self::__set_long_size(this, __s);
        } else {
            <Self as SetShortSize>::__set_short_size(this, __s);
        }
    }

    #[inline]
    pub unsafe fn __get_long_cap(this: *const Self) -> usize { (*this).__rep.__l.__cap() }

    #[inline]
    pub unsafe fn __get_long_pointer(this: *mut Self) -> *mut _CharT { (*this).__rep.__l.__data }

    #[inline]
    pub unsafe fn __get_long_pointer_const(this: *const Self) -> *const _CharT { (*this).__rep.__l.__data }

    #[inline]
    pub unsafe fn __get_pointer(this: *mut Self) -> *mut _CharT
    where
        Self: IsLong + GetShortPointer_2<_CharT>,
    {
        if <Self as IsLong>::__is_long(this) {
            Self::__get_long_pointer(this)
        } else {
            <Self as GetShortPointer_2<_CharT>>::__get_short_pointer(this)
        }
    }

    #[inline]
    pub unsafe fn __get_pointer_const(this: *const Self) -> *const _CharT
    where
        Self: IsLong + GetShortPointer<_CharT>,
    {
        if <Self as IsLong>::__is_long(this) {
            Self::__get_long_pointer_const(this)
        } else {
            <Self as GetShortPointer<_CharT>>::__get_short_pointer(this)
        }
    }

    /// Replace the current buffer with __new_rep. Deallocate the old long buffer if it exists.
    #[inline]
    pub unsafe fn __reset_internal_buffer(this: *mut Self, __new_rep: basic_string_rep<_CharT, _Traits, T>)
    where
        Self: IsLong,
    {
        if <Self as IsLong>::__is_long(this) {
            allocator_traits::<allocator<_CharT>>::deallocate_allocator_ref(
                &raw mut (*this).__rep as *mut allocator<_CharT>,
                Self::__get_long_pointer(this),
                Self::__get_long_cap(this),
            );
        }
        (*this).__rep = __new_rep;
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
            guess += 1;
        }
        guess
    }

    #[inline]
    pub unsafe fn __erase_to_end(this: *mut Self, __pos: usize)
    where
        Self: NullTerminateAt<_CharT> + IsLong + GetShortPointer_2<_CharT>,
    {
        <Self as NullTerminateAt<_CharT>>::__null_terminate_at(this, Self::__data(this), __pos);
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __str: *mut Self) {
        Self::__move_assign_alloc_with_true_type(this, __str, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_with_true_type(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {}

    /// Slow path for the (inlined) copy constructor for 'long' strings.
    /// Always externally instantiated and not inlined.
    /// Requires that __s is zero terminated.
    /// The main reason for this function to exist is because for unstable, we
    /// want to allow inlining of the copy constructor. However, we don't want
    /// to call the __init() functions as those are marked as inline which may
    /// result in over-aggressive inlining by the compiler, where our aim is
    /// to only inline the fast path code directly in the ctor.
    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external<const N: u32, U: Copy>(this: *mut Self, __s: *const _CharT, __sz: usize)
    where
        Self: InitInternalBuffer<_CharT, N>,
        U: Copy_<_CharT>,
    {
        let p: *mut _CharT = <Self as InitInternalBuffer<_CharT, N>>::__init_internal_buffer(this, __sz);
        <U as Copy_<_CharT>>::copy(p, __s, __sz.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn __init_last<_ForwardIterator: Copy, U: Copy>(
        this: *mut Self,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) where
        _ForwardIterator: Distance,
        Self: InitWithSize<_ForwardIterator, U>,
    {
        let sz = <_ForwardIterator as Distance>::distance(__first, __last) as usize;
        <Self as InitWithSize<_ForwardIterator, U>>::__init_with_size(this, __first, __last, sz);
    }

    #[inline(never)]
    pub unsafe fn __assign_external_with_n<const N: u32, U: Copy>(
        this: *mut Self,
        __s: *const _CharT,
        __n: usize,
    ) -> *mut Self
    where
        Self: IsLong + GetShortSize + GetShortPointer_2<_CharT> + NullTerminateAt<_CharT> + GrowByAndReplace<_CharT>,
        U: Move<_CharT>,
    {
        let cap: usize = Self::capacity::<N>(this);
        let size: usize = Self::size(this);
        if cap >= __n {
            let p: *mut _CharT = Self::__data(this);
            <U as Move<_CharT>>::move_(p, __s, __n);
            <Self as NullTerminateAt<_CharT>>::__null_terminate_at(this, p, __n)
        } else {
            <Self as GrowByAndReplace<_CharT>>::__grow_by_and_replace(
                this,
                cap,
                __n.wrapping_sub(cap),
                size,
                0,
                size,
                __n,
                __s,
            );
            this
        }
    }

    #[inline]
    pub unsafe fn assign_s<const N: u32, U: Copy>(this: *mut Self, __s: *const _CharT, __n: usize) -> *mut Self
    where
        Self: IsLong + GetShortSize + GetShortPointer_2<_CharT> + NullTerminateAt<_CharT> + GrowByAndReplace<_CharT>,
        U: Move<_CharT>,
    {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:2771: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::assign received nullptr\n".as_ptr()));
        Self::__assign_external_with_n::<N, U>(this, __s, __n)
    }

    #[inline]
    pub unsafe fn assign_usize<const N: u32, U: Copy>(this: *mut Self, __n: usize, __c: _CharT) -> *mut Self
    where
        Self: IsLong + GetShortSize + GrowByWithoutReplace + GetShortPointer_2<_CharT> + NullTerminateAt<_CharT>,
        U: Assign<_CharT>,
    {
        let cap: usize = Self::capacity::<N>(this);
        let old_size: usize = Self::size(this);
        if cap < __n {
            <Self as GrowByWithoutReplace>::__grow_by_without_replace(
                this,
                cap,
                __n.wrapping_sub(cap),
                old_size,
                0,
                old_size,
                0,
            );
        }
        let p: *mut _CharT = Self::__data(this);
        <U as Assign<_CharT>>::assign(p, __n, __c);
        <Self as NullTerminateAt<_CharT>>::__null_terminate_at(this, p, __n)
    }

    #[inline]
    pub unsafe fn assign_str_str_2(this: *mut Self, __str: *const Self) -> *mut Self
    where
        Self: IsLong + AssignNoAlias<_CharT> + GetShortPointer<_CharT> + GetShortSize + AssignNoAlias_2<_CharT>,
    {
        if this as *const Self == __str {
            return this;
        }
        if <Self as IsLong>::__is_long(this) {
            return <Self as AssignNoAlias<_CharT>>::__assign_no_alias(this, Self::data(__str), Self::size(__str));
        }
        if <Self as IsLong>::__is_long(__str) {
            return <Self as AssignNoAlias_2<_CharT>>::__assign_no_alias(this, Self::data(__str), Self::size(__str));
        }
        let mut guard = rt::room::<__scope_guard<basic_string_annotate_new_size<_CharT, _Traits, T>>>();
        __make_scope_guard::<basic_string_annotate_new_size<_CharT, _Traits, T>>(
            &raw mut guard,
            basic_string_annotate_new_size::<_CharT, _Traits, T>::new(this),
        );
        (*this).__rep = (*__str).__rep;
        this
    }

    // erase

    /// __erase_external_with_move is invoked for erase() invocations where
    /// `n ~= npos`, likely requiring memory moves on the string data.
    /// 'externally instantiated' erase() implementation, called when __n != npos.
    /// Does not check __pos against size()
    #[inline(never)]
    pub unsafe fn __erase_external_with_move<U: Copy>(this: *mut Self, __pos: usize, mut __n: usize)
    where
        Self: IsLong + GetShortSize + GetShortPointer_2<_CharT> + NullTerminateAt<_CharT>,
        U: Move<_CharT>,
    {
        if __n == 0 {
            return;
        }
        let sz: usize = Self::size(this);
        let p: *mut _CharT = Self::__data(this);
        __n = __n.min(sz.wrapping_sub(__pos));
        let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n);
        if n_move != 0 {
            <U as Move<_CharT>>::move_(p.add(__pos), p.add(__pos).add(__n), n_move);
        }
        <Self as NullTerminateAt<_CharT>>::__null_terminate_at(this, p, sz.wrapping_sub(__n));
    }

    #[inline]
    pub unsafe fn resize_with_c(this: *mut Self, __n: usize, __c: _CharT)
    where
        Self: IsLong + GetShortSize + Append_2<_CharT> + NullTerminateAt<_CharT> + GetShortPointer_2<_CharT>,
    {
        let sz: usize = Self::size(this);
        if __n > sz {
            <Self as Append_2<_CharT>>::append(this, __n.wrapping_sub(sz), __c);
        } else {
            Self::__erase_to_end(this, __n);
        }
    }
}

impl basic_string<i8> {
    #[inline]
    pub unsafe fn construct_with___init_with_sentinel_tag<_Iter: Copy>(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: _Iter,
        __last: _Iter,
        __a: allocator<i8>,
    ) where
        Self: InitWithSentinel<_Iter>,
    {
        <Self as InitWithSentinel<_Iter>>::__init_with_sentinel(this, __first, __last);
    }

    #[inline]
    pub unsafe fn construct_with_first_i8<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __a: allocator<i8>,
    ) where
        __exception_guard_exceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>: rt::Destroy,
        _InputIterator: Distance,
        Self: CopyNonOverlappingRange<_InputIterator, i8, T>,
    {
        Self::__init_last_2::<_InputIterator, T>(this, __first, __last);
    }

    #[inline]
    pub unsafe fn assign_str_wrap_iter<T: Copy>(
        this: *mut Self,
        __first: __wrap_iter<*const T>,
        __last: __wrap_iter<*const T>,
    ) -> *mut Self
    where
        Self: AssignTrivial<T, __wrap_iter<*const T>>,
    {
        let n = distance_4::<__wrap_iter<*const T>, *const T>(__first, __last) as usize;
        <Self as AssignTrivial<T, __wrap_iter<*const T>>>::__assign_trivial(this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn insert_str<_ForwardIterator: Copy>(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> __wrap_iter<*mut i8>
    where
        _ForwardIterator: Distance,
        Self: InsertWithSize<_ForwardIterator>,
    {
        let n = <_ForwardIterator as Distance>::distance(__first, __last) as usize;
        <Self as InsertWithSize<_ForwardIterator>>::__insert_with_size(this, __pos, __first, __last, n)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_from_safe_copy<_ForwardIterator: Copy>(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> __wrap_iter<*mut i8>
    where
        Self: CopyNonOverlappingRange<_ForwardIterator, i8, ()>,
    {
        let mut sz = Self::size(this);
        let cap = Self::capacity::<{ <basic_string<i8>>::MIN_CAP }>(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__data(this);
            let n_move = sz.wrapping_sub(__ip);
            if n_move != 0 {
                CharTraitsI8::move__2(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            <basic_string<i8>>::__grow_by_without_replace_i8(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                __ip,
                0,
                __n,
            );
            p = Self::__get_long_pointer(this);
        }
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        CharTraitsI8::assign_2(p.add(sz), 0);
        <Self as CopyNonOverlappingRange<_ForwardIterator, i8, ()>>::__copy_non_overlapping_range(
            __first,
            __last,
            p.add(__ip),
        );
        Self::begin(this).add(__ip as isize)
    }

    #[inline]
    pub unsafe fn __addr_in_range<_Tp: Copy>(this: *const Self, __v: *const _Tp) -> bool {
        __is_pointer_in_range_str::<_Tp>(Self::data(this), Self::data(this).add(Self::size(this)).add(1), __v)
    }

    #[inline]
    pub unsafe fn __init_last_2<_ForwardIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) where
        __exception_guard_exceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _ForwardIterator>>: rt::Destroy,
        _ForwardIterator: Distance,
        Self: CopyNonOverlappingRange<_ForwardIterator, i8, T>,
    {
        let sz = <_ForwardIterator as Distance>::distance(__first, __last) as usize;
        Self::__init_with_size_2::<_ForwardIterator, T>(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init_with_size_2<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __sz: usize,
    ) where
        __exception_guard_exceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>: rt::Destroy,
        Self: CopyNonOverlappingRange<_InputIterator, i8, T>,
    {
        let p: *mut i8 = <basic_string<i8>>::__init_internal_buffer_i8(this, __sz);
        let mut guard = rt::room::<
            __exception_guard_exceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>,
        >();
        __make_exception_guard::<
            __exception_guard_exceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>,
            BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>,
        >(
            &raw mut guard,
            BasicStringInitWithSizeClosure::<i8, CharTraitsI8, _InputIterator, BasicStringShortI8> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        let _guard = rt::guard(&raw mut guard);
        let end: *mut i8 =
            <Self as CopyNonOverlappingRange<_InputIterator, i8, T>>::__copy_non_overlapping_range(__first, __last, p);
        CharTraitsI8::assign(end, 0);
        __exception_guard_exceptions::<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __init_with_size<_InputIterator: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __sz: usize,
    ) where
        Self: CopyNonOverlappingRange<_InputIterator, i8, ()>,
    {
        let p = <basic_string<i8>>::__init_internal_buffer_i8(this, __sz);
        let mut guard = rt::room::<
            __exception_guard_noexceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>,
        >();
        __make_exception_guard::<
            __exception_guard_noexceptions<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>,
            BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>,
        >(
            &raw mut guard,
            BasicStringInitWithSizeClosure::<i8, CharTraitsI8, _InputIterator, BasicStringShortI8> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        let end =
            <Self as CopyNonOverlappingRange<_InputIterator, i8, ()>>::__copy_non_overlapping_range(__first, __last, p);
        CharTraitsI8::assign_2(end, 0);
        __exception_guard_noexceptions::<BasicStringInitWithSizeClosure<i8, CharTraitsI8, _InputIterator>>::__complete(
            &raw mut guard,
        );
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __insert_with_size<T: Copy>(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*const T>,
        __last: __wrap_iter<*const T>,
        __n: usize,
    ) -> __wrap_iter<*mut i8>
    where
        Self: AddrInRange<T>
            + CopyNonOverlappingRange<__wrap_iter<*const T>, i8, ()>
            + InitWithSentinel<__wrap_iter<*const T>>,
    {
        let ip = sub_wrap_iter_ptr_wrap_iter::<i8>(__pos, Self::begin(this)) as usize;
        if __n == 0 {
            return Self::begin(this).add(ip as isize);
        }
        if !<Self as AddrInRange<T>>::__addr_in_range(this, __first.deref()) {
            Self::__insert_from_safe_copy::<__wrap_iter<*const T>>(this, __n, ip, __first, __last)
        } else {
            rt::object!(
                Self,
                temp = Self::construct_with___init_with_sentinel_tag::<__wrap_iter<*const T>>(
                    rt::zeroed!(__init_with_sentinel_tag),
                    __first,
                    __last,
                    allocator::<i8> { _empty: 0, _of: std::marker::PhantomData }
                )
            );
            Self::__insert_from_safe_copy::<__wrap_iter<*const i8>>(
                this,
                __n,
                ip,
                Self::begin_const(temp),
                Self::end_const(temp),
            )
        }
    }
}

pub const BASIC_STRING_NPOS: usize = usize::MAX;

impl basic_string<i8> {
    #[inline]
    pub unsafe fn construct_with_a(this: *mut Self, __a: allocator<i8>) {
        (*this).__rep = rt::zeroed!(basic_string_rep<i8>);
    }

    #[inline]
    pub unsafe fn construct_with_s(this: *mut Self, __s: *const i8, __a: allocator<i8>) {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr()));
        Self::__init(this, __s, CharTraitsI8::length(__s));
    }

    #[inline]
    pub unsafe fn construct_with_n(this: *mut Self, __n: usize, __c: i8, __a: allocator<i8>) {
        rt::ok!(Self::__init_usize(this, __n, __c));
    }

    #[inline]
    pub unsafe fn construct_with_str_str(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
        __a: allocator<i8>,
    ) {
        let str_sz: usize = Self::size(__str);
        if __pos > str_sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::__init(this, Self::data(__str).add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
    }

    #[inline]
    pub unsafe fn construct_with_t(this: *mut Self, __t: basic_string_view<i8, CharTraitsI8>, __a: allocator<i8>) {
        let sv = __t;
        Self::__init(this, sv.data(), sv.size());
    }

    #[inline]
    pub unsafe fn construct_with_first_str(this: *mut Self, __first: *const i8, __last: *const i8, __a: allocator<i8>) {
        rt::ok!(Self::__init_last_str(this, __first, __last));
    }

    #[inline]
    pub unsafe fn construct_with_first_i8_2(
        this: *mut Self,
        __first: istreambuf_iterator,
        __last: istreambuf_iterator,
        __a: allocator<i8>,
    ) {
        Self::__init_i8(this, __first, __last);
    }

    #[inline]
    pub unsafe fn to_string_view(this: *const Self) -> basic_string_view<i8, CharTraitsI8> {
        basic_string_view::<i8, CharTraitsI8>::with___assume_valid(
            rt::zeroed!(__assume_valid<i8>),
            Self::data(this),
            Self::size(this),
        )
    }

    #[inline]
    pub unsafe fn assign_str_2(this: *mut Self, __s: *const i8) -> *mut Self { Self::assign_str(this, __s) }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut i8> {
        Self::__make_iterator(this, Self::__get_pointer(this).add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, __n: usize) { Self::resize_with_c(this, __n, 0); }

    #[inline]
    pub unsafe fn add_assign_i8(this: *mut Self, __c: i8) -> *mut Self {
        Self::push_back(this, __c);
        this
    }

    #[inline]
    pub unsafe fn append_with_last_str(this: *mut Self, __first: *const i8, __last: *const i8) -> *mut Self {
        let sz: usize = Self::size(this);
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let n = distance::<*const i8>(__first, __last) as usize;
        if n == 0 {
            return this;
        }
        if !Self::__addr_in_range_i8(this, __first) {
            if cap.wrapping_sub(sz) < n {
                rt::ok!(Self::__grow_by_without_replace_i8(
                    this,
                    cap,
                    sz.wrapping_add(n).wrapping_sub(cap),
                    sz,
                    sz,
                    0,
                    0
                ));
            }
            let end: *mut i8 = Self::__copy_non_overlapping_range_str_i8(__first, __last, Self::__data(this).add(sz));
            CharTraitsI8::assign(end, 0);
            Self::__set_size(this, sz.wrapping_add(n));
            this
        } else {
            rt::local!(temp, Self);
            rt::ok!(Self::construct_with_first_str(
                temp,
                __first,
                __last,
                allocator::<i8> { _empty: 0, _of: std::marker::PhantomData }
            ));
            let _temp = rt::guard(temp);
            rt::ok!(Self::append_with_n(this, Self::data(temp), Self::size(temp)))
        }
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut i8 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1410: libc++ Hardening assertion !empty() failed: string::back(): string is empty\n".as_ptr()
            )
        );
        Self::__get_pointer(this).add(Self::size(this)).sub(1)
    }

    #[inline]
    pub unsafe fn replace(this: *mut Self, __pos1: usize, __n1: usize, __str: *const Self) -> *mut Self {
        Self::replace_s_with_n2(this, __pos1, __n1, Self::data(__str), Self::size(__str))
    }

    #[inline]
    pub unsafe fn substr(ret: *mut Self, this: *const Self, __pos: usize, __n: usize) {
        rt::ok!(Self::construct_with_str_str(ret, this, __pos, __n, rt::zeroed!(allocator<i8>)));
    }

    #[inline]
    pub unsafe fn find_str(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1764: libc++ Hardening assertion __s != nullptr failed: string::find(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::find_with_n(this, __s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn rfind_str(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1795: libc++ Hardening assertion __s != nullptr failed: string::rfind(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::rfind_with_n(this, __s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn rfind_2(this: *const Self, __c: i8, __pos: usize) -> usize {
        __str_rfind_i8(Self::data(this), Self::size(this), __c, __pos)
    }

    #[inline]
    pub unsafe fn find_first_of(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1827: libc++ Hardening assertion __s != nullptr failed: string::find_first_of(): received nullptr\n".as_ptr()));
        Self::find_first_of_s(this, __s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn find_first_not_of_s(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1885: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr()));
        __str_find_first_not_of_i8(Self::data(this), Self::size(this), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_first_not_of(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1891: libc++ Hardening assertion __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr()));
        Self::find_first_not_of_s(this, __s, __pos, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn compare_usize(this: *const Self, __pos1: usize, __n1: usize, __str: *const Self) -> i32 {
        Self::compare_usize_s_with_n2(this, __pos1, __n1, Self::data(__str), Self::size(__str))
    }

    #[inline]
    pub unsafe fn compare_usize_str(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        Self::compare_usize_t(this, __pos1, __n1, Self::to_string_view(__str), __pos2, __n2)
    }

    #[inline]
    pub unsafe fn compare_usize_t(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __t: basic_string_view<i8, CharTraitsI8>,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        let sv = __t;
        Self::to_string_view(this).substr(__pos1, __n1).compare_i8(sv.substr(__pos2, __n2))
    }

    #[inline]
    pub unsafe fn compare_s(this: *const Self, __s: *const i8) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1983: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::compare_usize_s_with_n2(this, 0, usize::MAX, __s, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn compare_usize_s(this: *const Self, __pos1: usize, __n1: usize, __s: *const i8) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1989: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::compare_usize_s_with_n2(this, __pos1, __n1, __s, CharTraitsI8::length(__s))
    }

    // starts_with

    #[inline]
    pub unsafe fn starts_with(this: *const Self, __sv: basic_string_view<i8, CharTraitsI8>) -> bool {
        basic_string_view::<i8, CharTraitsI8>::with___assume_valid(
            rt::zeroed!(__assume_valid<i8>),
            Self::data(this),
            Self::size(this),
        )
        .starts_with(__sv)
    }

    #[inline]
    pub unsafe fn starts_with_str(this: *const Self, __s: *const i8) -> bool {
        Self::starts_with(this, basic_string_view::<i8, CharTraitsI8>::from_s_i8(__s))
    }

    #[inline]
    pub unsafe fn __is_long_i8(this: *const Self) -> bool { (*(*this).__rep.__s()).__is_long() != 0 }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_str_i8(
        __first: *const i8,
        __last: *const i8,
        __dest: *mut i8,
    ) -> *mut i8 {
        CharTraitsI8::copy(__dest, __first, rt::ptr_diff(__last, __first) as usize);
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_i8_ptr___wrap_iter(
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __dest: *mut i8,
    ) -> *mut i8 {
        CharTraitsI8::copy(
            __dest,
            __to_address::<*mut i8>(__first),
            sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(__last, __first) as usize,
        );
        __dest.offset(sub_wrap_iter_ptr_ptr___wrap_iter::<i8>(__last, __first))
    }

    // internal buffer accessors
    // -------------------------

    #[inline]
    pub unsafe fn __set_short_size_i8(this: *mut Self, __s: usize) {
        (*(*this).__rep.__s()).set___size(__s as u8);
        (*(*this).__rep.__s()).set___is_long(false as u8);
    }

    #[inline]
    pub unsafe fn __get_short_size_i8(this: *const Self) -> usize { (*(*this).__rep.__s()).__size() as usize }

    #[inline]
    pub unsafe fn __get_short_pointer_i8(this: *mut Self) -> *mut i8 {
        pointer_traits::<*mut i8>::pointer_to(&raw mut (*(*this).__rep.__s()).__data[0])
    }

    #[inline]
    pub unsafe fn __get_short_pointer_const_i8(this: *const Self) -> *const i8 {
        pointer_traits::<*const i8>::pointer_to(&raw const (*(*this).__rep.__s()).__data[0])
    }

    // Internal buffer management
    // --------------------------
    //
    // These functions are only responsible for managing the buffer itself, not the value inside the buffer. As such,
    // none of these facilities ensure that there is a null terminator at `data()[size()]`.

    /// Allocate a buffer of __capacity size with __alloc and return it
    #[inline]
    pub unsafe fn __allocate_long_buffer_with_min_capacity(
        __alloc: *mut allocator<i8>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<i8> {
        let buffer: __allocation_result<*mut i8> = rt::ok!(__allocate_at_least_i8(
            __alloc,
            Self::__align_allocation_size::<16, { Self::MIN_CAP }>(__min_capacity)
        ));
        <basic_string_long<i8>>::new(buffer, __size)
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer_i8(__alloc: *mut allocator<i8>, __size: usize) -> basic_string_long<i8> {
        rt::ok!(Self::__allocate_long_buffer_with_min_capacity(__alloc, __size, __size))
    }

    /// Initialize the internal buffer to hold __size elements
    /// The elements and null terminator have to be set by the caller
    #[inline]
    pub unsafe fn __init_internal_buffer_i8(this: *mut Self, __size: usize) -> *mut i8 {
        if __size > Self::max_size(this) {
            {
                Self::__throw_length_error();
                return rt::nothing();
            };
        }
        if Self::__fits_in_sso::<{ Self::MIN_CAP }>(__size) {
            Self::__set_short_size_i8(this, __size);
            Self::__get_short_pointer_i8(this)
        } else {
            (*this).__rep.__l =
                rt::ok!(Self::__allocate_long_buffer_i8(&raw mut (*this).__rep as *mut allocator<i8>, __size));
            Self::__get_long_pointer(this)
        }
    }

    #[inline]
    pub unsafe fn __get_amortized_growth_capacity(this: *mut Self, __required_capacity: usize) -> usize {
        let max_size: usize = Self::max_size(this);
        if __required_capacity > max_size {
            {
                Self::__throw_length_error();
                return rt::nothing();
            };
        }
        let current_cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __null_terminate_at(this: *mut Self, __p: *mut i8, __newsz: usize) -> *mut Self {
        Self::__set_size(this, __newsz);
        CharTraitsI8::assign(__p.add(__newsz), 0);
        this
    }

    #[inline]
    pub unsafe fn __addr_in_range_i8(this: *const Self, __v: *const i8) -> bool {
        __is_pointer_in_range::<i8>(Self::data(this), Self::data(this).add(Self::size(this)).add(1), __v)
    }

    #[inline]
    pub unsafe fn __throw_length_error() {
        {
            __throw_length_error(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __throw_out_of_range() {
        {
            __throw_out_of_range(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __init(this: *mut Self, __s: *const i8, __sz: usize) {
        let p: *mut i8 = Self::__init_internal_buffer_i8(this, __sz);
        CharTraitsI8::copy(p, __s, __sz);
        CharTraitsI8::assign(p.add(__sz), 0);
    }

    #[inline]
    pub unsafe fn __init_usize(this: *mut Self, __n: usize, __c: i8) {
        let p: *mut i8 = rt::ok!(Self::__init_internal_buffer_i8(this, __n));
        CharTraitsI8::assign_ptr(p, __n, __c);
        CharTraitsI8::assign(p.add(__n), 0);
    }

    #[inline]
    pub unsafe fn __init_i8(this: *mut Self, __first: istreambuf_iterator, __last: istreambuf_iterator) {
        Self::__init_with_sentinel_i8_istreambuf_iterator(this, __first, __last);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_i8_istreambuf_iterator(
        this: *mut Self,
        mut __first: istreambuf_iterator,
        __last: istreambuf_iterator,
    ) {
        (*this).__rep = rt::zeroed!(basic_string_rep<i8>);
        let mut guard = rt::room!(__exception_guard_exceptions<InitWithSentinelClosure<istreambuf_iterator>>);
        __make_exception_guard::<
            __exception_guard_exceptions<InitWithSentinelClosure<istreambuf_iterator>>,
            InitWithSentinelClosure<istreambuf_iterator>,
        >(
            &raw mut guard,
            InitWithSentinelClosure::<istreambuf_iterator> { this_: this, _of: std::marker::PhantomData },
        );
        let _guard = rt::guard(&raw mut guard);
        while !iterator::eq(&raw const __first, &raw const __last) {
            Self::push_back(this, istreambuf_iterator::deref(&raw const __first));
            istreambuf_iterator::inc(&raw mut __first);
        }
        __exception_guard_exceptions::<InitWithSentinelClosure<istreambuf_iterator>>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_last_str(this: *mut Self, __first: *const i8, __last: *const i8) {
        let sz = distance::<*const i8>(__first, __last) as usize;
        rt::ok!(Self::__init_with_size_str(this, __first, __last, sz));
    }

    #[inline]
    pub unsafe fn __init_with_size_str(this: *mut Self, __first: *const i8, __last: *const i8, __sz: usize) {
        let p: *mut i8 = rt::ok!(Self::__init_internal_buffer_i8(this, __sz));
        let mut guard = rt::room!(__exception_guard_exceptions<BasicStringInitWithSizeClosureStrI8_2>);
        __make_exception_guard::<
            __exception_guard_exceptions<BasicStringInitWithSizeClosureStrI8_2>,
            BasicStringInitWithSizeClosureStrI8_2,
        >(&raw mut guard, BasicStringInitWithSizeClosureStrI8_2 { this_: this, _of: std::marker::PhantomData });
        let _guard = rt::guard(&raw mut guard);
        let end: *mut i8 = Self::__copy_non_overlapping_range_str_i8(__first, __last, p);
        CharTraitsI8::assign(end, 0);
        __exception_guard_exceptions::<BasicStringInitWithSizeClosureStrI8_2>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __grow_by_and_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const i8,
    ) {
        let mut buffer: basic_string_long<i8> = rt::ok!(Self::__allocate_long_buffer_with_min_capacity(
            &raw mut (*this).__rep as *mut allocator<i8>,
            0,
            rt::ok!(Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)))
        ));
        let old_p: *mut i8 = Self::__data(this);
        let mut guard = rt::room!(__scope_guard<basic_string_annotate_new_size<i8>>);
        __make_scope_guard::<basic_string_annotate_new_size<i8>>(
            &raw mut guard,
            <basic_string_annotate_new_size<i8>>::new(this),
        );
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
        Self::__reset_internal_buffer(this, <basic_string_rep<i8>>::from_basic_string___long(buffer));
    }

    /// __grow_by is deprecated because it does not set the size. It may not update the size when the size is changed, and it
    /// may also not set the size at all when the string was short initially. This leads to unpredictable size value. It is
    /// not removed or changed to avoid breaking the ABI.
    #[inline]
    pub unsafe fn __grow_by(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer: basic_string_long<i8> = rt::ok!(Self::__allocate_long_buffer_with_min_capacity(
            &raw mut (*this).__rep as *mut allocator<i8>,
            0,
            rt::ok!(Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)))
        ));
        let old_p: *mut i8 = Self::__data(this);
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
        Self::__reset_internal_buffer(this, <basic_string_rep<i8>>::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn __grow_by_without_replace_i8(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut guard = rt::room!(__scope_guard<basic_string_annotate_new_size<i8>>);
        __make_scope_guard::<basic_string_annotate_new_size<i8>>(
            &raw mut guard,
            <basic_string_annotate_new_size<i8>>::new(this),
        );
        rt::ok!(Self::__grow_by(this, __old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add));
        // Due to the ABI of __grow_by we have to set the size after calling it.
        Self::__set_long_size(this, __old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }

    /// __assign_no_alias is invoked for assignment operations where we
    /// have proof that the input does not alias the current instance.
    /// For example, operator=(basic_string) performs a 'self' check.
    #[inline(never)]
    pub unsafe fn __assign_no_alias_i8_no___is_short(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        let cap: usize = Self::__get_long_cap(this);
        let size: usize = Self::__get_long_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(
                this,
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return this;
        }
        let mut guard = rt::room!(__scope_guard<basic_string_annotate_new_size<i8>>);
        __make_scope_guard::<basic_string_annotate_new_size<i8>>(
            &raw mut guard,
            <basic_string_annotate_new_size<i8>>::new(this),
        );
        let p: *mut i8 = Self::__get_long_pointer(this);
        Self::__set_long_size(this, __n);
        CharTraitsI8::copy(p, __s, __n);
        CharTraitsI8::assign(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_i8_is_short(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        let cap: usize = 23;
        let size: usize = Self::__get_short_size_i8(this);
        if __n >= cap {
            Self::__grow_by_and_replace(this, cap - 1, __n - cap + 1, size, 0, size, __n, __s);
            return this;
        }
        let mut guard = rt::room!(__scope_guard<basic_string_annotate_new_size<i8>>);
        __make_scope_guard::<basic_string_annotate_new_size<i8>>(
            &raw mut guard,
            <basic_string_annotate_new_size<i8>>::new(this),
        );
        let p: *mut i8 = Self::__get_short_pointer_i8(this);
        Self::__set_short_size_i8(this, __n);
        CharTraitsI8::copy(p, __s, __n);
        CharTraitsI8::assign(p.add(__n), 0);
        this
    }

    #[inline]
    pub unsafe fn assign_c(this: *mut Self, __c: i8) -> *mut Self {
        let mut p: *mut i8;
        if Self::__is_long_i8(this) {
            p = Self::__get_long_pointer(this);
            Self::__set_long_size(this, 1);
        } else {
            p = Self::__get_short_pointer_i8(this);
            Self::__set_short_size_i8(this, 1);
        }
        CharTraitsI8::assign(p, __c);
        p = p.add(1);
        CharTraitsI8::assign(p, 0);
        this
    }

    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __str: *mut Self, p2: integral_constant<bool>) {
        if Self::__is_long_i8(this) {
            Self::__reset_internal_buffer(this, <basic_string_rep<i8>>::new(rt::zeroed!(BasicStringShortI8)));
        }
        let str_was_short: bool = !Self::__is_long_i8(__str);
        Self::__move_assign_alloc(this, __str);
        (*this).__rep = (*__str).__rep;
        Self::__set_short_size_i8(__str, 0);
        CharTraitsI8::assign(Self::__get_short_pointer_i8(__str).add(0), 0);
        if !(str_was_short && this != __str) {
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
        if !Self::__is_long_i8(this) && __str != this {
            // If it is long string, delete was never called on original __str's buffer.
        }
    }

    #[inline]
    pub unsafe fn assign_str_str(this: *mut Self, __str: *const Self, __pos: usize, __n: usize) -> *mut Self {
        let sz: usize = Self::size(__str);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::assign_s::<{ Self::MIN_CAP }, CharTraitsI8>(
            this,
            Self::data(__str).add(__pos),
            __n.min(sz.wrapping_sub(__pos)),
        )
    }

    #[inline(never)]
    pub unsafe fn __assign_external(this: *mut Self, __s: *const i8) -> *mut Self {
        Self::__assign_external_with_n::<{ Self::MIN_CAP }, CharTraitsI8>(this, __s, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn assign_str(this: *mut Self, __s: *const i8) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:2955: libc++ Hardening assertion __s != nullptr failed: string::assign received nullptr\n"
                    .as_ptr()
            )
        );
        Self::__assign_external(this, __s)
    }

    // append

    #[inline]
    pub unsafe fn append_with_n(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr()));
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let mut sz: usize = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            rt::ok!(Self::__grow_by_and_replace(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                sz,
                0,
                __n,
                __s
            ));
            return this;
        }
        if __n == 0 {
            return this;
        }
        let p: *mut i8 = Self::__data(this);
        CharTraitsI8::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        CharTraitsI8::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn append_usize(this: *mut Self, __n: usize, __c: i8) -> *mut Self {
        if __n == 0 {
            return this;
        }
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let mut sz: usize = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_without_replace_i8(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, 0);
        }
        let p: *mut i8 = Self::__data(this);
        CharTraitsI8::assign_ptr(p.add(sz), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        CharTraitsI8::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: i8) {
        let mut is_short: bool = !Self::__is_long_i8(this);
        let cap: usize;
        let sz: usize;
        if is_short {
            cap = (Self::MIN_CAP as i32 - 1) as usize;
            sz = Self::__get_short_size_i8(this);
        } else {
            cap = Self::__get_long_cap(this).wrapping_sub(1);
            sz = Self::__get_long_size(this);
        }
        if sz == cap {
            Self::__grow_by_without_replace_i8(this, cap, 1, sz, sz, 0, 0);
            is_short = false; // the string is always long after __grow_by
        }
        let mut p: *mut i8;
        if is_short {
            p = Self::__get_short_pointer_i8(this).add(sz);
            Self::__set_short_size_i8(this, sz.wrapping_add(1));
        } else {
            p = Self::__get_long_pointer(this).add(sz);
            Self::__set_long_size(this, sz.wrapping_add(1));
        }
        CharTraitsI8::assign(p, __c);
        p = p.add(1);
        CharTraitsI8::assign(p, 0);
    }

    #[inline]
    pub unsafe fn append_with_pos(this: *mut Self, __str: *const Self, __pos: usize, __n: usize) -> *mut Self {
        let sz: usize = Self::size(__str);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::append_with_n(this, Self::data(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }

    #[inline]
    pub unsafe fn append_i8(this: *mut Self, __s: *const i8) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3045: libc++ Hardening assertion __s != nullptr failed: string::append received nullptr\n"
                    .as_ptr()
            )
        );
        Self::append_with_n(this, __s, CharTraitsI8::length(__s))
    }

    // insert

    #[inline]
    pub unsafe fn insert_s_with_n(this: *mut Self, __pos: usize, mut __s: *const i8, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3061: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::insert received nullptr\n".as_ptr()));
        let mut sz: usize = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        let p: *mut i8 = Self::__data(this);
        let n_move = sz.wrapping_sub(__pos);
        if n_move != 0 {
            if __is_pointer_in_range::<i8>(p.add(__pos), p.add(sz), __s) {
                __s = __s.add(__n);
            }
            CharTraitsI8::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
        }
        CharTraitsI8::move_(p.add(__pos), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        CharTraitsI8::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn insert_usize(this: *mut Self, __pos: usize, __n: usize, __c: i8) -> *mut Self {
        let mut sz: usize = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        if __n == 0 {
            return this;
        }
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__data(this);
            let n_move = sz.wrapping_sub(__pos);
            if n_move != 0 {
                CharTraitsI8::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
            }
        } else {
            Self::__grow_by_without_replace_i8(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n);
            p = Self::__get_long_pointer(this);
        }
        CharTraitsI8::assign_ptr(p.add(__pos), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        CharTraitsI8::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn insert_str_usize(
        this: *mut Self,
        __pos1: usize,
        __str: *const Self,
        __pos2: usize,
        __n: usize,
    ) -> *mut Self {
        let str_sz: usize = Self::size(__str);
        if __pos2 > str_sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::insert_s_with_n(this, __pos1, Self::data(__str).add(__pos2), __n.min(str_sz.wrapping_sub(__pos2)))
    }

    #[inline]
    pub unsafe fn insert_s(this: *mut Self, __pos: usize, __s: *const i8) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3149: libc++ Hardening assertion __s != nullptr failed: string::insert received nullptr\n"
                    .as_ptr()
            )
        );
        Self::insert_s_with_n(this, __pos, __s, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn insert_wrap_iter(this: *mut Self, __pos: __wrap_iter<*const i8>, __c: i8) -> __wrap_iter<*mut i8> {
        let ip = sub_wrap_iter_ptr_wrap_iter::<i8>(__pos, Self::begin(this)) as usize;
        let mut sz: usize = Self::size(this);
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let p: *mut i8;
        if cap == sz {
            Self::__grow_by_without_replace_i8(this, cap, 1, sz, ip, 0, 1);
            p = Self::__get_long_pointer(this);
        } else {
            p = Self::__data(this);
            let n_move = sz.wrapping_sub(ip);
            if n_move != 0 {
                CharTraitsI8::move_(p.add(ip).add(1), p.add(ip), n_move);
            }
        }
        CharTraitsI8::assign(p.add(ip), __c);
        sz = sz.wrapping_add(1);
        CharTraitsI8::assign(p.add(sz), 0);
        Self::__set_size(this, sz);
        Self::begin(this).add(ip as isize)
    }

    // replace

    #[inline]
    pub unsafe fn replace_s_with_n2(
        this: *mut Self,
        mut __pos: usize,
        mut __n1: usize,
        mut __s: *const i8,
        mut __n2: usize,
    ) -> *mut Self {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3183: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::replace received nullptr\n".as_ptr()));
        let sz: usize = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        if cap.wrapping_sub(sz).wrapping_add(__n1) < __n2 {
            Self::__grow_by_and_replace(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
                __s,
            );
            return this;
        }
        let p: *mut i8 = Self::__data(this);
        if __n1 != __n2 {
            let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
            if n_move != 0 {
                if __n1 > __n2 {
                    CharTraitsI8::move_(p.add(__pos), __s, __n2);
                    CharTraitsI8::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                    return Self::__null_terminate_at(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)));
                }
                if __is_pointer_in_range::<i8>(p.add(__pos).add(1), p.add(sz), __s) {
                    if p.add(__pos).add(__n1) as *const i8 <= __s {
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
        Self::__null_terminate_at(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)))
    }

    #[inline]
    pub unsafe fn replace_usize(this: *mut Self, __pos: usize, mut __n1: usize, __n2: usize, __c: i8) -> *mut Self {
        let sz: usize = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz).wrapping_add(__n1) >= __n2 {
            p = Self::__data(this);
            if __n1 != __n2 {
                let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
                if n_move != 0 {
                    CharTraitsI8::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                }
            }
        } else {
            Self::__grow_by_without_replace_i8(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
            );
            p = Self::__get_long_pointer(this);
        }
        CharTraitsI8::assign_ptr(p.add(__pos), __n2, __c);
        Self::__null_terminate_at(this, p, sz.wrapping_sub(__n1.wrapping_sub(__n2)))
    }

    #[inline]
    pub unsafe fn replace_str(
        this: *mut Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> *mut Self {
        let str_sz: usize = Self::size(__str);
        if __pos2 > str_sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::replace_s_with_n2(
            this,
            __pos1,
            __n1,
            Self::data(__str).add(__pos2),
            __n2.min(str_sz.wrapping_sub(__pos2)),
        )
    }

    #[inline]
    pub unsafe fn replace_s(this: *mut Self, __pos: usize, __n1: usize, __s: *const i8) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3262: libc++ Hardening assertion __s != nullptr failed: string::replace received nullptr\n"
                    .as_ptr()
            )
        );
        Self::replace_s_with_n2(this, __pos, __n1, __s, CharTraitsI8::length(__s))
    }

    #[inline]
    pub unsafe fn erase_usize(this: *mut Self, __pos: usize, __n: usize) -> *mut Self {
        if __pos > Self::size(this) {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        if __n == usize::MAX {
            Self::__erase_to_end(this, __pos);
        } else {
            Self::__erase_external_with_move::<CharTraitsI8>(this, __pos, __n);
        }
        this
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3321: libc++ Hardening assertion !empty() failed: string::pop_back(): string is already empty\n".as_ptr()));
        Self::__erase_to_end(this, Self::size(this).wrapping_sub(1));
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size: usize;
        if Self::__is_long_i8(this) {
            old_size = Self::__get_long_size(this);
            CharTraitsI8::assign(Self::__get_long_pointer(this), 0);
            Self::__set_long_size(this, 0);
        } else {
            old_size = Self::__get_short_size_i8(this);
            CharTraitsI8::assign(Self::__get_short_pointer_i8(this), 0);
            Self::__set_short_size_i8(this, 0);
        }
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __requested_capacity: usize) {
        if __requested_capacity > Self::max_size(this) {
            {
                Self::__throw_length_error();
                return rt::nothing();
            };
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= Self::capacity::<{ Self::MIN_CAP }>(this) {
            return;
        }
        rt::local!(g, basic_string_annotation_guard<i8>);
        <basic_string_annotation_guard<i8>>::construct(g, this);
        let _g = rt::guard(g);
        let buffer: basic_string_long<i8> = Self::__allocate_long_buffer_with_min_capacity(
            &raw mut (*this).__rep as *mut allocator<i8>,
            Self::size(this),
            __requested_capacity,
        );
        CharTraitsI8::copy(buffer.__data, Self::data_mut(this), buffer.__size.wrapping_add(1));
        Self::__reset_internal_buffer(this, <basic_string_rep<i8>>::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const i8 {
        if __n >= Self::size(this) {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::index(this, __n)
    }

    #[inline]
    pub unsafe fn at_mut(this: *mut Self, __n: usize) -> *mut i8 {
        if __n >= Self::size(this) {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::index_mut(this, __n)
    }

    #[inline]
    pub unsafe fn copy(this: *const Self, __s: *mut i8, __n: usize, __pos: usize) -> usize {
        let sz: usize = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        let rlen = __n.min(sz.wrapping_sub(__pos));
        CharTraitsI8::copy(__s, Self::data(this).add(__pos), rlen);
        rlen
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __str: *mut Self) {
        if !Self::__is_long_i8(this) {}
        if this != __str && !Self::__is_long_i8(__str) {}
        swap_ref::<basic_string_rep<i8>>(&raw mut (*this).__rep, &raw mut (*__str).__rep);
        if !Self::__is_long_i8(this) {}
        if this != __str && !Self::__is_long_i8(__str) {}
    }

    // compare

    #[inline]
    pub unsafe fn compare_usize_s_with_n2(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __s: *const i8,
        __n2: usize,
    ) -> i32 {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3466: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::compare(): received nullptr\n".as_ptr()));
        let sz: usize = Self::size(this);
        if __pos1 > sz || __n2 == usize::MAX {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        let rlen = __n1.min(sz.wrapping_sub(__pos1));
        let mut r: i32 = CharTraitsI8::compare(Self::data(this).add(__pos1), __s, rlen.min(__n2));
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

impl BasicStringI32 {
    #[inline]
    pub unsafe fn construct_with_n(this: *mut Self, __n: usize, __c: i32, __a: allocator<i32>) {
        Self::__init_usize(this, __n, __c);
    }

    #[inline]
    pub unsafe fn construct_with_str_str(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
        __a: allocator<i32>,
    ) {
        let str_sz: usize = Self::size(__str);
        if __pos > str_sz {
            Self::__throw_out_of_range();
        }
        Self::__init(this, Self::data(__str).add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
    }

    #[inline]
    pub unsafe fn to_wstring_view(this: *const Self) -> basic_string_view<i32, CharTraitsI32> {
        basic_string_view::<i32, CharTraitsI32>::with___assume_valid(
            rt::zeroed!(__assume_valid<i32, CharTraitsI32>),
            Self::data(this),
            Self::size(this),
        )
    }

    #[inline]
    pub unsafe fn resize(this: *mut Self, __n: usize) { Self::resize_with_c(this, __n, 0); }

    #[inline]
    pub unsafe fn rfind_2(this: *const Self, __c: i32, __pos: usize) -> usize {
        __str_rfind::<i32, __char_traits_base<i32, u32>>(Self::data(this), Self::size(this), __c, __pos)
    }

    #[inline]
    pub unsafe fn find_first_not_of_s(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:1885: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr()));
        __str_find_first_not_of::<i32, CharTraitsI32>(Self::data(this), Self::size(this), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn compare_usize_str(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        Self::compare_usize_t(this, __pos1, __n1, Self::to_wstring_view(__str), __pos2, __n2)
    }

    #[inline]
    pub unsafe fn compare_usize_t(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __t: basic_string_view<i32, CharTraitsI32>,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        let sv = __t;
        basic_string_view::<i32, CharTraitsI32>::compare_i32(
            &Self::to_wstring_view(this).substr(__pos1, __n1),
            sv.substr(__pos2, __n2),
        )
    }

    #[inline]
    pub unsafe fn compare_s(this: *const Self, __s: *const i32) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1983: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::compare_usize_s_with_n2(this, 0, usize::MAX, __s, CharTraitsI32::length(__s))
    }

    #[inline]
    pub unsafe fn compare_usize_s(this: *const Self, __pos1: usize, __n1: usize, __s: *const i32) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:1989: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::compare_usize_s_with_n2(this, __pos1, __n1, __s, CharTraitsI32::length(__s))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_i8_ptr(
        mut __first: *mut i8,
        __last: *mut i8,
        mut __dest: *mut i32,
    ) -> *mut i32 {
        while __first != __last {
            __char_traits_base::<i32, u32>::assign(__dest, *__first as i32);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer_with_min_capacity(
        __alloc: *mut allocator<i32>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<i32, CharTraitsI32> {
        let buffer: __allocation_result<*mut i32> =
            __allocate_at_least_i32(__alloc, Self::__align_allocation_size::<4, { Self::MIN_CAP }>(__min_capacity));
        basic_string_long::new(buffer, __size)
    }

    #[inline]
    pub unsafe fn __get_amortized_growth_capacity(this: *mut Self, __required_capacity: usize) -> usize {
        let max_size: usize = Self::max_size(this);
        if __required_capacity > max_size {
            Self::__throw_length_error();
        }
        let current_cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __null_terminate_at(this: *mut Self, __p: *mut i32, __newsz: usize) -> *mut Self {
        Self::__set_size(this, __newsz);
        __char_traits_base::<i32, u32>::assign(__p.add(__newsz), 0);
        this
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! {
        {
            __throw_length_error(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! {
        {
            __throw_out_of_range(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __init(this: *mut Self, __s: *const i32, __sz: usize) {
        let p: *mut i32 = Self::__init_internal_buffer::<{ Self::MIN_CAP }>(this, __sz);
        __char_traits_base::<i32, u32>::copy(p, __s, __sz);
        __char_traits_base::<i32, u32>::assign(p.add(__sz), 0);
    }

    #[inline]
    pub unsafe fn __init_usize(this: *mut Self, __n: usize, __c: i32) {
        let p: *mut i32 = Self::__init_internal_buffer::<{ Self::MIN_CAP }>(this, __n);
        __char_traits_base::<i32, u32>::assign_i32(p, __n, __c);
        __char_traits_base::<i32, u32>::assign(p.add(__n), 0);
    }

    #[inline]
    pub unsafe fn __init_with_size_i8(this: *mut Self, __first: *mut i8, __last: *mut i8, __sz: usize) {
        let p: *mut i32 = Self::__init_internal_buffer::<{ Self::MIN_CAP }>(this, __sz);
        let mut guard = rt::room!(__exception_guard_exceptions<BasicStringInitWithSizeClosureI8PtrI32>);
        __make_exception_guard::<
            __exception_guard_exceptions<BasicStringInitWithSizeClosureI8PtrI32>,
            BasicStringInitWithSizeClosureI8PtrI32,
        >(&raw mut guard, BasicStringInitWithSizeClosureI8PtrI32 { this_: this, _of: std::marker::PhantomData });
        let _guard = rt::guard(&raw mut guard);
        let end: *mut i32 = Self::__copy_non_overlapping_range_i8_ptr(__first, __last, p);
        __char_traits_base::<i32, u32>::assign(end, 0);
        __exception_guard_exceptions::<BasicStringInitWithSizeClosureI8PtrI32>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __grow_by_and_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const i32,
    ) {
        let mut buffer: basic_string_long<i32, CharTraitsI32> = Self::__allocate_long_buffer_with_min_capacity(
            &raw mut (*this).__rep as *mut allocator<i32>,
            0,
            Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p: *mut i32 = Self::__data(this);
        let mut guard = rt::room!(__scope_guard<BasicStringAnnotateNewSizeI32>);
        __make_scope_guard::<BasicStringAnnotateNewSizeI32>(&raw mut guard, BasicStringAnnotateNewSizeI32::new(this));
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
        Self::__reset_internal_buffer(this, BasicStringRepI32::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn __grow_by(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer: basic_string_long<i32, CharTraitsI32> = Self::__allocate_long_buffer_with_min_capacity(
            &raw mut (*this).__rep as *mut allocator<i32>,
            0,
            Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p: *mut i32 = Self::__data(this);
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
        Self::__reset_internal_buffer(this, BasicStringRepI32::from_basic_string___long(buffer));
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_i32_no___is_short(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        let cap: usize = Self::__get_long_cap(this);
        let size: usize = Self::__get_long_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(
                this,
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return this;
        }
        let mut guard = rt::room!(__scope_guard<BasicStringAnnotateNewSizeI32>);
        __make_scope_guard::<BasicStringAnnotateNewSizeI32>(&raw mut guard, BasicStringAnnotateNewSizeI32::new(this));
        let p: *mut i32 = Self::__get_long_pointer(this);
        Self::__set_long_size(this, __n);
        __char_traits_base::<i32, u32>::copy(p, __s, __n);
        __char_traits_base::<i32, u32>::assign(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_i32_is_short(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        let cap: usize = 5;
        let size: usize = Self::__get_short_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(this, cap - 1, __n - cap + 1, size, 0, size, __n, __s);
            return this;
        }
        let mut guard = rt::room!(__scope_guard<BasicStringAnnotateNewSizeI32>);
        __make_scope_guard::<BasicStringAnnotateNewSizeI32>(&raw mut guard, BasicStringAnnotateNewSizeI32::new(this));
        let p: *mut i32 = Self::__get_short_pointer(this);
        Self::__set_short_size(this, __n);
        __char_traits_base::<i32, u32>::copy(p, __s, __n);
        __char_traits_base::<i32, u32>::assign(p.add(__n), 0);
        this
    }

    #[inline]
    pub unsafe fn assign_c(this: *mut Self, __c: i32) -> *mut Self {
        let mut p: *mut i32;
        if Self::__is_long(this) {
            p = Self::__get_long_pointer(this);
            Self::__set_long_size(this, 1);
        } else {
            p = Self::__get_short_pointer(this);
            Self::__set_short_size(this, 1);
        }
        __char_traits_base::<i32, u32>::assign(p, __c);
        p = p.add(1);
        __char_traits_base::<i32, u32>::assign(p, 0);
        this
    }

    #[inline]
    pub unsafe fn assign_str_str(this: *mut Self, __str: *const Self, __pos: usize, __n: usize) -> *mut Self {
        let sz: usize = Self::size(__str);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        Self::assign_s::<{ Self::MIN_CAP }, __char_traits_base<i32, u32>>(
            this,
            Self::data(__str).add(__pos),
            __n.min(sz.wrapping_sub(__pos)),
        )
    }

    #[inline(never)]
    pub unsafe fn __assign_external(this: *mut Self, __s: *const i32) -> *mut Self {
        Self::__assign_external_with_n::<{ Self::MIN_CAP }, __char_traits_base<i32, u32>>(
            this,
            __s,
            CharTraitsI32::length(__s),
        )
    }

    #[inline]
    pub unsafe fn append_with_n(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr()));
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let mut sz: usize = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        let p: *mut i32 = Self::__data(this);
        __char_traits_base::<i32, u32>::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn append_usize(this: *mut Self, __n: usize, __c: i32) -> *mut Self {
        if __n == 0 {
            return this;
        }
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let mut sz: usize = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, 0);
        }
        let p: *mut i32 = Self::__data(this);
        __char_traits_base::<i32, u32>::assign_i32(p.add(sz), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: i32) {
        let mut is_short: bool = !Self::__is_long(this);
        let cap: usize;
        let sz: usize;
        if is_short {
            cap = (Self::MIN_CAP as i32 - 1) as usize;
            sz = Self::__get_short_size(this);
        } else {
            cap = Self::__get_long_cap(this).wrapping_sub(1);
            sz = Self::__get_long_size(this);
        }
        if sz == cap {
            Self::__grow_by_without_replace(this, cap, 1, sz, sz, 0, 0);
            is_short = false; // the string is always long after __grow_by
        }
        let mut p: *mut i32;
        if is_short {
            p = Self::__get_short_pointer(this).add(sz);
            Self::__set_short_size(this, sz.wrapping_add(1));
        } else {
            p = Self::__get_long_pointer(this).add(sz);
            Self::__set_long_size(this, sz.wrapping_add(1));
        }
        __char_traits_base::<i32, u32>::assign(p, __c);
        p = p.add(1);
        __char_traits_base::<i32, u32>::assign(p, 0);
    }

    #[inline]
    pub unsafe fn append_with_pos(this: *mut Self, __str: *const Self, __pos: usize, __n: usize) -> *mut Self {
        let sz: usize = Self::size(__str);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        Self::append_with_n(this, Self::data(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }

    #[inline]
    pub unsafe fn insert_s_with_n(this: *mut Self, __pos: usize, mut __s: *const i32, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3061: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::insert received nullptr\n".as_ptr()));
        let mut sz: usize = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        let p: *mut i32 = Self::__data(this);
        let n_move = sz.wrapping_sub(__pos);
        if n_move != 0 {
            if __is_pointer_in_range::<i32>(p.add(__pos), p.add(sz), __s) {
                __s = __s.add(__n);
            }
            __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
        }
        __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn insert_usize(this: *mut Self, __pos: usize, __n: usize, __c: i32) -> *mut Self {
        let mut sz: usize = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        if __n == 0 {
            return this;
        }
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let p: *mut i32;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__data(this);
            let n_move = sz.wrapping_sub(__pos);
            if n_move != 0 {
                __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
            }
        } else {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n);
            p = Self::__get_long_pointer(this);
        }
        __char_traits_base::<i32, u32>::assign_i32(p.add(__pos), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn insert_str_usize(
        this: *mut Self,
        __pos1: usize,
        __str: *const Self,
        __pos2: usize,
        __n: usize,
    ) -> *mut Self {
        let str_sz: usize = Self::size(__str);
        if __pos2 > str_sz {
            Self::__throw_out_of_range();
        }
        Self::insert_s_with_n(this, __pos1, Self::data(__str).add(__pos2), __n.min(str_sz.wrapping_sub(__pos2)))
    }

    #[inline]
    pub unsafe fn insert_s(this: *mut Self, __pos: usize, __s: *const i32) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3149: libc++ Hardening assertion __s != nullptr failed: string::insert received nullptr\n"
                    .as_ptr()
            )
        );
        Self::insert_s_with_n(this, __pos, __s, CharTraitsI32::length(__s))
    }

    #[inline]
    pub unsafe fn insert_wrap_iter(this: *mut Self, __pos: __wrap_iter<*const i32>, __c: i32) -> __wrap_iter<*mut i32> {
        let ip = sub_wrap_iter_ptr_wrap_iter::<i32>(__pos, Self::begin(this)) as usize;
        let mut sz: usize = Self::size(this);
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let p: *mut i32;
        if cap == sz {
            Self::__grow_by_without_replace(this, cap, 1, sz, ip, 0, 1);
            p = Self::__get_long_pointer(this);
        } else {
            p = Self::__data(this);
            let n_move = sz.wrapping_sub(ip);
            if n_move != 0 {
                __char_traits_base::<i32, u32>::move_(p.add(ip).add(1), p.add(ip), n_move);
            }
        }
        __char_traits_base::<i32, u32>::assign(p.add(ip), __c);
        sz = sz.wrapping_add(1);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        Self::__set_size(this, sz);
        Self::begin(this).add(ip as isize)
    }

    #[inline]
    pub unsafe fn replace_s_with_n2(
        this: *mut Self,
        mut __pos: usize,
        mut __n1: usize,
        mut __s: *const i32,
        mut __n2: usize,
    ) -> *mut Self {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3183: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::replace received nullptr\n".as_ptr()));
        let sz: usize = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        if cap.wrapping_sub(sz).wrapping_add(__n1) < __n2 {
            Self::__grow_by_and_replace(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
                __s,
            );
            return this;
        }
        let p: *mut i32 = Self::__data(this);
        if __n1 != __n2 {
            let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
            if n_move != 0 {
                if __n1 > __n2 {
                    __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n2);
                    __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                    return Self::__null_terminate_at(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)));
                }
                if __is_pointer_in_range::<i32>(p.add(__pos).add(1), p.add(sz), __s) {
                    if p.add(__pos).add(__n1) as *const i32 <= __s {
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
        Self::__null_terminate_at(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)))
    }

    #[inline]
    pub unsafe fn replace_usize(this: *mut Self, __pos: usize, mut __n1: usize, __n2: usize, __c: i32) -> *mut Self {
        let sz: usize = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = Self::capacity::<{ Self::MIN_CAP }>(this);
        let p: *mut i32;
        if cap.wrapping_sub(sz).wrapping_add(__n1) >= __n2 {
            p = Self::__data(this);
            if __n1 != __n2 {
                let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
                if n_move != 0 {
                    __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                }
            }
        } else {
            Self::__grow_by_without_replace(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
            );
            p = Self::__get_long_pointer(this);
        }
        __char_traits_base::<i32, u32>::assign_i32(p.add(__pos), __n2, __c);
        Self::__null_terminate_at(this, p, sz.wrapping_sub(__n1.wrapping_sub(__n2)))
    }

    #[inline]
    pub unsafe fn replace_str(
        this: *mut Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> *mut Self {
        let str_sz: usize = Self::size(__str);
        if __pos2 > str_sz {
            Self::__throw_out_of_range();
        }
        Self::replace_s_with_n2(
            this,
            __pos1,
            __n1,
            Self::data(__str).add(__pos2),
            __n2.min(str_sz.wrapping_sub(__pos2)),
        )
    }

    #[inline]
    pub unsafe fn replace_s(this: *mut Self, __pos: usize, __n1: usize, __s: *const i32) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3262: libc++ Hardening assertion __s != nullptr failed: string::replace received nullptr\n"
                    .as_ptr()
            )
        );
        Self::replace_s_with_n2(this, __pos, __n1, __s, CharTraitsI32::length(__s))
    }

    #[inline]
    pub unsafe fn reserve(this: *mut Self, __requested_capacity: usize) {
        if __requested_capacity > Self::max_size(this) {
            Self::__throw_length_error();
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= Self::capacity::<{ Self::MIN_CAP }>(this) {
            return;
        }
        rt::local!(g, BasicStringAnnotationGuardI32);
        BasicStringAnnotationGuardI32::construct(g, this);
        let _g = rt::guard(g);
        let buffer: basic_string_long<i32, CharTraitsI32> = Self::__allocate_long_buffer_with_min_capacity(
            &raw mut (*this).__rep as *mut allocator<i32>,
            Self::size(this),
            __requested_capacity,
        );
        __char_traits_base::<i32, u32>::copy(buffer.__data, Self::data_mut(this), buffer.__size.wrapping_add(1));
        Self::__reset_internal_buffer(this, BasicStringRepI32::from_basic_string___long(buffer));
    }

    #[inline]
    pub unsafe fn at(this: *const Self, __n: usize) -> *const i32 {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        Self::index(this, __n)
    }

    #[inline]
    pub unsafe fn at_mut(this: *mut Self, __n: usize) -> *mut i32 {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        Self::index_mut(this, __n)
    }

    #[inline]
    pub unsafe fn copy(this: *const Self, __s: *mut i32, __n: usize, __pos: usize) -> usize {
        let sz: usize = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        let rlen = __n.min(sz.wrapping_sub(__pos));
        __char_traits_base::<i32, u32>::copy(__s, Self::data(this).add(__pos), rlen);
        rlen
    }

    #[inline]
    pub unsafe fn compare_usize_s_with_n2(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __s: *const i32,
        __n2: usize,
    ) -> i32 {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3466: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::compare(): received nullptr\n".as_ptr()));
        let sz: usize = Self::size(this);
        if __pos1 > sz || __n2 == usize::MAX {
            Self::__throw_out_of_range();
        }
        let rlen = __n1.min(sz.wrapping_sub(__pos1));
        let mut r: i32 = CharTraitsI32::compare(Self::data(this).add(__pos1), __s, rlen.min(__n2));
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
    pub unsafe fn __is_long(this: *const Self) -> bool { (*(*this).__rep.__s()).__is_long() != 0 }

    #[inline]
    pub unsafe fn __set_short_size(this: *mut Self, __s: usize) {
        (*(*this).__rep.__s()).set___size(__s as u8);
        (*(*this).__rep.__s()).set___is_long(false as u8);
    }

    #[inline]
    pub unsafe fn __get_short_size(this: *const Self) -> usize { (*(*this).__rep.__s()).__size() as usize }

    #[inline]
    pub unsafe fn __get_short_pointer(this: *mut Self) -> *mut _CharT {
        pointer_traits::<*mut _CharT>::pointer_to(&raw mut (*(*this).__rep.__s()).__data[0])
    }

    #[inline]
    pub unsafe fn __get_short_pointer_const(this: *const Self) -> *const _CharT {
        pointer_traits::<*const _CharT>::pointer_to(&raw const (*(*this).__rep.__s()).__data[0])
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer(
        __alloc: *mut allocator<_CharT>,
        __size: usize,
    ) -> basic_string_long<_CharT, _Traits>
    where
        Self: AllocateLongBuffer<_CharT, _Traits>,
    {
        <Self as AllocateLongBuffer<_CharT, _Traits>>::__allocate_long_buffer(__alloc, __size, __size)
    }

    #[inline]
    pub unsafe fn __init_internal_buffer<const K: u32>(this: *mut Self, __size: usize) -> *mut _CharT
    where
        Self: MaxSize + ThrowLengthError + AllocateLongBuffer<_CharT, _Traits>,
    {
        if __size > <Self as MaxSize>::max_size(this) {
            <Self as ThrowLengthError>::__throw_length_error();
        }
        if Self::__fits_in_sso::<K>(__size) {
            Self::__set_short_size(this, __size);
            Self::__get_short_pointer(this)
        } else {
            (*this).__rep.__l = Self::__allocate_long_buffer(&raw mut (*this).__rep as *mut allocator<_CharT>, __size);
            Self::__get_long_pointer(this)
        }
    }

    #[inline]
    pub unsafe fn __grow_by_without_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) where
        Self: GrowBy,
    {
        let mut guard = rt::room::<
            __scope_guard<basic_string_annotate_new_size<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>>,
        >();
        __make_scope_guard::<basic_string_annotate_new_size<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>>(
            &raw mut guard,
            basic_string_annotate_new_size::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::new(this),
        );
        <Self as GrowBy>::__grow_by(this, __old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add);
        // Due to the ABI of __grow_by we have to set the size after calling it.
        Self::__set_long_size(this, __old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }

    #[inline]
    pub unsafe fn append_2(this: *mut Self, __s: *const _CharT) -> *mut Self
    where
        Self: Append<_CharT>,
        _Traits: Length<_CharT>,
    {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"string:3045: libc++ Hardening assertion __s != nullptr failed: string::append received nullptr\n"
                    .as_ptr()
            )
        );
        <Self as Append<_CharT>>::append(this, __s, <_Traits as Length<_CharT>>::length(__s))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitWithSentinelClosure<_InputIterator> {
    pub this_: *mut basic_string<i8>,
    pub _of: std::marker::PhantomData<_InputIterator>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicStringInitWithSizeClosure<_CharT, _Traits, _InputIterator, T = BasicStringShortI8> {
    pub this_: *mut basic_string<_CharT, _Traits, T>,
    pub _of: std::marker::PhantomData<(_Traits, _InputIterator, T)>,
}

impl rt::Destroy for basic_string<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_string<i8>) { <basic_string<i8>>::destroy(this) }
}

impl rt::Destroy for BasicStringI32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicStringI32) { BasicStringI32::destroy(this) }
}

pub type BasicStringShortU16 = basic_string_short<u16, CharTraitsU16, 11, 1>;

pub type BasicStringShortI32 = basic_string_short<i32, CharTraitsI32, 5, 3>;

pub type BasicStringRepU16 = basic_string_rep<u16, CharTraitsU16, BasicStringShortU16>;

pub type BasicStringRepI32 = basic_string_rep<i32, CharTraitsI32, BasicStringShortI32>;

pub type BasicStringAnnotateNewSizeU16 = basic_string_annotate_new_size<u16, CharTraitsU16, BasicStringShortU16>;

pub type BasicStringAnnotateNewSizeI32 = basic_string_annotate_new_size<i32, CharTraitsI32, BasicStringShortI32>;

impl<_CharT: Copy, _Traits: Copy, T: Copy> json_parser::Construct for basic_string<_CharT, _Traits, T> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { basic_string::<_CharT, _Traits, T>::construct(this) }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy>
    ConstructCopy<*const basic_string<_CharT, _Traits, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for basic_string<_CharT, _Traits, T>
where
    Self: IsLong + InitCopyCtorExternal<_CharT>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __str: *const Self) {
        basic_string::<_CharT, _Traits, T>::construct_copy(this, __str)
    }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy>
    ConstructCopy<*mut basic_string<_CharT, _Traits, T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for basic_string<_CharT, _Traits, T>
where
    Self: IsLong,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, __str: *mut Self) {
        basic_string::<_CharT, _Traits, T>::construct_move(this, __str)
    }
}

pub trait Construct<_InputIterator, _CharT, T>: Sized {
    unsafe fn construct(this: *mut Self, __first: _InputIterator, __last: _InputIterator, __a: allocator<_CharT>);
}

impl Construct<*mut i8, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __first: *mut i8, __last: *mut i8, __a: allocator<i8>) {
        <basic_string<i8>>::construct_with_first_i8::<*mut i8, CharTraitsI8>(this, __first, __last, __a)
    }
}

impl Construct<__wrap_iter<*mut i8>, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __a: allocator<i8>,
    ) {
        <basic_string<i8>>::construct_with_first_i8::<__wrap_iter<*mut i8>, ()>(this, __first, __last, __a)
    }
}

impl Construct<*const i8, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __first: *const i8, __last: *const i8, __a: allocator<i8>) {
        <basic_string<i8>>::construct_with_first_str(this, __first, __last, __a)
    }
}

#[cfg(feature = "v8")]
impl Construct<*const u8, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __first: *const u8, __last: *const u8, __a: allocator<i8>) {
        <basic_string<i8>>::construct_with_first::<*const u8, ()>(this, __first, __last, __a)
    }
}

impl<T: Copy> Construct<__wrap_iter<*const T>, i8, ()> for basic_string<i8>
where
    Self: CopyNonOverlappingRange<__wrap_iter<*const T>, i8, ()>,
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __first: __wrap_iter<*const T>,
        __last: __wrap_iter<*const T>,
        __a: allocator<i8>,
    ) {
        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const T>, ()>(this, __first, __last, __a)
    }
}

#[cfg(feature = "unittests")]
impl Construct<__wrap_iter<*mut u8>, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
        __a: allocator<i8>,
    ) {
        <basic_string<i8>>::construct_with_first::<__wrap_iter<*mut u8>, ()>(this, __first, __last, __a)
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: usize, const M: usize, W: Copy> Construct<T, U, W>
    for basic_string<U, V, basic_string_short<U, V, N, M>>
where
    T: Distance,
    Self: InitWithSize<T, W>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, __first: T, __last: T, __a: allocator<U>) {
        basic_string::<U, V, basic_string_short<U, V, N, M>>::construct_with_first::<T, W>(this, __first, __last, __a)
    }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> Destroy<(), (), (), 0, 0, 0> for basic_string<_CharT, _Traits, T>
where
    Self: IsLong,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { basic_string::<_CharT, _Traits, T>::destroy(this) }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> AssignMove<*mut basic_string<_CharT, _Traits, T>, (), ()>
    for basic_string<_CharT, _Traits, T>
where
    Self: MoveAssign,
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __str: *mut Self) -> *mut Self {
        basic_string::<_CharT, _Traits, T>::assign_move(this, __str)
    }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> Begin<*mut basic_string<_CharT, _Traits, T>, __wrap_iter<*mut _CharT>>
    for basic_string<_CharT, _Traits, T>
where
    Self: IsLong + GetShortPointer_2<_CharT>,
{
    #[inline(always)]
    unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut _CharT> { basic_string::<_CharT, _Traits, T>::begin(this) }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> Begin<*const basic_string<_CharT, _Traits, T>, __wrap_iter<*const _CharT>>
    for basic_string<_CharT, _Traits, T>
where
    Self: IsLong + GetShortPointer<_CharT>,
{
    #[inline(always)]
    unsafe fn begin(this: *const Self) -> __wrap_iter<*const _CharT> {
        basic_string::<_CharT, _Traits, T>::begin_const(this)
    }
}

impl End<*mut basic_string<i8>, __wrap_iter<*mut i8>> for basic_string<i8> {
    #[inline(always)]
    unsafe fn end(this: *mut Self) -> __wrap_iter<*mut i8> { <basic_string<i8>>::end(this) }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> End<*const basic_string<_CharT, _Traits, T>, __wrap_iter<*const _CharT>>
    for basic_string<_CharT, _Traits, T>
where
    Self: IsLong + GetShortPointer<_CharT> + GetShortSize,
{
    #[inline(always)]
    unsafe fn end(this: *const Self) -> __wrap_iter<*const _CharT> {
        basic_string::<_CharT, _Traits, T>::end_const(this)
    }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> Size for basic_string<_CharT, _Traits, T>
where
    Self: IsLong + GetShortSize,
{
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { basic_string::<_CharT, _Traits, T>::size(this) }
}

pub trait MaxSize: Sized {
    unsafe fn max_size(this: *const Self) -> usize;
}

impl MaxSize for basic_string<i8> {
    #[inline(always)]
    unsafe fn max_size(this: *const Self) -> usize { <basic_string<i8>>::max_size(this) }
}

impl MaxSize for BasicStringI32 {
    #[inline(always)]
    unsafe fn max_size(this: *const Self) -> usize { BasicStringI32::max_size(this) }
}

#[cfg(feature = "v8")]
impl MaxSize for BasicStringU16 {
    #[inline(always)]
    unsafe fn max_size(this: *const Self) -> usize { BasicStringU16::max_size_u16(this) }
}

pub trait Resize: Sized {
    unsafe fn resize(this: *mut Self, __n: usize);
}

impl Resize for basic_string<i8> {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, __n: usize) { <basic_string<i8>>::resize(this, __n) }
}

impl Resize for BasicStringI32 {
    #[inline(always)]
    unsafe fn resize(this: *mut Self, __n: usize) { BasicStringI32::resize(this, __n) }
}

impl<_ForwardIterator: Copy> Insert_5<i8, _ForwardIterator> for basic_string<i8>
where
    _ForwardIterator: Distance,
    Self: InsertWithSize<_ForwardIterator>,
{
    #[inline(always)]
    unsafe fn insert(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: _ForwardIterator,
        __last: _ForwardIterator,
    ) -> __wrap_iter<*mut i8> {
        <basic_string<i8>>::insert_str::<_ForwardIterator>(this, __pos, __first, __last)
    }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> Data<*const basic_string<_CharT, _Traits, T>, *const _CharT>
    for basic_string<_CharT, _Traits, T>
where
    Self: IsLong + GetShortPointer<_CharT>,
{
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *const _CharT { basic_string::<_CharT, _Traits, T>::data(this) }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> Data<*mut basic_string<_CharT, _Traits, T>, *mut _CharT>
    for basic_string<_CharT, _Traits, T>
where
    Self: IsLong + GetShortPointer_2<_CharT>,
{
    #[inline(always)]
    unsafe fn data(this: *mut Self) -> *mut _CharT { basic_string::<_CharT, _Traits, T>::data_mut(this) }
}

pub trait IsLong: Sized {
    unsafe fn __is_long(this: *const Self) -> bool;
}

impl IsLong for basic_string<i8> {
    #[inline(always)]
    unsafe fn __is_long(this: *const Self) -> bool { <basic_string<i8>>::__is_long_i8(this) }
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> IsLong
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __is_long(this: *const Self) -> bool {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__is_long(this)
    }
}

pub trait CopyNonOverlappingRange<_ForwardIter, _CharT, T>: Sized {
    unsafe fn __copy_non_overlapping_range(
        __first: _ForwardIter,
        __last: _ForwardIter,
        __dest: *mut _CharT,
    ) -> *mut _CharT;
}

impl<_CharT: Copy, _Traits: Copy, T: Copy, U: Copy> CopyNonOverlappingRange<*mut _CharT, _CharT, U>
    for basic_string<_CharT, _Traits, T>
where
    U: Copy_<_CharT>,
{
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(
        __first: *mut _CharT,
        __last: *mut _CharT,
        __dest: *mut _CharT,
    ) -> *mut _CharT {
        basic_string::<_CharT, _Traits, T>::__copy_non_overlapping_range::<U>(__first, __last, __dest)
    }
}

impl CopyNonOverlappingRange<*const i8, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(__first: *const i8, __last: *const i8, __dest: *mut i8) -> *mut i8 {
        <basic_string<i8>>::__copy_non_overlapping_range_str_i8(__first, __last, __dest)
    }
}

#[cfg(feature = "v8")]
impl CopyNonOverlappingRange<*const u8, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(__first: *const u8, __last: *const u8, __dest: *mut i8) -> *mut i8 {
        <basic_string<i8>>::__copy_non_overlapping_range_str_i8_2(__first, __last, __dest)
    }
}

impl CopyNonOverlappingRange<__wrap_iter<*mut i8>, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __dest: *mut i8,
    ) -> *mut i8 {
        <basic_string<i8>>::__copy_non_overlapping_range_i8_ptr___wrap_iter(__first, __last, __dest)
    }
}

#[cfg(feature = "v8")]
impl CopyNonOverlappingRange<__wrap_iter<*const i8>, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __dest: *mut i8,
    ) -> *mut i8 {
        <basic_string<i8>>::__copy_non_overlapping_range_str___wrap_iter(__first, __last, __dest)
    }
}

#[cfg(feature = "unittests")]
impl CopyNonOverlappingRange<__wrap_iter<*const i16>, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(
        __first: __wrap_iter<*const i16>,
        __last: __wrap_iter<*const i16>,
        __dest: *mut i8,
    ) -> *mut i8 {
        <basic_string<i8>>::__copy_non_overlapping_range_i16(__first, __last, __dest)
    }
}

#[cfg(feature = "v8")]
impl CopyNonOverlappingRange<__wrap_iter<*const u8>, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        __dest: *mut i8,
    ) -> *mut i8 {
        <basic_string<i8>>::__copy_non_overlapping_range_str___wrap_iter_2(__first, __last, __dest)
    }
}

#[cfg(feature = "unittests")]
impl CopyNonOverlappingRange<__wrap_iter<*mut u8>, i8, ()> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
        __dest: *mut i8,
    ) -> *mut i8 {
        <basic_string<i8>>::__copy_non_overlapping_range_u8(__first, __last, __dest)
    }
}

#[cfg(feature = "v8")]
impl CopyNonOverlappingRange<*const i8, u16, ()> for BasicStringU16 {
    #[inline(always)]
    unsafe fn __copy_non_overlapping_range(__first: *const i8, __last: *const i8, __dest: *mut u16) -> *mut u16 {
        BasicStringU16::__copy_non_overlapping_range_str_u16(__first, __last, __dest)
    }
}

pub trait SetShortSize: Sized {
    unsafe fn __set_short_size(this: *mut Self, __s: usize);
}

impl SetShortSize for basic_string<i8> {
    #[inline(always)]
    unsafe fn __set_short_size(this: *mut Self, __s: usize) { <basic_string<i8>>::__set_short_size_i8(this, __s) }
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> SetShortSize
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __set_short_size(this: *mut Self, __s: usize) {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__set_short_size(this, __s)
    }
}

pub trait GetShortSize: Sized {
    unsafe fn __get_short_size(this: *const Self) -> usize;
}

impl GetShortSize for basic_string<i8> {
    #[inline(always)]
    unsafe fn __get_short_size(this: *const Self) -> usize { <basic_string<i8>>::__get_short_size_i8(this) }
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> GetShortSize
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __get_short_size(this: *const Self) -> usize {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__get_short_size(this)
    }
}

pub trait GetShortPointer_2<_CharT>: Sized {
    unsafe fn __get_short_pointer(this: *mut Self) -> *mut _CharT;
}

impl GetShortPointer_2<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __get_short_pointer(this: *mut Self) -> *mut i8 { <basic_string<i8>>::__get_short_pointer_i8(this) }
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> GetShortPointer_2<_CharT>
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __get_short_pointer(this: *mut Self) -> *mut _CharT {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__get_short_pointer(this)
    }
}

pub trait GetShortPointer<_CharT>: Sized {
    unsafe fn __get_short_pointer(this: *const Self) -> *const _CharT;
}

impl GetShortPointer<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __get_short_pointer(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__get_short_pointer_const_i8(this)
    }
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> GetShortPointer<_CharT>
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
{
    #[inline(always)]
    unsafe fn __get_short_pointer(this: *const Self) -> *const _CharT {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__get_short_pointer_const(this)
    }
}

pub trait AllocateLongBuffer<_CharT, _Traits>: Sized {
    unsafe fn __allocate_long_buffer(
        __alloc: *mut allocator<_CharT>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<_CharT, _Traits>;
}

#[cfg(feature = "v8")]
impl AllocateLongBuffer<u16, CharTraitsU16> for BasicStringU16 {
    #[inline(always)]
    unsafe fn __allocate_long_buffer(
        __alloc: *mut allocator<u16>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<u16, CharTraitsU16> {
        BasicStringU16::__allocate_long_buffer_with_min_capacity(__alloc, __size, __min_capacity)
    }
}

impl AllocateLongBuffer<i32, CharTraitsI32> for BasicStringI32 {
    #[inline(always)]
    unsafe fn __allocate_long_buffer(
        __alloc: *mut allocator<i32>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string_long<i32, CharTraitsI32> {
        BasicStringI32::__allocate_long_buffer_with_min_capacity(__alloc, __size, __min_capacity)
    }
}

pub trait InitInternalBuffer<_CharT, const N: u32>: Sized {
    unsafe fn __init_internal_buffer(this: *mut Self, __size: usize) -> *mut _CharT;
}

impl InitInternalBuffer<i8, 0> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __init_internal_buffer(this: *mut Self, __size: usize) -> *mut i8 {
        <basic_string<i8>>::__init_internal_buffer_i8(this, __size)
    }
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize, const K: u32> InitInternalBuffer<_CharT, K>
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
where
    Self: MaxSize + ThrowLengthError + AllocateLongBuffer<_CharT, _Traits>,
{
    #[inline(always)]
    unsafe fn __init_internal_buffer(this: *mut Self, __size: usize) -> *mut _CharT {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__init_internal_buffer::<K>(
            this, __size,
        )
    }
}

pub type BasicStringAnnotationGuardU16 = basic_string_annotation_guard<u16, CharTraitsU16, BasicStringShortU16>;

pub type BasicStringAnnotationGuardI32 = basic_string_annotation_guard<i32, CharTraitsI32, BasicStringShortI32>;

pub trait NullTerminateAt<_CharT>: Sized {
    unsafe fn __null_terminate_at(this: *mut Self, __p: *mut _CharT, __newsz: usize) -> *mut Self;
}

impl NullTerminateAt<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __null_terminate_at(this: *mut Self, __p: *mut i8, __newsz: usize) -> *mut Self {
        <basic_string<i8>>::__null_terminate_at(this, __p, __newsz)
    }
}

impl NullTerminateAt<i32> for BasicStringI32 {
    #[inline(always)]
    unsafe fn __null_terminate_at(this: *mut Self, __p: *mut i32, __newsz: usize) -> *mut Self {
        BasicStringI32::__null_terminate_at(this, __p, __newsz)
    }
}

pub trait AddrInRange<_Tp>: Sized {
    unsafe fn __addr_in_range(this: *const basic_string<i8>, __v: *const _Tp) -> bool;
}

impl AddrInRange<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __addr_in_range(this: *const Self, __v: *const i8) -> bool {
        <basic_string<i8>>::__addr_in_range_i8(this, __v)
    }
}

impl AddrInRange<i16> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __addr_in_range(this: *const Self, __v: *const i16) -> bool {
        <basic_string<i8>>::__addr_in_range::<i16>(this, __v)
    }
}

impl AddrInRange<u8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __addr_in_range(this: *const Self, __v: *const u8) -> bool {
        <basic_string<i8>>::__addr_in_range::<u8>(this, __v)
    }
}

pub trait ThrowLengthError: Sized {
    unsafe fn __throw_length_error() -> !;
}

#[cfg(feature = "v8")]
impl ThrowLengthError for BasicStringU16 {
    #[inline(always)]
    unsafe fn __throw_length_error() -> ! { BasicStringU16::__throw_length_error() }
}

impl ThrowLengthError for BasicStringI32 {
    #[inline(always)]
    unsafe fn __throw_length_error() -> ! { BasicStringI32::__throw_length_error() }
}

pub trait Init<_CharT>: Sized {
    unsafe fn __init(this: *mut Self, __s: *const _CharT, __sz: usize);
}

impl Init<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __init(this: *mut Self, __s: *const i8, __sz: usize) { <basic_string<i8>>::__init(this, __s, __sz) }
}

#[cfg(feature = "v8")]
impl Init<u16> for BasicStringU16 {
    #[inline(always)]
    unsafe fn __init(this: *mut Self, __s: *const u16, __sz: usize) { BasicStringU16::__init(this, __s, __sz) }
}

pub trait InitCopyCtorExternal<_CharT>: Sized {
    unsafe fn __init_copy_ctor_external(this: *mut Self, __s: *const _CharT, __sz: usize);
}

impl InitCopyCtorExternal<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __init_copy_ctor_external(this: *mut Self, __s: *const i8, __sz: usize) {
        <basic_string<i8>>::__init_copy_ctor_external::<0, CharTraitsI8>(this, __s, __sz)
    }
}

impl InitCopyCtorExternal<i32> for BasicStringI32 {
    #[inline(always)]
    unsafe fn __init_copy_ctor_external(this: *mut Self, __s: *const i32, __sz: usize) {
        BasicStringI32::__init_copy_ctor_external::<{ BasicStringI32::MIN_CAP }, __char_traits_base<i32, u32>>(
            this, __s, __sz,
        )
    }
}

#[cfg(feature = "v8")]
impl InitCopyCtorExternal<u16> for BasicStringU16 {
    #[inline(always)]
    unsafe fn __init_copy_ctor_external(this: *mut Self, __s: *const u16, __sz: usize) {
        BasicStringU16::__init_copy_ctor_external_u16(this, __s, __sz)
    }
}

pub trait InitWithSentinel<_InputIterator>: Sized {
    unsafe fn __init_with_sentinel(this: *mut basic_string<i8>, __first: _InputIterator, __last: _InputIterator);
}

#[cfg(feature = "v8")]
impl InitWithSentinel<*const i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __init_with_sentinel(this: *mut Self, __first: *const i8, __last: *const i8) {
        <basic_string<i8>>::__init_with_sentinel_str(this, __first, __last)
    }
}

#[cfg(feature = "v8")]
impl InitWithSentinel<__wrap_iter<*mut i8>> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __init_with_sentinel(this: *mut Self, __first: __wrap_iter<*mut i8>, __last: __wrap_iter<*mut i8>) {
        <basic_string<i8>>::__init_with_sentinel_i8_ptr___wrap_iter(this, __first, __last)
    }
}

#[cfg(feature = "v8")]
impl InitWithSentinel<__wrap_iter<*const i8>> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __init_with_sentinel(this: *mut Self, __first: __wrap_iter<*const i8>, __last: __wrap_iter<*const i8>) {
        <basic_string<i8>>::__init_with_sentinel_str___wrap_iter(this, __first, __last)
    }
}

#[cfg(feature = "unittests")]
impl InitWithSentinel<__wrap_iter<*const i16>> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __init_with_sentinel(this: *mut Self, __first: __wrap_iter<*const i16>, __last: __wrap_iter<*const i16>) {
        <basic_string<i8>>::__init_with_sentinel_i16(this, __first, __last)
    }
}

#[cfg(feature = "v8")]
impl InitWithSentinel<__wrap_iter<*const u8>> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __init_with_sentinel(this: *mut Self, __first: __wrap_iter<*const u8>, __last: __wrap_iter<*const u8>) {
        <basic_string<i8>>::__init_with_sentinel_str___wrap_iter_2(this, __first, __last)
    }
}

impl InitWithSentinelClosure<istreambuf_iterator> {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        <basic_string<i8>>::__reset_internal_buffer(
            (*this).this_,
            <basic_string_rep<i8>>::new(rt::zeroed!(BasicStringShortI8)),
        );
    }
}

impl Call for InitWithSentinelClosure<istreambuf_iterator> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { InitWithSentinelClosure::<istreambuf_iterator>::call(this) }
}

pub trait InitWithSize<_InputIterator, T>: Sized {
    unsafe fn __init_with_size(this: *mut Self, __first: _InputIterator, __last: _InputIterator, __sz: usize);
}

impl BasicStringU16 {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __init_with_size<_InputIterator: Copy, T: Copy>(
        this: *mut Self,
        __first: _InputIterator,
        __last: _InputIterator,
        __sz: usize,
    ) where
        Self: CopyNonOverlappingRange<_InputIterator, u16, T>,
    {
        let p = Self::__init_internal_buffer::<{ BasicStringU16::MIN_CAP }>(this, __sz);
        let mut guard = rt::room::<
            __exception_guard_noexceptions<
                BasicStringInitWithSizeClosure<u16, CharTraitsU16, _InputIterator, BasicStringShortU16>,
            >,
        >();
        __make_exception_guard::<
            __exception_guard_noexceptions<
                BasicStringInitWithSizeClosure<u16, CharTraitsU16, _InputIterator, BasicStringShortU16>,
            >,
            BasicStringInitWithSizeClosure<u16, CharTraitsU16, _InputIterator, BasicStringShortU16>,
        >(
            &raw mut guard,
            BasicStringInitWithSizeClosure::<u16, CharTraitsU16, _InputIterator, BasicStringShortU16> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        let end =
            <Self as CopyNonOverlappingRange<_InputIterator, u16, T>>::__copy_non_overlapping_range(__first, __last, p);
        __char_traits_base::<u16, u16>::assign(end, 0);
        __exception_guard_noexceptions::<
            BasicStringInitWithSizeClosure<u16, CharTraitsU16, _InputIterator, BasicStringShortU16>,
        >::__complete(&raw mut guard);
    }
}

impl<_InputIterator: Copy> InitWithSize<_InputIterator, ()> for basic_string<i8>
where
    Self: CopyNonOverlappingRange<_InputIterator, i8, ()>,
{
    #[inline(always)]
    unsafe fn __init_with_size(this: *mut Self, __first: _InputIterator, __last: _InputIterator, __sz: usize) {
        <basic_string<i8>>::__init_with_size::<_InputIterator>(this, __first, __last, __sz)
    }
}

#[cfg(feature = "v8")]
impl<_InputIterator: Copy, T: Copy> InitWithSize<_InputIterator, T> for BasicStringU16
where
    Self: CopyNonOverlappingRange<_InputIterator, u16, T>,
{
    #[inline(always)]
    unsafe fn __init_with_size(this: *mut Self, __first: _InputIterator, __last: _InputIterator, __sz: usize) {
        BasicStringU16::__init_with_size::<_InputIterator, T>(this, __first, __last, __sz)
    }
}

impl InitWithSize<*mut i8, ()> for BasicStringI32 {
    #[inline(always)]
    unsafe fn __init_with_size(this: *mut Self, __first: *mut i8, __last: *mut i8, __sz: usize) {
        BasicStringI32::__init_with_size_i8(this, __first, __last, __sz)
    }
}

impl<_CharT: Copy, _Traits: Copy, _InputIterator: Copy, T: Copy>
    BasicStringInitWithSizeClosure<_CharT, _Traits, _InputIterator, T>
{
    #[inline]
    pub unsafe fn call(this: *const Self)
    where
        basic_string<_CharT, _Traits, T>: IsLong,
    {
        basic_string::<_CharT, _Traits, T>::__reset_internal_buffer(
            (*this).this_,
            basic_string_rep::<_CharT, _Traits, T>::new(rt::zeroed::<T>()),
        );
    }
}

pub type BasicStringInitWithSizeClosureI8PtrI32 =
    BasicStringInitWithSizeClosure<i32, CharTraitsI32, *mut i8, BasicStringShortI32>;

pub type BasicStringInitWithSizeClosureStrI8 = BasicStringInitWithSizeClosure<i8, CharTraitsI8, *const u8>;

pub type BasicStringInitWithSizeClosureStrWrapIter =
    BasicStringInitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*const i8>>;

pub type BasicStringInitWithSizeClosureStrWrapIter_2 =
    BasicStringInitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*const u8>>;

pub type BasicStringInitWithSizeClosureU8 = BasicStringInitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*mut u8>>;

pub type BasicStringInitWithSizeClosureStrI8_2 = BasicStringInitWithSizeClosure<i8, CharTraitsI8, *const i8>;

pub type BasicStringInitWithSizeClosureI8PtrI8 = BasicStringInitWithSizeClosure<i8, CharTraitsI8, *mut i8>;

pub type BasicStringInitWithSizeClosureI8PtrWrapIter =
    BasicStringInitWithSizeClosure<i8, CharTraitsI8, __wrap_iter<*mut i8>>;

pub type BasicStringInitWithSizeClosureU16 =
    BasicStringInitWithSizeClosure<u16, CharTraitsU16, *mut u16, BasicStringShortU16>;

pub type BasicStringInitWithSizeClosureStrU16 =
    BasicStringInitWithSizeClosure<u16, CharTraitsU16, *const i8, BasicStringShortU16>;

impl<_CharT: Copy, _Traits: Copy, _InputIterator: Copy, T: Copy> Call
    for BasicStringInitWithSizeClosure<_CharT, _Traits, _InputIterator, T>
where
    basic_string<_CharT, _Traits, T>: IsLong,
{
    #[inline(always)]
    unsafe fn call(this: *const Self) {
        BasicStringInitWithSizeClosure::<_CharT, _Traits, _InputIterator, T>::call(this)
    }
}

pub trait GrowByAndReplace<_CharT>: Sized {
    unsafe fn __grow_by_and_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const _CharT,
    );
}

impl GrowByAndReplace<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __grow_by_and_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const i8,
    ) {
        <basic_string<i8>>::__grow_by_and_replace(
            this,
            __old_cap,
            __delta_cap,
            __old_sz,
            __n_copy,
            __n_del,
            __n_add,
            __p_new_stuff,
        )
    }
}

impl GrowByAndReplace<i32> for BasicStringI32 {
    #[inline(always)]
    unsafe fn __grow_by_and_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const i32,
    ) {
        BasicStringI32::__grow_by_and_replace(
            this,
            __old_cap,
            __delta_cap,
            __old_sz,
            __n_copy,
            __n_del,
            __n_add,
            __p_new_stuff,
        )
    }
}

pub trait GrowBy: Sized {
    unsafe fn __grow_by(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    );
}

#[cfg(feature = "v8")]
impl GrowBy for BasicStringU16 {
    #[inline(always)]
    unsafe fn __grow_by(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        BasicStringU16::__grow_by(this, __old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add)
    }
}

impl GrowBy for BasicStringI32 {
    #[inline(always)]
    unsafe fn __grow_by(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        BasicStringI32::__grow_by(this, __old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add)
    }
}

pub trait GrowByWithoutReplace: Sized {
    unsafe fn __grow_by_without_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    );
}

impl GrowByWithoutReplace for basic_string<i8> {
    #[inline(always)]
    unsafe fn __grow_by_without_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        <basic_string<i8>>::__grow_by_without_replace_i8(
            this,
            __old_cap,
            __delta_cap,
            __old_sz,
            __n_copy,
            __n_del,
            __n_add,
        )
    }
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> GrowByWithoutReplace
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
where
    Self: GrowBy,
{
    #[inline(always)]
    unsafe fn __grow_by_without_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::__grow_by_without_replace(
            this,
            __old_cap,
            __delta_cap,
            __old_sz,
            __n_copy,
            __n_del,
            __n_add,
        )
    }
}

pub trait AssignNoAlias<_CharT>: Sized {
    unsafe fn __assign_no_alias(this: *mut Self, __s: *const _CharT, __n: usize) -> *mut Self;
}

pub trait AssignNoAlias_2<_CharT>: Sized {
    unsafe fn __assign_no_alias(this: *mut Self, __s: *const _CharT, __n: usize) -> *mut Self;
}

impl AssignNoAlias<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __assign_no_alias(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        <basic_string<i8>>::__assign_no_alias_i8_no___is_short(this, __s, __n)
    }
}

impl AssignNoAlias_2<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __assign_no_alias(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        <basic_string<i8>>::__assign_no_alias_i8_is_short(this, __s, __n)
    }
}

#[cfg(feature = "v8")]
impl AssignNoAlias<u16> for BasicStringU16 {
    #[inline(always)]
    unsafe fn __assign_no_alias(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        BasicStringU16::__assign_no_alias_u16_no___is_short(this, __s, __n)
    }
}

#[cfg(feature = "v8")]
impl AssignNoAlias_2<u16> for BasicStringU16 {
    #[inline(always)]
    unsafe fn __assign_no_alias(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        BasicStringU16::__assign_no_alias_u16_is_short(this, __s, __n)
    }
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> AssignMove<*const basic_string<_CharT, _Traits, T>, (), ()>
    for basic_string<_CharT, _Traits, T>
where
    Self: IsLong + AssignNoAlias<_CharT> + GetShortPointer<_CharT> + GetShortSize + AssignNoAlias_2<_CharT>,
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, __str: *const Self) -> *mut Self {
        basic_string::<_CharT, _Traits, T>::assign_str_str_2(this, __str)
    }
}

pub trait MoveAssign: Sized {
    unsafe fn __move_assign(this: *mut Self, __str: *mut Self, p2: integral_constant<bool>);
}

impl MoveAssign for basic_string<i8> {
    #[inline(always)]
    unsafe fn __move_assign(this: *mut Self, __str: *mut Self, p2: integral_constant<bool>) {
        <basic_string<i8>>::__move_assign(this, __str, p2)
    }
}

#[cfg(feature = "v8")]
impl MoveAssign for BasicStringU16 {
    #[inline(always)]
    unsafe fn __move_assign(this: *mut Self, __str: *mut Self, p2: integral_constant<bool>) {
        BasicStringU16::__move_assign(this, __str, p2)
    }
}

pub trait AssignTrivial<T, _Iterator>: Sized {
    unsafe fn __assign_trivial(this: *mut basic_string<i8>, __first: _Iterator, __last: _Iterator, __n: usize);
}

#[cfg(feature = "unittests")]
impl AssignTrivial<i8, __wrap_iter<*const i8>> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __assign_trivial(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __n: usize,
    ) {
        <basic_string<i8>>::__assign_trivial(this, __first, __last, __n)
    }
}

#[cfg(feature = "unittests")]
impl AssignTrivial<u8, __wrap_iter<*const u8>> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __assign_trivial(
        this: *mut Self,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        __n: usize,
    ) {
        <basic_string<i8>>::__assign_trivial_2(this, __first, __last, __n)
    }
}

pub trait Append<_CharT>: Sized {
    unsafe fn append(this: *mut Self, __s: *const _CharT, __n: usize) -> *mut Self;
}

impl Append<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn append(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        <basic_string<i8>>::append_with_n(this, __s, __n)
    }
}

#[cfg(feature = "v8")]
impl Append<u16> for BasicStringU16 {
    #[inline(always)]
    unsafe fn append(this: *mut Self, __s: *const u16, __n: usize) -> *mut Self {
        BasicStringU16::append_with_n(this, __s, __n)
    }
}

impl Append<i32> for BasicStringI32 {
    #[inline(always)]
    unsafe fn append(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        BasicStringI32::append_with_n(this, __s, __n)
    }
}

pub trait Append_2<_CharT>: Sized {
    unsafe fn append(this: *mut Self, __n: usize, __c: _CharT) -> *mut Self;
}

impl Append_2<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn append(this: *mut Self, __n: usize, __c: i8) -> *mut Self {
        <basic_string<i8>>::append_usize(this, __n, __c)
    }
}

impl Append_2<i32> for BasicStringI32 {
    #[inline(always)]
    unsafe fn append(this: *mut Self, __n: usize, __c: i32) -> *mut Self {
        BasicStringI32::append_usize(this, __n, __c)
    }
}

impl PushBack<i8, 0> for basic_string<i8> {
    #[inline(always)]
    unsafe fn push_back(this: *mut Self, __c: i8) { <basic_string<i8>>::push_back(this, __c) }
}

pub trait Append_3<_CharT>: Sized {
    unsafe fn append(this: *mut Self, __s: *const _CharT) -> *mut Self;
}

impl Append_3<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn append(this: *mut Self, __s: *const i8) -> *mut Self { <basic_string<i8>>::append_i8(this, __s) }
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> Append_3<_CharT>
    for basic_string<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>
where
    Self: Append<_CharT>,
    _Traits: Length<_CharT>,
{
    #[inline(always)]
    unsafe fn append(this: *mut Self, __s: *const _CharT) -> *mut Self {
        basic_string::<_CharT, _Traits, basic_string_short<_CharT, _Traits, N, M>>::append_2(this, __s)
    }
}

pub trait InsertWithSize<_Iterator>: Sized {
    unsafe fn __insert_with_size(
        this: *mut basic_string<i8>,
        __pos: __wrap_iter<*const i8>,
        __first: _Iterator,
        __last: _Iterator,
        __n: usize,
    ) -> __wrap_iter<*mut i8>;
}

#[cfg(feature = "v8")]
impl InsertWithSize<*const i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __insert_with_size(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: *const i8,
        __last: *const i8,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        <basic_string<i8>>::__insert_with_size_str(this, __pos, __first, __last, __n)
    }
}

#[cfg(feature = "v8")]
impl InsertWithSize<__wrap_iter<*mut i8>> for basic_string<i8> {
    #[inline(always)]
    unsafe fn __insert_with_size(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        <basic_string<i8>>::__insert_with_size_i8(this, __pos, __first, __last, __n)
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> InsertWithSize<__wrap_iter<*const T>> for basic_string<i8>
where
    Self: AddrInRange<T>
        + CopyNonOverlappingRange<__wrap_iter<*const T>, i8, ()>
        + InitWithSentinel<__wrap_iter<*const T>>,
{
    #[inline(always)]
    unsafe fn __insert_with_size(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*const T>,
        __last: __wrap_iter<*const T>,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        <basic_string<i8>>::__insert_with_size::<T>(this, __pos, __first, __last, __n)
    }
}

#[cfg(feature = "v8")]
impl Erase<i8> for basic_string<i8> {
    #[inline(always)]
    unsafe fn erase(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> __wrap_iter<*mut i8> {
        <basic_string<i8>>::erase_with_last(this, __first, __last)
    }
}

pub trait Eq_2<T>: Sized {
    unsafe fn eq(__lhs: *const basic_string<i8>, __rhs: *const T) -> bool;
}

// operator==

#[inline]
pub unsafe fn eq(__lhs: *const basic_string<i8>, __rhs: *const basic_string<i8>) -> bool {
    let lhs_sz: usize = <basic_string<i8>>::size(__lhs);
    lhs_sz == <basic_string<i8>>::size(__rhs)
        && CharTraitsI8::compare(<basic_string<i8>>::data(__lhs), <basic_string<i8>>::data(__rhs), lhs_sz) == 0
}

impl Eq_2<basic_string<i8>> for *const basic_string<i8> {
    #[inline(always)]
    unsafe fn eq(__lhs: Self, __rhs: Self) -> bool { eq(__lhs, __rhs) }
}

#[inline]
pub unsafe fn eq_str(__lhs: *const basic_string<i8>, __rhs: *const i8) -> bool {
    rt::check!(!__rhs.is_null(), __libcpp_verbose_abort(c"%s".as_ptr(), c"string:3510: libc++ Hardening assertion __rhs != nullptr failed: operator==(basic_string, char*): received nullptr\n".as_ptr()));
    let rhs_len: usize = CharTraitsI8::length(__rhs);
    if rhs_len != <basic_string<i8>>::size(__lhs) {
        return false;
    }
    rt::ok!(<basic_string<i8>>::compare_usize_s_with_n2(__lhs, 0, usize::MAX, __rhs, rhs_len), rt::uncaught()) == 0
}

impl Eq_2<i8> for *const basic_string<i8> {
    #[inline(always)]
    unsafe fn eq(__lhs: Self, __rhs: *const i8) -> bool { eq_str(__lhs, __rhs) }
}

#[inline]
pub unsafe fn cmp(__lhs: *const basic_string<i8>, __rhs: *const basic_string<i8>) -> strong_ordering {
    cmp_i8(<basic_string<i8>>::to_string_view(__lhs), <basic_string<i8>>::to_string_view(__rhs))
}

#[inline]
pub unsafe fn cmp_str(__lhs: *const basic_string<i8>, __rhs: *const i8) -> strong_ordering {
    cmp_i8(<basic_string<i8>>::to_string_view(__lhs), basic_string_view::<i8, CharTraitsI8>::from_s_i8(__rhs))
}

// basic_string

// operator +

#[inline]
pub unsafe fn __concatenate_strings(
    ret: *mut basic_string<i8>,
    __alloc: allocator<i8>,
    __str1: basic_string_view<i8, CharTraitsI8>,
    __str2: basic_string_view<i8, CharTraitsI8>,
) {
    <basic_string<i8>>::construct_with___uninitialized_size_tag::<0>(
        ret,
        rt::zeroed!(__uninitialized_size_tag),
        __str1.size().wrapping_add(__str2.size()),
        allocator_traits::<allocator<i8>>::select_on_container_copy_construction(__alloc),
    );
    let _r = rt::guard(ret);
    let ptr: *mut i8 = <basic_string<i8>>::__data(ret);
    CharTraitsI8::copy(ptr, __str1.data(), __str1.size());
    CharTraitsI8::copy(ptr.add(__str1.size()), __str2.data(), __str2.size());
    CharTraitsI8::assign(ptr.add(__str1.size().wrapping_add(__str2.size())), 0);
    core::mem::forget(_r);
}

#[inline]
pub unsafe fn add(ret: *mut basic_string<i8>, __lhs: *const basic_string<i8>, __rhs: *const basic_string<i8>) {
    __concatenate_strings(
        ret,
        <basic_string<i8>>::get_allocator(__lhs),
        <basic_string<i8>>::to_string_view(__lhs),
        <basic_string<i8>>::to_string_view(__rhs),
    );
}

#[inline]
pub unsafe fn add_str(ret: *mut basic_string<i8>, __lhs: *const i8, __rhs: *const basic_string<i8>) {
    __concatenate_strings(
        ret,
        <basic_string<i8>>::get_allocator(__rhs),
        basic_string_view::<i8, CharTraitsI8>::from_s_i8(__lhs),
        <basic_string<i8>>::to_string_view(__rhs),
    );
}

#[inline]
pub unsafe fn add_str_string(ret: *mut basic_string<i8>, __lhs: *const basic_string<i8>, __rhs: *const i8) {
    __concatenate_strings(
        ret,
        <basic_string<i8>>::get_allocator(__lhs),
        <basic_string<i8>>::to_string_view(__lhs),
        basic_string_view::<i8, CharTraitsI8>::from_s_i8(__rhs),
    );
}

#[inline]
pub unsafe fn add_move(ret: *mut basic_string<i8>, __lhs: *mut basic_string<i8>, __rhs: *const basic_string<i8>) {
    <basic_string<i8>>::construct_move(ret, <basic_string<i8>>::append(__lhs, __rhs));
}

#[inline]
pub unsafe fn add_move_move(ret: *mut basic_string<i8>, __lhs: *mut basic_string<i8>, __rhs: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_move(ret, <basic_string<i8>>::append(__lhs, __rhs));
}

#[inline]
pub unsafe fn add_str_move(ret: *mut basic_string<i8>, __lhs: *const i8, __rhs: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_move(ret, <basic_string<i8>>::insert_s(__rhs, 0, __lhs));
}

#[inline]
pub unsafe fn add_move_str(ret: *mut basic_string<i8>, __lhs: *mut basic_string<i8>, __rhs: *const i8) {
    <basic_string<i8>>::construct_move(ret, <basic_string<i8>>::append_i8(__lhs, __rhs));
}

// swap

#[inline]
pub unsafe fn swap(__lhs: *mut basic_string<i8>, __rhs: *mut basic_string<i8>) {
    <basic_string<i8>>::swap(__lhs, __rhs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __string_hash {
    pub _empty: u8,
}

impl __string_hash {
    #[inline]
    pub unsafe fn call(self, __val: *const basic_string<i8>) -> usize {
        __do_string_hash(
            <basic_string<i8>>::data(__val),
            <basic_string<i8>>::data(__val).add(<basic_string<i8>>::size(__val)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashString {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn lits(ret: *mut basic_string<i8>, __str: *const i8, __len: usize) {
    <basic_string<i8>>::construct_with_s_and_n(ret, __str, __len, rt::zeroed!(allocator<i8>));
}
