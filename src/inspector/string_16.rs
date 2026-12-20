// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/string-16.cc, src/inspector/string-16.h

use crate::imports::strtoll;
use crate::include::v8_maybe::{AssignMove, Destroy, New, NewWithZone};
use crate::lib::algorithm::Eq;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::functional::Lt;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::u16string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::vector;
use crate::src::base::platform::platform::OS;
use crate::src::base::vector::array_vector;
use crate::src::copies::lib::string;
use crate::src::copies::lib::string::{cmp, eq};
use crate::src::inspector::v8_string_conversions::{utf16_to_utf8, utf8_to_utf16};
use crate::src::numbers::conversions::{
    DOUBLE_TO_PRECISION_MAX_CHARS, double_to_precision_string_view, double_to_string_view, int_to_string_view,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String16 {
    pub m_impl: u16string,
    pub hash_code: usize,
}

impl String16 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { u16string::destroy_u16(&raw mut (*this).m_impl); }
}

rt::forward!(String16 as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl String16 {
    pub const NOT_FOUND: usize = usize::MAX;

    #[inline]
    pub unsafe fn new() -> Self { Self { m_impl: u16string::new(), hash_code: 0 } }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { m_impl: u16string::new_copy(&raw const (*other).m_impl), hash_code: (*(other as *mut Self)).hash_code }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { m_impl: u16string::new_move(&raw mut (*other).m_impl), hash_code: (*other).hash_code }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        u16string::assign_str_str_2(&raw mut (*this).m_impl, &raw const (*other).m_impl);
        (*this).hash_code = (*(other as *mut Self)).hash_code;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        u16string::assign_move(&raw mut (*this).m_impl, &raw mut (*other).m_impl);
        (*this).hash_code = (*other).hash_code;
        this
    }

    #[inline]
    pub unsafe fn characters16(this: *const Self) -> *const u16 { u16string::c_str(&raw const (*this).m_impl) }

    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { u16string::length(&raw const (*this).m_impl) }

    #[inline]
    pub unsafe fn is_empty(this: *const Self) -> bool { u16string::length(&raw const (*this).m_impl) == 0 }

    #[inline]
    pub unsafe fn index(this: *const Self, index: usize) -> u16 { *u16string::index(&raw const (*this).m_impl, index) }

    #[inline]
    pub unsafe fn substring(ret: *mut Self, this: *const Self, pos: usize, len: usize) {
        {
            rt::temp!(t, u16string);
            u16string::substr(t.p(), &raw const (*this).m_impl, pos, len);
            Self::construct_from_u16string(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn find(this: *const Self, str_: *const Self, start: usize) -> usize {
        u16string::find_u16(&raw const (*this).m_impl, &raw const (*str_).m_impl, start)
    }

    #[inline]
    pub unsafe fn reverse_find(this: *const Self, str_: *const Self, start: usize) -> usize {
        u16string::rfind(&raw const (*this).m_impl, &raw const (*str_).m_impl, start)
    }

    #[inline]
    pub unsafe fn find_u16(this: *const Self, c: u16, start: usize) -> usize {
        u16string::find_u16_2(&raw const (*this).m_impl, c, start)
    }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> usize {
        if (*(this as *mut Self)).hash_code == 0 {
            let mut begin = u16string::begin(&raw const (*this).m_impl);
            let end = u16string::end(&raw const (*this).m_impl);
            while !eq_wrap_iter_wrap_iter::<u16>(begin, end) {
                let c = *begin.deref() as i8;
                (*(this as *mut Self)).hash_code =
                    31usize.wrapping_mul((*(this as *mut Self)).hash_code).wrapping_add(c as usize);
                __wrap_iter::<*const u16>::inc(&raw mut begin);
            }
            // Map hash code 0 to 1. This double the number of hash collisions for 1,
            // but avoids recomputing the hash code.
            if (*(this as *mut Self)).hash_code == 0 {
                (*(this as *mut Self)).hash_code = (*(this as *mut Self)).hash_code.wrapping_add(1);
            }
        }
        (*(this as *mut Self)).hash_code
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq(&raw const (*this).m_impl, &raw const (*other).m_impl)
    }

    #[inline]
    pub unsafe fn lt(this: *const Self, other: *const Self) -> bool {
        lt_strong_ordering_2(
            cmp(&raw const (*this).m_impl, &raw const (*other).m_impl),
            CmpUnspecifiedParam { _empty: 0 },
        )
    }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool {
        !eq(&raw const (*this).m_impl, &raw const (*other).m_impl)
    }

    #[inline]
    pub unsafe fn add(ret: *mut Self, this: *const Self, other: *const Self) {
        {
            rt::temp!(t, u16string);
            string::add(t.p(), &raw const (*this).m_impl, &raw const (*other).m_impl);
            Self::construct_from_u16string(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, other: *const Self) -> *mut Self {
        u16string::add_assign(&raw mut (*this).m_impl, &raw const (*other).m_impl);
        this
    }
}

impl rt::Destroy for String16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut String16) { String16::destroy(this) }
}

rt::forward!(String16 as New: new() -> Self = Self::new);
rt::forward!(String16 as NewWithZone<*const String16, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(String16 as NewWithZone<*mut String16, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(String16 as AssignMove<*const String16, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(String16 as AssignMove<*mut String16, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(String16 as Eq: eq(this: *const Self, other: *const Self) -> bool = Self::eq);
rt::forward!(String16 as Lt: lt(this: *const Self, other: *const Self) -> bool = Self::lt);

#[inline]
pub unsafe fn add(ret: *mut String16, a: *const i8, b: *const String16) {
    {
        rt::temp!(t, String16);
        String16::construct_from_str(t.p(), a);
        String16::add(ret, t.live(), b);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String16Builder {
    pub m_buffer: vector<u16, allocator<u16>>,
}

impl String16Builder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<u16, allocator<u16>>::destroy(&raw mut (*this).m_buffer); }

    #[inline]
    pub unsafe fn append_all_string16_i8(this: *mut Self, first: i8, rest: *mut String16, rest_2: i8) {
        Self::append_i8(this, first);
        Self::append_all_2::<i8>(this, &mut rt::scoped(String16::new_copy(rest)).0, rest_2);
    }

    #[inline]
    pub unsafe fn append_all<T: Copy>(this: *mut Self, first: T)
    where
        Self: Append<T>,
    {
        <Self as Append<T>>::append(this, first);
    }

    #[inline]
    pub unsafe fn append_all_string16_2<R1: Copy>(this: *mut Self, first: *const i8, rest: *mut String16, rest_2: R1)
    where
        Self: AppendAll<R1>,
    {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), first);
            Self::append(this, t.live());
        }
        Self::append_all_2::<R1>(this, &mut rt::scoped(String16::new_copy(rest)).0, rest_2);
    }

    #[inline]
    pub unsafe fn append_all_2<R0: Copy>(this: *mut Self, first: *mut String16, rest: R0)
    where
        Self: AppendAll<R0>,
    {
        Self::append(this, first);
        <Self as AppendAll<R0>>::append_all(this, rest);
    }

    #[inline]
    pub unsafe fn append_all_string16_str_str(
        this: *mut Self,
        first: *const i8,
        rest: *mut String16,
        rest_2: *const i8,
        rest_3: *mut String16,
    ) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), first);
            Self::append(this, t.live());
        }
        Self::append_all_str_string16(
            this,
            &mut rt::scoped(String16::new_copy(rest)).0,
            rest_2,
            &mut rt::scoped(String16::new_copy(rest_3)).0,
        );
    }

    #[inline]
    pub unsafe fn append_all_string16_str(this: *mut Self, first: *const i8, rest: *mut String16) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), first);
            Self::append(this, t.live());
        }
        Self::append_all_string16(this, &mut rt::scoped(String16::new_copy(rest)).0);
    }

    #[inline]
    pub unsafe fn append_all_str(this: *mut Self, first: *const i8) {
        {
            rt::temp!(t, String16);
            String16::construct_from_str(t.p(), first);
            Self::append(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn append_all_i8(this: *mut Self, first: *mut String16, rest: i8, rest_2: *mut String16, rest_3: i8) {
        Self::append(this, first);
        Self::append_all_string16_i8(this, rest, &mut rt::scoped(String16::new_copy(rest_2)).0, rest_3);
    }

    #[inline]
    pub unsafe fn append_all_str_str(
        this: *mut Self,
        first: *mut String16,
        rest: *const i8,
        rest_2: *mut String16,
        rest_3: *const i8,
        rest_4: *mut String16,
    ) {
        Self::append(this, first);
        Self::append_all_string16_str_str(
            this,
            rest,
            &mut rt::scoped(String16::new_copy(rest_2)).0,
            rest_3,
            &mut rt::scoped(String16::new_copy(rest_4)).0,
        );
    }

    #[inline]
    pub unsafe fn append_all_str_string16(
        this: *mut Self,
        first: *mut String16,
        rest: *const i8,
        rest_2: *mut String16,
    ) {
        Self::append(this, first);
        Self::append_all_string16_str(this, rest, &mut rt::scoped(String16::new_copy(rest_2)).0);
    }

    #[inline]
    pub unsafe fn append_all_string16_string16_string16(
        this: *mut Self,
        first: *mut String16,
        rest: *mut String16,
        rest_2: *mut String16,
    ) {
        Self::append(this, first);
        Self::append_all_string16_string16(
            this,
            &mut rt::scoped(String16::new_copy(rest)).0,
            &mut rt::scoped(String16::new_copy(rest_2)).0,
        );
    }

    #[inline]
    pub unsafe fn append_all_string16_string16(this: *mut Self, first: *mut String16, rest: *mut String16) {
        Self::append(this, first);
        Self::append_all_string16(this, &mut rt::scoped(String16::new_copy(rest)).0);
    }

    #[inline]
    pub unsafe fn append_all_string16(this: *mut Self, first: *mut String16) { Self::append(this, first); }
}

impl rt::Destroy for String16Builder {
    #[inline(always)]
    unsafe fn destroy(this: *mut String16Builder) { String16Builder::destroy(this) }
}

pub trait Append<T>: Sized {
    unsafe fn append(this: *mut String16Builder, c: T);
}

pub trait AppendAll<T>: Sized {
    unsafe fn append_all(this: *mut String16Builder, first: T);
}

rt::forward!(String16Builder as AppendAllStr<i8, i8>: append_all(this: *mut Self, first: i8, rest: *mut String16, rest_2: i8) = Self::append_all_string16_i8);
rt::forward!(String16Builder as AppendAll<u16>: append_all(this: *mut Self, first: u16) = Self::append_all::<u16>);
rt::forward!(String16Builder as AppendAll<i8>: append_all(this: *mut Self, first: i8) = Self::append_all::<i8>);

impl<R1: Copy> AppendAllStr<*const i8, R1> for String16Builder
where
    Self: AppendAll<R1>,
{
    #[inline(always)]
    unsafe fn append_all(this: *mut Self, first: *const i8, rest: *mut String16, rest_2: R1) {
        String16Builder::append_all_string16_2::<R1>(this, first, rest, rest_2)
    }
}

rt::forward!(String16Builder as AppendAll<*const i8>: append_all(this: *mut Self, first: *const i8) = Self::append_all_str);

pub trait AppendAllStr<T, R1>: Sized {
    unsafe fn append_all(this: *mut String16Builder, first: T, rest: *mut String16, rest_2: R1);
}

impl String16 {
    /// Defined later, since it uses the String16Builder.
    pub unsafe fn concat<T0: Copy, T2: Copy>(ret: *mut Self, args: T0, args_2: *mut Self, args_3: T2)
    where
        String16Builder: AppendAllStr<T0, T2>,
    {
        rt::object!(builder = String16Builder::construct());
        <String16Builder as AppendAllStr<T0, T2>>::append_all(
            builder,
            args,
            &mut rt::scoped(Self::new_copy(args_2)).0,
            args_3,
        );
        String16Builder::to_string(ret, builder);
    }

    pub unsafe fn concat_i8(ret: *mut Self, args: *mut Self, args_2: i8, args_3: *mut Self, args_4: i8) {
        rt::object!(builder = String16Builder::construct());
        String16Builder::append_all_i8(
            builder,
            &mut rt::scoped(Self::new_copy(args)).0,
            args_2,
            &mut rt::scoped(Self::new_copy(args_3)).0,
            args_4,
        );
        String16Builder::to_string(ret, builder);
    }

    pub unsafe fn concat_u16(ret: *mut Self, args: *mut Self, args_2: u16) {
        rt::object!(builder = String16Builder::construct());
        String16Builder::append_all_2::<u16>(builder, &mut rt::scoped(Self::new_copy(args)).0, args_2);
        String16Builder::to_string(ret, builder);
    }

    pub unsafe fn concat_str(
        ret: *mut Self,
        args: *mut Self,
        args_2: *const i8,
        args_3: *mut Self,
        args_4: *const i8,
        args_5: *mut Self,
    ) {
        rt::object!(builder = String16Builder::construct());
        String16Builder::append_all_str_str(
            builder,
            &mut rt::scoped(Self::new_copy(args)).0,
            args_2,
            &mut rt::scoped(Self::new_copy(args_3)).0,
            args_4,
            &mut rt::scoped(Self::new_copy(args_5)).0,
        );
        String16Builder::to_string(ret, builder);
    }

    pub unsafe fn concat_string16(ret: *mut Self, args: *mut Self, args_2: *mut Self, args_3: *mut Self) {
        rt::object!(builder = String16Builder::construct());
        String16Builder::append_all_string16_string16_string16(
            builder,
            &mut rt::scoped(Self::new_copy(args)).0,
            &mut rt::scoped(Self::new_copy(args_2)).0,
            &mut rt::scoped(Self::new_copy(args_3)).0,
        );
        String16Builder::to_string(ret, builder);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashString16 {
    pub _empty: u8,
}

impl HashString16 {
    #[inline]
    pub unsafe fn call(self, string: *const String16) -> usize { String16::hash(string) }
}

pub unsafe fn is_ascii(c: u16) -> bool { (c as i32 & !0x7F) == 0 }

pub unsafe fn is_space_or_new_line(c: u16) -> bool {
    is_ascii(c) && c <= b' ' as u16 && (c == b' ' as u16 || (c <= 0xD && c >= 9))
}

pub unsafe fn characters_to_integer(characters: *const u16, length: usize, ok: *mut bool) -> isize {
    rt::scoped!(vector<i8, allocator<i8>>, buffer = vector::<i8, allocator<i8>>::new());
    vector::<i8, allocator<i8>>::reserve_4(&raw mut buffer, length.wrapping_add(1));
    for i in 0..length {
        if !is_ascii(*characters.add(i)) {
            if !ok.is_null() {
                *ok = false;
            }
            return 0;
        }
        vector::<i8, allocator<i8>>::push_back_move_3(&raw mut buffer, *characters.add(i) as i8);
    }
    vector::<i8, allocator<i8>>::push_back_move_3(&raw mut buffer, 0);
    let mut endptr = std::ptr::null_mut::<i8>();
    let result = strtoll(vector::<i8, allocator<i8>>::data_mut(&raw mut buffer), &raw mut endptr, 10) as isize;
    if !ok.is_null() {
        *ok = *endptr == 0;
    }
    result
}

impl String16 {
    pub unsafe fn construct_with_size(this: *mut Self, characters: *const u16, size: usize) {
        (*this).m_impl = u16string::with_s_and_n(characters, size, rt::zeroed!(allocator<u16>));
        (*this).hash_code = 0;
    }

    pub unsafe fn construct_with_size_2(this: *mut Self, characters: *const u16, size: usize) {
        (*this).m_impl = u16string::with_s_and_n(characters, size, rt::zeroed!(allocator<u16>));
        (*this).hash_code = 0;
    }

    pub unsafe fn construct(this: *mut Self, characters: *const u16) {
        (*this).m_impl = u16string::with_s(characters, rt::zeroed!(allocator<u16>));
        (*this).hash_code = 0;
    }

    pub unsafe fn construct_from_str(this: *mut Self, characters: *const i8) {
        Self::construct_str(this, characters, rt::strlen(characters));
    }

    pub unsafe fn construct_str(this: *mut Self, characters: *const i8, size: usize) {
        (*this).m_impl =
            u16string::with_first::<*const i8, ()>(characters, characters.add(size), rt::zeroed!(allocator<u16>));
        (*this).hash_code = 0;
    }

    pub unsafe fn construct_from_string_view(this: *mut Self, string: string_view) {
        Self::construct_str(this, string.data(), string.length());
    }

    pub unsafe fn construct_from_u16string_copy(this: *mut Self, impl_: *const u16string) {
        (*this).m_impl = u16string::new_copy(impl_);
        (*this).hash_code = 0;
    }

    pub unsafe fn construct_from_u16string(this: *mut Self, impl_: *mut u16string) {
        (*this).m_impl = u16string::new_copy(impl_);
        (*this).hash_code = 0;
    }

    pub unsafe fn from_integer(ret: *mut Self, number: i32) {
        rt::local!(arr, [i8; 50]);
        let buffer = array_vector::<i8, 50>(arr);
        let str_ = int_to_string_view(number, buffer);
        Self::construct_from_string_view(ret, str_);
    }

    pub unsafe fn from_integer_usize(ret: *mut Self, number: usize) {
        let buffer_size: usize = 50;
        rt::local!(buffer, [i8; 50]);
        OS::sn_print_f(buffer as *mut i8, buffer_size, c"%zu".as_ptr(), rt::va!(number));
        Self::construct_from_str(ret, buffer as *const i8);
    }

    pub unsafe fn from_integer64(ret: *mut Self, number: isize) {
        rt::local!(buffer, [i8; 50]);
        OS::sn_print_f(buffer as *mut i8, rt::len(buffer), c"%ld".as_ptr(), rt::va!(number));
        Self::construct_from_str(ret, buffer as *const i8);
    }

    pub unsafe fn from_double(ret: *mut Self, number: f64) {
        rt::local!(arr, [i8; 50]);
        let buffer = array_vector::<i8, 50>(arr);
        let str_ = double_to_string_view(number, buffer);
        Self::construct_from_string_view(ret, str_);
    }

    pub unsafe fn from_double_with_precision(ret: *mut Self, number: f64, precision: i32) {
        rt::local!(arr, [i8; DOUBLE_TO_PRECISION_MAX_CHARS as usize]);
        let buffer = array_vector::<i8, 108>(arr);
        let str_ = double_to_precision_string_view(number, precision, buffer);
        Self::construct_from_string_view(ret, str_);
    }

    pub unsafe fn to_integer64(this: *const Self, ok: *mut bool) -> isize {
        characters_to_integer(Self::characters16(this), Self::length(this), ok)
    }

    pub unsafe fn to_integer(this: *const Self, ok: *mut bool) -> i32 {
        let result = Self::to_integer64(this, ok);
        if !ok.is_null() && *ok {
            *ok = result <= i32::MAX as isize && result >= i32::MIN as isize;
        }
        result as i32
    }

    pub unsafe fn get_trimmed_offset_and_length(this: *const Self) -> pair<usize, usize> {
        if Self::length(this) == 0 {
            return pair::<usize, usize>::from_pair(make_pair::<i32, i32>(0, 0));
        }
        let mut start: usize = 0;
        let mut end = Self::length(this).wrapping_sub(1);
        // skip white space from start
        while start <= end && is_space_or_new_line(*Self::characters16(this).add(start)) {
            start = start.wrapping_add(1);
        }
        // only white space
        if start > end {
            return pair::<usize, usize>::from_pair(make_pair::<i32, i32>(0, 0));
        }
        // skip white space from end
        while end != 0 && is_space_or_new_line(*Self::characters16(this).add(end)) {
            end -= 1;
        }
        make_pair::<usize, usize>(start, end.wrapping_add(1).wrapping_sub(start))
    }

    pub unsafe fn strip_white_space(ret: *mut Self, this: *const Self) {
        let offset_and_length = Self::get_trimmed_offset_and_length(this);
        if offset_and_length.second == 0 {
            *ret = Self::new();
            return;
        }
        if offset_and_length.first == 0 && offset_and_length.second == Self::length(this).wrapping_sub(1) {
            *ret = Self::new_copy(this);
            return;
        }
        Self::substring(ret, this, offset_and_length.first, offset_and_length.second);
    }
}

impl String16Builder {
    pub unsafe fn construct(this: *mut Self) { (*this).m_buffer = vector::<u16, allocator<u16>>::new(); }

    pub unsafe fn append(this: *mut Self, s: *const String16) {
        vector::<u16, allocator<u16>>::insert_copy_with_last_u16(
            &raw mut (*this).m_buffer,
            __wrap_iter::<*const u16>::from_ptr(vector::<u16, allocator<u16>>::end_mut(&raw mut (*this).m_buffer)),
            String16::characters16(s),
            String16::characters16(s).add(String16::length(s)),
        );
    }

    pub unsafe fn append_u16(this: *mut Self, c: u16) {
        vector::<u16, allocator<u16>>::push_back_copy(&raw mut (*this).m_buffer, c);
    }
}

rt::forward!(String16Builder as Append<u16>: append(this: *mut Self, c: u16) = Self::append_u16);

impl String16Builder {
    pub unsafe fn append_i8(this: *mut Self, c: i8) {
        let u = c as u16;
        vector::<u16, allocator<u16>>::push_back_copy(&raw mut (*this).m_buffer, u);
    }
}

rt::forward!(String16Builder as Append<i8>: append(this: *mut Self, c: i8) = Self::append_i8);

impl String16Builder {
    pub unsafe fn append_u16_ptr(this: *mut Self, characters: *const u16, length: usize) {
        vector::<u16, allocator<u16>>::insert_copy_with_last_ptr(
            &raw mut (*this).m_buffer,
            __wrap_iter::<*const u16>::from_ptr(vector::<u16, allocator<u16>>::end_mut(&raw mut (*this).m_buffer)),
            characters,
            characters.add(length),
        );
    }

    pub unsafe fn append_str(this: *mut Self, characters: *const i8, length: usize) {
        vector::<u16, allocator<u16>>::insert_copy_with_last_str_u16(
            &raw mut (*this).m_buffer,
            __wrap_iter::<*const u16>::from_ptr(vector::<u16, allocator<u16>>::end_mut(&raw mut (*this).m_buffer)),
            characters,
            characters.add(length),
        );
    }

    pub unsafe fn append_number(this: *mut Self, number: i32) {
        let buffer_size: i32 = 12;
        rt::local!(buffer, [i8; 12]);
        let chars = OS::sn_print_f(buffer as *mut i8, buffer_size as usize, c"%d".as_ptr(), rt::va!(number));
        vector::<u16, allocator<u16>>::insert_copy_with_last_i8(
            &raw mut (*this).m_buffer,
            __wrap_iter::<*const u16>::from_ptr(vector::<u16, allocator<u16>>::end_mut(&raw mut (*this).m_buffer)),
            buffer as *mut i8,
            (buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn append_number_usize(this: *mut Self, number: usize) {
        let buffer_size: i32 = 21;
        rt::local!(buffer, [i8; 21]);
        let chars = OS::sn_print_f(buffer as *mut i8, buffer_size as usize, c"%zu".as_ptr(), rt::va!(number));
        vector::<u16, allocator<u16>>::insert_copy_with_last_i8(
            &raw mut (*this).m_buffer,
            __wrap_iter::<*const u16>::from_ptr(vector::<u16, allocator<u16>>::end_mut(&raw mut (*this).m_buffer)),
            buffer as *mut i8,
            (buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn append_unsigned_as_hex(this: *mut Self, number: usize) {
        let buffer_size: i32 = 17;
        rt::local!(buffer, [i8; 17]);
        let chars = OS::sn_print_f(buffer as *mut i8, buffer_size as usize, c"%016lx".as_ptr(), rt::va!(number));
        vector::<u16, allocator<u16>>::insert_copy_with_last_i8(
            &raw mut (*this).m_buffer,
            __wrap_iter::<*const u16>::from_ptr(vector::<u16, allocator<u16>>::end_mut(&raw mut (*this).m_buffer)),
            buffer as *mut i8,
            (buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn append_unsigned_as_hex_u32(this: *mut Self, number: u32) {
        let buffer_size: i32 = 9;
        rt::local!(buffer, [i8; 9]);
        let chars = OS::sn_print_f(buffer as *mut i8, buffer_size as usize, c"%08x".as_ptr(), rt::va!(number));
        vector::<u16, allocator<u16>>::insert_copy_with_last_i8(
            &raw mut (*this).m_buffer,
            __wrap_iter::<*const u16>::from_ptr(vector::<u16, allocator<u16>>::end_mut(&raw mut (*this).m_buffer)),
            buffer as *mut i8,
            (buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn append_unsigned_as_hex_u8(this: *mut Self, number: u8) {
        let buffer_size: i32 = 3;
        let mut buffer = rt::room!([i8; 3]);
        let chars =
            OS::sn_print_f(&raw mut buffer as *mut i8, buffer_size as usize, c"%02x".as_ptr(), rt::va!(number as i32));
        vector::<u16, allocator<u16>>::insert_copy_with_last_i8(
            &raw mut (*this).m_buffer,
            __wrap_iter::<*const u16>::from_ptr(vector::<u16, allocator<u16>>::end_mut(&raw mut (*this).m_buffer)),
            &raw mut buffer as *mut i8,
            (&raw mut buffer as *mut i8).offset(chars as isize),
        );
    }

    pub unsafe fn to_string(ret: *mut String16, this: *mut Self) {
        String16::construct_with_size(
            ret,
            vector::<u16, allocator<u16>>::data_mut(&raw mut (*this).m_buffer),
            vector::<u16, allocator<u16>>::size(&raw const (*this).m_buffer),
        );
    }

    pub unsafe fn reserve_capacity(this: *mut Self, capacity: usize) {
        vector::<u16, allocator<u16>>::reserve(&raw mut (*this).m_buffer, capacity);
    }
}

impl String16 {
    pub unsafe fn from_utf8(ret: *mut Self, string_start: *const i8, length: usize) {
        {
            rt::temp!(t, u16string);
            utf8_to_utf16(t.p(), string_start, length);
            Self::construct_from_u16string(ret, t.live());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn from_utf16_le(ret: *mut Self, string_start: *const u16, length: usize) {
        // No need to do anything on little endian machines.
        Self::construct_with_size(ret, string_start, length);
    }

    pub unsafe fn from_utf16_le_2(ret: *mut Self, string_start: *const u16, length: usize) {
        Self::from_utf16_le(ret, string_start, length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn utf8(ret: *mut crate::lib::string::string, this: *const Self) {
        utf16_to_utf8(ret, u16string::data(&raw const (*this).m_impl), u16string::size(&raw const (*this).m_impl));
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/string_16.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
