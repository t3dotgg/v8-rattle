// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/json.cc

use crate::experimental::fuzztests::modules_fuzztest::New;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::lib::algorithm::all_of_wrap_iter;
use crate::lib::iterator::__wrap_iter;
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{UniquePtrParserHandler, allocator};
use crate::lib::span::span;
use crate::lib::stack::StackState;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorU16Allocator, VectorWasmType};
use crate::third_party::inspector_protocol::crdtp::cbor::{new_cbor_encoder, parse_cbor};
use crate::third_party::inspector_protocol::crdtp::json_platform_v8::{d_to_str, str_to_d};
use crate::third_party::inspector_protocol::crdtp::parser_handler::{ParserHandler, ParserHandlerVtable};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize};

// =============================================================================
// json::new_json_encoder - for encoding streaming parser events as JSON
// =============================================================================

/// Prints |value| to |out| with 4 hex digits, most significant chunk first.
pub unsafe fn print_hex_string(value: u16, out: *mut basic_string<i8>) {
    let mut ii: i32 = 3;
    while ii >= 0 {
        let four_bits: i32 = 0xf & (value as i32).wrapping_shr(4i32.wrapping_mul(ii) as u32);
        <basic_string<i8>>::push_back(
            out,
            (four_bits + if four_bits <= 9 { b'0' as i32 } else { b'a' as i32 - 10 }) as i8,
        );
        ii -= 1;
    }
}

pub unsafe fn print_hex_u8(value: u16, out: *mut VectorWasmType) {
    let mut ii: i32 = 3;
    while ii >= 0 {
        let four_bits: i32 = 0xf & (value as i32).wrapping_shr(4i32.wrapping_mul(ii) as u32);
        VectorWasmType::push_back_move_move_4(
            out,
            (four_bits + if four_bits <= 9 { b'0' as i32 } else { b'a' as i32 - 10 }) as u8,
        );
        ii -= 1;
    }
}

/// In the writer below, we maintain a stack of State instances.
/// It is just enough to emit the appropriate delimiters and brackets
/// in JSON.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Container {
    /// Used for the top-level, initial state.
    NONE,
    /// Inside a JSON object.
    MAP,
    /// Inside a JSON array.
    ARRAY,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct State {
    pub container: Container,
    pub size: i32,
}

impl State {
    #[inline]
    pub unsafe fn new(container: Container) -> Self { Self { container, size: 0 } }

    #[inline]
    pub unsafe fn start_element(this: *mut Self, out: *mut VectorWasmType) { Self::start_element_tmpl_u8(this, out); }

    #[inline]
    pub unsafe fn start_element_string(this: *mut Self, out: *mut basic_string<i8>) {
        Self::start_element_tmpl_string(this, out);
    }

    #[inline]
    pub unsafe fn start_element_tmpl_string(this: *mut Self, out: *mut basic_string<i8>) {
        if (*this).size != 0 {
            let delim: i8 = if ((*this).size & 1) == 0 || matches!((*this).container, Container::ARRAY) {
                b',' as i8
            } else {
                b':' as i8
            };
            <basic_string<i8>>::push_back(out, delim);
        }
        (*this).size = (*this).size.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn start_element_tmpl_u8(this: *mut Self, out: *mut VectorWasmType) {
        if (*this).size != 0 {
            let delim: i8 = if ((*this).size & 1) == 0 || matches!((*this).container, Container::ARRAY) {
                b',' as i8
            } else {
                b':' as i8
            };
            VectorWasmType::push_back_move_move_4(out, delim as u8);
        }
        (*this).size = (*this).size.wrapping_add(1);
    }
}

impl New<Container, false, (), (), (), false> for State {
    #[inline(always)]
    unsafe fn new(container: Container) -> Self { State::new(container) }
}

pub static BASE64_TABLE: rt::Const<[i8; 65]> =
    rt::Const::new(rt::chars(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"));

pub unsafe fn base64_encode_string(in_: *const span<u8, *const u8>, out: *mut basic_string<i8>) {
    // The following three cases are based on the tables in the example
    // section in https://en.wikipedia.org/wiki/Base64. We process three
    // input bytes at a time, emitting 4 output bytes at a time.
    let mut ii: usize = 0;
    // While possible, process three input bytes.
    while ii.wrapping_add(3) <= (*in_).size() {
        let twentyfour_bits = ((*(*in_).index(ii) as u32) << 16)
            | ((*(*in_).index(ii.wrapping_add(1)) as u32) << 8)
            | *(*in_).index(ii.wrapping_add(2)) as u32;
        <basic_string<i8>>::push_back(out, *(BASE64_TABLE.p() as *const i8).offset((twentyfour_bits >> 18) as isize));
        <basic_string<i8>>::push_back(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 6) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(out, *(BASE64_TABLE.p() as *const i8).offset((twentyfour_bits & 0x3f) as isize));
        ii = ii.wrapping_add(3);
    }
    if ii.wrapping_add(2) <= (*in_).size() {
        // Process two input bytes.
        let twentyfour_bits = ((*(*in_).index(ii) as u32) << 16) | ((*(*in_).index(ii.wrapping_add(1)) as u32) << 8);
        <basic_string<i8>>::push_back(out, *(BASE64_TABLE.p() as *const i8).offset((twentyfour_bits >> 18) as isize));
        <basic_string<i8>>::push_back(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 6) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(out, b'=' as i8); // Emit padding.
        return;
    }
    if ii.wrapping_add(1) <= (*in_).size() {
        // Process a single input byte.
        let twentyfour_bits = (*(*in_).index(ii) as u32) << 16;
        <basic_string<i8>>::push_back(out, *(BASE64_TABLE.p() as *const i8).offset((twentyfour_bits >> 18) as isize));
        <basic_string<i8>>::push_back(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(out, b'=' as i8); // Emit padding.
        <basic_string<i8>>::push_back(out, b'=' as i8); // Emit padding.
    }
}

pub unsafe fn base64_encode_u8(in_: *const span<u8, *const u8>, out: *mut VectorWasmType) {
    // The following three cases are based on the tables in the example
    // section in https://en.wikipedia.org/wiki/Base64. We process three
    // input bytes at a time, emitting 4 output bytes at a time.
    let mut ii: usize = 0;
    // While possible, process three input bytes.
    while ii.wrapping_add(3) <= (*in_).size() {
        let twentyfour_bits = ((*(*in_).index(ii) as u32) << 16)
            | ((*(*in_).index(ii.wrapping_add(1)) as u32) << 8)
            | *(*in_).index(ii.wrapping_add(2)) as u32;
        VectorWasmType::push_back_move_move_4(
            out,
            *(BASE64_TABLE.p() as *const i8).offset((twentyfour_bits >> 18) as isize) as u8,
        );
        VectorWasmType::push_back_move_move_4(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize) as u8,
        );
        VectorWasmType::push_back_move_move_4(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 6) & 0x3f) as isize) as u8,
        );
        VectorWasmType::push_back_move_move_4(
            out,
            *(BASE64_TABLE.p() as *const i8).offset((twentyfour_bits & 0x3f) as isize) as u8,
        );
        ii = ii.wrapping_add(3);
    }
    if ii.wrapping_add(2) <= (*in_).size() {
        // Process two input bytes.
        let twentyfour_bits = ((*(*in_).index(ii) as u32) << 16) | ((*(*in_).index(ii.wrapping_add(1)) as u32) << 8);
        VectorWasmType::push_back_move_move_4(
            out,
            *(BASE64_TABLE.p() as *const i8).offset((twentyfour_bits >> 18) as isize) as u8,
        );
        VectorWasmType::push_back_move_move_4(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize) as u8,
        );
        VectorWasmType::push_back_move_move_4(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 6) & 0x3f) as isize) as u8,
        );
        VectorWasmType::push_back_move_move_4(out, b'='); // Emit padding.
        return;
    }
    if ii.wrapping_add(1) <= (*in_).size() {
        // Process a single input byte.
        let twentyfour_bits = (*(*in_).index(ii) as u32) << 16;
        VectorWasmType::push_back_move_move_4(
            out,
            *(BASE64_TABLE.p() as *const i8).offset((twentyfour_bits >> 18) as isize) as u8,
        );
        VectorWasmType::push_back_move_move_4(
            out,
            *(BASE64_TABLE.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize) as u8,
        );
        VectorWasmType::push_back_move_move_4(out, b'='); // Emit padding.
        VectorWasmType::push_back_move_move_4(out, b'='); // Emit padding.
    }
}

/// Implements a handler for JSON parser events to emit a JSON string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEncoderVtable<C> {
    pub base: ParserHandler,
    pub out: *mut C,
    pub status: *mut Status,
    pub state: StackState,
}

impl JSONEncoderVtable<basic_string<i8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const JSON_ENCODER_STRING_VTABLE.0.0.slots as *const rt::Table;
        StackState::destroy::<64, 64>(&raw mut (*this).state);
        ParserHandler::destroy(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, out: *mut basic_string<i8>, status: *mut Status) {
        *(this as *mut ParserHandler) = ParserHandler::new();
        (*this).base.vptr = &raw const JSON_ENCODER_STRING_VTABLE.0.0.slots as *const rt::Table;
        (*this).out = out;
        (*this).status = status;
        (*this).state = StackState::new();
        *(*this).status = Status::new();
        StackState::emplace(&raw mut (*this).state, &mut Container::NONE);
    }

    #[inline]
    pub unsafe fn handle_map_begin(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element_string(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        StackState::emplace(&raw mut (*this).state, &mut Container::MAP);
        Self::emit(this, b'{' as i8);
    }

    #[inline]
    pub unsafe fn handle_map_end(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        StackState::pop_2::<64>(&raw mut (*this).state);
        Self::emit(this, b'}' as i8);
    }

    #[inline]
    pub unsafe fn handle_array_begin(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element_string(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        StackState::emplace(&raw mut (*this).state, &mut Container::ARRAY);
        Self::emit(this, b'[' as i8);
    }

    #[inline]
    pub unsafe fn handle_array_end(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        StackState::pop_2::<64>(&raw mut (*this).state);
        Self::emit(this, b']' as i8);
    }

    #[inline]
    pub unsafe fn handle_string16(this: *mut Self, chars: span<u16, *const u16>) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element_string(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        Self::emit(this, b'"' as i8);
        for ch in rt::values(chars.begin().__i, chars.end().__i) {
            if ch == b'"' as u16 {
                Self::emit(this, 92);
                Self::emit(this, b'"' as i8);
            } else if ch == 92 {
                Self::emit(this, 92);
                Self::emit(this, 92);
            } else if ch >= 32 && ch <= 127 {
                Self::emit(this, ch as i8);
            } else if ch == b'\n' as u16 {
                Self::emit(this, 92);
                Self::emit(this, b'n' as i8);
            } else if ch == 13 {
                Self::emit(this, 92);
                Self::emit(this, b'r' as i8);
            } else if ch == 9 {
                Self::emit(this, 92);
                Self::emit(this, b't' as i8);
            } else if ch == 8 {
                Self::emit(this, 92);
                Self::emit(this, b'b' as i8);
            } else if ch == 12 {
                Self::emit(this, 92);
                Self::emit(this, b'f' as i8);
            } else {
                Self::emit(this, 92);
                Self::emit(this, b'u' as i8);
                print_hex_string(ch, (*this).out);
            }
        }
        Self::emit(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn handle_string8(this: *mut Self, chars: span<u8, *const u8>) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element_string(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        Self::emit(this, b'"' as i8);
        // Fast path for input strings that can be emitted as-is.
        if all_of_wrap_iter::<u8, HandleString8Closure<basic_string<i8>>>(
            chars.begin(),
            chars.end(),
            HandleString8Closure::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData },
        ) {
            Self::emit_u8(this, chars);
            Self::emit(this, b'"' as i8);
            return;
        }
        let mut ii: usize = 0;
        while ii < chars.size() {
            'next: {
                let mut c = *chars.index(ii);
                if c == b'"' {
                    Self::emit(this, 92);
                    Self::emit(this, b'"' as i8);
                } else if c == 92 {
                    Self::emit(this, 92);
                    Self::emit(this, 92);
                } else if c >= 32 && c <= 127 {
                    Self::emit(this, c as i8);
                } else if c == b'\n' {
                    Self::emit(this, 92);
                    Self::emit(this, b'n' as i8);
                } else if c == 13 {
                    Self::emit(this, 92);
                    Self::emit(this, b'r' as i8);
                } else if c == 9 {
                    Self::emit(this, 92);
                    Self::emit(this, b't' as i8);
                } else if c == 8 {
                    Self::emit(this, 92);
                    Self::emit(this, b'b' as i8);
                } else if c == 12 {
                    Self::emit(this, 92);
                    Self::emit(this, b'f' as i8);
                } else if c < 32 {
                    Self::emit(this, 92);
                    Self::emit(this, b'u' as i8);
                    print_hex_string(c as u16, (*this).out);
                } else {
                    // Inspect the leading byte to figure out how long the utf8
                    // byte sequence is; while doing this initialize |codepoint|
                    // with the first few bits.
                    // See table in: https://en.wikipedia.org/wiki/UTF-8
                    // byte one is 110x xxxx -> 2 byte utf8 sequence
                    // byte one is 1110 xxxx -> 3 byte utf8 sequence
                    // byte one is 1111 0xxx -> 4 byte utf8 sequence
                    let mut codepoint: u32;
                    let mut num_bytes_left: i32;
                    if (c & 0xe0) == 0xc0 {
                        // 2 byte utf8 sequence
                        num_bytes_left = 1;
                        codepoint = (c & 0x1f) as u32;
                    } else if (c & 0xf0) == 0xe0 {
                        // 3 byte utf8 sequence
                        num_bytes_left = 2;
                        codepoint = (c & 0x0f) as u32;
                    } else if (c & 0xf8) == 0xf0 {
                        // 4 byte utf8 sequence
                        codepoint = (c & 7) as u32;
                        num_bytes_left = 3;
                    } else {
                        // invalid leading byte
                        break 'next;
                    }
                    // If we have enough bytes in our input, decode the remaining ones
                    // belonging to this Unicode character into |codepoint|.
                    if ii.wrapping_add(num_bytes_left as usize) >= chars.size() {
                        break 'next;
                    }
                    let mut invalid_byte_seen = false;
                    while num_bytes_left > 0 {
                        ii = ii.wrapping_add(1);
                        c = *chars.index(ii);
                        num_bytes_left -= 1;
                        // Check the next byte is a continuation byte, that is 10xx xxxx.
                        if (c & 0xc0) != 0x80 {
                            invalid_byte_seen = true;
                        }
                        codepoint = (codepoint << 6) | (c & 0x3f) as u32;
                    }
                    if invalid_byte_seen {
                        break 'next;
                    }
                    // Disallow overlong encodings for ascii characters, as these
                    // would include " and other characters significant to JSON
                    // string termination / control.
                    if codepoint <= 0x7f {
                        break 'next;
                    }
                    // Invalid in UTF8, and can't be represented in UTF16 anyway.
                    if codepoint > 0x10ffff {
                        break 'next;
                    }
                    // So, now we transcode to UTF16,
                    // using the math described at https://en.wikipedia.org/wiki/UTF-16,
                    // for either one or two 16 bit characters.
                    if codepoint <= 0xffff {
                        Self::emit_array::<3>(this, rt::literal(b"\\u\0"));
                        print_hex_string(codepoint as u16, (*this).out);
                        break 'next;
                    }
                    codepoint -= 0x10000;
                    // high surrogate
                    Self::emit_array::<3>(this, rt::literal(b"\\u\0"));
                    print_hex_string(((codepoint >> 10) + 0xd800) as u16, (*this).out);
                    // low surrogate
                    Self::emit_array::<3>(this, rt::literal(b"\\u\0"));
                    print_hex_string(((codepoint & 0x3ff) + 0xdc00) as u16, (*this).out);
                }
            }
            ii = ii.wrapping_add(1);
        }
        Self::emit(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn handle_binary(this: *mut Self, bytes: span<u8, *const u8>) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element_string(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        Self::emit(this, b'"' as i8);
        base64_encode_string(&raw const bytes, (*this).out);
        Self::emit(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn handle_double(this: *mut Self, value: f64) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element_string(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        // JSON cannot represent NaN or Infinity. So, for compatibility,
        // we behave like the JSON object in web browsers: emit 'null'.
        if !isfinite_f64(value) {
            Self::emit_array::<5>(this, rt::literal(b"null\0"));
            return;
        }
        // If |value| is a scalar, emit it as an int. Taken from json_writer.cc in
        // Chromium.
        if value < isize::MAX as f64 && value >= isize::MIN as f64 && rt::math::floor(value) == value {
            {
                rt::temp!(t, basic_string<i8>);
                to_string_isize(t.p(), rt::f64_to_isize(value));
                Self::emit_string(this, t.live());
            }
            return;
        }
        rt::object!(basic_string<i8>, str_value = d_to_str(value));
        // The following is somewhat paranoid, but also taken from json_writer.cc
        // in Chromium:
        // Ensure that the number has a .0 if there's no decimal or 'e'.  This
        // makes sure that when we read the JSON back, it's interpreted as a
        // real rather than an int.
        if <basic_string<i8>>::find_first_of(str_value, c".eE".as_ptr(), 0) == usize::MAX {
            <basic_string<i8>>::append_i8(str_value, c".0".as_ptr());
        }
        // d_to_str may fail to emit a 0 before the decimal dot. E.g. this is
        // the case in base::NumberToString in Chromium (which is based on
        // dmg_fp). So, much like
        // https://cs.chromium.org/chromium/src/base/json/json_writer.cc
        // we probe for this and emit the leading 0 anyway if necessary.
        if *<basic_string<i8>>::index_mut(str_value, 0) as u8 == b'.' {
            Self::emit(this, b'0' as i8);
            Self::emit_string(this, str_value);
        } else if *<basic_string<i8>>::index_mut(str_value, 0) as u8 == b'-'
            && *<basic_string<i8>>::index_mut(str_value, 1) as u8 == b'.'
        {
            Self::emit_array::<3>(this, rt::literal(b"-0\0"));
            // Skip the '-' from the original string and emit the rest.
            <basic_string<i8>>::insert_str::<__wrap_iter<*mut i8>>(
                (*this).out,
                __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::end((*this).out)),
                <basic_string<i8>>::begin(str_value).add(1),
                <basic_string<i8>>::end(str_value),
            );
        } else {
            Self::emit_string(this, str_value);
        }
    }

    #[inline]
    pub unsafe fn handle_int32(this: *mut Self, value: i32) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element_string(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        {
            rt::temp!(t, basic_string<i8>);
            to_string(t.p(), value);
            Self::emit_string(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn handle_bool(this: *mut Self, value: bool) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element_string(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        if value {
            Self::emit_array::<5>(this, rt::literal(b"true\0"));
        } else {
            Self::emit_array::<6>(this, rt::literal(b"false\0"));
        }
    }

    #[inline]
    pub unsafe fn handle_null(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element_string(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        Self::emit_array::<5>(this, rt::literal(b"null\0"));
    }

    #[inline]
    pub unsafe fn handle_error(this: *mut Self, error: Status) {
        *(*this).status = error;
        <basic_string<i8>>::clear((*this).out);
    }

    #[inline]
    pub unsafe fn emit(this: *mut Self, c: i8) { <basic_string<i8>>::push_back((*this).out, c); }

    #[inline]
    pub unsafe fn emit_string(this: *mut Self, str_: *const basic_string<i8>) {
        <basic_string<i8>>::insert_str::<__wrap_iter<*const i8>>(
            (*this).out,
            __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::end((*this).out)),
            <basic_string<i8>>::begin_const(str_),
            <basic_string<i8>>::end_const(str_),
        );
    }

    #[inline]
    pub unsafe fn emit_u8(this: *mut Self, bytes: span<u8, *const u8>) {
        <basic_string<i8>>::insert_str::<__wrap_iter<*const u8>>(
            (*this).out,
            __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::end((*this).out)),
            bytes.begin(),
            bytes.end(),
        );
    }
}

impl JSONEncoderVtable<VectorWasmType> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const JSON_ENCODER_U8_VTABLE.0.0.slots as *const rt::Table;
        StackState::destroy::<64, 64>(&raw mut (*this).state);
        ParserHandler::destroy(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, out: *mut VectorWasmType, status: *mut Status) {
        *(this as *mut ParserHandler) = ParserHandler::new();
        (*this).base.vptr = &raw const JSON_ENCODER_U8_VTABLE.0.0.slots as *const rt::Table;
        (*this).out = out;
        (*this).status = status;
        (*this).state = StackState::new();
        *(*this).status = Status::new();
        StackState::emplace(&raw mut (*this).state, &mut Container::NONE);
    }

    #[inline]
    pub unsafe fn handle_map_begin(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        StackState::emplace(&raw mut (*this).state, &mut Container::MAP);
        Self::emit(this, b'{' as i8);
    }

    #[inline]
    pub unsafe fn handle_map_end(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        StackState::pop_2::<64>(&raw mut (*this).state);
        Self::emit(this, b'}' as i8);
    }

    #[inline]
    pub unsafe fn handle_array_begin(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        StackState::emplace(&raw mut (*this).state, &mut Container::ARRAY);
        Self::emit(this, b'[' as i8);
    }

    #[inline]
    pub unsafe fn handle_array_end(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        StackState::pop_2::<64>(&raw mut (*this).state);
        Self::emit(this, b']' as i8);
    }

    #[inline]
    pub unsafe fn handle_string16(this: *mut Self, chars: span<u16, *const u16>) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        Self::emit(this, b'"' as i8);
        for ch in rt::values(chars.begin().__i, chars.end().__i) {
            if ch == b'"' as u16 {
                Self::emit(this, 92);
                Self::emit(this, b'"' as i8);
            } else if ch == 92 {
                Self::emit(this, 92);
                Self::emit(this, 92);
            } else if ch >= 32 && ch <= 127 {
                Self::emit(this, ch as i8);
            } else if ch == b'\n' as u16 {
                Self::emit(this, 92);
                Self::emit(this, b'n' as i8);
            } else if ch == 13 {
                Self::emit(this, 92);
                Self::emit(this, b'r' as i8);
            } else if ch == 9 {
                Self::emit(this, 92);
                Self::emit(this, b't' as i8);
            } else if ch == 8 {
                Self::emit(this, 92);
                Self::emit(this, b'b' as i8);
            } else if ch == 12 {
                Self::emit(this, 92);
                Self::emit(this, b'f' as i8);
            } else {
                Self::emit(this, 92);
                Self::emit(this, b'u' as i8);
                print_hex_u8(ch, (*this).out);
            }
        }
        Self::emit(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn handle_string8(this: *mut Self, chars: span<u8, *const u8>) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        Self::emit(this, b'"' as i8);
        // Fast path for input strings that can be emitted as-is.
        if all_of_wrap_iter::<u8, HandleString8Closure<VectorWasmType>>(
            chars.begin(),
            chars.end(),
            HandleString8Closure::<VectorWasmType> { _empty: 0, _of: std::marker::PhantomData },
        ) {
            Self::emit_u8(this, chars);
            Self::emit(this, b'"' as i8);
            return;
        }
        let mut ii: usize = 0;
        while ii < chars.size() {
            'next: {
                let mut c = *chars.index(ii);
                if c == b'"' {
                    Self::emit(this, 92);
                    Self::emit(this, b'"' as i8);
                } else if c == 92 {
                    Self::emit(this, 92);
                    Self::emit(this, 92);
                } else if c >= 32 && c <= 127 {
                    Self::emit(this, c as i8);
                } else if c == b'\n' {
                    Self::emit(this, 92);
                    Self::emit(this, b'n' as i8);
                } else if c == 13 {
                    Self::emit(this, 92);
                    Self::emit(this, b'r' as i8);
                } else if c == 9 {
                    Self::emit(this, 92);
                    Self::emit(this, b't' as i8);
                } else if c == 8 {
                    Self::emit(this, 92);
                    Self::emit(this, b'b' as i8);
                } else if c == 12 {
                    Self::emit(this, 92);
                    Self::emit(this, b'f' as i8);
                } else if c < 32 {
                    Self::emit(this, 92);
                    Self::emit(this, b'u' as i8);
                    print_hex_u8(c as u16, (*this).out);
                } else {
                    // Inspect the leading byte to figure out how long the utf8
                    // byte sequence is; while doing this initialize |codepoint|
                    // with the first few bits.
                    // See table in: https://en.wikipedia.org/wiki/UTF-8
                    // byte one is 110x xxxx -> 2 byte utf8 sequence
                    // byte one is 1110 xxxx -> 3 byte utf8 sequence
                    // byte one is 1111 0xxx -> 4 byte utf8 sequence
                    let mut codepoint: u32;
                    let mut num_bytes_left: i32;
                    if (c & 0xe0) == 0xc0 {
                        // 2 byte utf8 sequence
                        num_bytes_left = 1;
                        codepoint = (c & 0x1f) as u32;
                    } else if (c & 0xf0) == 0xe0 {
                        // 3 byte utf8 sequence
                        num_bytes_left = 2;
                        codepoint = (c & 0x0f) as u32;
                    } else if (c & 0xf8) == 0xf0 {
                        // 4 byte utf8 sequence
                        codepoint = (c & 7) as u32;
                        num_bytes_left = 3;
                    } else {
                        // invalid leading byte
                        break 'next;
                    }
                    // If we have enough bytes in our input, decode the remaining ones
                    // belonging to this Unicode character into |codepoint|.
                    if ii.wrapping_add(num_bytes_left as usize) >= chars.size() {
                        break 'next;
                    }
                    let mut invalid_byte_seen = false;
                    while num_bytes_left > 0 {
                        ii = ii.wrapping_add(1);
                        c = *chars.index(ii);
                        num_bytes_left -= 1;
                        // Check the next byte is a continuation byte, that is 10xx xxxx.
                        if (c & 0xc0) != 0x80 {
                            invalid_byte_seen = true;
                        }
                        codepoint = (codepoint << 6) | (c & 0x3f) as u32;
                    }
                    if invalid_byte_seen {
                        break 'next;
                    }
                    // Disallow overlong encodings for ascii characters, as these
                    // would include " and other characters significant to JSON
                    // string termination / control.
                    if codepoint <= 0x7f {
                        break 'next;
                    }
                    // Invalid in UTF8, and can't be represented in UTF16 anyway.
                    if codepoint > 0x10ffff {
                        break 'next;
                    }
                    // So, now we transcode to UTF16,
                    // using the math described at https://en.wikipedia.org/wiki/UTF-16,
                    // for either one or two 16 bit characters.
                    if codepoint <= 0xffff {
                        Self::emit_array::<3>(this, rt::literal(b"\\u\0"));
                        print_hex_u8(codepoint as u16, (*this).out);
                        break 'next;
                    }
                    codepoint -= 0x10000;
                    // high surrogate
                    Self::emit_array::<3>(this, rt::literal(b"\\u\0"));
                    print_hex_u8(((codepoint >> 10) + 0xd800) as u16, (*this).out);
                    // low surrogate
                    Self::emit_array::<3>(this, rt::literal(b"\\u\0"));
                    print_hex_u8(((codepoint & 0x3ff) + 0xdc00) as u16, (*this).out);
                }
            }
            ii = ii.wrapping_add(1);
        }
        Self::emit(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn handle_binary(this: *mut Self, bytes: span<u8, *const u8>) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        Self::emit(this, b'"' as i8);
        base64_encode_u8(&raw const bytes, (*this).out);
        Self::emit(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn handle_double(this: *mut Self, value: f64) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        // JSON cannot represent NaN or Infinity. So, for compatibility,
        // we behave like the JSON object in web browsers: emit 'null'.
        if !isfinite_f64(value) {
            Self::emit_array::<5>(this, rt::literal(b"null\0"));
            return;
        }
        // If |value| is a scalar, emit it as an int. Taken from json_writer.cc in
        // Chromium.
        if value < isize::MAX as f64 && value >= isize::MIN as f64 && rt::math::floor(value) == value {
            {
                rt::temp!(t, basic_string<i8>);
                to_string_isize(t.p(), rt::f64_to_isize(value));
                Self::emit_string(this, t.live());
            }
            return;
        }
        rt::object!(basic_string<i8>, str_value = d_to_str(value));
        // The following is somewhat paranoid, but also taken from json_writer.cc
        // in Chromium:
        // Ensure that the number has a .0 if there's no decimal or 'e'.  This
        // makes sure that when we read the JSON back, it's interpreted as a
        // real rather than an int.
        if <basic_string<i8>>::find_first_of(str_value, c".eE".as_ptr(), 0) == usize::MAX {
            <basic_string<i8>>::append_i8(str_value, c".0".as_ptr());
        }
        // d_to_str may fail to emit a 0 before the decimal dot. E.g. this is
        // the case in base::NumberToString in Chromium (which is based on
        // dmg_fp). So, much like
        // https://cs.chromium.org/chromium/src/base/json/json_writer.cc
        // we probe for this and emit the leading 0 anyway if necessary.
        if *<basic_string<i8>>::index_mut(str_value, 0) as u8 == b'.' {
            Self::emit(this, b'0' as i8);
            Self::emit_string(this, str_value);
        } else if *<basic_string<i8>>::index_mut(str_value, 0) as u8 == b'-'
            && *<basic_string<i8>>::index_mut(str_value, 1) as u8 == b'.'
        {
            Self::emit_array::<3>(this, rt::literal(b"-0\0"));
            // Skip the '-' from the original string and emit the rest.
            VectorWasmType::insert_with_last_i8_ptr___wrap_iter(
                (*this).out,
                __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end((*this).out)),
                <basic_string<i8>>::begin(str_value).add(1),
                <basic_string<i8>>::end(str_value),
            );
        } else {
            Self::emit_string(this, str_value);
        }
    }

    #[inline]
    pub unsafe fn handle_int32(this: *mut Self, value: i32) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        {
            rt::temp!(t, basic_string<i8>);
            to_string(t.p(), value);
            Self::emit_string(this, t.live());
        }
    }

    #[inline]
    pub unsafe fn handle_bool(this: *mut Self, value: bool) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        if value {
            Self::emit_array::<5>(this, rt::literal(b"true\0"));
        } else {
            Self::emit_array::<6>(this, rt::literal(b"false\0"));
        }
    }

    #[inline]
    pub unsafe fn handle_null(this: *mut Self) {
        if !(*(*this).status).ok() {
            return;
        }
        State::start_element(StackState::top::<64>(&raw mut (*this).state), (*this).out);
        Self::emit_array::<5>(this, rt::literal(b"null\0"));
    }

    #[inline]
    pub unsafe fn handle_error(this: *mut Self, error: Status) {
        *(*this).status = error;
        VectorWasmType::clear((*this).out);
    }

    #[inline]
    pub unsafe fn emit(this: *mut Self, c: i8) { VectorWasmType::push_back_move_move_4((*this).out, c as u8); }

    #[inline]
    pub unsafe fn emit_string(this: *mut Self, str_: *const basic_string<i8>) {
        VectorWasmType::insert_with_last_str___wrap_iter(
            (*this).out,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end((*this).out)),
            <basic_string<i8>>::begin_const(str_),
            <basic_string<i8>>::end_const(str_),
        );
    }

    #[inline]
    pub unsafe fn emit_u8(this: *mut Self, bytes: span<u8, *const u8>) {
        VectorWasmType::insert_with_last_str___wrap_iter_2(
            (*this).out,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end((*this).out)),
            bytes.begin(),
            bytes.end(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleString8Closure<C> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<C>,
}

impl<C: Copy> HandleString8Closure<C> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> bool { c != b'"' && c != 92 && c >= 32 && c <= 127 }
}

impl JSONEncoderVtable<basic_string<i8>> {
    #[inline]
    pub unsafe fn emit_array<const N: usize>(this: *mut Self, str_: *const [i8; N]) {
        <basic_string<i8>>::insert_str::<*const i8>(
            (*this).out,
            __wrap_iter::<*const i8>::from_ptr(<basic_string<i8>>::end((*this).out)),
            str_ as *const i8,
            (str_ as *const i8).add(N).sub(1),
        );
    }
}

impl JSONEncoderVtable<VectorWasmType> {
    #[inline]
    pub unsafe fn emit_array<const N: usize>(this: *mut Self, str_: *const [i8; N]) {
        VectorWasmType::insert_with_last_str_u8(
            (*this).out,
            __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end((*this).out)),
            str_ as *const i8,
            (str_ as *const i8).add(N).sub(1),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEncoderVtable_2<C> {
    pub destroy: unsafe fn(*mut JSONEncoderVtable<C>),
    pub delete: unsafe fn(*mut JSONEncoderVtable<C>),
    pub handle_map_begin: unsafe fn(*mut JSONEncoderVtable<C>),
    pub handle_map_end: unsafe fn(*mut JSONEncoderVtable<C>),
    pub handle_array_begin: unsafe fn(*mut JSONEncoderVtable<C>),
    pub handle_array_end: unsafe fn(*mut JSONEncoderVtable<C>),
    pub handle_string8: unsafe fn(*mut JSONEncoderVtable<C>, span<u8, *const u8>),
    pub handle_string16: unsafe fn(*mut JSONEncoderVtable<C>, span<u16, *const u16>),
    pub handle_binary: unsafe fn(*mut JSONEncoderVtable<C>, span<u8, *const u8>),
    pub handle_double: unsafe fn(*mut JSONEncoderVtable<C>, f64),
    pub handle_int32: unsafe fn(*mut JSONEncoderVtable<C>, i32),
    pub handle_bool: unsafe fn(*mut JSONEncoderVtable<C>, bool),
    pub handle_null: unsafe fn(*mut JSONEncoderVtable<C>),
    pub handle_error: unsafe fn(*mut JSONEncoderVtable<C>, Status),
}

pub static JSON_ENCODER_STRING_VTABLE: rt::Const<(rt::VTable<JSONEncoderVtable_2<basic_string<i8>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSONEncoderVtable_2::<basic_string<i8>> {
            destroy: JSONEncoderVtable::<basic_string<i8>>::destroy,
            delete: |p0| unsafe {
                JSONEncoderVtable::<basic_string<i8>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            handle_map_begin: JSONEncoderVtable::<basic_string<i8>>::handle_map_begin,
            handle_map_end: JSONEncoderVtable::<basic_string<i8>>::handle_map_end,
            handle_array_begin: JSONEncoderVtable::<basic_string<i8>>::handle_array_begin,
            handle_array_end: JSONEncoderVtable::<basic_string<i8>>::handle_array_end,
            handle_string8: JSONEncoderVtable::<basic_string<i8>>::handle_string8,
            handle_string16: JSONEncoderVtable::<basic_string<i8>>::handle_string16,
            handle_binary: JSONEncoderVtable::<basic_string<i8>>::handle_binary,
            handle_double: JSONEncoderVtable::<basic_string<i8>>::handle_double,
            handle_int32: JSONEncoderVtable::<basic_string<i8>>::handle_int32,
            handle_bool: JSONEncoderVtable::<basic_string<i8>>::handle_bool,
            handle_null: JSONEncoderVtable::<basic_string<i8>>::handle_null,
            handle_error: JSONEncoderVtable::<basic_string<i8>>::handle_error,
        },
    },));

pub static JSON_ENCODER_U8_VTABLE: rt::Const<(rt::VTable<JSONEncoderVtable_2<VectorWasmType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSONEncoderVtable_2::<VectorWasmType> {
            destroy: JSONEncoderVtable::<VectorWasmType>::destroy,
            delete: |p0| unsafe {
                JSONEncoderVtable::<VectorWasmType>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            handle_map_begin: JSONEncoderVtable::<VectorWasmType>::handle_map_begin,
            handle_map_end: JSONEncoderVtable::<VectorWasmType>::handle_map_end,
            handle_array_begin: JSONEncoderVtable::<VectorWasmType>::handle_array_begin,
            handle_array_end: JSONEncoderVtable::<VectorWasmType>::handle_array_end,
            handle_string8: JSONEncoderVtable::<VectorWasmType>::handle_string8,
            handle_string16: JSONEncoderVtable::<VectorWasmType>::handle_string16,
            handle_binary: JSONEncoderVtable::<VectorWasmType>::handle_binary,
            handle_double: JSONEncoderVtable::<VectorWasmType>::handle_double,
            handle_int32: JSONEncoderVtable::<VectorWasmType>::handle_int32,
            handle_bool: JSONEncoderVtable::<VectorWasmType>::handle_bool,
            handle_null: JSONEncoderVtable::<VectorWasmType>::handle_null,
            handle_error: JSONEncoderVtable::<VectorWasmType>::handle_error,
        },
    },));

impl<C: Copy> Call<u8, bool, 0, (), 0> for HandleString8Closure<C> {
    #[inline(always)]
    unsafe fn call(this: *const Self, c: u8) -> bool { HandleString8Closure::<C>::call(this, c) }
}

pub trait NewJsonEncoder: Sized {
    unsafe fn new_json_encoder(out: Self, status: *mut Status) -> UniquePtrParserHandler;
}

// =============================================================================
// json::new_json_encoder - for encoding streaming parser events as JSON
// =============================================================================

/// Returns a handler object which will write ascii characters to |out|.
/// |status->ok()| will be false iff the handler routine handle_error() is called.
/// In that case, we'll stop emitting output.
/// Except for calling the handle_error routine at any time, the client
/// code must call the Handle* methods in an order in which they'd occur
/// in valid JSON; otherwise we may crash (the code uses assert).
pub unsafe fn new_json_encoder(out: *mut VectorWasmType, status: *mut Status) -> UniquePtrParserHandler {
    let p = rt::operator_new(size_of::<JSONEncoderVtable<VectorWasmType>>()) as *mut JSONEncoderVtable<VectorWasmType>;
    JSONEncoderVtable::<VectorWasmType>::construct(p, out, status);
    UniquePtrParserHandler::with_p(p as *mut ParserHandler)
}

impl NewJsonEncoder for *mut VectorWasmType {
    #[inline(always)]
    unsafe fn new_json_encoder(out: Self, status: *mut Status) -> UniquePtrParserHandler {
        new_json_encoder(out, status)
    }
}

pub unsafe fn new_json_encoder_string(out: *mut basic_string<i8>, status: *mut Status) -> UniquePtrParserHandler {
    let p =
        rt::operator_new(size_of::<JSONEncoderVtable<basic_string<i8>>>()) as *mut JSONEncoderVtable<basic_string<i8>>;
    JSONEncoderVtable::<basic_string<i8>>::construct(p, out, status);
    UniquePtrParserHandler::with_p(p as *mut ParserHandler)
}

impl NewJsonEncoder for *mut basic_string<i8> {
    #[inline(always)]
    unsafe fn new_json_encoder(out: Self, status: *mut Status) -> UniquePtrParserHandler {
        new_json_encoder_string(out, status)
    }
}

// =============================================================================
// json::parse_json - for receiving streaming parser events for JSON.
// =============================================================================

pub const STACK_LIMIT: i32 = 300;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Token {
    ObjectBegin,
    ObjectEnd,
    ArrayBegin,
    ArrayEnd,
    StringLiteral,
    Number,
    BoolTrue,
    BoolFalse,
    NullToken,
    ListSeparator,
    ObjectPairSeparator,
    InvalidToken,
    NoInput,
}

pub static NULL_STRING: rt::Const<*const i8> = rt::Const::new(c"null".as_ptr());

pub static TRUE_STRING: rt::Const<*const i8> = rt::Const::new(c"true".as_ptr());

pub static FALSE_STRING: rt::Const<*const i8> = rt::Const::new(c"false".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser<Char> {
    pub start_pos: *const Char,
    pub error: bool,
    pub handler: *mut ParserHandler,
}

impl<Char: Copy> JsonParser<Char> {
    #[inline]
    pub unsafe fn new(handler: *mut ParserHandler) -> Self {
        Self { start_pos: std::ptr::null::<Char>(), error: false, handler }
    }

    #[inline]
    pub unsafe fn parse(this: *mut Self, start: *const Char, length: usize)
    where
        Self: ParseToken<Char> + CharsToDouble<Char> + DecodeString<Char> + SkipWhitespaceAndComments<Char>,
    {
        (*this).start_pos = start;
        let end = start.add(length);
        let mut token_end: *const Char = std::ptr::null::<Char>();
        Self::parse_value(this, start, end, &raw mut token_end, 0);
        if (*this).error {
            return;
        }
        if token_end != end {
            Self::handle_error(this, Error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS, token_end);
        }
    }

    #[inline]
    pub unsafe fn parse_value(
        this: *mut Self,
        mut start: *const Char,
        end: *const Char,
        value_token_end: *mut *const Char,
        depth: i32,
    ) where
        Self: ParseToken<Char> + CharsToDouble<Char> + DecodeString<Char> + SkipWhitespaceAndComments<Char>,
    {
        if depth > STACK_LIMIT {
            Self::handle_error(this, Error::JSON_PARSER_STACK_LIMIT_EXCEEDED, start);
            return;
        }
        let mut token_start: *const Char = std::ptr::null::<Char>();
        let mut token_end: *const Char = std::ptr::null::<Char>();
        let mut token = <Self as ParseToken<Char>>::parse_token(start, end, &raw mut token_start, &raw mut token_end);
        match token {
            Token::NoInput => {
                Self::handle_error(this, Error::JSON_PARSER_NO_INPUT, token_start);
                return;
            }
            Token::InvalidToken => {
                Self::handle_error(this, Error::JSON_PARSER_INVALID_TOKEN, token_start);
                return;
            }
            Token::NullToken => {
                ((**((*this).handler as *const *const ParserHandlerVtable)).handle_null)((*this).handler);
            }
            Token::BoolTrue => {
                ((**((*this).handler as *const *const ParserHandlerVtable)).handle_bool)((*this).handler, true);
            }
            Token::BoolFalse => {
                ((**((*this).handler as *const *const ParserHandlerVtable)).handle_bool)((*this).handler, false);
            }
            Token::Number => {
                let mut value = 0.0f64;
                if !<Self as CharsToDouble<Char>>::chars_to_double(
                    this,
                    token_start,
                    rt::ptr_diff(token_end, token_start) as usize,
                    &raw mut value,
                ) {
                    Self::handle_error(this, Error::JSON_PARSER_INVALID_NUMBER, token_start);
                    return;
                }
                if value >= i32::MIN as f64 && value <= i32::MAX as f64 && rt::f64_to_i32(value) as f64 == value {
                    ((**((*this).handler as *const *const ParserHandlerVtable)).handle_int32)(
                        (*this).handler,
                        rt::f64_to_i32(value),
                    );
                } else {
                    ((**((*this).handler as *const *const ParserHandlerVtable)).handle_double)((*this).handler, value);
                }
            }
            Token::StringLiteral => {
                rt::scoped!(VectorU16Allocator, value = VectorU16Allocator::new());
                let ok =
                    <Self as DecodeString<Char>>::decode_string(token_start.add(1), token_end.sub(1), &raw mut value);
                if !ok {
                    Self::handle_error(this, Error::JSON_PARSER_INVALID_STRING, token_start);
                    return;
                }
                ((**((*this).handler as *const *const ParserHandlerVtable)).handle_string16)(
                    (*this).handler,
                    span::<u16, *const u16>::from_r_vector_ref(&raw mut value),
                );
            }
            Token::ArrayBegin => {
                ((**((*this).handler as *const *const ParserHandlerVtable)).handle_array_begin)((*this).handler);
                start = token_end;
                token = <Self as ParseToken<Char>>::parse_token(start, end, &raw mut token_start, &raw mut token_end);
                while !matches!(token, Token::ArrayEnd) {
                    Self::parse_value(this, start, end, &raw mut token_end, depth + 1);
                    if (*this).error {
                        return;
                    }
                    // After a list value, we expect a comma or the end of the list.
                    start = token_end;
                    token =
                        <Self as ParseToken<Char>>::parse_token(start, end, &raw mut token_start, &raw mut token_end);
                    if matches!(token, Token::ListSeparator) {
                        start = token_end;
                        token = <Self as ParseToken<Char>>::parse_token(
                            start,
                            end,
                            &raw mut token_start,
                            &raw mut token_end,
                        );
                        if matches!(token, Token::ArrayEnd) {
                            Self::handle_error(this, Error::JSON_PARSER_UNEXPECTED_ARRAY_END, token_start);
                            return;
                        }
                    } else if !matches!(token, Token::ArrayEnd) {
                        // Unexpected value after list value. Bail out.
                        Self::handle_error(this, Error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED, token_start);
                        return;
                    }
                }
                ((**((*this).handler as *const *const ParserHandlerVtable)).handle_array_end)((*this).handler);
            }
            Token::ObjectBegin => {
                ((**((*this).handler as *const *const ParserHandlerVtable)).handle_map_begin)((*this).handler);
                start = token_end;
                token = <Self as ParseToken<Char>>::parse_token(start, end, &raw mut token_start, &raw mut token_end);
                while !matches!(token, Token::ObjectEnd) {
                    if !matches!(token, Token::StringLiteral) {
                        Self::handle_error(this, Error::JSON_PARSER_STRING_LITERAL_EXPECTED, token_start);
                        return;
                    }
                    rt::scoped!(VectorU16Allocator, key = VectorU16Allocator::new());
                    if !<Self as DecodeString<Char>>::decode_string(token_start.add(1), token_end.sub(1), &raw mut key)
                    {
                        Self::handle_error(this, Error::JSON_PARSER_INVALID_STRING, token_start);
                        return;
                    }
                    ((**((*this).handler as *const *const ParserHandlerVtable)).handle_string16)(
                        (*this).handler,
                        span::<u16, *const u16>::from_r_vector_ref(&raw mut key),
                    );
                    start = token_end;
                    token =
                        <Self as ParseToken<Char>>::parse_token(start, end, &raw mut token_start, &raw mut token_end);
                    if !matches!(token, Token::ObjectPairSeparator) {
                        Self::handle_error(this, Error::JSON_PARSER_COLON_EXPECTED, token_start);
                        return;
                    }
                    start = token_end;
                    Self::parse_value(this, start, end, &raw mut token_end, depth + 1);
                    if (*this).error {
                        return;
                    }
                    start = token_end;
                    // After a key/value pair, we expect a comma or the end of the
                    // object.
                    token =
                        <Self as ParseToken<Char>>::parse_token(start, end, &raw mut token_start, &raw mut token_end);
                    if matches!(token, Token::ListSeparator) {
                        start = token_end;
                        token = <Self as ParseToken<Char>>::parse_token(
                            start,
                            end,
                            &raw mut token_start,
                            &raw mut token_end,
                        );
                        if matches!(token, Token::ObjectEnd) {
                            Self::handle_error(this, Error::JSON_PARSER_UNEXPECTED_MAP_END, token_start);
                            return;
                        }
                    } else if !matches!(token, Token::ObjectEnd) {
                        // Unexpected value after last object value. Bail out.
                        Self::handle_error(this, Error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED, token_start);
                        return;
                    }
                }
                ((**((*this).handler as *const *const ParserHandlerVtable)).handle_map_end)((*this).handler);
            }
            _ => {
                // We got a token that's not a value.
                Self::handle_error(this, Error::JSON_PARSER_VALUE_EXPECTED, token_start);
                return;
            }
        }
        <Self as SkipWhitespaceAndComments<Char>>::skip_whitespace_and_comments(token_end, end, value_token_end);
    }

    #[inline]
    pub unsafe fn handle_error(this: *mut Self, error: Error, pos: *const Char) {
        if !(*this).error {
            ((**((*this).handler as *const *const ParserHandlerVtable)).handle_error)(
                (*this).handler,
                Status::with_error(error, rt::ptr_diff(pos, (*this).start_pos) as usize),
            );
            (*this).error = true;
        }
    }
}

impl JsonParser<u16> {
    #[inline]
    pub unsafe fn chars_to_double(this: *mut Self, chars: *const u16, length: usize, result: *mut f64) -> bool {
        rt::object!(basic_string<i8>, buffer = <basic_string<i8>>::construct());
        <basic_string<i8>>::reserve(buffer, length.wrapping_add(1));
        for ii in 0..length {
            let is_ascii = (*chars.add(ii) as i32 & !0x7F) == 0;
            if !is_ascii {
                return false;
            }
            <basic_string<i8>>::push_back(buffer, *chars.add(ii) as i8);
        }
        str_to_d(<basic_string<i8>>::c_str(buffer), result)
    }

    #[inline]
    pub unsafe fn parse_const_token(
        mut start: *const u16,
        end: *const u16,
        token_end: *mut *const u16,
        mut token: *const i8,
    ) -> bool {
        // |token| is \0 terminated, it's one of the constants at top of the file.
        while start < end
            && *token != 0
            && *{
                let v = start;
                start = v.add(1);
                v
            } as i32
                == *{
                    let v = token;
                    token = v.add(1);
                    v
                } as i32
        {}
        if *token != 0 {
            return false;
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn read_int(
        mut start: *const u16,
        end: *const u16,
        token_end: *mut *const u16,
        allow_leading_zeros: bool,
    ) -> bool {
        if start == end {
            return false;
        }
        let has_leading_zero = b'0' as u16 == *start;
        let mut length: i32 = 0;
        while start < end && b'0' as u16 <= *start && *start <= b'9' as u16 {
            start = start.add(1);
            length = length.wrapping_add(1);
        }
        if length == 0 {
            return false;
        }
        if !allow_leading_zeros && length > 1 && has_leading_zero {
            return false;
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn parse_number_token(mut start: *const u16, end: *const u16, token_end: *mut *const u16) -> bool {
        // We just grab the number here. We validate the size in DecodeNumber.
        // According to RFC4627, a valid number is: [minus] int [frac] [exp]
        if start == end {
            return false;
        }
        let mut c = *start;
        if b'-' as u16 == c {
            start = start.add(1);
        }
        if !Self::read_int(start, end, &raw mut start, /* allow_leading_zeros= */ false) {
            return false;
        }
        if start == end {
            *token_end = start;
            return true;
        }
        // Optional fraction part
        c = *start;
        if b'.' as u16 == c {
            start = start.add(1);
            if !Self::read_int(start, end, &raw mut start, /* allow_leading_zeros= */ true) {
                return false;
            }
            if start == end {
                *token_end = start;
                return true;
            }
            c = *start;
        }
        // Optional exponent part
        if b'e' as u16 == c || b'E' as u16 == c {
            start = start.add(1);
            if start == end {
                return false;
            }
            c = *start;
            if b'-' as u16 == c || b'+' as u16 == c {
                start = start.add(1);
                if start == end {
                    return false;
                }
            }
            if !Self::read_int(start, end, &raw mut start, /* allow_leading_zeros= */ true) {
                return false;
            }
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn read_hex_digits(
        mut start: *const u16,
        end: *const u16,
        token_end: *mut *const u16,
        digits: i32,
    ) -> bool {
        if rt::ptr_diff(end, start) < digits as isize {
            return false;
        }
        for _ in 0..digits {
            let c = *start;
            start = start.add(1);
            if !((b'0' as u16 <= c && c <= b'9' as u16)
                || (b'a' as u16 <= c && c <= b'f' as u16)
                || (b'A' as u16 <= c && c <= b'F' as u16))
            {
                return false;
            }
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn parse_string_token(mut start: *const u16, end: *const u16, token_end: *mut *const u16) -> bool {
        while start < end {
            let v = start;
            start = v.add(1);
            let mut c = *v;
            if 92 == c {
                if start == end {
                    return false;
                }
                let v_2 = start;
                start = v_2.add(1);
                c = *v_2;
                // Make sure the escaped char is valid.
                match c {
                    120 /* 'x' */ => {
                        if !Self::read_hex_digits(start, end, &raw mut start, 2) {
                            return false;
                        }
                    }
                    117 /* 'u' */ => {
                        if !Self::read_hex_digits(start, end, &raw mut start, 4) {
                            return false;
                        }
                    }
                    92 /* '\\' */ | 47 /* '/' */ | 98 /* 'b' */ | 102 /* 'f' */ | 110 /* 'n' */ | 114 /* 'r' */ | 116 /* 't' */ | 118 /* 'v' */ | 34 /* '"' */ => {}
                    _ => return false,
                }
            } else if b'"' as u16 == c {
                *token_end = start;
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn skip_comment(mut start: *const u16, end: *const u16, comment_end: *mut *const u16) -> bool {
        if start == end {
            return false;
        }
        if *start != b'/' as u16 || start.add(1) >= end {
            return false;
        }
        start = start.add(1);
        if *start == b'/' as u16 {
            // Single line comment, read to newline.
            start = start.add(1);
            while start < end {
                if *start == b'\n' as u16 || *start == 13 {
                    *comment_end = start.add(1);
                    return true;
                }
                start = start.add(1);
            }
            *comment_end = end;
            // Comment reaches end-of-input, which is fine.
            return true;
        }
        if *start == b'*' as u16 {
            let mut previous: u16 = 0;
            // Block comment, read until end marker.
            start = start.add(1);
            while start < end {
                if previous == b'*' as u16 && *start == b'/' as u16 {
                    *comment_end = start.add(1);
                    return true;
                }
                previous = *start;
                start = start.add(1);
            }
            // Block comment must close before end-of-input.
            return false;
        }
        false
    }

    #[inline]
    pub unsafe fn is_space_or_new_line(c: u16) -> bool {
        // \v = vertial tab; \f = form feed page break.
        c == b' ' as u16 || c == b'\n' as u16 || c == 11 || c == 12 || c == 13 || c == 9
    }

    #[inline]
    pub unsafe fn skip_whitespace_and_comments(
        mut start: *const u16,
        end: *const u16,
        whitespace_end: *mut *const u16,
    ) {
        while start < end {
            if Self::is_space_or_new_line(*start) {
                start = start.add(1);
            } else if *start == b'/' as u16 {
                let mut comment_end: *const u16 = std::ptr::null::<u16>();
                if !Self::skip_comment(start, end, &raw mut comment_end) {
                    break;
                }
                start = comment_end;
            } else {
                break;
            }
        }
        *whitespace_end = start;
    }

    #[inline]
    pub unsafe fn parse_token(
        mut start: *const u16,
        end: *const u16,
        token_start: *mut *const u16,
        token_end: *mut *const u16,
    ) -> Token {
        Self::skip_whitespace_and_comments(start, end, token_start);
        start = *token_start;
        if start == end {
            return Token::NoInput;
        }
        match *start {
            110 /* 'n' */ => {
                if Self::parse_const_token(start, end, token_end, *NULL_STRING.p()) {
                    return Token::NullToken;
                }
            }
            116 /* 't' */ => {
                if Self::parse_const_token(start, end, token_end, *TRUE_STRING.p()) {
                    return Token::BoolTrue;
                }
            }
            102 /* 'f' */ => {
                if Self::parse_const_token(start, end, token_end, *FALSE_STRING.p()) {
                    return Token::BoolFalse;
                }
            }
            91 /* '[' */ => {
                *token_end = start.add(1);
                return Token::ArrayBegin;
            }
            93 /* ']' */ => {
                *token_end = start.add(1);
                return Token::ArrayEnd;
            }
            44 /* ',' */ => {
                *token_end = start.add(1);
                return Token::ListSeparator;
            }
            123 /* '{' */ => {
                *token_end = start.add(1);
                return Token::ObjectBegin;
            }
            125 /* '}' */ => {
                *token_end = start.add(1);
                return Token::ObjectEnd;
            }
            58 /* ':' */ => {
                *token_end = start.add(1);
                return Token::ObjectPairSeparator;
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 45 /* '-' */ => {
                if Self::parse_number_token(start, end, token_end) {
                    return Token::Number;
                }
            }
            34 /* '"' */ => {
                if Self::parse_string_token(start.add(1), end, token_end) {
                    return Token::StringLiteral;
                }
            }
            _ => {}
        }
        Token::InvalidToken
    }

    #[inline]
    pub unsafe fn hex_to_int(c: u16) -> i32 {
        if b'0' as u16 <= c && c <= b'9' as u16 {
            return c as i32 - b'0' as i32;
        }
        if b'A' as u16 <= c && c <= b'F' as u16 {
            return c as i32 - b'A' as i32 + 10;
        }
        if b'a' as u16 <= c && c <= b'f' as u16 {
            return c as i32 - b'a' as i32 + 10;
        }
        0
    }

    #[inline]
    pub unsafe fn decode_string(mut start: *const u16, end: *const u16, output: *mut VectorU16Allocator) -> bool {
        if start == end {
            return true;
        }
        if start > end {
            return false;
        }
        VectorU16Allocator::reserve(output, rt::ptr_diff(end, start) as usize);
        while start < end {
            let mut c = *start;
            start = start.add(1);
            // If the |Char| we're dealing with is really a byte, then
            // we have utf8 here, and we need to check for multibyte characters
            // and transcode them to utf16 (either one or two utf16 chars).
            if size_of::<u16>() == size_of::<u8>() && c > 0x7f {
                // Inspect the leading byte to figure out how long the utf8
                // byte sequence is; while doing this initialize |codepoint|
                // with the first few bits.
                // See table in: https://en.wikipedia.org/wiki/UTF-8
                // byte one is 110x xxxx -> 2 byte utf8 sequence
                // byte one is 1110 xxxx -> 3 byte utf8 sequence
                // byte one is 1111 0xxx -> 4 byte utf8 sequence
                let mut codepoint: u32;
                let mut num_bytes_left: i32;
                if (c & 0xe0) == 0xc0 {
                    // 2 byte utf8 sequence
                    num_bytes_left = 1;
                    codepoint = (c & 0x1f) as u32;
                } else if (c & 0xf0) == 0xe0 {
                    // 3 byte utf8 sequence
                    num_bytes_left = 2;
                    codepoint = (c & 0x0f) as u32;
                } else if (c & 0xf8) == 0xf0 {
                    // 4 byte utf8 sequence
                    codepoint = (c & 7) as u32;
                    num_bytes_left = 3;
                } else {
                    // invalid leading byte
                    return false;
                }
                // If we have enough bytes in our inpput, decode the remaining ones
                // belonging to this Unicode character into |codepoint|.
                if start.offset(num_bytes_left as isize) > end {
                    return false;
                }
                while num_bytes_left > 0 {
                    c = *start;
                    start = start.add(1);
                    num_bytes_left -= 1;
                    // Check the next byte is a continuation byte, that is 10xx xxxx.
                    if (c & 0xc0) != 0x80 {
                        return false;
                    }
                    codepoint = (codepoint << 6) | (c & 0x3f) as u32;
                }
                // Disallow overlong encodings for ascii characters, as these
                // would include " and other characters significant to JSON
                // string termination / control.
                if codepoint <= 0x7f {
                    return false;
                }
                // Invalid in UTF8, and can't be represented in UTF16 anyway.
                if codepoint > 0x10ffff {
                    return false;
                }
                // So, now we transcode to UTF16,
                // using the math described at https://en.wikipedia.org/wiki/UTF-16,
                // for either one or two 16 bit characters.
                if codepoint <= 0xffff {
                    VectorU16Allocator::push_back_move_move(output, codepoint as u16);
                    continue;
                }
                codepoint -= 0x10000;
                VectorU16Allocator::push_back_move_move(output, ((codepoint >> 10) + 0xd800) as u16); // high surrogate
                VectorU16Allocator::push_back_move_move(output, ((codepoint & 0x3ff) + 0xdc00) as u16); // low surrogate
                continue;
            }
            if 92 != c {
                VectorU16Allocator::push_back(output, c);
                continue;
            }
            if start == end {
                return false;
            }
            c = *start;
            start = start.add(1);
            if c == b'x' as u16 {
                // \x is not supported.
                return false;
            }
            match c {
                34 /* '"' */ | 47 /* '/' */ | 92 /* '\\' */ => {}
                98 /* 'b' */ => {
                    c = 8;
                }
                102 /* 'f' */ => {
                    c = 12;
                }
                110 /* 'n' */ => {
                    c = b'\n' as u16;
                }
                114 /* 'r' */ => {
                    c = 13;
                }
                116 /* 't' */ => {
                    c = 9;
                }
                118 /* 'v' */ => {
                    c = 11;
                }
                117 /* 'u' */ => {
                    c = (Self::hex_to_int(*start) << 12).wrapping_add(Self::hex_to_int(*start.add(1)) << 8).wrapping_add(Self::hex_to_int(*start.add(2)) << 4).wrapping_add(Self::hex_to_int(*start.add(3))) as u16;
                    start = start.add(4);
                }
                _ => return false,
            }
            VectorU16Allocator::push_back(output, c);
        }
        true
    }
}

impl JsonParser<u8> {
    #[inline]
    pub unsafe fn chars_to_double_str(this: *mut Self, chars: *const u8, length: usize, result: *mut f64) -> bool {
        rt::object!(
            basic_string<i8>,
            buffer = <basic_string<i8>>::construct_with_s_and_n(chars as *const i8, length, rt::zeroed!(allocator<i8>))
        );
        str_to_d(<basic_string<i8>>::c_str(buffer), result)
    }

    #[inline]
    pub unsafe fn parse_const_token(
        mut start: *const u8,
        end: *const u8,
        token_end: *mut *const u8,
        mut token: *const i8,
    ) -> bool {
        // |token| is \0 terminated, it's one of the constants at top of the file.
        while start < end
            && *token != 0
            && *{
                let v = start;
                start = v.add(1);
                v
            } as i32
                == *{
                    let v = token;
                    token = v.add(1);
                    v
                } as i32
        {}
        if *token != 0 {
            return false;
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn read_int(
        mut start: *const u8,
        end: *const u8,
        token_end: *mut *const u8,
        allow_leading_zeros: bool,
    ) -> bool {
        if start == end {
            return false;
        }
        let has_leading_zero = b'0' == *start;
        let mut length: i32 = 0;
        while start < end && b'0' <= *start && *start <= b'9' {
            start = start.add(1);
            length = length.wrapping_add(1);
        }
        if length == 0 {
            return false;
        }
        if !allow_leading_zeros && length > 1 && has_leading_zero {
            return false;
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn parse_number_token(mut start: *const u8, end: *const u8, token_end: *mut *const u8) -> bool {
        // We just grab the number here. We validate the size in DecodeNumber.
        // According to RFC4627, a valid number is: [minus] int [frac] [exp]
        if start == end {
            return false;
        }
        let mut c = *start;
        if b'-' == c {
            start = start.add(1);
        }
        if !Self::read_int(start, end, &raw mut start, /* allow_leading_zeros= */ false) {
            return false;
        }
        if start == end {
            *token_end = start;
            return true;
        }
        // Optional fraction part
        c = *start;
        if b'.' == c {
            start = start.add(1);
            if !Self::read_int(start, end, &raw mut start, /* allow_leading_zeros= */ true) {
                return false;
            }
            if start == end {
                *token_end = start;
                return true;
            }
            c = *start;
        }
        // Optional exponent part
        if b'e' == c || b'E' == c {
            start = start.add(1);
            if start == end {
                return false;
            }
            c = *start;
            if b'-' == c || b'+' == c {
                start = start.add(1);
                if start == end {
                    return false;
                }
            }
            if !Self::read_int(start, end, &raw mut start, /* allow_leading_zeros= */ true) {
                return false;
            }
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn read_hex_digits(
        mut start: *const u8,
        end: *const u8,
        token_end: *mut *const u8,
        digits: i32,
    ) -> bool {
        if rt::ptr_diff(end, start) < digits as isize {
            return false;
        }
        for _ in 0..digits {
            let c = *start;
            start = start.add(1);
            if !((b'0' <= c && c <= b'9') || (b'a' <= c && c <= b'f') || (b'A' <= c && c <= b'F')) {
                return false;
            }
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn parse_string_token(mut start: *const u8, end: *const u8, token_end: *mut *const u8) -> bool {
        while start < end {
            let v_3 = start;
            start = v_3.add(1);
            let mut c = *v_3;
            if 92 == c {
                if start == end {
                    return false;
                }
                let v_2 = start;
                start = v_2.add(1);
                c = *v_2;
                // Make sure the escaped char is valid.
                match c {
                    b'x' => {
                        if !Self::read_hex_digits(start, end, &raw mut start, 2) {
                            return false;
                        }
                    }
                    b'u' => {
                        if !Self::read_hex_digits(start, end, &raw mut start, 4) {
                            return false;
                        }
                    }
                    b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' | b'v' | b'"' => {}
                    _ => return false,
                }
            } else if b'"' == c {
                *token_end = start;
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn skip_comment(mut start: *const u8, end: *const u8, comment_end: *mut *const u8) -> bool {
        if start == end {
            return false;
        }
        if *start != b'/' || start.add(1) >= end {
            return false;
        }
        start = start.add(1);
        if *start == b'/' {
            // Single line comment, read to newline.
            start = start.add(1);
            while start < end {
                if *start == b'\n' || *start == 13 {
                    *comment_end = start.add(1);
                    return true;
                }
                start = start.add(1);
            }
            *comment_end = end;
            // Comment reaches end-of-input, which is fine.
            return true;
        }
        if *start == b'*' {
            let mut previous: u8 = 0;
            // Block comment, read until end marker.
            start = start.add(1);
            while start < end {
                if previous == b'*' && *start == b'/' {
                    *comment_end = start.add(1);
                    return true;
                }
                previous = *start;
                start = start.add(1);
            }
            // Block comment must close before end-of-input.
            return false;
        }
        false
    }

    #[inline]
    pub unsafe fn is_space_or_new_line(c: u8) -> bool {
        // \v = vertial tab; \f = form feed page break.
        c == b' ' || c == b'\n' || c == 11 || c == 12 || c == 13 || c == 9
    }

    #[inline]
    pub unsafe fn skip_whitespace_and_comments(mut start: *const u8, end: *const u8, whitespace_end: *mut *const u8) {
        while start < end {
            if Self::is_space_or_new_line(*start) {
                start = start.add(1);
            } else if *start == b'/' {
                let mut comment_end: *const u8 = std::ptr::null::<u8>();
                if !Self::skip_comment(start, end, &raw mut comment_end) {
                    break;
                }
                start = comment_end;
            } else {
                break;
            }
        }
        *whitespace_end = start;
    }

    #[inline]
    pub unsafe fn parse_token(
        mut start: *const u8,
        end: *const u8,
        token_start: *mut *const u8,
        token_end: *mut *const u8,
    ) -> Token {
        Self::skip_whitespace_and_comments(start, end, token_start);
        start = *token_start;
        if start == end {
            return Token::NoInput;
        }
        match *start {
            b'n' => {
                if Self::parse_const_token(start, end, token_end, *NULL_STRING.p()) {
                    return Token::NullToken;
                }
            }
            b't' => {
                if Self::parse_const_token(start, end, token_end, *TRUE_STRING.p()) {
                    return Token::BoolTrue;
                }
            }
            b'f' => {
                if Self::parse_const_token(start, end, token_end, *FALSE_STRING.p()) {
                    return Token::BoolFalse;
                }
            }
            b'[' => {
                *token_end = start.add(1);
                return Token::ArrayBegin;
            }
            b']' => {
                *token_end = start.add(1);
                return Token::ArrayEnd;
            }
            b',' => {
                *token_end = start.add(1);
                return Token::ListSeparator;
            }
            b'{' => {
                *token_end = start.add(1);
                return Token::ObjectBegin;
            }
            b'}' => {
                *token_end = start.add(1);
                return Token::ObjectEnd;
            }
            b':' => {
                *token_end = start.add(1);
                return Token::ObjectPairSeparator;
            }
            b'0' | b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' | b'-' => {
                if Self::parse_number_token(start, end, token_end) {
                    return Token::Number;
                }
            }
            b'"' => {
                if Self::parse_string_token(start.add(1), end, token_end) {
                    return Token::StringLiteral;
                }
            }
            _ => {}
        }
        Token::InvalidToken
    }

    #[inline]
    pub unsafe fn hex_to_int(c: u8) -> i32 {
        if b'0' <= c && c <= b'9' {
            return c as i32 - b'0' as i32;
        }
        if b'A' <= c && c <= b'F' {
            return c as i32 - b'A' as i32 + 10;
        }
        if b'a' <= c && c <= b'f' {
            return c as i32 - b'a' as i32 + 10;
        }
        0
    }

    #[inline]
    pub unsafe fn decode_string(mut start: *const u8, end: *const u8, output: *mut VectorU16Allocator) -> bool {
        if start == end {
            return true;
        }
        if start > end {
            return false;
        }
        VectorU16Allocator::reserve(output, rt::ptr_diff(end, start) as usize);
        while start < end {
            let mut c = *start as u16;
            start = start.add(1);
            // If the |Char| we're dealing with is really a byte, then
            // we have utf8 here, and we need to check for multibyte characters
            // and transcode them to utf16 (either one or two utf16 chars).
            if size_of::<u8>() == size_of::<u8>() && c > 0x7f {
                // Inspect the leading byte to figure out how long the utf8
                // byte sequence is; while doing this initialize |codepoint|
                // with the first few bits.
                // See table in: https://en.wikipedia.org/wiki/UTF-8
                // byte one is 110x xxxx -> 2 byte utf8 sequence
                // byte one is 1110 xxxx -> 3 byte utf8 sequence
                // byte one is 1111 0xxx -> 4 byte utf8 sequence
                let mut codepoint: u32;
                let mut num_bytes_left: i32;
                if (c & 0xe0) == 0xc0 {
                    // 2 byte utf8 sequence
                    num_bytes_left = 1;
                    codepoint = (c & 0x1f) as u32;
                } else if (c & 0xf0) == 0xe0 {
                    // 3 byte utf8 sequence
                    num_bytes_left = 2;
                    codepoint = (c & 0x0f) as u32;
                } else if (c & 0xf8) == 0xf0 {
                    // 4 byte utf8 sequence
                    codepoint = (c & 7) as u32;
                    num_bytes_left = 3;
                } else {
                    // invalid leading byte
                    return false;
                }
                // If we have enough bytes in our inpput, decode the remaining ones
                // belonging to this Unicode character into |codepoint|.
                if start.offset(num_bytes_left as isize) > end {
                    return false;
                }
                while num_bytes_left > 0 {
                    c = *start as u16;
                    start = start.add(1);
                    num_bytes_left -= 1;
                    // Check the next byte is a continuation byte, that is 10xx xxxx.
                    if (c & 0xc0) != 0x80 {
                        return false;
                    }
                    codepoint = (codepoint << 6) | (c & 0x3f) as u32;
                }
                // Disallow overlong encodings for ascii characters, as these
                // would include " and other characters significant to JSON
                // string termination / control.
                if codepoint <= 0x7f {
                    return false;
                }
                // Invalid in UTF8, and can't be represented in UTF16 anyway.
                if codepoint > 0x10ffff {
                    return false;
                }
                // So, now we transcode to UTF16,
                // using the math described at https://en.wikipedia.org/wiki/UTF-16,
                // for either one or two 16 bit characters.
                if codepoint <= 0xffff {
                    VectorU16Allocator::push_back_move_move(output, codepoint as u16);
                    continue;
                }
                codepoint -= 0x10000;
                VectorU16Allocator::push_back_move_move(output, ((codepoint >> 10) + 0xd800) as u16); // high surrogate
                VectorU16Allocator::push_back_move_move(output, ((codepoint & 0x3ff) + 0xdc00) as u16); // low surrogate
                continue;
            }
            if 92 != c {
                VectorU16Allocator::push_back(output, c);
                continue;
            }
            if start == end {
                return false;
            }
            c = *start as u16;
            start = start.add(1);
            if c == b'x' as u16 {
                // \x is not supported.
                return false;
            }
            match c {
                34 /* '"' */ | 47 /* '/' */ | 92 /* '\\' */ => {}
                98 /* 'b' */ => {
                    c = 8;
                }
                102 /* 'f' */ => {
                    c = 12;
                }
                110 /* 'n' */ => {
                    c = b'\n' as u16;
                }
                114 /* 'r' */ => {
                    c = 13;
                }
                116 /* 't' */ => {
                    c = 9;
                }
                118 /* 'v' */ => {
                    c = 11;
                }
                117 /* 'u' */ => {
                    c = (Self::hex_to_int(*start) << 12).wrapping_add(Self::hex_to_int(*start.add(1)) << 8).wrapping_add(Self::hex_to_int(*start.add(2)) << 4).wrapping_add(Self::hex_to_int(*start.add(3))) as u16;
                    start = start.add(4);
                }
                _ => return false,
            }
            VectorU16Allocator::push_back(output, c);
        }
        true
    }
}

pub trait CharsToDouble<Char>: Sized {
    unsafe fn chars_to_double(this: *mut Self, chars: *const Char, length: usize, result: *mut f64) -> bool;
}

impl CharsToDouble<u16> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn chars_to_double(this: *mut Self, chars: *const u16, length: usize, result: *mut f64) -> bool {
        JsonParser::<u16>::chars_to_double(this, chars, length, result)
    }
}

impl CharsToDouble<u8> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn chars_to_double(this: *mut Self, chars: *const u8, length: usize, result: *mut f64) -> bool {
        JsonParser::<u8>::chars_to_double_str(this, chars, length, result)
    }
}

pub trait SkipWhitespaceAndComments<Char>: Sized {
    unsafe fn skip_whitespace_and_comments(start: *const Char, end: *const Char, whitespace_end: *mut *const Char);
}

impl SkipWhitespaceAndComments<u8> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn skip_whitespace_and_comments(start: *const u8, end: *const u8, whitespace_end: *mut *const u8) {
        JsonParser::<u8>::skip_whitespace_and_comments(start, end, whitespace_end)
    }
}

impl SkipWhitespaceAndComments<u16> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn skip_whitespace_and_comments(start: *const u16, end: *const u16, whitespace_end: *mut *const u16) {
        JsonParser::<u16>::skip_whitespace_and_comments(start, end, whitespace_end)
    }
}

pub trait ParseToken<Char>: Sized {
    unsafe fn parse_token(
        start: *const Char,
        end: *const Char,
        token_start: *mut *const Char,
        token_end: *mut *const Char,
    ) -> Token;
}

impl ParseToken<u8> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn parse_token(
        start: *const u8,
        end: *const u8,
        token_start: *mut *const u8,
        token_end: *mut *const u8,
    ) -> Token {
        JsonParser::<u8>::parse_token(start, end, token_start, token_end)
    }
}

impl ParseToken<u16> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn parse_token(
        start: *const u16,
        end: *const u16,
        token_start: *mut *const u16,
        token_end: *mut *const u16,
    ) -> Token {
        JsonParser::<u16>::parse_token(start, end, token_start, token_end)
    }
}

pub trait DecodeString<Char>: Sized {
    unsafe fn decode_string(start: *const Char, end: *const Char, output: *mut VectorU16Allocator) -> bool;
}

impl DecodeString<u8> for JsonParser<u8> {
    #[inline(always)]
    unsafe fn decode_string(start: *const u8, end: *const u8, output: *mut VectorU16Allocator) -> bool {
        JsonParser::<u8>::decode_string(start, end, output)
    }
}

impl DecodeString<u16> for JsonParser<u16> {
    #[inline(always)]
    unsafe fn decode_string(start: *const u16, end: *const u16, output: *mut VectorU16Allocator) -> bool {
        JsonParser::<u16>::decode_string(start, end, output)
    }
}

pub trait ParseJson: Sized {
    unsafe fn parse_json(chars: Self, handler: *mut ParserHandler);
}

// =============================================================================
// json::parse_json - for receiving streaming parser events for JSON
// =============================================================================

pub unsafe fn parse_json(chars: span<u8, *const u8>, handler: *mut ParserHandler) {
    let mut parser = JsonParser::<u8>::new(handler);
    JsonParser::<u8>::parse(&raw mut parser, chars.data(), chars.size());
}

impl ParseJson for span<u8, *const u8> {
    #[inline(always)]
    unsafe fn parse_json(chars: Self, handler: *mut ParserHandler) { parse_json(chars, handler) }
}

pub unsafe fn parse_json_u16(chars: span<u16, *const u16>, handler: *mut ParserHandler) {
    let mut parser = JsonParser::<u16>::new(handler);
    JsonParser::<u16>::parse(&raw mut parser, chars.data(), chars.size());
}

impl ParseJson for span<u16, *const u16> {
    #[inline(always)]
    unsafe fn parse_json(chars: Self, handler: *mut ParserHandler) { parse_json_u16(chars, handler) }
}

/// =============================================================================
/// json::convert_cbor_to_json, json::convert_json_to_cbor - for transcoding
/// =============================================================================
pub unsafe fn convert_cbor_to_json_tmpl<C: Copy>(cbor: span<u8, *const u8>, json: *mut C) -> Status
where
    *mut C: NewJsonEncoder,
{
    let mut status = Status::new();
    rt::scoped!(
        UniquePtrParserHandler,
        json_writer = <*mut C as NewJsonEncoder>::new_json_encoder(json, &raw mut status)
    );
    parse_cbor(cbor, json_writer.get());
    status
}

pub unsafe fn convert_cbor_to_json(cbor: span<u8, *const u8>, json: *mut VectorWasmType) -> Status {
    convert_cbor_to_json_tmpl::<VectorWasmType>(cbor, json)
}

// =============================================================================
// json::convert_cbor_to_json, json::convert_json_to_cbor - for transcoding
// =============================================================================

pub unsafe fn convert_cbor_to_json_string(cbor: span<u8, *const u8>, json: *mut basic_string<i8>) -> Status {
    convert_cbor_to_json_tmpl::<basic_string<i8>>(cbor, json)
}

pub unsafe fn convert_json_to_cbor_tmpl<T: Copy>(json: span<T, *const T>, cbor: *mut VectorWasmType) -> Status
where
    span<T, *const T>: ParseJson,
{
    let mut status = Status::new();
    rt::scoped!(UniquePtrParserHandler, encoder = new_cbor_encoder(cbor, &raw mut status));
    <span<T, *const T> as ParseJson>::parse_json(json, encoder.get());
    status
}

pub unsafe fn convert_json_to_cbor(json: span<u8, *const u8>, cbor: *mut VectorWasmType) -> Status {
    convert_json_to_cbor_tmpl::<u8>(json, cbor)
}

pub unsafe fn convert_json_to_cbor_u16(json: span<u16, *const u16>, cbor: *mut VectorWasmType) -> Status {
    convert_json_to_cbor_tmpl::<u16>(json, cbor)
}
