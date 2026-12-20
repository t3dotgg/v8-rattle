//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/src/string.cpp

use crate::copies::lib::__charconv::to_chars_integral::{
    to_chars_i32_0, to_chars_i64_0, to_chars_isize_0, to_chars_u32_0, to_chars_u64_0, to_chars_usize_0,
};
use crate::imports::__errno_location;
use crate::lib::__charconv::to_chars_result::to_chars_result;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::stdexcept::{__Cr___throw_out_of_range_i8_ptr_10fbe, __throw_invalid_argument};
use crate::lib::stdio::snprintf_plain;
use crate::lib::stdlib::{
    strtod_plain, strtof_plain, strtol_plain, strtold_plain, strtoll_plain, strtoul_plain, strtoull_plain,
};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690, wstring};
use crate::lib::wchar::{
    swprintf_plain, wcstod_plain, wcstof_plain, wcstol_plain, wcstold_plain, wcstoll_plain, wcstoul_plain,
    wcstoull_plain,
};

#[inline]
pub unsafe fn throw_from_string_out_of_range(func: *const basic_string<i8>) {
    rt::temp!(t_1, basic_string<i8>);
    {
        __Cr___throw_out_of_range_i8_ptr_10fbe(<basic_string<i8>>::__Cr_c_str_const_e0295({
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), func, c": out of range".as_ptr());
            t_1.live()
        }));
        return rt::nothing();
    }
}

#[inline]
pub unsafe fn throw_from_string_invalid_arg(func: *const basic_string<i8>) {
    rt::temp!(t_1, basic_string<i8>);
    {
        __throw_invalid_argument(<basic_string<i8>>::__Cr_c_str_const_e0295({
            op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(t_1.p(), func, c": no conversion".as_ptr());
            t_1.live()
        }));
        return rt::nothing();
    }
}

// as_integer

#[inline]
pub unsafe fn local_as_integer_helper_string_ref_string_ref_usize_ptr_i32_fn_93_29b99<V: Copy>(
    func: *const basic_string<i8>,
    str_: *const basic_string<i8>,
    idx: *mut usize,
    base: i32,
    f: Option<unsafe fn(*const i8, *mut *mut i8, i32) -> V>,
) -> V {
    let mut ptr: *mut i8 = std::ptr::null_mut::<i8>();
    let p: *const i8 = <basic_string<i8>>::__Cr_c_str_const_e0295(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V = rt::known(f)(p, &raw mut ptr, base);
    __Cr_swap_T_T_41_4e003::<i32>(__errno_location(), &raw mut errno_save);
    if errno_save == 34 {
        throw_from_string_out_of_range(func);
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
pub unsafe fn as_integer_helper_wstring_ref<V: Copy>(
    func: *const basic_string<i8>,
    str_: *const wstring,
    idx: *mut usize,
    base: i32,
    f: Option<unsafe fn(*const i32, *mut *mut i32, i32) -> V>,
) -> V {
    let mut ptr: *mut i32 = std::ptr::null_mut::<i32>();
    let p: *const i32 = wstring::__Cr_c_str_const_a6209(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V = rt::known(f)(p, &raw mut ptr, base);
    __Cr_swap_T_T_41_4e003::<i32>(__errno_location(), &raw mut errno_save);
    if errno_save == 34 {
        throw_from_string_out_of_range(func);
    }
    if ptr as *const i32 == p {
        throw_from_string_invalid_arg(func);
    }
    if !idx.is_null() {
        *idx = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

#[inline]
pub unsafe fn local_as_integer_helper_string_ref_string_ref_usize_ptr_i32_fn_93_5ca09<V: Copy>(
    func: *const basic_string<i8>,
    str_: *const basic_string<i8>,
    idx: *mut usize,
    base: i32,
    f: Option<unsafe fn(*const i8, *mut *mut i8, i32) -> V>,
) -> V {
    let mut ptr: *mut i8 = std::ptr::null_mut::<i8>();
    let p: *const i8 = <basic_string<i8>>::__Cr_c_str_const_e0295(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V = rt::known(f)(p, &raw mut ptr, base);
    __Cr_swap_T_T_41_4e003::<i32>(__errno_location(), &raw mut errno_save);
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
pub unsafe fn as_integer_i32_string(
    func: *const basic_string<i8>,
    s: *const basic_string<i8>,
    idx: *mut usize,
    base: i32,
) -> i32 {
    // Use long as no Standard string to integer exists.
    let r: isize = rt::ok!(local_as_integer_helper_string_ref_string_ref_usize_ptr_i32_fn_93_5ca09::<isize>(
        func,
        s,
        idx,
        base,
        Some(strtol_plain)
    ));
    if r < i32::MIN as isize || (i32::MAX as isize) < r {
        rt::ok!(throw_from_string_out_of_range(func));
    }
    r as i32
}

#[inline]
pub unsafe fn as_integer_isize_string(
    func: *const basic_string<i8>,
    s: *const basic_string<i8>,
    idx: *mut usize,
    base: i32,
) -> isize {
    local_as_integer_helper_string_ref_string_ref_usize_ptr_i32_fn_93_5ca09::<isize>(
        func,
        s,
        idx,
        base,
        Some(strtol_plain),
    )
}

#[inline]
pub unsafe fn as_integer_usize_string(
    func: *const basic_string<i8>,
    s: *const basic_string<i8>,
    idx: *mut usize,
    base: i32,
) -> usize {
    local_as_integer_helper_string_ref_string_ref_usize_ptr_i32_fn_93_29b99::<usize>(
        func,
        s,
        idx,
        base,
        Some(strtoul_plain),
    )
}

#[inline]
pub unsafe fn as_integer_i64_string(
    func: *const basic_string<i8>,
    s: *const basic_string<i8>,
    idx: *mut usize,
    base: i32,
) -> i64 {
    local_as_integer_helper_string_ref_string_ref_usize_ptr_i32_fn_93_29b99::<i64>(
        func,
        s,
        idx,
        base,
        Some(strtoll_plain),
    )
}

#[inline]
pub unsafe fn as_integer_u64_string(
    func: *const basic_string<i8>,
    s: *const basic_string<i8>,
    idx: *mut usize,
    base: i32,
) -> u64 {
    rt::ok!(local_as_integer_helper_string_ref_string_ref_usize_ptr_i32_fn_93_5ca09::<u64>(
        func,
        s,
        idx,
        base,
        Some(strtoull_plain)
    ))
}

/// wstring
#[inline]
pub unsafe fn as_integer_i32_wstring(
    func: *const basic_string<i8>,
    s: *const wstring,
    idx: *mut usize,
    base: i32,
) -> i32 {
    // Use long as no Stantard string to integer exists.
    let r: isize = as_integer_helper_wstring_ref::<isize>(func, s, idx, base, Some(wcstol_plain));
    if r < i32::MIN as isize || (i32::MAX as isize) < r {
        throw_from_string_out_of_range(func);
    }
    r as i32
}

#[inline]
pub unsafe fn as_integer_isize_wstring(
    func: *const basic_string<i8>,
    s: *const wstring,
    idx: *mut usize,
    base: i32,
) -> isize {
    as_integer_helper_wstring_ref::<isize>(func, s, idx, base, Some(wcstol_plain))
}

#[inline]
pub unsafe fn as_integer_usize_wstring(
    func: *const basic_string<i8>,
    s: *const wstring,
    idx: *mut usize,
    base: i32,
) -> usize {
    as_integer_helper_wstring_ref::<usize>(func, s, idx, base, Some(wcstoul_plain))
}

#[inline]
pub unsafe fn as_integer_i64_wstring(
    func: *const basic_string<i8>,
    s: *const wstring,
    idx: *mut usize,
    base: i32,
) -> i64 {
    as_integer_helper_wstring_ref::<i64>(func, s, idx, base, Some(wcstoll_plain))
}

#[inline]
pub unsafe fn as_integer_u64_wstring(
    func: *const basic_string<i8>,
    s: *const wstring,
    idx: *mut usize,
    base: i32,
) -> u64 {
    as_integer_helper_wstring_ref::<u64>(func, s, idx, base, Some(wcstoull_plain))
}

// as_float

#[inline]
pub unsafe fn as_float_helper_f64_string_fn(
    func: *const basic_string<i8>,
    str_: *const basic_string<i8>,
    idx: *mut usize,
    f: Option<unsafe fn(*const i8, *mut *mut i8) -> f64>,
) -> f64 {
    let mut ptr: *mut i8 = std::ptr::null_mut::<i8>();
    let p: *const i8 = <basic_string<i8>>::__Cr_c_str_const_e0295(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: f64 = rt::known(f)(p, &raw mut ptr);
    __Cr_swap_T_T_41_4e003::<i32>(__errno_location(), &raw mut errno_save);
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
pub unsafe fn as_float_helper_wstring_ref<V: Copy>(
    func: *const basic_string<i8>,
    str_: *const wstring,
    idx: *mut usize,
    f: Option<unsafe fn(*const i32, *mut *mut i32) -> V>,
) -> V {
    let mut ptr: *mut i32 = std::ptr::null_mut::<i32>();
    let p: *const i32 = wstring::__Cr_c_str_const_a6209(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V = rt::known(f)(p, &raw mut ptr);
    __Cr_swap_T_T_41_4e003::<i32>(__errno_location(), &raw mut errno_save);
    if errno_save == 34 {
        throw_from_string_out_of_range(func);
    }
    if ptr as *const i32 == p {
        throw_from_string_invalid_arg(func);
    }
    if !idx.is_null() {
        *idx = rt::ptr_diff(ptr, p) as usize;
    }
    r
}

#[inline]
pub unsafe fn as_float_helper<V: Copy>(
    func: *const basic_string<i8>,
    str_: *const basic_string<i8>,
    idx: *mut usize,
    f: Option<unsafe fn(*const i8, *mut *mut i8) -> V>,
) -> V {
    let mut ptr: *mut i8 = std::ptr::null_mut::<i8>();
    let p: *const i8 = <basic_string<i8>>::__Cr_c_str_const_e0295(str_);
    let mut errno_save = *__errno_location();
    *__errno_location() = 0;
    let r: V = rt::known(f)(p, &raw mut ptr);
    __Cr_swap_T_T_41_4e003::<i32>(__errno_location(), &raw mut errno_save);
    if errno_save == 34 {
        throw_from_string_out_of_range(func);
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
pub unsafe fn as_float_f32_string(func: *const basic_string<i8>, s: *const basic_string<i8>, idx: *mut usize) -> f32 {
    as_float_helper::<f32>(func, s, idx, Some(strtof_plain))
}

#[inline]
pub unsafe fn as_float_f64_string(func: *const basic_string<i8>, s: *const basic_string<i8>, idx: *mut usize) -> f64 {
    rt::ok!(as_float_helper_f64_string_fn(func, s, idx, Some(strtod_plain)))
}

#[inline]
pub unsafe fn as_float_rtf80_string(
    func: *const basic_string<i8>,
    s: *const basic_string<i8>,
    idx: *mut usize,
) -> rt::f80 {
    as_float_helper::<rt::f80>(func, s, idx, Some(strtold_plain))
}

#[inline]
pub unsafe fn as_float_f32_wstring(func: *const basic_string<i8>, s: *const wstring, idx: *mut usize) -> f32 {
    as_float_helper_wstring_ref::<f32>(func, s, idx, Some(wcstof_plain))
}

#[inline]
pub unsafe fn as_float_f64_wstring(func: *const basic_string<i8>, s: *const wstring, idx: *mut usize) -> f64 {
    as_float_helper_wstring_ref::<f64>(func, s, idx, Some(wcstod_plain))
}

#[inline]
pub unsafe fn as_float_rtf80_wstring(func: *const basic_string<i8>, s: *const wstring, idx: *mut usize) -> rt::f80 {
    as_float_helper_wstring_ref::<rt::f80>(func, s, idx, Some(wcstold_plain))
}

pub unsafe fn stoi(str_: *const basic_string<i8>, idx: *mut usize, base: i32) -> i32 {
    rt::temp!(t_1, basic_string<i8>);
    rt::ok!(as_integer_i32_string(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stoi".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base
    ))
}

pub unsafe fn stol(str_: *const basic_string<i8>, idx: *mut usize, base: i32) -> isize {
    rt::temp!(t_1, basic_string<i8>);
    as_integer_isize_string(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stol".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoul(str_: *const basic_string<i8>, idx: *mut usize, base: i32) -> usize {
    rt::temp!(t_1, basic_string<i8>);
    as_integer_usize_string(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stoul".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoll(str_: *const basic_string<i8>, idx: *mut usize, base: i32) -> i64 {
    rt::temp!(t_1, basic_string<i8>);
    as_integer_i64_string(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stoll".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoull(str_: *const basic_string<i8>, idx: *mut usize, base: i32) -> u64 {
    rt::temp!(t_1, basic_string<i8>);
    rt::ok!(as_integer_u64_string(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stoull".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base
    ))
}

pub unsafe fn stof(str_: *const basic_string<i8>, idx: *mut usize) -> f32 {
    rt::temp!(t_1, basic_string<i8>);
    as_float_f32_string(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stof".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
    )
}

pub unsafe fn stod(str_: *const basic_string<i8>, idx: *mut usize) -> f64 {
    rt::temp!(t_1, basic_string<i8>);
    rt::ok!(as_float_f64_string(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stod".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx
    ))
}

pub unsafe fn stold(str_: *const basic_string<i8>, idx: *mut usize) -> rt::f80 {
    rt::temp!(t_1, basic_string<i8>);
    as_float_rtf80_string(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stold".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
    )
}

pub unsafe fn stoi_wstring_ref(str_: *const wstring, idx: *mut usize, base: i32) -> i32 {
    rt::temp!(t_1, basic_string<i8>);
    as_integer_i32_wstring(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stoi".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base,
    )
}

pub unsafe fn stol_wstring_ref(str_: *const wstring, idx: *mut usize, base: i32) -> isize {
    rt::temp!(t_1, basic_string<i8>);
    as_integer_isize_wstring(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stol".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoul_wstring_ref(str_: *const wstring, idx: *mut usize, base: i32) -> usize {
    rt::temp!(t_1, basic_string<i8>);
    as_integer_usize_wstring(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stoul".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoll_wstring_ref(str_: *const wstring, idx: *mut usize, base: i32) -> i64 {
    rt::temp!(t_1, basic_string<i8>);
    as_integer_i64_wstring(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stoll".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base,
    )
}

pub unsafe fn stoull_wstring_ref(str_: *const wstring, idx: *mut usize, base: i32) -> u64 {
    rt::temp!(t_1, basic_string<i8>);
    as_integer_u64_wstring(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stoull".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
        base,
    )
}

pub unsafe fn stof_wstring_ref(str_: *const wstring, idx: *mut usize) -> f32 {
    rt::temp!(t_1, basic_string<i8>);
    as_float_f32_wstring(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stof".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
    )
}

pub unsafe fn stod_wstring_ref(str_: *const wstring, idx: *mut usize) -> f64 {
    rt::temp!(t_1, basic_string<i8>);
    as_float_f64_wstring(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stod".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
    )
}

pub unsafe fn stold_wstring_ref(str_: *const wstring, idx: *mut usize) -> rt::f80 {
    rt::temp!(t_1, basic_string<i8>);
    as_float_rtf80_wstring(
        {
            <basic_string<i8>>::ctor_0(t_1.p(), c"stold".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        },
        str_,
        idx,
    )
}

// to_string

// as_string

#[inline]
pub unsafe fn as_string_string_fn_f64(
    ret: *mut basic_string<i8>,
    sprintf_like: Option<unsafe fn(*mut i8, usize, *const i8, rt::Varargs) -> i32>,
    s: *mut basic_string<i8>,
    fmt: *const i8,
    a: f64,
) {
    let mut available: usize = <basic_string<i8>>::__Cr_size_const_a6eef(s);
    loop {
        let status: i32 = rt::known(sprintf_like)(
            <basic_string<i8>>::__Cr_op_index_usize_7901d(s, 0),
            available.wrapping_add(1),
            fmt,
            rt::va!(a),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                <basic_string<i8>>::__Cr_resize_usize_e5ae4(s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        <basic_string<i8>>::__Cr_resize_usize_e5ae4(s, available);
    }
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, s);
}

#[inline]
pub unsafe fn as_string_string_fn_f32(
    ret: *mut basic_string<i8>,
    sprintf_like: Option<unsafe fn(*mut i8, usize, *const i8, rt::Varargs) -> i32>,
    s: *mut basic_string<i8>,
    fmt: *const i8,
    a: f32,
) {
    let mut available: usize = <basic_string<i8>>::__Cr_size_const_a6eef(s);
    loop {
        let status: i32 = rt::known(sprintf_like)(
            <basic_string<i8>>::__Cr_op_index_usize_7901d(s, 0),
            available.wrapping_add(1),
            fmt,
            rt::va!(a as f64),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                <basic_string<i8>>::__Cr_resize_usize_e5ae4(s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        <basic_string<i8>>::__Cr_resize_usize_e5ae4(s, available);
    }
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, s);
}

#[inline]
pub unsafe fn as_string_string_fn_rtf80(
    ret: *mut basic_string<i8>,
    sprintf_like: Option<unsafe fn(*mut i8, usize, *const i8, rt::Varargs) -> i32>,
    s: *mut basic_string<i8>,
    fmt: *const i8,
    a: rt::f80,
) {
    let mut available: usize = <basic_string<i8>>::__Cr_size_const_a6eef(s);
    loop {
        let status: i32 = rt::known(sprintf_like)(
            <basic_string<i8>>::__Cr_op_index_usize_7901d(s, 0),
            available.wrapping_add(1),
            fmt,
            rt::va!(rt::gap::<u64>(
                "argument of a variadic function: long double, third_party/libc++/src/src/string.cpp:283"
            )),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                <basic_string<i8>>::__Cr_resize_usize_e5ae4(s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        <basic_string<i8>>::__Cr_resize_usize_e5ae4(s, available);
    }
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, s);
}

#[inline]
pub unsafe fn as_string_wstring_fn_f64(
    ret: *mut wstring,
    sprintf_like: Option<unsafe fn(*mut i32, usize, *const i32, rt::Varargs) -> i32>,
    s: *mut wstring,
    fmt: *const i32,
    a: f64,
) {
    let mut available: usize = wstring::__Cr_size_const_46945(s);
    loop {
        let status: i32 = rt::known(sprintf_like)(
            wstring::__Cr_op_index_usize_e82ef(s, 0),
            available.wrapping_add(1),
            fmt,
            rt::va!(a),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                wstring::__Cr_resize_usize_0ef11(s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        wstring::__Cr_resize_usize_0ef11(s, available);
    }
    wstring::ctor_T(ret, s);
}

#[inline]
pub unsafe fn as_string_wstring_fn_f32(
    ret: *mut wstring,
    sprintf_like: Option<unsafe fn(*mut i32, usize, *const i32, rt::Varargs) -> i32>,
    s: *mut wstring,
    fmt: *const i32,
    a: f32,
) {
    let mut available: usize = wstring::__Cr_size_const_46945(s);
    loop {
        let status: i32 = rt::known(sprintf_like)(
            wstring::__Cr_op_index_usize_e82ef(s, 0),
            available.wrapping_add(1),
            fmt,
            rt::va!(a as f64),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                wstring::__Cr_resize_usize_0ef11(s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        wstring::__Cr_resize_usize_0ef11(s, available);
    }
    wstring::ctor_T(ret, s);
}

#[inline]
pub unsafe fn as_string_wstring_fn_rtf80(
    ret: *mut wstring,
    sprintf_like: Option<unsafe fn(*mut i32, usize, *const i32, rt::Varargs) -> i32>,
    s: *mut wstring,
    fmt: *const i32,
    a: rt::f80,
) {
    let mut available: usize = wstring::__Cr_size_const_46945(s);
    loop {
        let status: i32 = rt::known(sprintf_like)(
            wstring::__Cr_op_index_usize_e82ef(s, 0),
            available.wrapping_add(1),
            fmt,
            rt::va!(rt::gap::<u64>(
                "argument of a variadic function: long double, third_party/libc++/src/src/string.cpp:283"
            )),
        );
        if status >= 0 {
            let used = status as usize;
            if used <= available {
                wstring::__Cr_resize_usize_0ef11(s, used);
                break;
            }
            available = used; // Assume this is advice of how much space we need.
        } else {
            available = available.wrapping_mul(2).wrapping_add(1);
        }
        wstring::__Cr_resize_usize_0ef11(s, available);
    }
    wstring::ctor_T(ret, s);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initial_string_string {
    pub _empty: u8,
}

impl initial_string_string {
    #[inline]
    pub unsafe fn call(ret: *mut basic_string<i8>, this: Self) {
        <basic_string<i8>>::ctor(ret);
        let _s = rt::guard(ret);
        <basic_string<i8>>::__Cr_resize_usize_e5ae4(ret, <basic_string<i8>>::__Cr_capacity_const_ace72(ret));
        core::mem::forget(_s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initial_string_wstring {
    pub _empty: u8,
}

impl initial_string_wstring {
    #[inline]
    pub unsafe fn call(ret: *mut wstring, this: Self) {
        wstring::ctor_0_usize_i32_allocator_i32_ref_1051(ret, 20, 0, rt::zeroed!(allocator<i32>));
        let _s = rt::guard(ret);
        wstring::__Cr_resize_usize_0ef11(
            ret,
            wstring::__Cr_capacity_const_d7b89::<{ wstring::wstring_Enum___min_cap }>(ret),
        );
        core::mem::forget(_s);
    }
}

#[inline]
pub unsafe fn get_swprintf() -> Option<unsafe fn(*mut i32, usize, *const i32, rt::Varargs) -> i32> {
    Some(swprintf_plain)
}

pub unsafe fn i_to_string_string_i32(ret: *mut basic_string<i8>, v: i32) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 9 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 11]);
    let res: to_chars_result = to_chars_i32_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    <basic_string<i8>>::ctor_i8_ptr_0(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i8>));
}

pub unsafe fn i_to_string_string_i64(ret: *mut basic_string<i8>, v: i64) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 18 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 20]);
    let res: to_chars_result = to_chars_i64_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    <basic_string<i8>>::ctor_i8_ptr_0(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i8>));
}

pub unsafe fn i_to_string_string_isize(ret: *mut basic_string<i8>, v: isize) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 18 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 20]);
    let res: to_chars_result = to_chars_isize_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    <basic_string<i8>>::ctor_i8_ptr_0(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i8>));
}

pub unsafe fn i_to_string_string_u32(ret: *mut basic_string<i8>, v: u32) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 9 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 11]);
    let res: to_chars_result = to_chars_u32_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    <basic_string<i8>>::ctor_i8_ptr_0(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i8>));
}

pub unsafe fn i_to_string_string_u64(ret: *mut basic_string<i8>, v: u64) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 19 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 21]);
    let res: to_chars_result = to_chars_u64_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    <basic_string<i8>>::ctor_i8_ptr_0(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i8>));
}

pub unsafe fn i_to_string_string_usize(ret: *mut basic_string<i8>, v: usize) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 19 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 21]);
    let res: to_chars_result = to_chars_usize_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    <basic_string<i8>>::ctor_i8_ptr_0(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i8>));
}

pub unsafe fn i_to_string_wstring_i32(ret: *mut wstring, v: i32) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 9 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 11]);
    let res: to_chars_result = to_chars_i32_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    wstring::ctor_i8_ptr_0_allocator_i32_ref(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i32>));
}

pub unsafe fn i_to_string_wstring_i64(ret: *mut wstring, v: i64) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 18 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 20]);
    let res: to_chars_result = to_chars_i64_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    wstring::ctor_i8_ptr_0_allocator_i32_ref(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i32>));
}

pub unsafe fn i_to_string_wstring_isize(ret: *mut wstring, v: isize) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 18 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 20]);
    let res: to_chars_result = to_chars_isize_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    wstring::ctor_i8_ptr_0_allocator_i32_ref(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i32>));
}

pub unsafe fn i_to_string_wstring_u32(ret: *mut wstring, v: u32) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 9 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 11]);
    let res: to_chars_result = to_chars_u32_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    wstring::ctor_i8_ptr_0_allocator_i32_ref(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i32>));
}

pub unsafe fn i_to_string_wstring_u64(ret: *mut wstring, v: u64) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 19 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 21]);
    let res: to_chars_result = to_chars_u64_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    wstring::ctor_i8_ptr_0_allocator_i32_ref(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i32>));
}

pub unsafe fn i_to_string_wstring_usize(ret: *mut wstring, v: usize) {
    //  numeric_limits::digits10 returns value less on 1 than desired for unsigned numbers.
    //  For example, for 1-byte unsigned value digits10 is 2 (999 can not be represented),
    //  so we need +1 here.
    let bufsize: usize = 19 + 2; // +1 for minus, +1 for digits10
    rt::local!(buf, [i8; 21]);
    let res: to_chars_result = to_chars_usize_0(buf as *mut i8, (buf as *mut i8).add(bufsize), v);
    wstring::ctor_i8_ptr_0_allocator_i32_ref(ret, buf as *mut i8, res.ptr, rt::zeroed!(allocator<i32>));
}

pub unsafe fn to_string_i32(ret: *mut basic_string<i8>, val: i32) { i_to_string_string_i32(ret, val); }

pub unsafe fn to_string_isize(ret: *mut basic_string<i8>, val: isize) { i_to_string_string_isize(ret, val); }

pub unsafe fn to_string_i64(ret: *mut basic_string<i8>, val: i64) { i_to_string_string_i64(ret, val); }

pub unsafe fn to_string_u32(ret: *mut basic_string<i8>, val: u32) { i_to_string_string_u32(ret, val); }

pub unsafe fn to_string_usize(ret: *mut basic_string<i8>, val: usize) { i_to_string_string_usize(ret, val); }

pub unsafe fn to_string_u64(ret: *mut basic_string<i8>, val: u64) { i_to_string_string_u64(ret, val); }

pub unsafe fn to_wstring_i32(ret: *mut wstring, val: i32) { i_to_string_wstring_i32(ret, val); }

pub unsafe fn to_wstring_isize(ret: *mut wstring, val: isize) { i_to_string_wstring_isize(ret, val); }

pub unsafe fn to_wstring_i64(ret: *mut wstring, val: i64) { i_to_string_wstring_i64(ret, val); }

pub unsafe fn to_wstring_u32(ret: *mut wstring, val: u32) { i_to_string_wstring_u32(ret, val); }

pub unsafe fn to_wstring_usize(ret: *mut wstring, val: usize) { i_to_string_wstring_usize(ret, val); }

pub unsafe fn to_wstring_u64(ret: *mut wstring, val: u64) { i_to_string_wstring_u64(ret, val); }

pub unsafe fn to_string(ret: *mut basic_string<i8>, val: f32) {
    {
        rt::temp!(t_1, basic_string<i8>);
        as_string_string_fn_f32(
            ret,
            Some(snprintf_plain),
            {
                initial_string_string::call(t_1.p(), rt::zeroed!(initial_string_string));
                t_1.live()
            },
            c"%f".as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_string_f64(ret: *mut basic_string<i8>, val: f64) {
    {
        rt::temp!(t_1, basic_string<i8>);
        as_string_string_fn_f64(
            ret,
            Some(snprintf_plain),
            {
                initial_string_string::call(t_1.p(), rt::zeroed!(initial_string_string));
                t_1.live()
            },
            c"%f".as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_string_rtf80(ret: *mut basic_string<i8>, val: rt::f80) {
    {
        rt::temp!(t_1, basic_string<i8>);
        as_string_string_fn_rtf80(
            ret,
            Some(snprintf_plain),
            {
                initial_string_string::call(t_1.p(), rt::zeroed!(initial_string_string));
                t_1.live()
            },
            c"%Lf".as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_wstring(ret: *mut wstring, val: f32) {
    {
        rt::temp!(t_1, wstring);
        as_string_wstring_fn_f32(
            ret,
            get_swprintf(),
            {
                initial_string_wstring::call(t_1.p(), rt::zeroed!(initial_string_wstring));
                t_1.live()
            },
            (const { &[37, 102, 0i32] }).as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_wstring_f64(ret: *mut wstring, val: f64) {
    {
        rt::temp!(t_1, wstring);
        as_string_wstring_fn_f64(
            ret,
            get_swprintf(),
            {
                initial_string_wstring::call(t_1.p(), rt::zeroed!(initial_string_wstring));
                t_1.live()
            },
            (const { &[37, 102, 0i32] }).as_ptr(),
            val,
        );
    }
}

pub unsafe fn to_wstring_rtf80(ret: *mut wstring, val: rt::f80) {
    {
        rt::temp!(t_1, wstring);
        as_string_wstring_fn_rtf80(
            ret,
            get_swprintf(),
            {
                initial_string_wstring::call(t_1.p(), rt::zeroed!(initial_string_wstring));
                t_1.live()
            },
            (const { &[37, 76, 102, 0i32] }).as_ptr(),
            val,
        );
    }
}
