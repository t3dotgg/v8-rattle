// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/json_parser.cc, experimental/redline/base/json_parser.h

use crate::experimental::redline::base::json::JsonQuote;
use crate::experimental::redline::base::log::StringPrintf;
use crate::imports::strtod;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_604_94f2d, __Cr_get_T_604_b0417, pair_string_JsonValue};
use crate::lib::__vector::vector::{__Cr_vector_pair_string_JsonValue_da383, vector_JsonValue};
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

pub static kNullValue: rt::Const<JsonValue> = rt::Const::new(rt::zeroed());

impl JsonValue {
    /// Object member lookup; returns a null value for missing keys.
    pub unsafe fn Get(this: *const Self, key: basic_string_view<i8, char_traits_i8>) -> *const Self {
        let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(&raw const (*this).object_);
        let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(&raw const (*this).object_);
        while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let k = __Cr_get_T_604_b0417::<basic_string<i8>, Self>(parts);
            let v = __Cr_get_T_604_94f2d::<basic_string<i8>, Self>(parts);
            if op_eq_i8_char_traits_i8_1(key, <basic_string<i8>>::to_string_view(k)) {
                return v;
            }
            __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        kNullValue.p()
    }

    pub unsafe fn Has(this: *const Self, key: basic_string_view<i8, char_traits_i8>) -> bool {
        let mut begin_1 = __Cr_vector_pair_string_JsonValue_da383::begin_const(&raw const (*this).object_);
        let end_1 = __Cr_vector_pair_string_JsonValue_da383::end_const(&raw const (*this).object_);
        while !__Cr_op_eq_T_T_1f82b::<pair_string_JsonValue>(begin_1, end_1) {
            let parts = begin_1.op_deref();
            let k = __Cr_get_T_604_b0417::<basic_string<i8>, Self>(parts);
            if op_eq_i8_char_traits_i8_1(key, <basic_string<i8>>::to_string_view(k)) {
                return true;
            }
            __wrap_iter::<*const pair_string_JsonValue>::__Cr_op_inc_9f5ff(&raw mut begin_1);
        }
        false
    }

    /// Typed getters with defaults (also used for missing keys).
    pub unsafe fn GetNumber(this: *const Self, key: basic_string_view<i8, char_traits_i8>, fallback: f64) -> f64 {
        let v = Self::Get(this, key);
        if Self::is_number(v) { Self::as_number(v) } else { fallback }
    }

    pub unsafe fn GetInt(this: *const Self, key: basic_string_view<i8, char_traits_i8>, fallback: isize) -> isize {
        let v = Self::Get(this, key);
        if Self::is_number(v) { Self::as_int(v) } else { fallback }
    }

    pub unsafe fn GetBool(this: *const Self, key: basic_string_view<i8, char_traits_i8>, fallback: bool) -> bool {
        let v = Self::Get(this, key);
        if Self::is_bool(v) { Self::as_bool(v) } else { fallback }
    }

    pub unsafe fn GetString(
        ret: *mut basic_string<i8>,
        this: *const Self,
        key: basic_string_view<i8, char_traits_i8>,
        fallback: basic_string_view<i8, char_traits_i8>,
    ) {
        let v = Self::Get(this, key);
        if Self::is_string(v) {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, Self::as_string(v));
        } else {
            <basic_string<i8>>::ctor_string_view_0(ret, fallback, rt::zeroed!(allocator<i8>));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser {
    pub text_: basic_string_view<i8, char_traits_i8>,
    pub pos_: usize,
    pub line_: i32,
    pub error_: basic_string<i8>,
}

impl rt::Destroy for JsonParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonParser) { JsonParser::dtor(this) }
}

impl JsonParser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).error_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, text: basic_string_view<i8, char_traits_i8>) {
        (*this).text_ = text;
        (*this).pos_ = 0;
        (*this).line_ = 1;
        <basic_string<i8>>::ctor(&raw mut (*this).error_);
    }

    #[inline]
    pub unsafe fn Parse(this: *mut Self, out: *mut JsonValue, error: *mut basic_string<i8>) -> bool {
        Self::SkipWhitespace(this);
        if !Self::ParseValue(this, out, 0) {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(
                    t_1.p(),
                    c"%d:%d: %s".as_ptr(),
                    rt::va!(
                        (*this).line_,
                        Self::Column(this),
                        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).error_)
                    ),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_1.live());
            }
            return false;
        }
        Self::SkipWhitespace(this);
        if (*this).pos_ != (*this).text_.size() {
            {
                rt::temp!(t_2, basic_string<i8>);
                StringPrintf(
                    t_2.p(),
                    c"%d:%d: trailing characters".as_ptr(),
                    rt::va!((*this).line_, Self::Column(this)),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(error, t_2.live());
            }
            return false;
        }
        true
    }

    pub const kMaxDepth: i32 = 64;

    #[inline]
    pub unsafe fn Column(this: *const Self) -> i32 {
        let line_start =
            (*this).text_.rfind(b'\n' as i8, if (*this).pos_ == 0 { 0 } else { (*this).pos_.wrapping_sub(1) });
        let start: usize = if line_start == usize::MAX { 0 } else { line_start.wrapping_add(1) };
        ((*this).pos_.wrapping_sub(start) as i32).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn SkipWhitespace(this: *mut Self) {
        while (*this).pos_ < (*this).text_.size() {
            let c = *(*this).text_.op_index((*this).pos_);
            if c as u8 == b'\n' {
                (*this).line_ = (*this).line_.wrapping_add(1);
            }
            if c as u8 != b' ' && c != 9 && c as u8 != b'\n' && c != 13 {
                break;
            }
            (*this).pos_ = (*this).pos_.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn Fail(this: *mut Self, message: *const i8) -> bool {
        <basic_string<i8>>::op_assign_i8_ptr(&raw mut (*this).error_, message);
        false
    }

    #[inline]
    pub unsafe fn ParseValue(this: *mut Self, out: *mut JsonValue, depth: i32) -> bool {
        if depth > Self::kMaxDepth {
            return Self::Fail(this, c"nesting too deep".as_ptr());
        }
        if (*this).pos_ >= (*this).text_.size() {
            return Self::Fail(this, c"unexpected end of input".as_ptr());
        }
        let c = *(*this).text_.op_index((*this).pos_);
        if c as u8 == b'{' {
            return Self::ParseObject(this, out, depth);
        }
        if c as u8 == b'[' {
            return Self::ParseArray(this, out, depth);
        }
        if c as u8 == b'"' {
            (*out).type_ = json_value_type::kString;
            return Self::ParseString(this, &raw mut (*out).string_);
        }
        if c as u8 == b't' || c as u8 == b'f' || c as u8 == b'n' {
            return Self::ParseKeyword(this, out);
        }
        if c as u8 == b'-' || (c >= b'0' as i8 && c <= b'9' as i8) {
            return Self::ParseNumber(this, out);
        }
        Self::Fail(this, c"unexpected character".as_ptr())
    }

    #[inline]
    pub unsafe fn ParseKeyword(this: *mut Self, out: *mut JsonValue) -> bool {
        let rest = (*this).text_.__Cr_substr_usize_usize_const_620df((*this).pos_, usize::MAX);
        if rest.__Cr_starts_with_i8_ptr_const_e23b3(c"true".as_ptr()) {
            (*this).pos_ = (*this).pos_.wrapping_add(4);
            (*out).type_ = json_value_type::kBool;
            (*out).bool_ = true;
            return true;
        }
        if rest.__Cr_starts_with_i8_ptr_const_e23b3(c"false".as_ptr()) {
            (*this).pos_ = (*this).pos_.wrapping_add(5);
            (*out).type_ = json_value_type::kBool;
            (*out).bool_ = false;
            return true;
        }
        if rest.__Cr_starts_with_i8_ptr_const_e23b3(c"null".as_ptr()) {
            (*this).pos_ = (*this).pos_.wrapping_add(4);
            (*out).type_ = json_value_type::kNull;
            return true;
        }
        Self::Fail(this, c"invalid literal".as_ptr())
    }

    #[inline]
    pub unsafe fn ParseNumber(this: *mut Self, out: *mut JsonValue) -> bool {
        let start = (*this).pos_;
        if *(*this).text_.op_index((*this).pos_) as u8 == b'-' {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
        }
        let digits = JsonParser_ParseNumber_Lambda { this_: this };
        if !JsonParser_ParseNumber_Lambda::call(&raw const digits) {
            return Self::Fail(this, c"invalid number".as_ptr());
        }
        if (*this).pos_ < (*this).text_.size() && *(*this).text_.op_index((*this).pos_) as u8 == b'.' {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
            if !JsonParser_ParseNumber_Lambda::call(&raw const digits) {
                return Self::Fail(this, c"invalid number".as_ptr());
            }
        }
        if (*this).pos_ < (*this).text_.size()
            && (*(*this).text_.op_index((*this).pos_) as u8 == b'e'
                || *(*this).text_.op_index((*this).pos_) as u8 == b'E')
        {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
            if (*this).pos_ < (*this).text_.size()
                && (*(*this).text_.op_index((*this).pos_) as u8 == b'+'
                    || *(*this).text_.op_index((*this).pos_) as u8 == b'-')
            {
                (*this).pos_ = (*this).pos_.wrapping_add(1);
            }
            if !JsonParser_ParseNumber_Lambda::call(&raw const digits) {
                return Self::Fail(this, c"invalid number".as_ptr());
            }
        }
        rt::local!(literal, basic_string<i8>);
        <basic_string<i8>>::ctor_string_view_0(
            literal,
            (*this).text_.__Cr_substr_usize_usize_const_620df(start, (*this).pos_.wrapping_sub(start)),
            rt::zeroed!(allocator<i8>),
        );
        let _literal = rt::guard(literal);
        (*out).type_ = json_value_type::kNumber;
        (*out).number_ = strtod(<basic_string<i8>>::__Cr_c_str_const_e0295(literal), std::ptr::null_mut::<*mut i8>());
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser_ParseNumber_Lambda {
    pub this_: *mut JsonParser,
}

impl JsonParser_ParseNumber_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        let before = (*(*this).this_).pos_;
        while (*(*this).this_).pos_ < (*(*this).this_).text_.size()
            && *(*(*this).this_).text_.op_index((*(*this).this_).pos_) >= b'0' as i8
            && *(*(*this).this_).text_.op_index((*(*this).this_).pos_) <= b'9' as i8
        {
            (*(*this).this_).pos_ = (*(*this).this_).pos_.wrapping_add(1);
        }
        (*(*this).this_).pos_ > before
    }
}

impl JsonParser {
    #[inline]
    pub unsafe fn AppendUtf8(out: *mut basic_string<i8>, code_point: u32) {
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
    pub unsafe fn ParseHex4(this: *mut Self, out: *mut u32) -> bool {
        if (*this).pos_.wrapping_add(4) > (*this).text_.size() {
            return Self::Fail(this, c"truncated \\u escape".as_ptr());
        }
        let mut value: u32 = 0;
        for _ in 0..4i32 {
            let v_1 = (*this).pos_;
            (*this).pos_ = v_1.wrapping_add(1);
            let c = *(*this).text_.op_index(v_1);
            value <<= 4;
            if c >= b'0' as i8 && c <= b'9' as i8 {
                value |= (c as u32).wrapping_sub(b'0' as u32);
            } else if c >= b'a' as i8 && c <= b'f' as i8 {
                value |= (c as u32).wrapping_sub(b'a' as u32).wrapping_add(10);
            } else if c >= b'A' as i8 && c <= b'F' as i8 {
                value |= (c as u32).wrapping_sub(b'A' as u32).wrapping_add(10);
            } else {
                return Self::Fail(this, c"invalid \\u escape".as_ptr());
            }
        }
        *out = value;
        true
    }

    #[inline]
    pub unsafe fn ParseString(this: *mut Self, out: *mut basic_string<i8>) -> bool {
        (*this).pos_ = (*this).pos_.wrapping_add(1); // opening quote
        loop {
            if (*this).pos_ >= (*this).text_.size() {
                return Self::Fail(this, c"unterminated string".as_ptr());
            }
            let v_1 = (*this).pos_;
            (*this).pos_ = v_1.wrapping_add(1);
            let c = *(*this).text_.op_index(v_1);
            if c as u8 == b'"' {
                return true;
            }
            if c as u8 == b'\n' {
                return Self::Fail(this, c"newline in string".as_ptr());
            }
            if c != 92 {
                <basic_string<i8>>::push_back(out, c);
                continue;
            }
            if (*this).pos_ >= (*this).text_.size() {
                return Self::Fail(this, c"unterminated escape".as_ptr());
            }
            let v_3 = (*this).pos_;
            (*this).pos_ = v_3.wrapping_add(1);
            let e = *(*this).text_.op_index(v_3);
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
                    if !Self::ParseHex4(this, &raw mut code_point) {
                        return false;
                    }
                    if code_point >= 0xD800
                        && code_point < 0xDC00
                        && (*this).pos_.wrapping_add(6) <= (*this).text_.size()
                        && *(*this).text_.op_index((*this).pos_) == 92
                        && *(*this).text_.op_index((*this).pos_.wrapping_add(1)) as u8 == b'u'
                    {
                        let saved_pos = (*this).pos_;
                        (*this).pos_ = (*this).pos_.wrapping_add(2);
                        let mut low: u32 = 0;
                        if !Self::ParseHex4(this, &raw mut low) {
                            return false;
                        }
                        if low >= 0xDC00 && low <= 0xDFFF {
                            code_point = 0x10000u32
                                .wrapping_add(code_point.wrapping_sub(0xD800) << 10)
                                .wrapping_add(low.wrapping_sub(0xDC00));
                        } else {
                            (*this).pos_ = saved_pos;
                        }
                    }
                    Self::AppendUtf8(out, code_point);
                }
                _ => return Self::Fail(this, c"invalid escape".as_ptr()),
            }
        }
    }

    #[inline]
    pub unsafe fn ParseArray(this: *mut Self, out: *mut JsonValue, depth: i32) -> bool {
        (*this).pos_ = (*this).pos_.wrapping_add(1); // [
        (*out).type_ = json_value_type::kArray;
        Self::SkipWhitespace(this);
        if (*this).pos_ < (*this).text_.size() && *(*this).text_.op_index((*this).pos_) as u8 == b']' {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
            return true;
        }
        loop {
            Self::SkipWhitespace(this);
            vector_JsonValue::__Cr_emplace_back_1091_bc168(&raw mut (*out).array_);
            if !Self::ParseValue(this, vector_JsonValue::back(&raw mut (*out).array_), depth.wrapping_add(1)) {
                return false;
            }
            Self::SkipWhitespace(this);
            if (*this).pos_ >= (*this).text_.size() {
                return Self::Fail(this, c"unterminated array".as_ptr());
            }
            let v_1 = (*this).pos_;
            (*this).pos_ = v_1.wrapping_add(1);
            let c = *(*this).text_.op_index(v_1);
            if c as u8 == b']' {
                return true;
            }
            if c as u8 != b',' {
                return Self::Fail(this, c"expected ',' or ']'".as_ptr());
            }
        }
    }

    #[inline]
    pub unsafe fn ParseObject(this: *mut Self, out: *mut JsonValue, depth: i32) -> bool {
        (*this).pos_ = (*this).pos_.wrapping_add(1); // {
        (*out).type_ = json_value_type::kObject;
        Self::SkipWhitespace(this);
        if (*this).pos_ < (*this).text_.size() && *(*this).text_.op_index((*this).pos_) as u8 == b'}' {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
            return true;
        }
        loop {
            Self::SkipWhitespace(this);
            if (*this).pos_ >= (*this).text_.size() || *(*this).text_.op_index((*this).pos_) as u8 != b'"' {
                return Self::Fail(this, c"expected object key".as_ptr());
            }
            rt::local!(key, basic_string<i8>);
            <basic_string<i8>>::ctor(key);
            let _key = rt::guard(key);
            if !Self::ParseString(this, key) {
                return false;
            }
            Self::SkipWhitespace(this);
            if (*this).pos_ >= (*this).text_.size() || *(*this).text_.op_index((*this).pos_) as u8 != b':' {
                return Self::Fail(this, c"expected ':'".as_ptr());
            }
            (*this).pos_ = (*this).pos_.wrapping_add(1);
            Self::SkipWhitespace(this);
            {
                rt::temp!(t_1, JsonValue);
                JsonValue::ctor(t_1.p());
                __Cr_vector_pair_string_JsonValue_da383::emplace_back_string_JsonValue(
                    &raw mut (*out).object_,
                    key,
                    t_1.live(),
                );
            }
            if !Self::ParseValue(
                this,
                &raw mut (*__Cr_vector_pair_string_JsonValue_da383::back(&raw mut (*out).object_)).second,
                depth.wrapping_add(1),
            ) {
                return false;
            }
            Self::SkipWhitespace(this);
            if (*this).pos_ >= (*this).text_.size() {
                return Self::Fail(this, c"unterminated object".as_ptr());
            }
            let v_2 = (*this).pos_;
            (*this).pos_ = v_2.wrapping_add(1);
            let c = *(*this).text_.op_index(v_2);
            if c as u8 == b'}' {
                return true;
            }
            if c as u8 != b',' {
                return Self::Fail(this, c"expected ',' or '}'".as_ptr());
            }
        }
    }
}

impl JsonValue {
    /// Parses `text`; on error returns false and sets `error` ("line:col: msg").
    pub unsafe fn Parse(
        text: basic_string_view<i8, char_traits_i8>,
        out: *mut Self,
        error: *mut basic_string<i8>,
    ) -> bool {
        {
            rt::temp!(t_1, Self);
            Self::ctor(t_1.p());
            Self::redline_op_assign_JsonValue_ref_7f82a(out, t_1.live());
        }
        rt::local!(parser, JsonParser);
        JsonParser::ctor(parser, text);
        let _parser = rt::guard(parser);
        JsonParser::Parse(parser, out, error)
    }

    /// Serializes back to compact JSON (for round-trip tests and dumps).
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self) {
        match (*this).type_ {
            json_value_type::kNull => {
                <basic_string<i8>>::ctor_0(ret, c"null".as_ptr(), rt::zeroed!(allocator<i8>));
                return;
            }
            json_value_type::kBool => {
                <basic_string<i8>>::ctor_0(
                    ret,
                    if (*this).bool_ { c"true".as_ptr() } else { c"false".as_ptr() },
                    rt::zeroed!(allocator<i8>),
                );
                return;
            }
            json_value_type::kNumber => {
                if isfinite_f64((*this).number_)
                    && (*this).number_ == rt::math::floor((*this).number_)
                    && rt::math::fabs((*this).number_) < 1e15
                {
                    StringPrintf(ret, c"%lld".as_ptr(), rt::va!(rt::f64_to_i64((*this).number_)));
                    return;
                }
                StringPrintf(ret, c"%.17g".as_ptr(), rt::va!((*this).number_));
                return;
            }
            json_value_type::kString => {
                JsonQuote(ret, <basic_string<i8>>::to_string_view(&raw const (*this).string_));
                return;
            }
            json_value_type::kArray => {
                rt::local!(out, basic_string<i8>);
                <basic_string<i8>>::ctor_0(out, c"[".as_ptr(), rt::zeroed!(allocator<i8>));
                let _out = rt::guard(out);
                let mut i: usize = 0;
                while i < vector_JsonValue::size(&raw const (*this).array_) {
                    if i != 0 {
                        <basic_string<i8>>::op_add_assign(out, b',' as i8);
                    }
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        Self::ToString(t_1.p(), vector_JsonValue::op_index_const(&raw const (*this).array_, i));
                        <basic_string<i8>>::op_add_assign_string_ref(out, t_1.live());
                    }
                    i = i.wrapping_add(1);
                }
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(ret, out, c"]".as_ptr());
                return;
            }
            json_value_type::kObject => {
                rt::local!(out, basic_string<i8>);
                <basic_string<i8>>::ctor_0(out, c"{".as_ptr(), rt::zeroed!(allocator<i8>));
                let _out_2 = rt::guard(out);
                let mut i: usize = 0;
                while i < __Cr_vector_pair_string_JsonValue_da383::size(&raw const (*this).object_) {
                    if i != 0 {
                        <basic_string<i8>>::op_add_assign(out, b',' as i8);
                    }
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        JsonQuote(
                            t_2.p(),
                            <basic_string<i8>>::to_string_view(
                                &raw const (*__Cr_vector_pair_string_JsonValue_da383::op_index_const(
                                    &raw const (*this).object_,
                                    i,
                                ))
                                .first,
                            ),
                        );
                        <basic_string<i8>>::op_add_assign_string_ref(out, t_2.live());
                    }
                    <basic_string<i8>>::op_add_assign(out, b':' as i8);
                    {
                        rt::temp!(t_3, basic_string<i8>);
                        Self::ToString(
                            t_3.p(),
                            &raw const (*__Cr_vector_pair_string_JsonValue_da383::op_index_const(
                                &raw const (*this).object_,
                                i,
                            ))
                            .second,
                        );
                        <basic_string<i8>>::op_add_assign_string_ref(out, t_3.live());
                    }
                    i = i.wrapping_add(1);
                }
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(ret, out, c"}".as_ptr());
                return;
            }
            _ => {}
        }
        <basic_string<i8>>::ctor_0(ret, c"null".as_ptr(), rt::zeroed!(allocator<i8>));
    }
}

/// A parsed JSON document (configuration files, saved state). Small and
/// strict: no comments, no trailing commas, numbers are doubles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonValue {
    pub type_: JsonValue_Type,
    pub bool_: bool,
    pub number_: f64,
    pub string_: basic_string<i8>,
    pub array_: vector_JsonValue,
    pub object_: __Cr_vector_pair_string_JsonValue_da383,
}

impl rt::Destroy for JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonValue) { JsonValue::dtor(this) }
}

impl JsonValue {
    #[inline]
    pub unsafe fn redline_ctor_JsonValue_ref_034e9(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        (*this).bool_ = (*p1).bool_;
        (*this).number_ = (*p1).number_;
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).string_, &raw const (*p1).string_);
        vector_JsonValue::ctor_vector_JsonValue_ref(&raw mut (*this).array_, &raw const (*p1).array_);
        __Cr_vector_pair_string_JsonValue_da383::ctor_vector_pair_string_JsonValue_ref(
            &raw mut (*this).object_,
            &raw const (*p1).object_,
        );
    }

    #[inline]
    pub unsafe fn redline_ctor_JsonValue_ref_db0df(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        (*this).bool_ = (*p1).bool_;
        (*this).number_ = (*p1).number_;
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).string_, &raw mut (*p1).string_);
        (*this).array_ = vector_JsonValue::__Cr_new_T_8c437(&raw mut (*p1).array_);
        (*this).object_ = __Cr_vector_pair_string_JsonValue_da383::__Cr_new_T_8c437(&raw mut (*p1).object_);
    }

    #[inline]
    pub unsafe fn redline_op_assign_JsonValue_ref_4cc56(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).bool_ = (*p1).bool_;
        (*this).number_ = (*p1).number_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).string_, &raw const (*p1).string_);
        vector_JsonValue::__Cr_op_assign_vector_JsonValue_ref_0ef61(&raw mut (*this).array_, &raw const (*p1).array_);
        __Cr_vector_pair_string_JsonValue_da383::__Cr_op_assign_vector_pair_string_JsonValue_ref_a8d05(
            &raw mut (*this).object_,
            &raw const (*p1).object_,
        );
        this
    }

    #[inline]
    pub unsafe fn redline_op_assign_JsonValue_ref_7f82a(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        (*this).bool_ = (*p1).bool_;
        (*this).number_ = (*p1).number_;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).string_, &raw mut (*p1).string_);
        vector_JsonValue::__Cr_op_assign_vector_JsonValue_ref_79121(&raw mut (*this).array_, &raw mut (*p1).array_);
        __Cr_vector_pair_string_JsonValue_da383::__Cr_op_assign_vector_pair_string_JsonValue_ref_e4828(
            &raw mut (*this).object_,
            &raw mut (*p1).object_,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_pair_string_JsonValue_da383::__Cr_dtor_3b9a2(&raw mut (*this).object_);
        vector_JsonValue::__Cr_dtor_e9a72(&raw mut (*this).array_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).string_);
    }
}

pub type JsonValue_Type = i32;
pub mod json_value_type {
    pub const kNull: i32 = 0;
    pub const kBool: i32 = 1;
    pub const kNumber: i32 = 2;
    pub const kString: i32 = 3;
    pub const kArray: i32 = 4;
    pub const kObject: i32 = 5;
}

impl JsonValue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).type_ = json_value_type::kNull;
        (*this).bool_ = false;
        (*this).number_ = 0.0;
        <basic_string<i8>>::ctor(&raw mut (*this).string_);
        (*this).array_ = vector_JsonValue::new();
        (*this).object_ = __Cr_vector_pair_string_JsonValue_da383::new();
    }

    #[inline]
    pub unsafe fn is_null(this: *const Self) -> bool { (*this).type_ == json_value_type::kNull }

    #[inline]
    pub unsafe fn is_bool(this: *const Self) -> bool { (*this).type_ == json_value_type::kBool }

    #[inline]
    pub unsafe fn is_number(this: *const Self) -> bool { (*this).type_ == json_value_type::kNumber }

    #[inline]
    pub unsafe fn is_string(this: *const Self) -> bool { (*this).type_ == json_value_type::kString }

    #[inline]
    pub unsafe fn is_array(this: *const Self) -> bool { (*this).type_ == json_value_type::kArray }

    #[inline]
    pub unsafe fn is_object(this: *const Self) -> bool { (*this).type_ == json_value_type::kObject }

    #[inline]
    pub unsafe fn as_bool(this: *const Self) -> bool { (*this).bool_ }

    #[inline]
    pub unsafe fn as_number(this: *const Self) -> f64 { (*this).number_ }

    #[inline]
    pub unsafe fn as_int(this: *const Self) -> isize {
        if !isfinite_f64((*this).number_) {
            return 0;
        }
        if (*this).number_ >= isize::MAX as f64 {
            return isize::MAX;
        }
        if (*this).number_ <= isize::MIN as f64 {
            return isize::MIN;
        }
        rt::f64_to_isize((*this).number_)
    }

    #[inline]
    pub unsafe fn as_string(this: *const Self) -> *const basic_string<i8> { &raw const (*this).string_ }

    #[inline]
    pub unsafe fn as_array(this: *const Self) -> *const vector_JsonValue { &raw const (*this).array_ }

    #[inline]
    pub unsafe fn as_object(this: *const Self) -> *const __Cr_vector_pair_string_JsonValue_da383 {
        &raw const (*this).object_
    }
}
