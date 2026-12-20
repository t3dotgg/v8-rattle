// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/json_parser.cc, experimental/redline/base/json_parser.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::imports::strtod;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, add_str_string, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringBasicStringJsonValue;
use crate::lib::vector::{VectorJsonValue, VectorStringPairAllocatorJsonValue};
#[cfg(feature = "redline")]
use crate::experimental::redline::base::json::json_quote;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::log::string_printf;

/// A parsed JSON document (configuration files, saved state). Small and
/// strict: no comments, no trailing commas, numbers are doubles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonValue {
    pub type_: JsonValueType,
    pub bool_: bool,
    pub number: f64,
    pub string: basic_string<i8>,
    pub array: VectorJsonValue,
    pub object: VectorStringPairAllocatorJsonValue,
}

pub trait ConstructCopy<T, const N: usize, U, V, W, X, Y, Z, T2, T2_2, T2_3, T2_4, const M: usize>: Sized {
    unsafe fn construct_copy(this: *mut Self, __x: T);
}

impl JsonValue {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        (*this).bool_ = (*p1).bool_;
        (*this).number = (*p1).number;
        <basic_string<i8>>::construct_copy(&raw mut (*this).string, &raw const (*p1).string);
        VectorJsonValue::construct_copy_vector_3(&raw mut (*this).array, &raw const (*p1).array);
        VectorStringPairAllocatorJsonValue::construct_copy_vector_3(&raw mut (*this).object, &raw const (*p1).object);
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        (*this).bool_ = (*p1).bool_;
        (*this).number = (*p1).number;
        <basic_string<i8>>::construct_move(&raw mut (*this).string, &raw mut (*p1).string);
        (*this).array = VectorJsonValue::new_move(&raw mut (*p1).array);
        (*this).object = VectorStringPairAllocatorJsonValue::new_move(&raw mut (*p1).object);
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).bool_ = (*p1).bool_;
        (*this).number = (*p1).number;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).string, &raw const (*p1).string);
        VectorJsonValue::assign_x_vector_2(&raw mut (*this).array, &raw const (*p1).array);
        VectorStringPairAllocatorJsonValue::assign_x_string_pair_vector(
            &raw mut (*this).object,
            &raw const (*p1).object,
        );
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).bool_ = (*p1).bool_;
        (*this).number = (*p1).number;
        <basic_string<i8>>::assign_move(&raw mut (*this).string, &raw mut (*p1).string);
        VectorJsonValue::assign_move_move(&raw mut (*this).array, &raw mut (*p1).array);
        VectorStringPairAllocatorJsonValue::assign_move_string(&raw mut (*this).object, &raw mut (*p1).object);
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringPairAllocatorJsonValue::destroy_5(&raw mut (*this).object);
        VectorJsonValue::destroy_2(&raw mut (*this).array);
        <basic_string<i8>>::destroy(&raw mut (*this).string);
    }
}

#[cfg(feature = "redline")]
impl ConstructCopy<*const JsonValue, 0, (), (), (), (), (), (), (), (), (), (), 0> for JsonValue {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { JsonValue::construct_copy(this, p1) }
}

#[cfg(feature = "redline")]
impl ConstructCopy<*mut JsonValue, 0, (), (), (), (), (), (), (), (), (), (), 0> for JsonValue {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { JsonValue::construct_move(this, p1) }
}

#[cfg(feature = "redline")]
impl AssignMove<*const JsonValue, (), ()> for JsonValue {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { JsonValue::assign(this, p1) }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { JsonValue::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JsonValueType {
    Null,
    Bool,
    Number,
    String,
    Array,
    Object,
}

impl JsonValue {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).type_ = JsonValueType::Null;
        (*this).bool_ = false;
        (*this).number = 0.0;
        <basic_string<i8>>::construct(&raw mut (*this).string);
        (*this).array = VectorJsonValue::new();
        (*this).object = VectorStringPairAllocatorJsonValue::new();
    }

    #[inline]
    pub unsafe fn is_null(this: *const Self) -> bool { matches!((*this).type_, JsonValueType::Null) }

    #[inline]
    pub unsafe fn is_bool(this: *const Self) -> bool { matches!((*this).type_, JsonValueType::Bool) }

    #[inline]
    pub unsafe fn is_number(this: *const Self) -> bool { matches!((*this).type_, JsonValueType::Number) }

    #[inline]
    pub unsafe fn is_string(this: *const Self) -> bool { matches!((*this).type_, JsonValueType::String) }

    #[inline]
    pub unsafe fn is_array(this: *const Self) -> bool { matches!((*this).type_, JsonValueType::Array) }

    #[inline]
    pub unsafe fn is_object(this: *const Self) -> bool { matches!((*this).type_, JsonValueType::Object) }

    #[inline]
    pub unsafe fn as_bool(this: *const Self) -> bool { (*this).bool_ }

    #[inline]
    pub unsafe fn as_number(this: *const Self) -> f64 { (*this).number }

    #[inline]
    pub unsafe fn as_int(this: *const Self) -> isize {
        if !isfinite_f64((*this).number) {
            return 0;
        }
        if (*this).number >= isize::MAX as f64 {
            return isize::MAX;
        }
        if (*this).number <= isize::MIN as f64 {
            return isize::MIN;
        }
        rt::f64_to_isize((*this).number)
    }

    #[inline]
    pub unsafe fn as_string(this: *const Self) -> *const basic_string<i8> { &raw const (*this).string }

    #[inline]
    pub unsafe fn as_array(this: *const Self) -> *const VectorJsonValue { &raw const (*this).array }

    #[inline]
    pub unsafe fn as_object(this: *const Self) -> *const VectorStringPairAllocatorJsonValue {
        &raw const (*this).object
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonValue) { JsonValue::destroy(this) }
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

#[cfg(feature = "redline")]
impl Construct for JsonValue {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { JsonValue::construct(this) }
}

pub static NULL_VALUE: rt::Const<JsonValue> = rt::Const::new(rt::zeroed());

impl JsonValue {
    /// Object member lookup; returns a null value for missing keys.
    #[cfg(feature = "redline")]
    pub unsafe fn get(this: *const Self, key: basic_string_view<i8, CharTraitsI8>) -> *const Self {
        let mut begin = VectorStringPairAllocatorJsonValue::begin_const(&raw const (*this).object);
        let end = VectorStringPairAllocatorJsonValue::end_const(&raw const (*this).object);
        while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
            let parts = begin.deref();
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            if eq(key, <basic_string<i8>>::to_string_view(k)) {
                return v;
            }
            __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
        }
        NULL_VALUE.p()
    }

    #[cfg(feature = "redline")]
    pub unsafe fn has(this: *const Self, key: basic_string_view<i8, CharTraitsI8>) -> bool {
        let mut begin = VectorStringPairAllocatorJsonValue::begin_const(&raw const (*this).object);
        let end = VectorStringPairAllocatorJsonValue::end_const(&raw const (*this).object);
        while !eq_wrap_iter_wrap_iter::<PairStringBasicStringJsonValue>(begin, end) {
            let parts = begin.deref();
            let k = &raw const (*parts).first;
            if eq(key, <basic_string<i8>>::to_string_view(k)) {
                return true;
            }
            __wrap_iter::<*const PairStringBasicStringJsonValue>::inc(&raw mut begin);
        }
        false
    }

    /// Typed getters with defaults (also used for missing keys).
    #[cfg(feature = "redline")]
    pub unsafe fn get_number(this: *const Self, key: basic_string_view<i8, CharTraitsI8>, fallback: f64) -> f64 {
        let v = Self::get(this, key);
        if Self::is_number(v) { Self::as_number(v) } else { fallback }
    }

    #[cfg(feature = "redline")]
    pub unsafe fn get_int(this: *const Self, key: basic_string_view<i8, CharTraitsI8>, fallback: isize) -> isize {
        let v = Self::get(this, key);
        if Self::is_number(v) { Self::as_int(v) } else { fallback }
    }

    #[cfg(feature = "redline")]
    pub unsafe fn get_bool(this: *const Self, key: basic_string_view<i8, CharTraitsI8>, fallback: bool) -> bool {
        let v = Self::get(this, key);
        if Self::is_bool(v) { Self::as_bool(v) } else { fallback }
    }

    #[cfg(feature = "redline")]
    pub unsafe fn get_string(
        ret: *mut basic_string<i8>,
        this: *const Self,
        key: basic_string_view<i8, CharTraitsI8>,
        fallback: basic_string_view<i8, CharTraitsI8>,
    ) {
        let v = Self::get(this, key);
        if Self::is_string(v) {
            <basic_string<i8>>::construct_copy(ret, Self::as_string(v));
        } else {
            <basic_string<i8>>::construct_with_t(ret, fallback, rt::zeroed!(allocator<i8>));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser {
    pub text: basic_string_view<i8, CharTraitsI8>,
    pub pos: usize,
    pub line: i32,
    pub error: basic_string<i8>,
}

impl JsonParser {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).error); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, text: basic_string_view<i8, CharTraitsI8>) {
        (*this).text = text;
        (*this).pos = 0;
        (*this).line = 1;
        <basic_string<i8>>::construct(&raw mut (*this).error);
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn parse(this: *mut Self, out: *mut JsonValue, error: *mut basic_string<i8>) -> bool {
        Self::skip_whitespace(this);
        if !Self::parse_value(this, out, 0) {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(
                    t.p(),
                    c"%d:%d: %s".as_ptr(),
                    rt::va!((*this).line, Self::column(this), <basic_string<i8>>::c_str(&raw const (*this).error)),
                );
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        Self::skip_whitespace(this);
        if (*this).pos != (*this).text.size() {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"%d:%d: trailing characters".as_ptr(), rt::va!((*this).line, Self::column(this)));
                <basic_string<i8>>::assign_move(error, t.live());
            }
            return false;
        }
        true
    }

    pub const MAX_DEPTH: i32 = 64;

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn column(this: *const Self) -> i32 {
        let line_start =
            (*this).text.rfind_i8(b'\n' as i8, if (*this).pos == 0 { 0 } else { (*this).pos.wrapping_sub(1) });
        let start: usize = if line_start == usize::MAX { 0 } else { line_start + 1 };
        ((*this).pos.wrapping_sub(start) as i32).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn skip_whitespace(this: *mut Self) {
        while (*this).pos < (*this).text.size() {
            let c = *(*this).text.index((*this).pos);
            if c as u8 == b'\n' {
                (*this).line = (*this).line.wrapping_add(1);
            }
            if c as u8 != b' ' && c != 9 && c as u8 != b'\n' && c != 13 {
                break;
            }
            (*this).pos = (*this).pos.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn fail(this: *mut Self, message: *const i8) -> bool {
        <basic_string<i8>>::assign_str_2(&raw mut (*this).error, message);
        false
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn parse_value(this: *mut Self, out: *mut JsonValue, depth: i32) -> bool {
        if depth > Self::MAX_DEPTH {
            return Self::fail(this, c"nesting too deep".as_ptr());
        }
        if (*this).pos >= (*this).text.size() {
            return Self::fail(this, c"unexpected end of input".as_ptr());
        }
        let c = *(*this).text.index((*this).pos);
        if c as u8 == b'{' {
            return Self::parse_object(this, out, depth);
        }
        if c as u8 == b'[' {
            return Self::parse_array(this, out, depth);
        }
        if c as u8 == b'"' {
            (*out).type_ = JsonValueType::String;
            return Self::parse_string(this, &raw mut (*out).string);
        }
        if c as u8 == b't' || c as u8 == b'f' || c as u8 == b'n' {
            return Self::parse_keyword(this, out);
        }
        if c as u8 == b'-' || (c >= b'0' as i8 && c <= b'9' as i8) {
            return Self::parse_number(this, out);
        }
        Self::fail(this, c"unexpected character".as_ptr())
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn parse_keyword(this: *mut Self, out: *mut JsonValue) -> bool {
        let rest = (*this).text.substr_i8((*this).pos, usize::MAX);
        if rest.starts_with_str_2(c"true".as_ptr()) {
            (*this).pos = (*this).pos.wrapping_add(4);
            (*out).type_ = JsonValueType::Bool;
            (*out).bool_ = true;
            return true;
        }
        if rest.starts_with_str_2(c"false".as_ptr()) {
            (*this).pos = (*this).pos.wrapping_add(5);
            (*out).type_ = JsonValueType::Bool;
            (*out).bool_ = false;
            return true;
        }
        if rest.starts_with_str_2(c"null".as_ptr()) {
            (*this).pos = (*this).pos.wrapping_add(4);
            (*out).type_ = JsonValueType::Null;
            return true;
        }
        Self::fail(this, c"invalid literal".as_ptr())
    }

    #[inline]
    pub unsafe fn parse_number(this: *mut Self, out: *mut JsonValue) -> bool {
        let start = (*this).pos;
        if *(*this).text.index((*this).pos) as u8 == b'-' {
            (*this).pos = (*this).pos.wrapping_add(1);
        }
        let digits = ParseNumberClosure { this_: this };
        if !ParseNumberClosure::call(&raw const digits) {
            return Self::fail(this, c"invalid number".as_ptr());
        }
        if (*this).pos < (*this).text.size() && *(*this).text.index((*this).pos) as u8 == b'.' {
            (*this).pos = (*this).pos.wrapping_add(1);
            if !ParseNumberClosure::call(&raw const digits) {
                return Self::fail(this, c"invalid number".as_ptr());
            }
        }
        if (*this).pos < (*this).text.size()
            && (*(*this).text.index((*this).pos) as u8 == b'e' || *(*this).text.index((*this).pos) as u8 == b'E')
        {
            (*this).pos = (*this).pos.wrapping_add(1);
            if (*this).pos < (*this).text.size()
                && (*(*this).text.index((*this).pos) as u8 == b'+' || *(*this).text.index((*this).pos) as u8 == b'-')
            {
                (*this).pos = (*this).pos.wrapping_add(1);
            }
            if !ParseNumberClosure::call(&raw const digits) {
                return Self::fail(this, c"invalid number".as_ptr());
            }
        }
        rt::object!(
            basic_string<i8>,
            literal = <basic_string<i8>>::construct_with_t(
                (*this).text.substr_i8(start, (*this).pos.wrapping_sub(start)),
                rt::zeroed!(allocator<i8>)
            )
        );
        (*out).type_ = JsonValueType::Number;
        (*out).number = strtod(<basic_string<i8>>::c_str(literal), std::ptr::null_mut::<*mut i8>());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseNumberClosure {
    pub this_: *mut JsonParser,
}

impl ParseNumberClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        let before = (*(*this).this_).pos;
        while (*(*this).this_).pos < (*(*this).this_).text.size()
            && *(*(*this).this_).text.index((*(*this).this_).pos) >= b'0' as i8
            && *(*(*this).this_).text.index((*(*this).this_).pos) <= b'9' as i8
        {
            (*(*this).this_).pos = (*(*this).this_).pos.wrapping_add(1);
        }
        (*(*this).this_).pos > before
    }
}

impl JsonParser {
    #[inline]
    pub unsafe fn append_utf8(out: *mut basic_string<i8>, code_point: u32) {
        if code_point < 0x80 {
            <basic_string<i8>>::push_back(out, code_point as i8);
        } else if code_point < 0x800 {
            <basic_string<i8>>::push_back(out, (0xC0 | (code_point >> 6)) as i8);
            <basic_string<i8>>::push_back(out, (0x80 | (code_point & 0x3F)) as i8);
        } else if code_point < 0x10000 {
            <basic_string<i8>>::push_back(out, (0xE0 | (code_point >> 12)) as i8);
            <basic_string<i8>>::push_back(out, (0x80 | ((code_point >> 6) & 0x3F)) as i8);
            <basic_string<i8>>::push_back(out, (0x80 | (code_point & 0x3F)) as i8);
        } else {
            <basic_string<i8>>::push_back(out, (0xF0 | (code_point >> 18)) as i8);
            <basic_string<i8>>::push_back(out, (0x80 | ((code_point >> 12) & 0x3F)) as i8);
            <basic_string<i8>>::push_back(out, (0x80 | ((code_point >> 6) & 0x3F)) as i8);
            <basic_string<i8>>::push_back(out, (0x80 | (code_point & 0x3F)) as i8);
        }
    }

    #[inline]
    pub unsafe fn parse_hex4(this: *mut Self, out: *mut u32) -> bool {
        if (*this).pos.wrapping_add(4) > (*this).text.size() {
            return Self::fail(this, c"truncated \\u escape".as_ptr());
        }
        let mut value: u32 = 0;
        for _ in 0..4i32 {
            let v = (*this).pos;
            (*this).pos = v.wrapping_add(1);
            let c = *(*this).text.index(v);
            value <<= 4;
            if c >= b'0' as i8 && c <= b'9' as i8 {
                value |= (c as u32).wrapping_sub(b'0' as u32);
            } else if c >= b'a' as i8 && c <= b'f' as i8 {
                value |= (c as u32).wrapping_sub(b'a' as u32).wrapping_add(10);
            } else if c >= b'A' as i8 && c <= b'F' as i8 {
                value |= (c as u32).wrapping_sub(b'A' as u32).wrapping_add(10);
            } else {
                return Self::fail(this, c"invalid \\u escape".as_ptr());
            }
        }
        *out = value;
        true
    }

    #[inline]
    pub unsafe fn parse_string(this: *mut Self, out: *mut basic_string<i8>) -> bool {
        (*this).pos = (*this).pos.wrapping_add(1); // opening quote
        loop {
            if (*this).pos >= (*this).text.size() {
                return Self::fail(this, c"unterminated string".as_ptr());
            }
            let v = (*this).pos;
            (*this).pos = v.wrapping_add(1);
            let c = *(*this).text.index(v);
            if c as u8 == b'"' {
                return true;
            }
            if c as u8 == b'\n' {
                return Self::fail(this, c"newline in string".as_ptr());
            }
            if c != 92 {
                <basic_string<i8>>::push_back(out, c);
                continue;
            }
            if (*this).pos >= (*this).text.size() {
                return Self::fail(this, c"unterminated escape".as_ptr());
            }
            let v_2 = (*this).pos;
            (*this).pos = v_2.wrapping_add(1);
            let e = *(*this).text.index(v_2);
            match e as u8 {
                b'"' => {
                    <basic_string<i8>>::push_back(out, b'"' as i8);
                }
                b'\\' => {
                    <basic_string<i8>>::push_back(out, 92);
                }
                b'/' => {
                    <basic_string<i8>>::push_back(out, b'/' as i8);
                }
                b'b' => {
                    <basic_string<i8>>::push_back(out, 8);
                }
                b'f' => {
                    <basic_string<i8>>::push_back(out, 12);
                }
                b'n' => {
                    <basic_string<i8>>::push_back(out, b'\n' as i8);
                }
                b'r' => {
                    <basic_string<i8>>::push_back(out, 13);
                }
                b't' => {
                    <basic_string<i8>>::push_back(out, 9);
                }
                b'u' => {
                    let mut code_point: u32 = 0;
                    if !Self::parse_hex4(this, &raw mut code_point) {
                        return false;
                    }
                    if code_point >= 0xD800
                        && code_point < 0xDC00
                        && (*this).pos.wrapping_add(6) <= (*this).text.size()
                        && *(*this).text.index((*this).pos) == 92
                        && *(*this).text.index((*this).pos.wrapping_add(1)) as u8 == b'u'
                    {
                        let saved_pos = (*this).pos;
                        (*this).pos = (*this).pos.wrapping_add(2);
                        let mut low: u32 = 0;
                        if !Self::parse_hex4(this, &raw mut low) {
                            return false;
                        }
                        if low >= 0xDC00 && low <= 0xDFFF {
                            code_point = 0x10000u32
                                .wrapping_add(code_point.wrapping_sub(0xD800) << 10)
                                .wrapping_add(low.wrapping_sub(0xDC00));
                        } else {
                            (*this).pos = saved_pos;
                        }
                    }
                    Self::append_utf8(out, code_point);
                }
                _ => return Self::fail(this, c"invalid escape".as_ptr()),
            }
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn parse_array(this: *mut Self, out: *mut JsonValue, depth: i32) -> bool {
        (*this).pos = (*this).pos.wrapping_add(1); // [
        (*out).type_ = JsonValueType::Array;
        Self::skip_whitespace(this);
        if (*this).pos < (*this).text.size() && *(*this).text.index((*this).pos) as u8 == b']' {
            (*this).pos = (*this).pos.wrapping_add(1);
            return true;
        }
        loop {
            Self::skip_whitespace(this);
            VectorJsonValue::emplace_back_2(&raw mut (*out).array);
            if !Self::parse_value(this, VectorJsonValue::back(&raw mut (*out).array), depth.wrapping_add(1)) {
                return false;
            }
            Self::skip_whitespace(this);
            if (*this).pos >= (*this).text.size() {
                return Self::fail(this, c"unterminated array".as_ptr());
            }
            let v = (*this).pos;
            (*this).pos = v.wrapping_add(1);
            let c = *(*this).text.index(v);
            if c as u8 == b']' {
                return true;
            }
            if c as u8 != b',' {
                return Self::fail(this, c"expected ',' or ']'".as_ptr());
            }
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn parse_object(this: *mut Self, out: *mut JsonValue, depth: i32) -> bool {
        (*this).pos = (*this).pos.wrapping_add(1); // {
        (*out).type_ = JsonValueType::Object;
        Self::skip_whitespace(this);
        if (*this).pos < (*this).text.size() && *(*this).text.index((*this).pos) as u8 == b'}' {
            (*this).pos = (*this).pos.wrapping_add(1);
            return true;
        }
        loop {
            Self::skip_whitespace(this);
            if (*this).pos >= (*this).text.size() || *(*this).text.index((*this).pos) as u8 != b'"' {
                return Self::fail(this, c"expected object key".as_ptr());
            }
            rt::object!(basic_string<i8>, key = <basic_string<i8>>::construct());
            if !Self::parse_string(this, key) {
                return false;
            }
            Self::skip_whitespace(this);
            if (*this).pos >= (*this).text.size() || *(*this).text.index((*this).pos) as u8 != b':' {
                return Self::fail(this, c"expected ':'".as_ptr());
            }
            (*this).pos = (*this).pos.wrapping_add(1);
            Self::skip_whitespace(this);
            {
                rt::temp!(t, JsonValue);
                JsonValue::construct(t.p());
                VectorStringPairAllocatorJsonValue::emplace_back_move_8(&raw mut (*out).object, key, t.live());
            }
            if !Self::parse_value(
                this,
                &raw mut (*VectorStringPairAllocatorJsonValue::back(&raw mut (*out).object)).second,
                depth.wrapping_add(1),
            ) {
                return false;
            }
            Self::skip_whitespace(this);
            if (*this).pos >= (*this).text.size() {
                return Self::fail(this, c"unterminated object".as_ptr());
            }
            let v = (*this).pos;
            (*this).pos = v.wrapping_add(1);
            let c = *(*this).text.index(v);
            if c as u8 == b'}' {
                return true;
            }
            if c as u8 != b',' {
                return Self::fail(this, c"expected ',' or '}'".as_ptr());
            }
        }
    }
}

impl rt::Destroy for JsonParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser) { JsonParser::destroy(this) }
}

impl JsonValue {
    /// Parses `text`; on error returns false and sets `error` ("line:col: msg").
    #[cfg(feature = "redline")]
    pub unsafe fn parse(
        text: basic_string_view<i8, CharTraitsI8>,
        out: *mut Self,
        error: *mut basic_string<i8>,
    ) -> bool {
        {
            rt::temp!(t, Self);
            Self::construct(t.p());
            Self::assign_move(out, t.live());
        }
        rt::object!(parser = JsonParser::construct(text));
        JsonParser::parse(parser, out, error)
    }

    /// Serializes back to compact JSON (for round-trip tests and dumps).
    #[cfg(feature = "redline")]
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        match (*this).type_ {
            JsonValueType::Null => {
                <basic_string<i8>>::construct_with_s(ret, c"null".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            JsonValueType::Bool => {
                <basic_string<i8>>::construct_with_s(
                    ret,
                    if (*this).bool_ { c"true".as_ptr() } else { c"false".as_ptr() },
                    rt::zeroed!(allocator<i8>),
                );
            }
            JsonValueType::Number => {
                if isfinite_f64((*this).number)
                    && (*this).number == rt::math::floor((*this).number)
                    && rt::math::fabs((*this).number) < 1e15
                {
                    string_printf(ret, c"%lld".as_ptr(), rt::va!(rt::f64_to_i64((*this).number)));
                    return;
                }
                string_printf(ret, c"%.17g".as_ptr(), rt::va!((*this).number));
            }
            JsonValueType::String => {
                json_quote(ret, <basic_string<i8>>::to_string_view(&raw const (*this).string));
            }
            JsonValueType::Array => {
                rt::object!(
                    basic_string<i8>,
                    out = <basic_string<i8>>::construct_with_s(c"[".as_ptr(), rt::zeroed!(allocator<i8>))
                );
                let mut i: usize = 0;
                while i < VectorJsonValue::size(&raw const (*this).array) {
                    if i != 0 {
                        <basic_string<i8>>::add_assign_i8(out, b',' as i8);
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        Self::to_string(t.p(), VectorJsonValue::index_const(&raw const (*this).array, i));
                        <basic_string<i8>>::add_assign(out, t.live());
                    }
                    i += 1;
                }
                add_str_string(ret, out, c"]".as_ptr());
            }
            JsonValueType::Object => {
                rt::object!(
                    basic_string<i8>,
                    out = <basic_string<i8>>::construct_with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>))
                );
                let mut i: usize = 0;
                while i < VectorStringPairAllocatorJsonValue::size(&raw const (*this).object) {
                    if i != 0 {
                        <basic_string<i8>>::add_assign_i8(out, b',' as i8);
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        json_quote(
                            t.p(),
                            <basic_string<i8>>::to_string_view(
                                &raw const (*VectorStringPairAllocatorJsonValue::index_const(
                                    &raw const (*this).object,
                                    i,
                                ))
                                .first,
                            ),
                        );
                        <basic_string<i8>>::add_assign(out, t.live());
                    }
                    <basic_string<i8>>::add_assign_i8(out, b':' as i8);
                    {
                        rt::temp!(t, basic_string<i8>);
                        Self::to_string(
                            t.p(),
                            &raw const (*VectorStringPairAllocatorJsonValue::index_const(&raw const (*this).object, i))
                                .second,
                        );
                        <basic_string<i8>>::add_assign(out, t.live());
                    }
                    i += 1;
                }
                add_str_string(ret, out, c"}".as_ptr());
            }
        }
    }
}
