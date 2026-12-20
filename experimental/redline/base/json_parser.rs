// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/json_parser.cc, experimental/redline/base/json_parser.h

use crate::experimental::redline::base::json::json_quote;
use crate::experimental::redline::base::log::string_printf;
use crate::imports::strtod;
use crate::include::v8_maybe::{AssignMove, Destroy, New, NewWithZone};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::allocator;
use crate::lib::string::{add_copy_copy_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringPairJsonValue, vector};

/// A parsed JSON document (configuration files, saved state). Small and
/// strict: no comments, no trailing commas, numbers are doubles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonValue {
    pub type_: JsonValueType,
    pub bool_: bool,
    pub number: f64,
    pub string: string,
    pub array: vector<JsonValue, allocator<JsonValue>>,
    pub object: VectorStringPairJsonValue,
}

impl JsonValue {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            type_: (*other).type_,
            bool_: (*other).bool_,
            number: (*other).number,
            string: string::new_copy(&raw const (*other).string),
            array: vector::<Self, allocator<Self>>::new_copy_vector_2(&raw const (*other).array),
            object: VectorStringPairJsonValue::new_copy_string(&raw const (*other).object),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            type_: (*other).type_,
            bool_: (*other).bool_,
            number: (*other).number,
            string: string::new_move(&raw mut (*other).string),
            array: vector::<Self, allocator<Self>>::new_move(&raw mut (*other).array),
            object: VectorStringPairJsonValue::new_move(&raw mut (*other).object),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).type_ = (*other).type_;
        (*this).bool_ = (*other).bool_;
        (*this).number = (*other).number;
        string::assign_str_str_2(&raw mut (*this).string, &raw const (*other).string);
        vector::<Self, allocator<Self>>::assign_x_vector_2(&raw mut (*this).array, &raw const (*other).array);
        VectorStringPairJsonValue::assign_x_string(&raw mut (*this).object, &raw const (*other).object);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).type_ = (*other).type_;
        (*this).bool_ = (*other).bool_;
        (*this).number = (*other).number;
        string::assign_move(&raw mut (*this).string, &raw mut (*other).string);
        vector::<Self, allocator<Self>>::assign_move_move(&raw mut (*this).array, &raw mut (*other).array);
        VectorStringPairJsonValue::assign_move_string(&raw mut (*this).object, &raw mut (*other).object);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringPairJsonValue::destroy_6(&raw mut (*this).object);
        vector::<Self, allocator<Self>>::destroy_2(&raw mut (*this).array);
        string::destroy(&raw mut (*this).string);
    }
}

rt::forward!(JsonValue as NewWithZone<*const JsonValue, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(JsonValue as NewWithZone<*mut JsonValue, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(JsonValue as AssignMove<*const JsonValue, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(JsonValue as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            type_: JsonValueType::Null,
            bool_: false,
            number: 0.0,
            string: string::new(),
            array: vector::<Self, allocator<Self>>::new(),
            object: VectorStringPairJsonValue::new(),
        }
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
    pub unsafe fn as_string(this: *const Self) -> *const string { &raw const (*this).string }

    #[inline]
    pub unsafe fn as_array(this: *const Self) -> *const vector<Self, allocator<Self>> { &raw const (*this).array }

    #[inline]
    pub unsafe fn as_object(this: *const Self) -> *const VectorStringPairJsonValue { &raw const (*this).object }
}

impl rt::Destroy for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonValue) { JsonValue::destroy(this) }
}

rt::forward!(JsonValue as New: new() -> Self = Self::new);

pub static NULL_VALUE: rt::Const<JsonValue> = rt::Const::new(rt::zeroed());

impl JsonValue {
    /// Object member lookup; returns a null value for missing keys.
    pub unsafe fn get(this: *const Self, key: string_view) -> *const Self {
        let mut begin = VectorStringPairJsonValue::begin(&raw const (*this).object);
        let end = VectorStringPairJsonValue::end(&raw const (*this).object);
        while !eq_wrap_iter_wrap_iter::<pair<string, Self>>(begin, end) {
            let parts = begin.deref();
            let k = &raw const (*parts).first;
            let v = &raw const (*parts).second;
            if eq(key, string::to_string_view(k)) {
                return v;
            }
            __wrap_iter::<*const pair<string, Self>>::inc(&raw mut begin);
        }
        NULL_VALUE.p()
    }

    pub unsafe fn has(this: *const Self, key: string_view) -> bool {
        let mut begin = VectorStringPairJsonValue::begin(&raw const (*this).object);
        let end = VectorStringPairJsonValue::end(&raw const (*this).object);
        while !eq_wrap_iter_wrap_iter::<pair<string, Self>>(begin, end) {
            let parts = begin.deref();
            let k = &raw const (*parts).first;
            if eq(key, string::to_string_view(k)) {
                return true;
            }
            __wrap_iter::<*const pair<string, Self>>::inc(&raw mut begin);
        }
        false
    }

    /// Typed getters with defaults (also used for missing keys).
    pub unsafe fn get_number(this: *const Self, key: string_view, fallback: f64) -> f64 {
        let v = Self::get(this, key);
        if Self::is_number(v) { Self::as_number(v) } else { fallback }
    }

    pub unsafe fn get_int(this: *const Self, key: string_view, fallback: isize) -> isize {
        let v = Self::get(this, key);
        if Self::is_number(v) { Self::as_int(v) } else { fallback }
    }

    pub unsafe fn get_bool(this: *const Self, key: string_view, fallback: bool) -> bool {
        let v = Self::get(this, key);
        if Self::is_bool(v) { Self::as_bool(v) } else { fallback }
    }

    pub unsafe fn get_string(ret: *mut string, this: *const Self, key: string_view, fallback: string_view) {
        let v = Self::get(this, key);
        *ret = if Self::is_string(v) {
            string::new_copy(Self::as_string(v))
        } else {
            string::with_t(fallback, rt::zeroed!(allocator<i8>))
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser {
    pub text: string_view,
    pub pos: usize,
    pub line: i32,
    pub error: string,
}

impl JsonParser {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).error); }

    #[inline]
    pub unsafe fn new(text: string_view) -> Self { Self { text, pos: 0, line: 1, error: string::new() } }

    #[inline]
    pub unsafe fn parse(this: *mut Self, out: *mut JsonValue, error: *mut string) -> bool {
        Self::skip_whitespace(this);
        if !Self::parse_value(this, out, 0) {
            {
                rt::temp!(t, string);
                string_printf(
                    t.p(),
                    c"%d:%d: %s".as_ptr(),
                    rt::va!((*this).line, Self::column(this), string::c_str(&raw const (*this).error)),
                );
                string::assign_move(error, t.live());
            }
            return false;
        }
        Self::skip_whitespace(this);
        if (*this).pos != (*this).text.size() {
            {
                rt::temp!(t, string);
                string_printf(t.p(), c"%d:%d: trailing characters".as_ptr(), rt::va!((*this).line, Self::column(this)));
                string::assign_move(error, t.live());
            }
            return false;
        }
        true
    }

    pub const MAX_DEPTH: i32 = 64;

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
        string::assign_str_2(&raw mut (*this).error, message);
        false
    }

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
        let digits = move || -> bool {
            let before = (*this).pos;
            while (*this).pos < (*this).text.size()
                && *(*this).text.index((*this).pos) >= b'0' as i8
                && *(*this).text.index((*this).pos) <= b'9' as i8
            {
                (*this).pos = (*this).pos.wrapping_add(1);
            }
            (*this).pos > before
        };
        if !digits() {
            return Self::fail(this, c"invalid number".as_ptr());
        }
        if (*this).pos < (*this).text.size() && *(*this).text.index((*this).pos) as u8 == b'.' {
            (*this).pos = (*this).pos.wrapping_add(1);
            if !digits() {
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
            if !digits() {
                return Self::fail(this, c"invalid number".as_ptr());
            }
        }
        rt::scoped!(
            string,
            literal = string::with_t(
                (*this).text.substr_i8(start, (*this).pos.wrapping_sub(start)),
                rt::zeroed!(allocator<i8>)
            )
        );
        (*out).type_ = JsonValueType::Number;
        (*out).number = strtod(string::c_str(&raw const literal), std::ptr::null_mut::<*mut i8>());
        true
    }

    #[inline]
    pub unsafe fn append_utf8(out: *mut string, code_point: u32) {
        if code_point < 0x80 {
            string::push_back(out, code_point as i8);
        } else if code_point < 0x800 {
            string::push_back(out, (0xC0 | (code_point >> 6)) as i8);
            string::push_back(out, (0x80 | (code_point & 0x3F)) as i8);
        } else if code_point < 0x10000 {
            string::push_back(out, (0xE0 | (code_point >> 12)) as i8);
            string::push_back(out, (0x80 | ((code_point >> 6) & 0x3F)) as i8);
            string::push_back(out, (0x80 | (code_point & 0x3F)) as i8);
        } else {
            string::push_back(out, (0xF0 | (code_point >> 18)) as i8);
            string::push_back(out, (0x80 | ((code_point >> 12) & 0x3F)) as i8);
            string::push_back(out, (0x80 | ((code_point >> 6) & 0x3F)) as i8);
            string::push_back(out, (0x80 | (code_point & 0x3F)) as i8);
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
    pub unsafe fn parse_string(this: *mut Self, out: *mut string) -> bool {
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
                string::push_back(out, c);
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
                    string::push_back(out, b'"' as i8);
                }
                b'\\' => {
                    string::push_back(out, 92);
                }
                b'/' => {
                    string::push_back(out, b'/' as i8);
                }
                b'b' => {
                    string::push_back(out, 8);
                }
                b'f' => {
                    string::push_back(out, 12);
                }
                b'n' => {
                    string::push_back(out, b'\n' as i8);
                }
                b'r' => {
                    string::push_back(out, 13);
                }
                b't' => {
                    string::push_back(out, 9);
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
            vector::<JsonValue, allocator<JsonValue>>::emplace_back_3(&raw mut (*out).array);
            if !Self::parse_value(
                this,
                vector::<JsonValue, allocator<JsonValue>>::back_mut(&raw mut (*out).array),
                depth.wrapping_add(1),
            ) {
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
            rt::scoped!(string, key = string::new());
            if !Self::parse_string(this, &raw mut key) {
                return false;
            }
            Self::skip_whitespace(this);
            if (*this).pos >= (*this).text.size() || *(*this).text.index((*this).pos) as u8 != b':' {
                return Self::fail(this, c"expected ':'".as_ptr());
            }
            (*this).pos = (*this).pos.wrapping_add(1);
            Self::skip_whitespace(this);
            VectorStringPairJsonValue::emplace_back_string_basic_string(
                &raw mut (*out).object,
                &raw mut key,
                &mut rt::scoped(JsonValue::new()).0,
            );
            if !Self::parse_value(
                this,
                &raw mut (*VectorStringPairJsonValue::back_mut(&raw mut (*out).object)).second,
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
    pub unsafe fn parse(text: string_view, out: *mut Self, error: *mut string) -> bool {
        Self::assign_move(out, &mut rt::scoped(Self::new()).0);
        rt::scoped!(JsonParser, parser = JsonParser::new(text));
        JsonParser::parse(&raw mut parser, out, error)
    }

    /// Serializes back to compact JSON (for round-trip tests and dumps).
    pub unsafe fn to_string(ret: *mut string, this: *const Self) {
        match (*this).type_ {
            JsonValueType::Null => {
                *ret = string::with_s(c"null".as_ptr(), rt::zeroed!(allocator<i8>));
            }
            JsonValueType::Bool => {
                *ret = string::with_s(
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
                json_quote(ret, string::to_string_view(&raw const (*this).string));
            }
            JsonValueType::Array => {
                rt::scoped!(string, out = string::with_s(c"[".as_ptr(), rt::zeroed!(allocator<i8>)));
                let mut i: usize = 0;
                while i < vector::<Self, allocator<Self>>::size(&raw const (*this).array) {
                    if i != 0 {
                        string::add_assign_i8(&raw mut out, b',' as i8);
                    }
                    {
                        rt::temp!(t, string);
                        Self::to_string(t.p(), vector::<Self, allocator<Self>>::index(&raw const (*this).array, i));
                        string::add_assign(&raw mut out, t.live());
                    }
                    i += 1;
                }
                add_copy_copy_str(ret, &raw const out, c"]".as_ptr());
            }
            JsonValueType::Object => {
                rt::scoped!(string, out = string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>)));
                let mut i: usize = 0;
                while i < VectorStringPairJsonValue::size(&raw const (*this).object) {
                    if i != 0 {
                        string::add_assign_i8(&raw mut out, b',' as i8);
                    }
                    {
                        rt::temp!(t, string);
                        json_quote(
                            t.p(),
                            string::to_string_view(
                                &raw const (*VectorStringPairJsonValue::index(&raw const (*this).object, i)).first,
                            ),
                        );
                        string::add_assign(&raw mut out, t.live());
                    }
                    string::add_assign_i8(&raw mut out, b':' as i8);
                    {
                        rt::temp!(t, string);
                        Self::to_string(
                            t.p(),
                            &raw const (*VectorStringPairJsonValue::index(&raw const (*this).object, i)).second,
                        );
                        string::add_assign(&raw mut out, t.live());
                    }
                    i += 1;
                }
                add_copy_copy_str(ret, &raw const out, c"}".as_ptr());
            }
        }
    }
}
