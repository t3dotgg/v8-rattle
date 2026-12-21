// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/string-16.cc, src/inspector/string-16.h

use crate::imports::strtoll;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::string;
use crate::lib::compare::{CmpUnspecifiedParam, lt_strong_ordering_2};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsU16, basic_string_short, u16string};
use crate::lib::string_view::string_view;
use crate::lib::utility::{make_pair, pair};
use crate::lib::vector::vector;
use crate::src::base::platform::platform::OS;
use crate::src::base::vector::array_vector;
use crate::src::copies::lib::string::{cmp, eq};
use crate::src::inspector::v8_string_conversions::{utf16_to_utf8, utf8_to_utf16};
use crate::src::numbers::conversions::{
    DOUBLE_TO_PRECISION_MAX_CHARS, double_to_precision_string_view, double_to_string_view, int_to_string_view,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String16 {
    pub m_impl: u16string,
    pub hash_code: usize,
}

impl String16 {
    #[inline]
    pub unsafe fn destroy(&self) { self.m_impl.destroy(); }

    pub const NOT_FOUND: usize = usize::MAX;

    #[inline]
    pub unsafe fn new() -> Self { Self { m_impl: u16string::new(), hash_code: 0 } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { m_impl: u16string::new_copy(other.m_impl.p()), hash_code: other.hash_code }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { m_impl: u16string::new_move(other.m_impl.p()), hash_code: other.hash_code }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m_impl.assign_str_str(other.m_impl.p());
        self.m().hash_code = other.hash_code;
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m_impl.assign_move(other.m_impl.p());
        self.m().hash_code = other.hash_code;
        self.p()
    }

    #[inline]
    pub unsafe fn characters16(&self) -> Ptr<u16> { self.m_impl.c_str() }

    #[inline]
    pub unsafe fn length(&self) -> usize { self.m_impl.length() }

    #[inline]
    pub unsafe fn is_empty(&self) -> bool { self.m_impl.length() == 0 }

    #[inline]
    pub unsafe fn index(&self, index: usize) -> u16 { *self.m_impl.index(index) }

    #[inline]
    pub unsafe fn substring(&self, ret: Ptr<Self>, pos: usize, len: usize) {
        rt::object!(u16string, t = self.m_impl.substr(pos, len));
        ret.construct_from_u16string(t);
    }

    #[inline]
    pub unsafe fn find(&self, str_: Ptr<Self>, start: usize) -> usize { self.m_impl.find_u16(str_.m_impl.p(), start) }

    #[inline]
    pub unsafe fn reverse_find(&self, str_: Ptr<Self>, start: usize) -> usize {
        self.m_impl.rfind(str_.m_impl.p(), start)
    }

    #[inline]
    pub unsafe fn find_u16(&self, c: u16, start: usize) -> usize { self.m_impl.find_u16_2(c, start) }

    #[inline]
    pub unsafe fn hash(&self) -> usize {
        if self.hash_code == 0 {
            let begin = self.m_impl.begin();
            let end = self.m_impl.end();
            while !eq_wrap_iter(begin, end) {
                let c = *begin.deref() as i8;
                self.m().hash_code = 31usize.wrapping_mul(self.hash_code).wrapping_add(c as usize);
                begin.inc();
            }
            // Map hash code 0 to 1. This double the number of hash collisions for 1,
            // but avoids recomputing the hash code.
            if self.hash_code == 0 {
                self.m().hash_code = self.hash_code.wrapping_add(1);
            }
        }
        self.hash_code
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { eq(self.m_impl.p(), other.m_impl.p()) }

    #[inline]
    pub unsafe fn lt(&self, other: Ptr<Self>) -> bool {
        lt_strong_ordering_2(cmp(self.m_impl.p(), other.m_impl.p()), CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool { !eq(self.m_impl.p(), other.m_impl.p()) }

    #[inline]
    pub unsafe fn add(&self, ret: Ptr<Self>, other: Ptr<Self>) {
        rt::object!(
            u16string,
            t = string::add::<u16, CharTraitsU16, basic_string_short<u16, CharTraitsU16, 11, 1>>(
                self.m_impl.p(),
                other.m_impl.p()
            )
        );
        ret.construct_from_u16string(t);
    }

    #[inline]
    pub unsafe fn add_assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m_impl.add_assign(other.m_impl.p());
        self.p()
    }
}

impl rt::Destroy for String16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut String16) { String16::destroy(&*this) }
}

rt::forward!(String16 as New: new() -> Self = Self::new);
rt::forward!(String16 as NewWithZone<Ptr<String16>, false, (), (), (), false>: new(other: Ptr<String16>) -> Self = Self::new_copy);

#[inline]
pub unsafe fn add(ret: Ptr<String16>, a: Ptr<i8>, b: Ptr<String16>) {
    rt::object!(t = String16::construct_from_str(a));
    (*t).add(ret, b);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String16Builder {
    pub m_buffer: vector<u16, allocator<u16>>,
}

impl String16Builder {
    #[inline]
    pub unsafe fn destroy(&self) { self.m_buffer.destroy(); }

    #[inline]
    pub unsafe fn append_all_string16_i8(&self, first: i8, rest: Ptr<String16>, rest_2: i8) {
        self.append_i8(first);
        self.append_all_2(Ptr::to(&mut rt::scoped(String16::new_copy(rest)).0), rest_2);
    }

    #[inline]
    pub unsafe fn append_all<T: Copy>(&self, first: T)
    where
        Self: Append<T>,
    {
        <Self as Append<T>>::append(self, first);
    }

    #[inline]
    pub unsafe fn append_all_string16<R1: Copy>(&self, first: Ptr<i8>, rest: Ptr<String16>, rest_2: R1)
    where
        Self: AppendAll<R1, R1>,
    {
        {
            rt::object!(t = String16::construct_from_str(first));
            self.append(t);
        }
        self.append_all_2(Ptr::to(&mut rt::scoped(String16::new_copy(rest)).0), rest_2);
    }

    #[inline]
    pub unsafe fn append_all_2<R0: Copy>(&self, first: Ptr<String16>, rest: R0)
    where
        Self: AppendAll<R0, R0>,
    {
        self.append(first);
        <Self as AppendAll<R0, R0>>::append_all(self, rest);
    }

    #[inline]
    pub unsafe fn append_all_string16_str_str(
        &self,
        first: Ptr<i8>,
        rest: Ptr<String16>,
        rest_2: Ptr<i8>,
        rest_3: Ptr<String16>,
    ) {
        {
            rt::object!(t = String16::construct_from_str(first));
            self.append(t);
        }
        self.append_all_str_string16(
            Ptr::to(&mut rt::scoped(String16::new_copy(rest)).0),
            rest_2,
            Ptr::to(&mut rt::scoped(String16::new_copy(rest_3)).0),
        );
    }

    #[inline]
    pub unsafe fn append_all_string16_str(&self, first: Ptr<i8>, rest: Ptr<String16>) {
        {
            rt::object!(t = String16::construct_from_str(first));
            self.append(t);
        }
        self.append_all::<Ptr<String16>>(Ptr::to(&mut rt::scoped(String16::new_copy(rest)).0));
    }

    #[inline]
    pub unsafe fn append_all_str(&self, first: Ptr<i8>) {
        rt::object!(t = String16::construct_from_str(first));
        self.append(t);
    }

    #[inline]
    pub unsafe fn append_all_i8(&self, first: Ptr<String16>, rest: i8, rest_2: Ptr<String16>, rest_3: i8) {
        self.append(first);
        self.append_all_string16_i8(rest, Ptr::to(&mut rt::scoped(String16::new_copy(rest_2)).0), rest_3);
    }

    #[inline]
    pub unsafe fn append_all_str_str(
        &self,
        first: Ptr<String16>,
        rest: Ptr<i8>,
        rest_2: Ptr<String16>,
        rest_3: Ptr<i8>,
        rest_4: Ptr<String16>,
    ) {
        self.append(first);
        self.append_all_string16_str_str(
            rest,
            Ptr::to(&mut rt::scoped(String16::new_copy(rest_2)).0),
            rest_3,
            Ptr::to(&mut rt::scoped(String16::new_copy(rest_4)).0),
        );
    }

    #[inline]
    pub unsafe fn append_all_str_string16(&self, first: Ptr<String16>, rest: Ptr<i8>, rest_2: Ptr<String16>) {
        self.append(first);
        self.append_all_string16_str(rest, Ptr::to(&mut rt::scoped(String16::new_copy(rest_2)).0));
    }

    #[inline]
    pub unsafe fn append_all_string16_string16_string16(
        &self,
        first: Ptr<String16>,
        rest: Ptr<String16>,
        rest_2: Ptr<String16>,
    ) {
        self.append(first);
        self.append_all_string16_string16(
            Ptr::to(&mut rt::scoped(String16::new_copy(rest)).0),
            Ptr::to(&mut rt::scoped(String16::new_copy(rest_2)).0),
        );
    }

    #[inline]
    pub unsafe fn append_all_string16_string16(&self, first: Ptr<String16>, rest: Ptr<String16>) {
        self.append(first);
        self.append_all::<Ptr<String16>>(Ptr::to(&mut rt::scoped(String16::new_copy(rest)).0));
    }
}

impl rt::Destroy for String16Builder {
    #[inline(always)]
    unsafe fn destroy(this: *mut String16Builder) { String16Builder::destroy(&*this) }
}

pub trait Append<T>: Sized {
    unsafe fn append(&self, s: T);
}

pub trait AppendAll<T, T_2>: Sized {
    unsafe fn append_all(&self, first: T);
}

rt::forward!(String16Builder as AppendAllStr<i8, i8>: append_all(&self, first: i8, rest: Ptr<String16>, rest_2: i8) = Self::append_all_string16_i8);
rt::forward!(String16Builder as AppendAll<u16, u16>: append_all(&self, first: u16) = Self::append_all::<u16>);
rt::forward!(String16Builder as AppendAll<i8, i8>: append_all(&self, first: i8) = Self::append_all::<i8>);
rt::forward!(String16Builder as AppendAll<Ptr<String16>, String16>: append_all(&self, first: Ptr<String16>) = Self::append_all::<Ptr<String16>>);

impl<R1: Copy> AppendAllStr<Ptr<i8>, R1> for String16Builder
where
    Self: AppendAll<R1, R1>,
{
    #[inline(always)]
    unsafe fn append_all(&self, first: Ptr<i8>, rest: Ptr<String16>, rest_2: R1) {
        String16Builder::append_all_string16::<R1>(self, first, rest, rest_2)
    }
}

rt::forward!(String16Builder as AppendAll<Ptr<i8>, Ptr<i8>>: append_all(&self, first: Ptr<i8>) = Self::append_all_str);

pub trait AppendAllStr<T, R1>: Sized {
    unsafe fn append_all(&self, first: T, rest: Ptr<String16>, rest_2: R1);
}

impl String16 {
    /// Defined later, since it uses the String16Builder.
    pub unsafe fn concat<T0: Copy, T2: Copy>(ret: Ptr<Self>, args: T0, args_2: Ptr<Self>, args_3: T2)
    where
        String16Builder: AppendAllStr<T0, T2>,
    {
        rt::object!(builder = String16Builder::construct());
        <String16Builder as AppendAllStr<T0, T2>>::append_all(
            &builder,
            args,
            Ptr::to(&mut rt::scoped(Self::new_copy(args_2)).0),
            args_3,
        );
        builder.to_string(ret);
    }

    pub unsafe fn concat_i8(ret: Ptr<Self>, args: Ptr<Self>, args_2: i8, args_3: Ptr<Self>, args_4: i8) {
        rt::object!(builder = String16Builder::construct());
        builder.append_all_i8(
            Ptr::to(&mut rt::scoped(Self::new_copy(args)).0),
            args_2,
            Ptr::to(&mut rt::scoped(Self::new_copy(args_3)).0),
            args_4,
        );
        builder.to_string(ret);
    }

    pub unsafe fn concat_u16(ret: Ptr<Self>, args: Ptr<Self>, args_2: u16) {
        rt::object!(builder = String16Builder::construct());
        builder.append_all_2(Ptr::to(&mut rt::scoped(Self::new_copy(args)).0), args_2);
        builder.to_string(ret);
    }

    pub unsafe fn concat_str(
        ret: Ptr<Self>,
        args: Ptr<Self>,
        args_2: Ptr<i8>,
        args_3: Ptr<Self>,
        args_4: Ptr<i8>,
        args_5: Ptr<Self>,
    ) {
        rt::object!(builder = String16Builder::construct());
        builder.append_all_str_str(
            Ptr::to(&mut rt::scoped(Self::new_copy(args)).0),
            args_2,
            Ptr::to(&mut rt::scoped(Self::new_copy(args_3)).0),
            args_4,
            Ptr::to(&mut rt::scoped(Self::new_copy(args_5)).0),
        );
        builder.to_string(ret);
    }

    pub unsafe fn concat_string16(ret: Ptr<Self>, args: Ptr<Self>, args_2: Ptr<Self>, args_3: Ptr<Self>) {
        rt::object!(builder = String16Builder::construct());
        builder.append_all_string16_string16_string16(
            Ptr::to(&mut rt::scoped(Self::new_copy(args)).0),
            Ptr::to(&mut rt::scoped(Self::new_copy(args_2)).0),
            Ptr::to(&mut rt::scoped(Self::new_copy(args_3)).0),
        );
        builder.to_string(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashString16 {
    pub _empty: u8,
}

impl HashString16 {
    #[inline]
    pub unsafe fn call(self, string: Ptr<String16>) -> usize { string.hash() }
}

pub unsafe fn is_ascii(c: u16) -> bool { (c as i32 & !0x7F) == 0 }

pub unsafe fn is_space_or_new_line(c: u16) -> bool {
    is_ascii(c) && c <= b' ' as u16 && (c == b' ' as u16 || (c <= 0xD && c >= 9))
}

pub unsafe fn characters_to_integer(characters: Ptr<u16>, length: usize, ok: Ptr<bool>) -> isize {
    rt::scoped!(vector<i8, allocator<i8>>, buffer = vector::<i8, allocator<i8>>::new());
    buffer.reserve(length.wrapping_add(1));
    for i in 0..length {
        if !is_ascii(*characters.add(i)) {
            if !ok.is_null() {
                *ok.m() = false;
            }
            return 0;
        }
        buffer.push_back_move(*characters.add(i) as i8);
    }
    buffer.push_back_move(0);
    let mut endptr = Ptr::<i8>::null();
    let result = strtoll(buffer.data_mut().raw(), endptr.p().raw(), 10) as isize;
    if !ok.is_null() {
        *ok.m() = *endptr == 0;
    }
    result
}

impl String16 {
    pub unsafe fn construct_with_size(&self, characters: Ptr<u16>, size: usize) {
        self.m().m_impl = u16string::with_value_and_n(characters, size, rt::zeroed!(allocator<u16>));
        self.m().hash_code = 0;
    }

    pub unsafe fn construct_with_size_2(&self, characters: Ptr<u16>, size: usize) {
        self.m().m_impl = u16string::with_value_and_n(characters, size, rt::zeroed!(allocator<u16>));
        self.m().hash_code = 0;
    }

    pub unsafe fn construct(&self, characters: Ptr<u16>) {
        self.m().m_impl = u16string::with_value(characters, rt::zeroed!(allocator<u16>));
        self.m().hash_code = 0;
    }

    pub unsafe fn construct_from_str(&self, characters: Ptr<i8>) {
        self.construct_str(characters, rt::strlen(characters));
    }

    pub unsafe fn construct_str(&self, characters: Ptr<i8>, size: usize) {
        self.m().m_impl = u16string::with_first(characters, characters.add(size), rt::zeroed!(allocator<u16>));
        self.m().hash_code = 0;
    }

    pub unsafe fn construct_from_string_view(&self, string: string_view) {
        self.construct_str(string.data(), string.length());
    }

    pub unsafe fn construct_from_u16string_copy(&self, impl_: Ptr<u16string>) {
        self.m().m_impl = u16string::new_copy(impl_);
        self.m().hash_code = 0;
    }

    pub unsafe fn construct_from_u16string(&self, impl_: Ptr<u16string>) {
        self.m().m_impl = u16string::new_copy(impl_);
        self.m().hash_code = 0;
    }

    pub unsafe fn from_integer(ret: Ptr<Self>, number: i32) {
        rt::local!(arr, [i8; 50]);
        let buffer = array_vector(arr);
        let str_ = int_to_string_view(number, buffer);
        ret.construct_from_string_view(str_);
    }

    pub unsafe fn from_integer_usize(ret: Ptr<Self>, number: usize) {
        let buffer_size: usize = 50;
        rt::local!(buffer, [i8; 50]);
        OS::snprintf(buffer.cast(), buffer_size, c"%zu".p(), rt::va!(number));
        ret.construct_from_str(buffer.cast());
    }

    pub unsafe fn from_integer64(ret: Ptr<Self>, number: isize) {
        rt::local!(buffer, [i8; 50]);
        OS::snprintf(buffer.cast(), rt::len(buffer), c"%ld".p(), rt::va!(number));
        ret.construct_from_str(buffer.cast());
    }

    pub unsafe fn from_double(ret: Ptr<Self>, number: f64) {
        rt::local!(arr, [i8; 50]);
        let buffer = array_vector(arr);
        let str_ = double_to_string_view(number, buffer);
        ret.construct_from_string_view(str_);
    }

    pub unsafe fn from_double_with_precision(ret: Ptr<Self>, number: f64, precision: i32) {
        rt::local!(arr, [i8; DOUBLE_TO_PRECISION_MAX_CHARS as usize]);
        let buffer = array_vector(arr);
        let str_ = double_to_precision_string_view(number, precision, buffer);
        ret.construct_from_string_view(str_);
    }

    pub unsafe fn to_integer64(&self, ok: Ptr<bool>) -> isize {
        characters_to_integer(self.characters16(), self.length(), ok)
    }

    pub unsafe fn to_integer(&self, ok: Ptr<bool>) -> i32 {
        let result = self.to_integer64(ok);
        if !ok.is_null() && *ok {
            *ok.m() = result <= i32::MAX as isize && result >= i32::MIN as isize;
        }
        result as i32
    }

    pub unsafe fn get_trimmed_offset_and_length(&self) -> pair<usize, usize> {
        if self.length() == 0 {
            return pair::<usize, usize>::from_pair(make_pair::<i32, i32, _, _, _, _>(0, 0));
        }
        let mut start: usize = 0;
        let mut end = self.length().wrapping_sub(1);
        // skip white space from start
        while start <= end && is_space_or_new_line(*self.characters16().add(start)) {
            start = start.wrapping_add(1);
        }
        // only white space
        if start > end {
            return pair::<usize, usize>::from_pair(make_pair::<i32, i32, _, _, _, _>(0, 0));
        }
        // skip white space from end
        while end != 0 && is_space_or_new_line(*self.characters16().add(end)) {
            end -= 1;
        }
        make_pair::<Ptr<usize>, usize, _, _, _, _>(start, end.wrapping_add(1).wrapping_sub(start))
    }

    pub unsafe fn strip_white_space(&self, ret: Ptr<Self>) {
        let offset_and_length = self.get_trimmed_offset_and_length();
        if offset_and_length.second == 0 {
            *ret.m() = Self::new();
            return;
        }
        if offset_and_length.first == 0 && offset_and_length.second == self.length().wrapping_sub(1) {
            *ret.m() = Self::new_copy(self.p());
            return;
        }
        self.substring(ret, offset_and_length.first, offset_and_length.second);
    }
}

impl String16Builder {
    pub unsafe fn construct(&self) { self.m().m_buffer = vector::<u16, allocator<u16>>::new(); }

    pub unsafe fn append(&self, s: Ptr<String16>) {
        self.m_buffer.insert_copy_with_last_wrap_iter(
            __wrap_iter::from_ptr(self.m_buffer.end_mut()),
            s.characters16(),
            s.characters16().add(s.length()),
        );
    }
}

rt::forward!(String16Builder as Append<Ptr<String16>>: append(&self, s: Ptr<String16>) = Self::append);

impl String16Builder {
    pub unsafe fn append_u16(&self, c: u16) { self.m_buffer.push_back_copy(c); }
}

rt::forward!(String16Builder as Append<u16>: append(&self, c: u16) = Self::append_u16);

impl String16Builder {
    pub unsafe fn append_i8(&self, c: i8) {
        let u = c as u16;
        self.m_buffer.push_back_copy(u);
    }
}

rt::forward!(String16Builder as Append<i8>: append(&self, c: i8) = Self::append_i8);

impl String16Builder {
    pub unsafe fn append_u16_ptr(&self, characters: Ptr<u16>, length: usize) {
        self.m_buffer.insert_copy_with_last_ptr(
            __wrap_iter::from_ptr(self.m_buffer.end_mut()),
            characters,
            characters.add(length),
        );
    }

    pub unsafe fn append_str(&self, characters: Ptr<i8>, length: usize) {
        self.m_buffer.insert_copy_with_last_wrap_iter(
            __wrap_iter::from_ptr(self.m_buffer.end_mut()),
            characters,
            characters.add(length),
        );
    }

    pub unsafe fn append_number(&self, number: i32) {
        let buffer_size: i32 = 12;
        rt::local!(buffer, [i8; 12]);
        let chars = OS::snprintf(buffer.cast(), buffer_size as usize, c"%d".p(), rt::va!(number));
        rt::dcheck!(0 <= chars);
        self.m_buffer.insert_copy_with_last_wrap_iter(
            __wrap_iter::from_ptr(self.m_buffer.end_mut()),
            buffer.cast(),
            buffer.cast::<i8>().offset(chars as isize),
        );
    }

    pub unsafe fn append_number_usize(&self, number: usize) {
        let buffer_size: i32 = 21;
        rt::local!(buffer, [i8; 21]);
        let chars = OS::snprintf(buffer.cast(), buffer_size as usize, c"%zu".p(), rt::va!(number));
        rt::dcheck!(0 <= chars);
        self.m_buffer.insert_copy_with_last_wrap_iter(
            __wrap_iter::from_ptr(self.m_buffer.end_mut()),
            buffer.cast(),
            buffer.cast::<i8>().offset(chars as isize),
        );
    }

    pub unsafe fn append_unsigned_as_hex(&self, number: usize) {
        let buffer_size: i32 = 17;
        rt::local!(buffer, [i8; 17]);
        let chars = OS::snprintf(buffer.cast(), buffer_size as usize, c"%016lx".p(), rt::va!(number));
        rt::dcheck!(0 <= chars);
        self.m_buffer.insert_copy_with_last_wrap_iter(
            __wrap_iter::from_ptr(self.m_buffer.end_mut()),
            buffer.cast(),
            buffer.cast::<i8>().offset(chars as isize),
        );
    }

    pub unsafe fn append_unsigned_as_hex_u32(&self, number: u32) {
        let buffer_size: i32 = 9;
        rt::local!(buffer, [i8; 9]);
        let chars = OS::snprintf(buffer.cast(), buffer_size as usize, c"%08x".p(), rt::va!(number));
        rt::dcheck!(0 <= chars);
        self.m_buffer.insert_copy_with_last_wrap_iter(
            __wrap_iter::from_ptr(self.m_buffer.end_mut()),
            buffer.cast(),
            buffer.cast::<i8>().offset(chars as isize),
        );
    }

    pub unsafe fn append_unsigned_as_hex_u8(&self, number: u8) {
        let buffer_size: i32 = 3;
        let mut buffer = rt::room!([i8; 3]);
        let chars = OS::snprintf(buffer.p().cast(), buffer_size as usize, c"%02x".p(), rt::va!(number as i32));
        rt::dcheck!(0 <= chars);
        self.m_buffer.insert_copy_with_last_wrap_iter(
            __wrap_iter::from_ptr(self.m_buffer.end_mut()),
            buffer.p().cast(),
            buffer.p().cast::<i8>().offset(chars as isize),
        );
    }

    pub unsafe fn to_string(&self, ret: Ptr<String16>) {
        ret.construct_with_size(self.m_buffer.data_mut(), self.m_buffer.size());
    }

    pub unsafe fn reserve_capacity(&self, capacity: usize) { self.m_buffer.reserve(capacity); }
}

impl String16 {
    pub unsafe fn from_utf8(ret: Ptr<Self>, string_start: Ptr<i8>, length: usize) {
        rt::object!(u16string, t = utf8_to_utf16(string_start, length));
        ret.construct_from_u16string(t);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn from_utf16_le(ret: Ptr<Self>, string_start: Ptr<u16>, length: usize) {
        // No need to do anything on little endian machines.
        ret.construct_with_size(string_start, length);
    }

    pub unsafe fn from_utf16_le_2(ret: Ptr<Self>, string_start: Ptr<u16>, length: usize) {
        Self::from_utf16_le(ret, string_start, length);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn utf8(&self, ret: Ptr<string::string>) { utf16_to_utf8(ret, self.m_impl.data(), self.m_impl.size()); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/string_16.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
