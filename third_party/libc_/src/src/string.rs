//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/src/string.cpp

use crate::imports::__errno_location;
use crate::lib::charconv::to_chars_result;
use crate::lib::memory::allocator;
use crate::lib::stdexcept::{__throw_invalid_argument, __throw_out_of_range};
use crate::lib::stdio::snprintf_plain;
use crate::lib::stdlib::{
    strtod_plain, strtof_plain, strtol_plain, strtold_plain, strtoll_plain, strtoul_plain, strtoull_plain,
};
use crate::lib::string::{
    BasicStringShortI8, CharTraitsI32, CharTraitsI8, GetShortPointer, GetShortPointer_2, GetShortSize, IsLong,
    add_copy_copy_str, basic_string, basic_string_short, string, wstring,
};
use crate::lib::utility::swap_mut;
use crate::lib::wchar::{
    swprintf_plain, wcstod_plain, wcstof_plain, wcstol_plain, wcstold_plain, wcstoll_plain, wcstoul_plain,
    wcstoull_plain,
};

#[inline]
pub unsafe fn throw_from_string_out_of_range(func: *const string) {
    rt::temp!(t, string);
    {
        __throw_out_of_range(string::c_str({
            add_copy_copy_str(t.p(), func, c": out of range".as_ptr());
            t.live()
        }));
        return rt::nothing();
    }
}

#[inline]
pub unsafe fn throw_from_string_invalid_arg(func: *const string) {
    rt::temp!(t, string);
    {
        __throw_invalid_argument(string::c_str({
            add_copy_copy_str(t.p(), func, c": no conversion".as_ptr());
            t.live()
        }));
        return rt::nothing();
    }
}

// as_integer

#[inline]
pub unsafe fn as_integer_helper<T: Copy, U: Copy, V: Copy, V_2: Copy>(
    func: *const string,
    str_: *const basic_string<T, U, V>,
    idx: *mut usize,
    base: i32,
    f: Option<unsafe fn(*const T, *mut *mut T, i32) -> V_2>,
) -> V_2
where
    basic_string<T, U, V>: IsLong + GetShortPointer<T>,
{
    let mut ptr: *mut T = std::ptr::null_mut::<T>();
    let p: *const T = basic_string::<T, U, V>::c_str(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V_2 = rt::known(f)(p, &raw mut ptr, base);
    swap_mut::<i32>(__errno_location(), &raw mut errno_save);
    if errno_save == 34 {
        throw_from_string_out_of_range(func);
    }
    if ptr as *const T == p {
        throw_from_string_invalid_arg(func);
    }
    if !idx.is_null() {
        *idx = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

#[inline]
pub unsafe fn as_integer_helper_string<V: Copy>(
    func: *const string,
    str_: *const string,
    idx: *mut usize,
    base: i32,
    f: Option<unsafe fn(*const i8, *mut *mut i8, i32) -> V>,
) -> V {
    let mut ptr: *mut i8 = std::ptr::null_mut::<i8>();
    let p: *const i8 = string::c_str(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V = rt::known(f)(p, &raw mut ptr, base);
    swap_mut::<i32>(__errno_location(), &raw mut errno_save);
    if errno_save == 34 {
        rt::ok!(throw_from_string_out_of_range(func));
    }
    if ptr as *const i8 == p {
        rt::ok!(throw_from_string_invalid_arg(func));
    }
    if !idx.is_null() {
        *idx = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

/// string
#[inline]
pub unsafe fn as_integer(func: *const string, s: *const string, idx: *mut usize, base: i32) -> i32 {
    // Use long as no Standard string to integer exists.
    let r: isize = rt::ok!(as_integer_helper_string::<isize>(func, s, idx, base, Some(strtol_plain)));
    if r < i32::MIN as isize || (i32::MAX as isize) < r {
        rt::ok!(throw_from_string_out_of_range(func));
    }
    r as i32
}

#[inline]
pub unsafe fn as_integer_isize(func: *const string, s: *const string, idx: *mut usize, base: i32) -> isize {
    as_integer_helper_string::<isize>(func, s, idx, base, Some(strtol_plain))
}

#[inline]
pub unsafe fn as_integer_usize(func: *const string, s: *const string, idx: *mut usize, base: i32) -> usize {
    as_integer_helper::<i8, CharTraitsI8, BasicStringShortI8, usize>(func, s, idx, base, Some(strtoul_plain))
}

#[inline]
pub unsafe fn as_integer_i64(func: *const string, s: *const string, idx: *mut usize, base: i32) -> i64 {
    as_integer_helper::<i8, CharTraitsI8, BasicStringShortI8, i64>(func, s, idx, base, Some(strtoll_plain))
}

#[inline]
pub unsafe fn as_integer_u64(func: *const string, s: *const string, idx: *mut usize, base: i32) -> u64 {
    rt::ok!(as_integer_helper_string::<u64>(func, s, idx, base, Some(strtoull_plain)))
}

/// wstring
#[inline]
pub unsafe fn as_integer_wstring(func: *const string, s: *const wstring, idx: *mut usize, base: i32) -> i32 {
    // Use long as no Stantard string to integer exists.
    let r: isize = as_integer_helper::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, isize>(
        func,
        s,
        idx,
        base,
        Some(wcstol_plain),
    );
    if r < i32::MIN as isize || (i32::MAX as isize) < r {
        throw_from_string_out_of_range(func);
    }
    r as i32
}

#[inline]
pub unsafe fn as_integer_wstring_isize(func: *const string, s: *const wstring, idx: *mut usize, base: i32) -> isize {
    as_integer_helper::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, isize>(
        func,
        s,
        idx,
        base,
        Some(wcstol_plain),
    )
}

#[inline]
pub unsafe fn as_integer_wstring_usize(func: *const string, s: *const wstring, idx: *mut usize, base: i32) -> usize {
    as_integer_helper::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, usize>(
        func,
        s,
        idx,
        base,
        Some(wcstoul_plain),
    )
}

#[inline]
pub unsafe fn as_integer_wstring_i64(func: *const string, s: *const wstring, idx: *mut usize, base: i32) -> i64 {
    as_integer_helper::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, i64>(
        func,
        s,
        idx,
        base,
        Some(wcstoll_plain),
    )
}

#[inline]
pub unsafe fn as_integer_wstring_u64(func: *const string, s: *const wstring, idx: *mut usize, base: i32) -> u64 {
    as_integer_helper::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, u64>(
        func,
        s,
        idx,
        base,
        Some(wcstoull_plain),
    )
}

// as_float

#[inline]
pub unsafe fn as_float_helper_f64(
    func: *const string,
    str_: *const string,
    idx: *mut usize,
    f: Option<unsafe fn(*const i8, *mut *mut i8) -> f64>,
) -> f64 {
    let mut ptr: *mut i8 = std::ptr::null_mut::<i8>();
    let p: *const i8 = string::c_str(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: f64 = rt::known(f)(p, &raw mut ptr);
    swap_mut::<i32>(__errno_location(), &raw mut errno_save);
    if errno_save == 34 {
        rt::ok!(throw_from_string_out_of_range(func));
    }
    if ptr as *const i8 == p {
        throw_from_string_invalid_arg(func);
    }
    if !idx.is_null() {
        *idx = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

#[inline]
pub unsafe fn as_float_helper<T: Copy, U: Copy, V: Copy, V_2: Copy>(
    func: *const string,
    str_: *const basic_string<T, U, V>,
    idx: *mut usize,
    f: Option<unsafe fn(*const T, *mut *mut T) -> V_2>,
) -> V_2
where
    basic_string<T, U, V>: IsLong + GetShortPointer<T>,
{
    let mut ptr: *mut T = std::ptr::null_mut::<T>();
    let p: *const T = basic_string::<T, U, V>::c_str(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V_2 = rt::known(f)(p, &raw mut ptr);
    swap_mut::<i32>(__errno_location(), &raw mut errno_save);
    if errno_save == 34 {
        throw_from_string_out_of_range(func);
    }
    if ptr as *const T == p {
        throw_from_string_invalid_arg(func);
    }
    if !idx.is_null() {
        *idx = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

#[inline]
pub unsafe fn as_float(func: *const string, s: *const string, idx: *mut usize) -> f32 {
    as_float_helper::<i8, CharTraitsI8, BasicStringShortI8, f32>(func, s, idx, Some(strtof_plain))
}

#[inline]
pub unsafe fn as_float_f64(func: *const string, s: *const string, idx: *mut usize) -> f64 {
    rt::ok!(as_float_helper_f64(func, s, idx, Some(strtod_plain)))
}

#[inline]
pub unsafe fn as_float_rtf80(func: *const string, s: *const string, idx: *mut usize) -> rt::f80 {
    as_float_helper::<i8, CharTraitsI8, BasicStringShortI8, rt::f80>(func, s, idx, Some(strtold_plain))
}

#[inline]
pub unsafe fn as_float_wstring(func: *const string, s: *const wstring, idx: *mut usize) -> f32 {
    as_float_helper::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, f32>(
        func,
        s,
        idx,
        Some(wcstof_plain),
    )
}

#[inline]
pub unsafe fn as_float_wstring_f64(func: *const string, s: *const wstring, idx: *mut usize) -> f64 {
    as_float_helper::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, f64>(
        func,
        s,
        idx,
        Some(wcstod_plain),
    )
}

#[inline]
pub unsafe fn as_float_wstring_rtf80(func: *const string, s: *const wstring, idx: *mut usize) -> rt::f80 {
    as_float_helper::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, rt::f80>(
        func,
        s,
        idx,
        Some(wcstold_plain),
    )
}

pub unsafe fn stoi(str_: *const string, idx: *mut usize, base: i32) -> i32 {
    rt::ok!(as_integer(&rt::scoped(string::with_s(c"stoi".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx, base))
}

pub unsafe fn stol(str_: *const string, idx: *mut usize, base: i32) -> isize {
    as_integer_isize(&rt::scoped(string::with_s(c"stol".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx, base)
}

pub unsafe fn stoul(str_: *const string, idx: *mut usize, base: i32) -> usize {
    as_integer_usize(&rt::scoped(string::with_s(c"stoul".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx, base)
}

pub unsafe fn stoll(str_: *const string, idx: *mut usize, base: i32) -> i64 {
    as_integer_i64(&rt::scoped(string::with_s(c"stoll".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx, base)
}

pub unsafe fn stoull(str_: *const string, idx: *mut usize, base: i32) -> u64 {
    rt::ok!(as_integer_u64(
        &rt::scoped(string::with_s(c"stoull".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        str_,
        idx,
        base
    ))
}

pub unsafe fn stof(str_: *const string, idx: *mut usize) -> f32 {
    as_float(&rt::scoped(string::with_s(c"stof".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx)
}

pub unsafe fn stod(str_: *const string, idx: *mut usize) -> f64 {
    rt::ok!(as_float_f64(&rt::scoped(string::with_s(c"stod".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx))
}

pub unsafe fn stold(str_: *const string, idx: *mut usize) -> rt::f80 {
    as_float_rtf80(&rt::scoped(string::with_s(c"stold".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx)
}

pub unsafe fn stoi_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> i32 {
    as_integer_wstring(&rt::scoped(string::with_s(c"stoi".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx, base)
}

pub unsafe fn stol_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> isize {
    as_integer_wstring_isize(
        &rt::scoped(string::with_s(c"stol".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoul_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> usize {
    as_integer_wstring_usize(
        &rt::scoped(string::with_s(c"stoul".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoll_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> i64 {
    as_integer_wstring_i64(
        &rt::scoped(string::with_s(c"stoll".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoull_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> u64 {
    as_integer_wstring_u64(
        &rt::scoped(string::with_s(c"stoull".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        str_,
        idx,
        base,
    )
}

pub unsafe fn stof_wstring(str_: *const wstring, idx: *mut usize) -> f32 {
    as_float_wstring(&rt::scoped(string::with_s(c"stof".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx)
}

pub unsafe fn stod_wstring(str_: *const wstring, idx: *mut usize) -> f64 {
    as_float_wstring_f64(&rt::scoped(string::with_s(c"stod".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx)
}

pub unsafe fn stold_wstring(str_: *const wstring, idx: *mut usize) -> rt::f80 {
    as_float_wstring_rtf80(&rt::scoped(string::with_s(c"stold".as_ptr(), rt::zeroed!(allocator<i8>))).0, str_, idx)
}

// to_string

// as_string

#[inline]
pub unsafe fn as_string<T: Copy, U: Copy, V: Copy>(
    ret: *mut basic_string<T, U, V>,
    sprintf_like: Option<unsafe fn(*mut T, usize, *const T, rt::Varargs) -> i32>,
    s: *mut basic_string<T, U, V>,
    fmt: *const T,
    a: f64,
) where
    basic_string<T, U, V>: IsLong + GetShortSize + GetShortPointer_2<T> + Resize,
{
    let mut available: usize = basic_string::<T, U, V>::size(s);
    loop {
        let status: i32 = rt::known(sprintf_like)(
            basic_string::<T, U, V>::index_mut(s, 0),
            available.wrapping_add(1),
            fmt,
            rt::va!(a),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                <basic_string<T, U, V> as Resize>::resize(s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        <basic_string<T, U, V> as Resize>::resize(s, available);
    }
    *ret = basic_string::<T, U, V>::new_move(s);
}

#[inline]
pub unsafe fn as_string_f32<T: Copy, U: Copy, V: Copy>(
    ret: *mut basic_string<T, U, V>,
    sprintf_like: Option<unsafe fn(*mut T, usize, *const T, rt::Varargs) -> i32>,
    s: *mut basic_string<T, U, V>,
    fmt: *const T,
    a: f32,
) where
    basic_string<T, U, V>: IsLong + GetShortSize + GetShortPointer_2<T> + Resize,
{
    let mut available: usize = basic_string::<T, U, V>::size(s);
    loop {
        let status: i32 = rt::known(sprintf_like)(
            basic_string::<T, U, V>::index_mut(s, 0),
            available.wrapping_add(1),
            fmt,
            rt::va!(a as f64),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                <basic_string<T, U, V> as Resize>::resize(s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        <basic_string<T, U, V> as Resize>::resize(s, available);
    }
    *ret = basic_string::<T, U, V>::new_move(s);
}

#[inline]
pub unsafe fn as_string_rtf80<T: Copy, U: Copy, V: Copy>(
    ret: *mut basic_string<T, U, V>,
    sprintf_like: Option<unsafe fn(*mut T, usize, *const T, rt::Varargs) -> i32>,
    s: *mut basic_string<T, U, V>,
    fmt: *const T,
    a: rt::f80,
) where
    basic_string<T, U, V>: IsLong + GetShortSize + GetShortPointer_2<T> + Resize,
{
    let mut available: usize = basic_string::<T, U, V>::size(s);
    loop {
        let status: i32 = rt::known(sprintf_like)(
            basic_string::<T, U, V>::index_mut(s, 0),
            available.wrapping_add(1),
            fmt,
            rt::va!(rt::gap::<u64>(
                "argument of a variadic function: long double, third_party/libc++/src/src/string.cpp:283"
            )),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                <basic_string<T, U, V> as Resize>::resize(s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        <basic_string<T, U, V> as Resize>::resize(s, available);
    }
    *ret = basic_string::<T, U, V>::new_move(s);
}

pub trait Resize: Sized {
    unsafe fn resize(this: *mut Self, __n: usize);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialStringString {
    pub _empty: u8,
}

impl InitialStringString {
    #[inline]
    pub unsafe fn call(ret: *mut string, this: Self) {
        *ret = string::new();
        let _s = rt::guard(ret);
        string::resize(ret, string::capacity::<{ string::MIN_CAP }>(ret));
        core::mem::forget(_s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialStringWstring {
    pub _empty: u8,
}

impl InitialStringWstring {
    #[inline]
    pub unsafe fn call(ret: *mut wstring, this: Self) {
        *ret = wstring::with_n(20, 0, rt::zeroed!(allocator<i32>));
        let _s = rt::guard(ret);
        wstring::resize(ret, wstring::capacity::<{ wstring::MIN_CAP }>(ret));
        core::mem::forget(_s);
    }
}

#[inline]
pub unsafe fn get_swprintf() -> Option<unsafe fn(*mut i32, usize, *const i32, rt::Varargs) -> i32> {
    Some(swprintf_plain)
}

pub unsafe fn i_to_string<T: Copy, U: Copy, V: Copy, V_2: Copy, const N: usize, const M: usize>(
    ret: *mut basic_string<T, U, V>,
    v: V_2,
) where
    *mut i8: ToChars<V_2>,
    basic_string<T, U, V>: New<*mut i8, T, ()>,
{
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = N + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; M]);
    let res: to_chars_result = <*mut i8 as ToChars<V_2>>::to_chars(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    *ret = <basic_string<T, U, V> as New<*mut i8, T, ()>>::new(buf as *mut i8, res.ptr, rt::zeroed::<allocator<T>>());
}

pub trait ToChars<_Tp>: Sized {
    unsafe fn to_chars(__first: *mut i8, __last: *mut i8, __value: _Tp) -> to_chars_result;
}

pub trait New<_InputIterator, _CharT, T>: Sized {
    unsafe fn new(__first: _InputIterator, __last: _InputIterator, __a: allocator<_CharT>) -> Self;
}

pub unsafe fn to_string(ret: *mut string, val: i32) {
    i_to_string::<i8, CharTraitsI8, BasicStringShortI8, i32, 9, 11>(ret, val);
}

pub unsafe fn to_string_isize(ret: *mut string, val: isize) {
    i_to_string::<i8, CharTraitsI8, BasicStringShortI8, isize, 18, 20>(ret, val);
}

pub unsafe fn to_string_i64(ret: *mut string, val: i64) {
    i_to_string::<i8, CharTraitsI8, BasicStringShortI8, i64, 18, 20>(ret, val);
}

pub unsafe fn to_string_u32(ret: *mut string, val: u32) {
    i_to_string::<i8, CharTraitsI8, BasicStringShortI8, u32, 9, 11>(ret, val);
}

pub unsafe fn to_string_usize(ret: *mut string, val: usize) {
    i_to_string::<i8, CharTraitsI8, BasicStringShortI8, usize, 19, 21>(ret, val);
}

pub unsafe fn to_string_u64(ret: *mut string, val: u64) {
    i_to_string::<i8, CharTraitsI8, BasicStringShortI8, u64, 19, 21>(ret, val);
}

pub unsafe fn to_wstring(ret: *mut wstring, val: i32) {
    i_to_string::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, i32, 9, 11>(ret, val);
}

pub unsafe fn to_wstring_isize(ret: *mut wstring, val: isize) {
    i_to_string::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, isize, 18, 20>(ret, val);
}

pub unsafe fn to_wstring_i64(ret: *mut wstring, val: i64) {
    i_to_string::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, i64, 18, 20>(ret, val);
}

pub unsafe fn to_wstring_u32(ret: *mut wstring, val: u32) {
    i_to_string::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, u32, 9, 11>(ret, val);
}

pub unsafe fn to_wstring_usize(ret: *mut wstring, val: usize) {
    i_to_string::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, usize, 19, 21>(ret, val);
}

pub unsafe fn to_wstring_u64(ret: *mut wstring, val: u64) {
    i_to_string::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>, u64, 19, 21>(ret, val);
}

pub unsafe fn to_string_f32(ret: *mut string, val: f32) {
    {
        rt::temp!(t, string);
        as_string_f32::<i8, CharTraitsI8, BasicStringShortI8>(
            ret,
            Some(snprintf_plain),
            {
                InitialStringString::call(t.p(), rt::zeroed!(InitialStringString));
                t.live()
            },
            c"%f".as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_string_f64(ret: *mut string, val: f64) {
    {
        rt::temp!(t, string);
        as_string::<i8, CharTraitsI8, BasicStringShortI8>(
            ret,
            Some(snprintf_plain),
            {
                InitialStringString::call(t.p(), rt::zeroed!(InitialStringString));
                t.live()
            },
            c"%f".as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_string_rtf80(ret: *mut string, val: rt::f80) {
    {
        rt::temp!(t, string);
        as_string_rtf80::<i8, CharTraitsI8, BasicStringShortI8>(
            ret,
            Some(snprintf_plain),
            {
                InitialStringString::call(t.p(), rt::zeroed!(InitialStringString));
                t.live()
            },
            c"%Lf".as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_wstring_f32(ret: *mut wstring, val: f32) {
    {
        rt::temp!(t, wstring);
        as_string_f32::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>>(
            ret,
            get_swprintf(),
            {
                InitialStringWstring::call(t.p(), rt::zeroed!(InitialStringWstring));
                t.live()
            },
            (const { &[37, 102, 0i32] }).as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_wstring_f64(ret: *mut wstring, val: f64) {
    {
        rt::temp!(t, wstring);
        as_string::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>>(
            ret,
            get_swprintf(),
            {
                InitialStringWstring::call(t.p(), rt::zeroed!(InitialStringWstring));
                t.live()
            },
            (const { &[37, 102, 0i32] }).as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_wstring_rtf80(ret: *mut wstring, val: rt::f80) {
    {
        rt::temp!(t, wstring);
        as_string_rtf80::<i32, CharTraitsI32, basic_string_short<i32, CharTraitsI32, 5, 3>>(
            ret,
            get_swprintf(),
            {
                InitialStringWstring::call(t.p(), rt::zeroed!(InitialStringWstring));
                t.live()
            },
            (const { &[37, 76, 102, 0i32] }).as_ptr(),
            val,
        );
    }
}
