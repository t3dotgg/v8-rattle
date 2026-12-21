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
    GetShortPointer, GetShortPointer_2, GetShortSize, IsLong, add_string_copy, basic_string, string, wstring,
};
use crate::lib::utility::swap_mut;
use crate::lib::wchar::{
    swprintf_plain, wcstod_plain, wcstof_plain, wcstol_plain, wcstold_plain, wcstoll_plain, wcstoul_plain,
    wcstoull_plain,
};
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn throw_from_string_out_of_range(func: Ptr<string>) {
    rt::temp!(t, string);
    {
        __throw_out_of_range(
            ({
                add_string_copy(t.p(), func, c": out of range".p());
                t.live()
            })
            .c_str(),
        );
        return rt::nothing();
    }
}

#[inline]
pub unsafe fn throw_from_string_invalid_arg(func: Ptr<string>) {
    rt::temp!(t, string);
    {
        __throw_invalid_argument(
            ({
                add_string_copy(t.p(), func, c": no conversion".p());
                t.live()
            })
            .c_str(),
        );
        return rt::nothing();
    }
}

// as_integer

#[inline]
pub unsafe fn as_integer_helper<V_2: Copy, T: Copy, U: Copy, V: Copy>(
    func: Ptr<string>,
    str_: Ptr<basic_string<T, U, V>>,
    idx: Ptr<usize>,
    base: i32,
    f: Option<unsafe fn(*const T, *mut Ptr<T>, i32) -> V_2>,
) -> V_2
where
    basic_string<T, U, V>: IsLong + GetShortPointer<T>,
{
    let mut ptr: Ptr<T> = Ptr::null();
    let p: Ptr<T> = str_.c_str();
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V_2 = rt::known(f)(p.raw(), ptr.p().raw(), base);
    swap_mut(Ptr::new(__errno_location()), errno_save.p());
    if errno_save == 34 {
        throw_from_string_out_of_range(func);
    }
    if ptr == p {
        throw_from_string_invalid_arg(func);
    }
    if !idx.is_null() {
        *idx.m() = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

#[inline]
pub unsafe fn as_integer_helper_string<V: Copy>(
    func: Ptr<string>,
    str_: Ptr<string>,
    idx: Ptr<usize>,
    base: i32,
    f: Option<unsafe fn(*const i8, *mut Ptr<i8>, i32) -> V>,
) -> V {
    let mut ptr: Ptr<i8> = Ptr::null();
    let p: Ptr<i8> = str_.c_str();
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V = rt::known(f)(p.raw(), ptr.p().raw(), base);
    swap_mut(Ptr::new(__errno_location()), errno_save.p());
    if errno_save == 34 {
        rt::ok!(throw_from_string_out_of_range(func));
    }
    if ptr == p {
        rt::ok!(throw_from_string_invalid_arg(func));
    }
    if !idx.is_null() {
        *idx.m() = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

/// string
#[inline]
pub unsafe fn as_integer(func: Ptr<string>, s: Ptr<string>, idx: Ptr<usize>, base: i32) -> i32 {
    // Use long as no Standard string to integer exists.
    let r: isize = rt::ok!(as_integer_helper_string::<isize>(func, s, idx, base, Some(strtol_plain)));
    if r < i32::MIN as isize || (i32::MAX as isize) < r {
        rt::ok!(throw_from_string_out_of_range(func));
    }
    r as i32
}

#[inline]
pub unsafe fn as_integer_isize(func: Ptr<string>, s: Ptr<string>, idx: Ptr<usize>, base: i32) -> isize {
    as_integer_helper_string(func, s, idx, base, Some(strtol_plain))
}

#[inline]
pub unsafe fn as_integer_usize(func: Ptr<string>, s: Ptr<string>, idx: Ptr<usize>, base: i32) -> usize {
    as_integer_helper(func, s, idx, base, Some(strtoul_plain))
}

#[inline]
pub unsafe fn as_integer_i64(func: Ptr<string>, s: Ptr<string>, idx: Ptr<usize>, base: i32) -> i64 {
    as_integer_helper(func, s, idx, base, Some(strtoll_plain))
}

#[inline]
pub unsafe fn as_integer_u64(func: Ptr<string>, s: Ptr<string>, idx: Ptr<usize>, base: i32) -> u64 {
    rt::ok!(as_integer_helper_string::<u64>(func, s, idx, base, Some(strtoull_plain)))
}

/// wstring
#[inline]
pub unsafe fn as_integer_wstring(func: Ptr<string>, s: Ptr<wstring>, idx: Ptr<usize>, base: i32) -> i32 {
    // Use long as no Stantard string to integer exists.
    let r: isize = as_integer_helper::<isize, _, _, _>(func, s, idx, base, Some(wcstol_plain));
    if r < i32::MIN as isize || (i32::MAX as isize) < r {
        throw_from_string_out_of_range(func);
    }
    r as i32
}

#[inline]
pub unsafe fn as_integer_wstring_isize(func: Ptr<string>, s: Ptr<wstring>, idx: Ptr<usize>, base: i32) -> isize {
    as_integer_helper(func, s, idx, base, Some(wcstol_plain))
}

#[inline]
pub unsafe fn as_integer_wstring_usize(func: Ptr<string>, s: Ptr<wstring>, idx: Ptr<usize>, base: i32) -> usize {
    as_integer_helper(func, s, idx, base, Some(wcstoul_plain))
}

#[inline]
pub unsafe fn as_integer_wstring_i64(func: Ptr<string>, s: Ptr<wstring>, idx: Ptr<usize>, base: i32) -> i64 {
    as_integer_helper(func, s, idx, base, Some(wcstoll_plain))
}

#[inline]
pub unsafe fn as_integer_wstring_u64(func: Ptr<string>, s: Ptr<wstring>, idx: Ptr<usize>, base: i32) -> u64 {
    as_integer_helper(func, s, idx, base, Some(wcstoull_plain))
}

// as_float

#[inline]
pub unsafe fn as_float_helper_f64(
    func: Ptr<string>,
    str_: Ptr<string>,
    idx: Ptr<usize>,
    f: Option<unsafe fn(*const i8, *mut Ptr<i8>) -> f64>,
) -> f64 {
    let mut ptr: Ptr<i8> = Ptr::null();
    let p: Ptr<i8> = str_.c_str();
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: f64 = rt::known(f)(p.raw(), ptr.p().raw());
    swap_mut(Ptr::new(__errno_location()), errno_save.p());
    if errno_save == 34 {
        rt::ok!(throw_from_string_out_of_range(func));
    }
    if ptr == p {
        throw_from_string_invalid_arg(func);
    }
    if !idx.is_null() {
        *idx.m() = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

#[inline]
pub unsafe fn as_float_helper<V_2: Copy, T: Copy, U: Copy, V: Copy>(
    func: Ptr<string>,
    str_: Ptr<basic_string<T, U, V>>,
    idx: Ptr<usize>,
    f: Option<unsafe fn(*const T, *mut Ptr<T>) -> V_2>,
) -> V_2
where
    basic_string<T, U, V>: IsLong + GetShortPointer<T>,
{
    let mut ptr: Ptr<T> = Ptr::null();
    let p: Ptr<T> = str_.c_str();
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V_2 = rt::known(f)(p.raw(), ptr.p().raw());
    swap_mut(Ptr::new(__errno_location()), errno_save.p());
    if errno_save == 34 {
        throw_from_string_out_of_range(func);
    }
    if ptr == p {
        throw_from_string_invalid_arg(func);
    }
    if !idx.is_null() {
        *idx.m() = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

#[inline]
pub unsafe fn as_float(func: Ptr<string>, s: Ptr<string>, idx: Ptr<usize>) -> f32 {
    as_float_helper(func, s, idx, Some(strtof_plain))
}

#[inline]
pub unsafe fn as_float_f64(func: Ptr<string>, s: Ptr<string>, idx: Ptr<usize>) -> f64 {
    rt::ok!(as_float_helper_f64(func, s, idx, Some(strtod_plain)))
}

#[inline]
pub unsafe fn as_float_rtf80(func: Ptr<string>, s: Ptr<string>, idx: Ptr<usize>) -> rt::f80 {
    as_float_helper(func, s, idx, Some(strtold_plain))
}

#[inline]
pub unsafe fn as_float_wstring(func: Ptr<string>, s: Ptr<wstring>, idx: Ptr<usize>) -> f32 {
    as_float_helper(func, s, idx, Some(wcstof_plain))
}

#[inline]
pub unsafe fn as_float_wstring_f64(func: Ptr<string>, s: Ptr<wstring>, idx: Ptr<usize>) -> f64 {
    as_float_helper(func, s, idx, Some(wcstod_plain))
}

#[inline]
pub unsafe fn as_float_wstring_rtf80(func: Ptr<string>, s: Ptr<wstring>, idx: Ptr<usize>) -> rt::f80 {
    as_float_helper(func, s, idx, Some(wcstold_plain))
}

pub unsafe fn stoi(str_: *const string, idx: *mut usize, base: i32) -> i32 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    rt::ok!(as_integer(
        Ptr::to(&mut rt::scoped(string::with_value(c"stoi".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base
    ))
}

pub unsafe fn stol(str_: *const string, idx: *mut usize, base: i32) -> isize {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_integer_isize(
        Ptr::to(&mut rt::scoped(string::with_value(c"stol".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoul(str_: *const string, idx: *mut usize, base: i32) -> usize {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_integer_usize(
        Ptr::to(&mut rt::scoped(string::with_value(c"stoul".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoll(str_: *const string, idx: *mut usize, base: i32) -> i64 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_integer_i64(
        Ptr::to(&mut rt::scoped(string::with_value(c"stoll".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoull(str_: *const string, idx: *mut usize, base: i32) -> u64 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    rt::ok!(as_integer_u64(
        Ptr::to(&mut rt::scoped(string::with_value(c"stoull".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base
    ))
}

pub unsafe fn stof(str_: *const string, idx: *mut usize) -> f32 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_float(Ptr::to(&mut rt::scoped(string::with_value(c"stof".p(), rt::zeroed!(allocator<i8>))).0), str_, idx)
}

pub unsafe fn stod(str_: *const string, idx: *mut usize) -> f64 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    rt::ok!(as_float_f64(
        Ptr::to(&mut rt::scoped(string::with_value(c"stod".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx
    ))
}

pub unsafe fn stold(str_: *const string, idx: *mut usize) -> rt::f80 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_float_rtf80(Ptr::to(&mut rt::scoped(string::with_value(c"stold".p(), rt::zeroed!(allocator<i8>))).0), str_, idx)
}

pub unsafe fn stoi_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> i32 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_integer_wstring(
        Ptr::to(&mut rt::scoped(string::with_value(c"stoi".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base,
    )
}

pub unsafe fn stol_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> isize {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_integer_wstring_isize(
        Ptr::to(&mut rt::scoped(string::with_value(c"stol".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoul_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> usize {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_integer_wstring_usize(
        Ptr::to(&mut rt::scoped(string::with_value(c"stoul".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoll_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> i64 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_integer_wstring_i64(
        Ptr::to(&mut rt::scoped(string::with_value(c"stoll".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoull_wstring(str_: *const wstring, idx: *mut usize, base: i32) -> u64 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_integer_wstring_u64(
        Ptr::to(&mut rt::scoped(string::with_value(c"stoull".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
        base,
    )
}

pub unsafe fn stof_wstring(str_: *const wstring, idx: *mut usize) -> f32 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_float_wstring(Ptr::to(&mut rt::scoped(string::with_value(c"stof".p(), rt::zeroed!(allocator<i8>))).0), str_, idx)
}

pub unsafe fn stod_wstring(str_: *const wstring, idx: *mut usize) -> f64 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_float_wstring_f64(
        Ptr::to(&mut rt::scoped(string::with_value(c"stod".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
    )
}

pub unsafe fn stold_wstring(str_: *const wstring, idx: *mut usize) -> rt::f80 {
    let str_ = Ptr::new(str_);
    let idx = Ptr::new(idx);
    as_float_wstring_rtf80(
        Ptr::to(&mut rt::scoped(string::with_value(c"stold".p(), rt::zeroed!(allocator<i8>))).0),
        str_,
        idx,
    )
}

// to_string

// as_string

#[inline]
pub unsafe fn as_string<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<basic_string<T, U, V>>,
    sprintf_like: Option<unsafe fn(*mut T, usize, *const T, rt::Varargs) -> i32>,
    s: Ptr<basic_string<T, U, V>>,
    fmt: Ptr<T>,
    a: f64,
) where
    basic_string<T, U, V>: IsLong + GetShortSize + GetShortPointer_2<T> + Resize,
{
    let mut available: usize = s.size();
    loop {
        let status: i32 =
            rt::known(sprintf_like)(s.index_mut(0).raw(), available.wrapping_add(1), fmt.raw(), rt::va!(a));
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                <basic_string<T, U, V> as Resize>::resize(&s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        <basic_string<T, U, V> as Resize>::resize(&s, available);
    }
    *ret.m() = basic_string::<T, U, V>::new_move(s);
}

#[inline]
pub unsafe fn as_string_f32<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<basic_string<T, U, V>>,
    sprintf_like: Option<unsafe fn(*mut T, usize, *const T, rt::Varargs) -> i32>,
    s: Ptr<basic_string<T, U, V>>,
    fmt: Ptr<T>,
    a: f32,
) where
    basic_string<T, U, V>: IsLong + GetShortSize + GetShortPointer_2<T> + Resize,
{
    let mut available: usize = s.size();
    loop {
        let status: i32 =
            rt::known(sprintf_like)(s.index_mut(0).raw(), available.wrapping_add(1), fmt.raw(), rt::va!(a as f64));
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                <basic_string<T, U, V> as Resize>::resize(&s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        <basic_string<T, U, V> as Resize>::resize(&s, available);
    }
    *ret.m() = basic_string::<T, U, V>::new_move(s);
}

#[inline]
pub unsafe fn as_string_rtf80<T: Copy, U: Copy, V: Copy>(
    ret: Ptr<basic_string<T, U, V>>,
    sprintf_like: Option<unsafe fn(*mut T, usize, *const T, rt::Varargs) -> i32>,
    s: Ptr<basic_string<T, U, V>>,
    fmt: Ptr<T>,
    a: rt::f80,
) where
    basic_string<T, U, V>: IsLong + GetShortSize + GetShortPointer_2<T> + Resize,
{
    let mut available: usize = s.size();
    loop {
        let status: i32 = rt::known(sprintf_like)(
            s.index_mut(0).raw(),
            available.wrapping_add(1),
            fmt.raw(),
            rt::va!(rt::gap::<u64>(
                "argument of a variadic function: long double, third_party/libc++/src/src/string.cpp:283"
            )),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                <basic_string<T, U, V> as Resize>::resize(&s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        <basic_string<T, U, V> as Resize>::resize(&s, available);
    }
    *ret.m() = basic_string::<T, U, V>::new_move(s);
}

pub trait Resize: Sized {
    unsafe fn resize(&self, __n: usize);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InitialStringString {
    pub _empty: u8,
}

impl InitialStringString {
    #[inline]
    pub unsafe fn call(self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _s = rt::guard(ret);
        ret.resize(ret.capacity::<{ string::MIN_CAP }>());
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
    pub unsafe fn call(self, ret: Ptr<wstring>) {
        *ret.m() = wstring::with_n(20, 0, rt::zeroed!(allocator<i32>));
        let _s = rt::guard(ret);
        ret.resize(ret.capacity::<{ wstring::MIN_CAP }>());
        core::mem::forget(_s);
    }
}

#[inline]
pub unsafe fn get_swprintf() -> Option<unsafe fn(*mut i32, usize, *const i32, rt::Varargs) -> i32> {
    Some(swprintf_plain)
}

pub unsafe fn i_to_string<V: Copy, const N: usize, const M: usize>(ret: Ptr<string>, v: V)
where
    Ptr<i8>: ToChars<V>,
{
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = N + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; M]);
    let res: to_chars_result = <Ptr<i8> as ToChars<V>>::to_chars(buf.cast(), buf.cast::<i8>().add(bufsize), v);
    *ret.m() = string::with_first_i8::<Ptr<i8>>(buf.cast(), res.ptr, rt::zeroed!(allocator<i8>));
}

pub unsafe fn i_to_string_wstring<V: Copy, const N: usize, const M: usize>(ret: Ptr<wstring>, v: V)
where
    Ptr<i8>: ToChars<V>,
{
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = N + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; M]);
    let res: to_chars_result = <Ptr<i8> as ToChars<V>>::to_chars(buf.cast(), buf.cast::<i8>().add(bufsize), v);
    *ret.m() = wstring::with_first::<Ptr<i8>>(buf.cast(), res.ptr, rt::zeroed!(allocator<i32>));
}

pub trait ToChars<_Tp>: Sized {
    unsafe fn to_chars(__first: Ptr<i8>, __last: Ptr<i8>, __value: _Tp) -> to_chars_result;
}

pub unsafe fn to_string(ret: *mut string, val: i32) {
    let ret = Ptr::new(ret);
    i_to_string::<_, 9, 11>(ret, val);
}

pub unsafe fn to_string_isize(ret: *mut string, val: isize) {
    let ret = Ptr::new(ret);
    i_to_string::<_, 18, 20>(ret, val);
}

pub unsafe fn to_string_i64(ret: *mut string, val: i64) {
    let ret = Ptr::new(ret);
    i_to_string::<_, 18, 20>(ret, val);
}

pub unsafe fn to_string_u32(ret: *mut string, val: u32) {
    let ret = Ptr::new(ret);
    i_to_string::<_, 9, 11>(ret, val);
}

pub unsafe fn to_string_usize(ret: *mut string, val: usize) {
    let ret = Ptr::new(ret);
    i_to_string::<_, 19, 21>(ret, val);
}

pub unsafe fn to_string_u64(ret: *mut string, val: u64) {
    let ret = Ptr::new(ret);
    i_to_string::<_, 19, 21>(ret, val);
}

pub unsafe fn to_wstring(ret: *mut wstring, val: i32) {
    let ret = Ptr::new(ret);
    i_to_string_wstring::<_, 9, 11>(ret, val);
}

pub unsafe fn to_wstring_isize(ret: *mut wstring, val: isize) {
    let ret = Ptr::new(ret);
    i_to_string_wstring::<_, 18, 20>(ret, val);
}

pub unsafe fn to_wstring_i64(ret: *mut wstring, val: i64) {
    let ret = Ptr::new(ret);
    i_to_string_wstring::<_, 18, 20>(ret, val);
}

pub unsafe fn to_wstring_u32(ret: *mut wstring, val: u32) {
    let ret = Ptr::new(ret);
    i_to_string_wstring::<_, 9, 11>(ret, val);
}

pub unsafe fn to_wstring_usize(ret: *mut wstring, val: usize) {
    let ret = Ptr::new(ret);
    i_to_string_wstring::<_, 19, 21>(ret, val);
}

pub unsafe fn to_wstring_u64(ret: *mut wstring, val: u64) {
    let ret = Ptr::new(ret);
    i_to_string_wstring::<_, 19, 21>(ret, val);
}

pub unsafe fn to_string_f32(ret: *mut string, val: f32) {
    let ret = Ptr::new(ret);
    {
        rt::temp!(t, string);
        as_string_f32(
            ret,
            Some(snprintf_plain),
            {
                rt::zeroed!(InitialStringString).call(t.p());
                t.live()
            },
            c"%f".p(),
            val,
        );
    }
}

pub unsafe fn to_string_f64(ret: *mut string, val: f64) {
    let ret = Ptr::new(ret);
    {
        rt::temp!(t, string);
        as_string(
            ret,
            Some(snprintf_plain),
            {
                rt::zeroed!(InitialStringString).call(t.p());
                t.live()
            },
            c"%f".p(),
            val,
        );
    }
}

pub unsafe fn to_string_rtf80(ret: *mut string, val: rt::f80) {
    let ret = Ptr::new(ret);
    {
        rt::temp!(t, string);
        as_string_rtf80(
            ret,
            Some(snprintf_plain),
            {
                rt::zeroed!(InitialStringString).call(t.p());
                t.live()
            },
            c"%Lf".p(),
            val,
        );
    }
}

pub unsafe fn to_wstring_f32(ret: *mut wstring, val: f32) {
    let ret = Ptr::new(ret);
    {
        rt::temp!(t, wstring);
        as_string_f32(
            ret,
            get_swprintf(),
            {
                rt::zeroed!(InitialStringWstring).call(t.p());
                t.live()
            },
            Ptr::new((const { &[37, 102, 0i32] }).as_ptr()),
            val,
        );
    }
}

pub unsafe fn to_wstring_f64(ret: *mut wstring, val: f64) {
    let ret = Ptr::new(ret);
    {
        rt::temp!(t, wstring);
        as_string(
            ret,
            get_swprintf(),
            {
                rt::zeroed!(InitialStringWstring).call(t.p());
                t.live()
            },
            Ptr::new((const { &[37, 102, 0i32] }).as_ptr()),
            val,
        );
    }
}

pub unsafe fn to_wstring_rtf80(ret: *mut wstring, val: rt::f80) {
    let ret = Ptr::new(ret);
    {
        rt::temp!(t, wstring);
        as_string_rtf80(
            ret,
            get_swprintf(),
            {
                rt::zeroed!(InitialStringWstring).call(t.p());
                t.live()
            },
            Ptr::new((const { &[37, 76, 102, 0i32] }).as_ptr()),
            val,
        );
    }
}
