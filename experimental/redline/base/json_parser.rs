// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/json_parser.cc, experimental/redline/base/json_parser.h

use std::ptr;
use crate::experimental::redline::base::json::json_quote;
use crate::experimental::redline::base::log::string_printf;
use crate::imports::strtod;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::math::isfinite_f64;
use crate::lib::memory::allocator;
use crate::lib::string::{add_string_copy, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{VectorStringPairJsonValue, vector};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            bool_: other.bool_,
            number: other.number,
            string: string::new_copy(other.string.p()),
            array: vector::new_copy_vector(other.array.p()),
            object: VectorStringPairJsonValue::new_copy_vector(other.object.p()),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            bool_: other.bool_,
            number: other.number,
            string: string::new_move(other.string.p()),
            array: vector::new_move(other.array.p()),
            object: VectorStringPairJsonValue::new_move(other.object.p()),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().type_ = other.type_;
        self.m().bool_ = other.bool_;
        self.m().number = other.number;
        self.string.assign_move(other.string.p());
        self.array.assign_move_move(other.array.p());
        self.object.assign_move_move(other.object.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().type_ = other.type_;
        self.m().bool_ = other.bool_;
        self.m().number = other.number;
        self.string.assign_str_str_2(other.string.p());
        self.array.assign_value_vector(other.array.p());
        self.object.assign_value_vector(other.object.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.object.destroy_2();
        self.array.destroy_2();
        self.string.destroy();
    }
}

rt::forward!(JsonValue as NewWithZone<Ptr<JsonValue>, false, (), (), (), false>: new(other: Ptr<JsonValue>) -> Self = Self::new_copy);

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
            array: vector::new(),
            object: VectorStringPairJsonValue::new(),
        }
    }

    #[inline]
    pub unsafe fn is_null(&self) -> bool { matches!(self.type_, JsonValueType::Null) }

    #[inline]
    pub unsafe fn is_bool(&self) -> bool { matches!(self.type_, JsonValueType::Bool) }

    #[inline]
    pub unsafe fn is_number(&self) -> bool { matches!(self.type_, JsonValueType::Number) }

    #[inline]
    pub unsafe fn is_string(&self) -> bool { matches!(self.type_, JsonValueType::String) }

    #[inline]
    pub unsafe fn is_array(&self) -> bool { matches!(self.type_, JsonValueType::Array) }

    #[inline]
    pub unsafe fn is_object(&self) -> bool { matches!(self.type_, JsonValueType::Object) }

    #[inline]
    pub unsafe fn as_bool(&self) -> bool { self.bool_ }

    #[inline]
    pub unsafe fn as_number(&self) -> f64 { self.number }

    #[inline]
    pub unsafe fn as_int(&self) -> isize {
        if !isfinite_f64(self.number) {
            return 0;
        }
        if self.number >= isize::MAX as f64 {
            return isize::MAX;
        }
        if self.number <= isize::MIN as f64 {
            return isize::MIN;
        }
        rt::f64_to_isize(self.number)
    }

    #[inline]
    pub unsafe fn as_string(&self) -> Ptr<string> { self.string.p() }

    #[inline]
    pub unsafe fn as_array(&self) -> Ptr<vector<Self, allocator<Self>>> { self.array.p() }

    #[inline]
    pub unsafe fn as_object(&self) -> Ptr<VectorStringPairJsonValue> { self.object.p() }
}

impl rt::Destroy for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonValue) { JsonValue::destroy(&*this) }
}

rt::forward!(JsonValue as New: new() -> Self = Self::new);

pub static NULL_VALUE: rt::Const<JsonValue> = rt::Const::new(rt::zeroed());

impl JsonValue {
    /// Object member lookup; returns a null value for missing keys.
    pub unsafe fn get(&self, key: string_view) -> Ptr<Self> {
        let begin = self.object.begin();
        let end = self.object.end();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let k = parts.first.p();
            let v = parts.second.p();
            if eq(key, k.to_basic_string_view()) {
                return v;
            }
            begin.inc();
        }
        NULL_VALUE.p()
    }

    pub unsafe fn has(&self, key: string_view) -> bool {
        let begin = self.object.begin();
        let end = self.object.end();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            let k = parts.first.p();
            if eq(key, k.to_basic_string_view()) {
                return true;
            }
            begin.inc();
        }
        false
    }

    /// Typed getters with defaults (also used for missing keys).
    pub unsafe fn get_number(&self, key: string_view, fallback: f64) -> f64 {
        let v = self.get(key);
        if v.is_number() { v.as_number() } else { fallback }
    }

    pub unsafe fn get_int(&self, key: string_view, fallback: isize) -> isize {
        let v = self.get(key);
        if v.is_number() { v.as_int() } else { fallback }
    }

    pub unsafe fn get_bool(&self, key: string_view, fallback: bool) -> bool {
        let v = self.get(key);
        if v.is_bool() { v.as_bool() } else { fallback }
    }

    pub unsafe fn get_string(&self, ret: Ptr<string>, key: string_view, fallback: string_view) {
        let v = self.get(key);
        *ret.m() = if v.is_string() {
            string::new_copy(v.as_string())
        } else {
            string::with_string_view(fallback, rt::zeroed!(allocator<i8>))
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
    pub unsafe fn destroy(&self) { self.error.destroy(); }

    #[inline]
    pub unsafe fn new(text: string_view) -> Self { Self { text, pos: 0, line: 1, error: string::new() } }

    #[inline]
    pub unsafe fn parse(&self, out: Ptr<JsonValue>, error: Ptr<string>) -> bool {
        self.skip_whitespace();
        if !self.parse_value(out, 0) {
            {
                rt::object!(
                    string,
                    t = string_printf(c"%d:%d: %s".p(), rt::va!(self.line, self.column(), self.error.c_str()))
                );
                error.assign_move(t);
            }
            return false;
        }
        self.skip_whitespace();
        if self.pos != self.text.size() {
            {
                rt::object!(
                    string,
                    t = string_printf(c"%d:%d: trailing characters".p(), rt::va!(self.line, self.column()))
                );
                error.assign_move(t);
            }
            return false;
        }
        true
    }

    pub const MAX_DEPTH: i32 = 64;

    #[inline]
    pub unsafe fn column(&self) -> i32 {
        let line_start = self.text.rfind_i8(b'\n' as i8, if self.pos == 0 { 0 } else { self.pos.wrapping_sub(1) });
        let start: usize = if line_start == usize::MAX { 0 } else { line_start.wrapping_add(1) };
        (self.pos.wrapping_sub(start) as i32).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn skip_whitespace(&self) {
        while self.pos < self.text.size() {
            let c = *self.text.index(self.pos);
            if c as u8 == b'\n' {
                self.m().line = self.line.wrapping_add(1);
            }
            if c as u8 != b' ' && c != 9 && c as u8 != b'\n' && c != 13 {
                break;
            }
            self.m().pos = self.pos.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn fail(&self, message: Ptr<i8>) -> bool {
        self.error.assign_str_2(message);
        false
    }

    #[inline]
    pub unsafe fn parse_value(&self, out: Ptr<JsonValue>, depth: i32) -> bool {
        if depth > Self::MAX_DEPTH {
            return self.fail(c"nesting too deep".p());
        }
        if self.pos >= self.text.size() {
            return self.fail(c"unexpected end of input".p());
        }
        let c = *self.text.index(self.pos);
        if c as u8 == b'{' {
            return self.parse_object(out, depth);
        }
        if c as u8 == b'[' {
            return self.parse_array(out, depth);
        }
        if c as u8 == b'"' {
            out.m().type_ = JsonValueType::String;
            return self.parse_string(out.string.p());
        }
        if c as u8 == b't' || c as u8 == b'f' || c as u8 == b'n' {
            return self.parse_keyword(out);
        }
        if c as u8 == b'-' || (c >= b'0' as i8 && c <= b'9' as i8) {
            return self.parse_number(out);
        }
        self.fail(c"unexpected character".p())
    }

    #[inline]
    pub unsafe fn parse_keyword(&self, out: Ptr<JsonValue>) -> bool {
        let rest = self.text.substr_i8(self.pos, usize::MAX);
        if rest.starts_with_str_2(c"true".p()) {
            self.m().pos = self.pos.wrapping_add(4);
            out.m().type_ = JsonValueType::Bool;
            out.m().bool_ = true;
            return true;
        }
        if rest.starts_with_str_2(c"false".p()) {
            self.m().pos = self.pos.wrapping_add(5);
            out.m().type_ = JsonValueType::Bool;
            out.m().bool_ = false;
            return true;
        }
        if rest.starts_with_str_2(c"null".p()) {
            self.m().pos = self.pos.wrapping_add(4);
            out.m().type_ = JsonValueType::Null;
            return true;
        }
        self.fail(c"invalid literal".p())
    }

    #[inline]
    pub unsafe fn parse_number(&self, out: Ptr<JsonValue>) -> bool {
        let start = self.pos;
        if *self.text.index(self.pos) as u8 == b'-' {
            self.m().pos = self.pos.wrapping_add(1);
        }
        let digits = move || -> bool {
            let before = self.pos;
            while self.pos < self.text.size()
                && *self.text.index(self.pos) >= b'0' as i8
                && *self.text.index(self.pos) <= b'9' as i8
            {
                self.m().pos = self.pos.wrapping_add(1);
            }
            self.pos > before
        };
        if !digits() {
            return self.fail(c"invalid number".p());
        }
        if self.pos < self.text.size() && *self.text.index(self.pos) as u8 == b'.' {
            self.m().pos = self.pos.wrapping_add(1);
            if !digits() {
                return self.fail(c"invalid number".p());
            }
        }
        if self.pos < self.text.size()
            && (*self.text.index(self.pos) as u8 == b'e' || *self.text.index(self.pos) as u8 == b'E')
        {
            self.m().pos = self.pos.wrapping_add(1);
            if self.pos < self.text.size()
                && (*self.text.index(self.pos) as u8 == b'+' || *self.text.index(self.pos) as u8 == b'-')
            {
                self.m().pos = self.pos.wrapping_add(1);
            }
            if !digits() {
                return self.fail(c"invalid number".p());
            }
        }
        rt::scoped!(
            string,
            literal = string::with_string_view(
                self.text.substr_i8(start, self.pos.wrapping_sub(start)),
                rt::zeroed!(allocator<i8>)
            )
        );
        out.m().type_ = JsonValueType::Number;
        out.m().number = strtod(literal.c_str().raw(), ptr::null_mut());
        true
    }

    #[inline]
    pub unsafe fn append_utf8(out: Ptr<string>, code_point: u32) {
        if code_point < 0x80 {
            out.push_back(code_point as i8);
        } else if code_point < 0x800 {
            out.push_back((0xC0 | (code_point >> 6)) as i8);
            out.push_back((0x80 | (code_point & 0x3F)) as i8);
        } else if code_point < 0x10000 {
            out.push_back((0xE0 | (code_point >> 12)) as i8);
            out.push_back((0x80 | ((code_point >> 6) & 0x3F)) as i8);
            out.push_back((0x80 | (code_point & 0x3F)) as i8);
        } else {
            out.push_back((0xF0 | (code_point >> 18)) as i8);
            out.push_back((0x80 | ((code_point >> 12) & 0x3F)) as i8);
            out.push_back((0x80 | ((code_point >> 6) & 0x3F)) as i8);
            out.push_back((0x80 | (code_point & 0x3F)) as i8);
        }
    }

    #[inline]
    pub unsafe fn parse_hex4(&self, out: Ptr<u32>) -> bool {
        if self.pos.wrapping_add(4) > self.text.size() {
            return self.fail(c"truncated \\u escape".p());
        }
        let mut value: u32 = 0;
        for _ in 0..4i32 {
            let v = self.pos;
            self.m().pos = v.wrapping_add(1);
            let c = *self.text.index(v);
            value <<= 4;
            if c >= b'0' as i8 && c <= b'9' as i8 {
                value |= (c as u32).wrapping_sub(b'0' as u32);
            } else if c >= b'a' as i8 && c <= b'f' as i8 {
                value |= (c as u32).wrapping_sub(b'a' as u32).wrapping_add(10);
            } else if c >= b'A' as i8 && c <= b'F' as i8 {
                value |= (c as u32).wrapping_sub(b'A' as u32).wrapping_add(10);
            } else {
                return self.fail(c"invalid \\u escape".p());
            }
        }
        *out.m() = value;
        true
    }

    #[inline]
    pub unsafe fn parse_string(&self, out: Ptr<string>) -> bool {
        self.m().pos = self.pos.wrapping_add(1); // opening quote
        loop {
            if self.pos >= self.text.size() {
                return self.fail(c"unterminated string".p());
            }
            let v = self.pos;
            self.m().pos = v.wrapping_add(1);
            let c = *self.text.index(v);
            if c as u8 == b'"' {
                return true;
            }
            if c as u8 == b'\n' {
                return self.fail(c"newline in string".p());
            }
            if c != 92 {
                out.push_back(c);
                continue;
            }
            if self.pos >= self.text.size() {
                return self.fail(c"unterminated escape".p());
            }
            let v_2 = self.pos;
            self.m().pos = v_2.wrapping_add(1);
            let e = *self.text.index(v_2);
            match e as u8 {
                b'"' => {
                    out.push_back(b'"' as i8);
                }
                b'\\' => {
                    out.push_back(92);
                }
                b'/' => {
                    out.push_back(b'/' as i8);
                }
                b'b' => {
                    out.push_back(8);
                }
                b'f' => {
                    out.push_back(12);
                }
                b'n' => {
                    out.push_back(b'\n' as i8);
                }
                b'r' => {
                    out.push_back(13);
                }
                b't' => {
                    out.push_back(9);
                }
                b'u' => {
                    let mut code_point: u32 = 0;
                    if !self.parse_hex4(code_point.p()) {
                        return false;
                    }
                    if code_point >= 0xD800
                        && code_point < 0xDC00
                        && self.pos.wrapping_add(6) <= self.text.size()
                        && *self.text.index(self.pos) == 92
                        && *self.text.index(self.pos.wrapping_add(1)) as u8 == b'u'
                    {
                        let saved_pos = self.pos;
                        self.m().pos = self.pos.wrapping_add(2);
                        let mut low: u32 = 0;
                        if !self.parse_hex4(low.p()) {
                            return false;
                        }
                        if low >= 0xDC00 && low <= 0xDFFF {
                            code_point = 0x10000u32
                                .wrapping_add(code_point.wrapping_sub(0xD800) << 10)
                                .wrapping_add(low.wrapping_sub(0xDC00));
                        } else {
                            self.m().pos = saved_pos;
                        }
                    }
                    Self::append_utf8(out, code_point);
                }
                _ => return self.fail(c"invalid escape".p()),
            }
        }
    }

    #[inline]
    pub unsafe fn parse_array(&self, out: Ptr<JsonValue>, depth: i32) -> bool {
        self.m().pos = self.pos.wrapping_add(1); // [
        out.m().type_ = JsonValueType::Array;
        self.skip_whitespace();
        if self.pos < self.text.size() && *self.text.index(self.pos) as u8 == b']' {
            self.m().pos = self.pos.wrapping_add(1);
            return true;
        }
        loop {
            self.skip_whitespace();
            out.array.emplace_back_2();
            if !self.parse_value(out.array.back_mut(), depth.wrapping_add(1)) {
                return false;
            }
            self.skip_whitespace();
            if self.pos >= self.text.size() {
                return self.fail(c"unterminated array".p());
            }
            let v = self.pos;
            self.m().pos = v.wrapping_add(1);
            let c = *self.text.index(v);
            if c as u8 == b']' {
                return true;
            }
            if c as u8 != b',' {
                return self.fail(c"expected ',' or ']'".p());
            }
        }
    }

    #[inline]
    pub unsafe fn parse_object(&self, out: Ptr<JsonValue>, depth: i32) -> bool {
        self.m().pos = self.pos.wrapping_add(1); // {
        out.m().type_ = JsonValueType::Object;
        self.skip_whitespace();
        if self.pos < self.text.size() && *self.text.index(self.pos) as u8 == b'}' {
            self.m().pos = self.pos.wrapping_add(1);
            return true;
        }
        loop {
            self.skip_whitespace();
            if self.pos >= self.text.size() || *self.text.index(self.pos) as u8 != b'"' {
                return self.fail(c"expected object key".p());
            }
            rt::scoped!(string, key = string::new());
            if !self.parse_string(key.p()) {
                return false;
            }
            self.skip_whitespace();
            if self.pos >= self.text.size() || *self.text.index(self.pos) as u8 != b':' {
                return self.fail(c"expected ':'".p());
            }
            self.m().pos = self.pos.wrapping_add(1);
            self.skip_whitespace();
            out.object.emplace_back_string_pair(key.p(), Ptr::to(&mut rt::scoped(JsonValue::new()).0));
            if !self.parse_value(out.object.back_mut().second.p(), depth.wrapping_add(1)) {
                return false;
            }
            self.skip_whitespace();
            if self.pos >= self.text.size() {
                return self.fail(c"unterminated object".p());
            }
            let v = self.pos;
            self.m().pos = v.wrapping_add(1);
            let c = *self.text.index(v);
            if c as u8 == b'}' {
                return true;
            }
            if c as u8 != b',' {
                return self.fail(c"expected ',' or '}'".p());
            }
        }
    }
}

impl rt::Destroy for JsonParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser) { JsonParser::destroy(&*this) }
}

impl JsonValue {
    /// Parses `text`; on error returns false and sets `error` ("line:col: msg").
    pub unsafe fn parse(text: string_view, out: Ptr<Self>, error: Ptr<string>) -> bool {
        out.assign_move(Ptr::to(&mut rt::scoped(Self::new()).0));
        rt::scoped!(JsonParser, parser = JsonParser::new(text));
        parser.parse(out, error)
    }

    /// Serializes back to compact JSON (for round-trip tests and dumps).
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        match self.type_ {
            JsonValueType::Null => {
                *ret.m() = string::with_value(c"null".p(), rt::zeroed!(allocator<i8>));
            }
            JsonValueType::Bool => {
                *ret.m() =
                    string::with_value(if self.bool_ { c"true".p() } else { c"false".p() }, rt::zeroed!(allocator<i8>));
            }
            JsonValueType::Number => {
                if isfinite_f64(self.number)
                    && self.number == rt::math::floor(self.number)
                    && rt::math::fabs(self.number) < 1e15
                {
                    string_printf(ret, c"%lld".p(), rt::va!(rt::f64_to_i64(self.number)));
                    return;
                }
                string_printf(ret, c"%.17g".p(), rt::va!(self.number));
            }
            JsonValueType::String => {
                json_quote(ret, self.string.to_basic_string_view());
            }
            JsonValueType::Array => {
                rt::scoped!(string, out = string::with_value(c"[".p(), rt::zeroed!(allocator<i8>)));
                let mut i: usize = 0;
                while i < self.array.size() {
                    {
                        if i != 0 {
                            out.add_assign_i8(b',' as i8);
                        }
                        rt::object!(string, t = self.array.index(i).to_string());
                        out.add_assign(t);
                    }
                    i += 1;
                }
                add_string_copy(ret, out.p(), c"]".p());
            }
            JsonValueType::Object => {
                rt::scoped!(string, out = string::with_value(c"{".p(), rt::zeroed!(allocator<i8>)));
                let mut i: usize = 0;
                while i < self.object.size() {
                    {
                        if i != 0 {
                            out.add_assign_i8(b',' as i8);
                        }
                        {
                            rt::object!(string, t = json_quote(self.object.index(i).first.to_basic_string_view()));
                            out.add_assign(t);
                        }
                        out.add_assign_i8(b':' as i8);
                        rt::object!(string, t = self.object.index(i).second.to_string());
                        out.add_assign(t);
                    }
                    i += 1;
                }
                add_string_copy(ret, out.p(), c"}".p());
            }
        }
    }
}
