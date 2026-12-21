// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/json.cc

use std::ptr;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::algorithm::all_of;
use crate::lib::deque::deque;
use crate::lib::iterator::__wrap_iter;
use crate::lib::math::isfinite_f64;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::stack::stack;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::third_party::inspector_protocol::crdtp::cbor::{new_cbor_encoder, parse_cbor};
use crate::third_party::inspector_protocol::crdtp::json_platform_v8::{d_to_str, str_to_d};
use crate::third_party::inspector_protocol::crdtp::parser_handler::ParserHandler;
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use crate::third_party::libc__::src::src::string::{to_string, to_string_isize};
use rt::{Place as _, Ptr, Text as _};

// =============================================================================
// json::new_json_encoder - for encoding streaming parser events as JSON
// =============================================================================

/// Prints |value| to |out| with 4 hex digits, most significant chunk first.
pub unsafe fn print_hex_string(value: u16, out: Ptr<string>) {
    let mut ii: i32 = 3;
    while ii >= 0 {
        let four_bits: i32 = 0xf & (value as i32).wrapping_shr(4i32.wrapping_mul(ii) as u32);
        out.push_back((four_bits + if four_bits <= 9 { b'0' as i32 } else { b'a' as i32 - 10 }) as i8);
        ii -= 1;
    }
}

pub unsafe fn print_hex_u8(value: u16, out: Ptr<vector<u8, allocator<u8>>>) {
    let mut ii: i32 = 3;
    while ii >= 0 {
        let four_bits: i32 = 0xf & (value as i32).wrapping_shr(4i32.wrapping_mul(ii) as u32);
        out.push_back_move((four_bits + if four_bits <= 9 { b'0' as i32 } else { b'a' as i32 - 10 }) as u8);
        ii -= 1;
    }
}

rt::forward!(u16 as PrintHex<string>: print_hex(value: Self, out: Ptr<string>) = print_hex_string);
rt::forward!(u16 as PrintHex<vector<u8, allocator<u8>>>: print_hex(value: Self, out: Ptr<vector<u8, allocator<u8>>>) = print_hex_u8);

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
    pub unsafe fn start_element(&self, out: Ptr<vector<u8, allocator<u8>>>) { self.start_element_tmpl_u8(out); }

    #[inline]
    pub unsafe fn start_element_string(&self, out: Ptr<string>) { self.start_element_tmpl_string(out); }

    #[inline]
    pub unsafe fn start_element_tmpl_string(&self, out: Ptr<string>) {
        if self.size != 0 {
            let delim: i8 = if (self.size & 1) == 0 || matches!(self.container, Container::ARRAY) {
                b',' as i8
            } else {
                b':' as i8
            };
            out.push_back(delim);
        }
        self.m().size = self.size.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn start_element_tmpl_u8(&self, out: Ptr<vector<u8, allocator<u8>>>) {
        if self.size != 0 {
            let delim: i8 = if (self.size & 1) == 0 || matches!(self.container, Container::ARRAY) {
                b',' as i8
            } else {
                b':' as i8
            };
            out.push_back_move(delim as u8);
        }
        self.m().size = self.size.wrapping_add(1);
    }
}

rt::forward!(State as NewWithZone<Container, false, (), (), (), false>: new(container: Container) -> Self = Self::new);
rt::forward!(State as StartElement<vector<u8, allocator<u8>>>: start_element(&self, out: Ptr<vector<u8, allocator<u8>>>) = Self::start_element);
rt::forward!(State as StartElement<string>: start_element(&self, out: Ptr<string>) = Self::start_element_string);

pub static BASE64_TABLE: rt::Const<[i8; 65]> =
    rt::Const::new(rt::chars(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"));

pub unsafe fn base64_encode_string(in_: Ptr<span<u8>>, out: Ptr<string>) {
    // The following three cases are based on the tables in the example
    // section in https://en.wikipedia.org/wiki/Base64. We process three
    // input bytes at a time, emitting 4 output bytes at a time.
    let mut ii: usize = 0;
    // While possible, process three input bytes.
    while ii.wrapping_add(3) <= in_.size() {
        let twentyfour_bits = ((*in_.index(ii) as u32) << 16)
            | ((*in_.index(ii.wrapping_add(1)) as u32) << 8)
            | *in_.index(ii.wrapping_add(2)) as u32;
        out.push_back(*BASE64_TABLE.p().cast::<i8>().offset((twentyfour_bits >> 18) as isize));
        out.push_back(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 12) & 0x3f) as isize));
        out.push_back(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 6) & 0x3f) as isize));
        out.push_back(*BASE64_TABLE.p().cast::<i8>().offset((twentyfour_bits & 0x3f) as isize));
        ii = ii.wrapping_add(3);
    }
    if ii.wrapping_add(2) <= in_.size() {
        // Process two input bytes.
        let twentyfour_bits = ((*in_.index(ii) as u32) << 16) | ((*in_.index(ii.wrapping_add(1)) as u32) << 8);
        out.push_back(*BASE64_TABLE.p().cast::<i8>().offset((twentyfour_bits >> 18) as isize));
        out.push_back(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 12) & 0x3f) as isize));
        out.push_back(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 6) & 0x3f) as isize));
        out.push_back(b'=' as i8); // Emit padding.
        return;
    }
    if ii.wrapping_add(1) <= in_.size() {
        // Process a single input byte.
        let twentyfour_bits = (*in_.index(ii) as u32) << 16;
        out.push_back(*BASE64_TABLE.p().cast::<i8>().offset((twentyfour_bits >> 18) as isize));
        out.push_back(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 12) & 0x3f) as isize));
        out.push_back(b'=' as i8); // Emit padding.
        out.push_back(b'=' as i8); // Emit padding.
    }
}

pub unsafe fn base64_encode_u8(in_: Ptr<span<u8>>, out: Ptr<vector<u8, allocator<u8>>>) {
    // The following three cases are based on the tables in the example
    // section in https://en.wikipedia.org/wiki/Base64. We process three
    // input bytes at a time, emitting 4 output bytes at a time.
    let mut ii: usize = 0;
    // While possible, process three input bytes.
    while ii.wrapping_add(3) <= in_.size() {
        let twentyfour_bits = ((*in_.index(ii) as u32) << 16)
            | ((*in_.index(ii.wrapping_add(1)) as u32) << 8)
            | *in_.index(ii.wrapping_add(2)) as u32;
        out.push_back_move(*BASE64_TABLE.p().cast::<i8>().offset((twentyfour_bits >> 18) as isize) as u8);
        out.push_back_move(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 12) & 0x3f) as isize) as u8);
        out.push_back_move(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 6) & 0x3f) as isize) as u8);
        out.push_back_move(*BASE64_TABLE.p().cast::<i8>().offset((twentyfour_bits & 0x3f) as isize) as u8);
        ii = ii.wrapping_add(3);
    }
    if ii.wrapping_add(2) <= in_.size() {
        // Process two input bytes.
        let twentyfour_bits = ((*in_.index(ii) as u32) << 16) | ((*in_.index(ii.wrapping_add(1)) as u32) << 8);
        out.push_back_move(*BASE64_TABLE.p().cast::<i8>().offset((twentyfour_bits >> 18) as isize) as u8);
        out.push_back_move(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 12) & 0x3f) as isize) as u8);
        out.push_back_move(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 6) & 0x3f) as isize) as u8);
        out.push_back_move(b'='); // Emit padding.
        return;
    }
    if ii.wrapping_add(1) <= in_.size() {
        // Process a single input byte.
        let twentyfour_bits = (*in_.index(ii) as u32) << 16;
        out.push_back_move(*BASE64_TABLE.p().cast::<i8>().offset((twentyfour_bits >> 18) as isize) as u8);
        out.push_back_move(*BASE64_TABLE.p().cast::<i8>().offset(((twentyfour_bits >> 12) & 0x3f) as isize) as u8);
        out.push_back_move(b'='); // Emit padding.
        out.push_back_move(b'='); // Emit padding.
    }
}

rt::forward!(Ptr<span<u8>> as Base64Encode<string>: base64_encode(in_: Self, out: Ptr<string>) = base64_encode_string);
rt::forward!(Ptr<span<u8>> as Base64Encode<vector<u8, allocator<u8>>>: base64_encode(in_: Self, out: Ptr<vector<u8, allocator<u8>>>) = base64_encode_u8);

/// Implements a handler for JSON parser events to emit a JSON string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEncoder<C> {
    pub base: ParserHandler,
    pub out: Ptr<C>,
    pub status: Ptr<Status>,
    pub state: stack<State, deque<State>>,
}

rt::derives!([C: Copy] JSONEncoder<C>, base: ParserHandler);

impl JSONEncoder<string> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_STRING_VTABLE));
        self.state.destroy::<64, 64>();
        ParserHandler::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, out: Ptr<string>, status: Ptr<Status>) {
        *self.p().cast::<ParserHandler>().m() = ParserHandler::new();
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_STRING_VTABLE));
        self.m().out = out;
        self.m().status = status;
        self.m().state = stack::<State, deque<State>>::new();
        *self.status.m() = Status::new();
        self.state.emplace(Ptr::to(&mut Container::NONE));
    }

    #[inline]
    pub unsafe fn handle_double(&self, value: f64) {
        if !self.status.ok() {
            return;
        }
        self.state.top_mut::<64>().start_element_string(self.out);
        // JSON cannot represent NaN or Infinity. So, for compatibility,
        // we behave like the JSON object in web browsers: emit 'null'.
        if !isfinite_f64(value) {
            self.emit_array::<5>(Ptr::new(rt::literal(b"null\0")));
            return;
        }
        // If |value| is a scalar, emit it as an int. Taken from json_writer.cc in
        // Chromium.
        if value < isize::MAX as f64 && value >= isize::MIN as f64 && rt::math::floor(value) == value {
            {
                rt::temp!(t, string);
                self.emit_string({
                    to_string_isize(t.p().raw(), rt::f64_to_isize(value));
                    t.live()
                });
            }
            return;
        }
        rt::object!(string, str_value = d_to_str(value));
        // The following is somewhat paranoid, but also taken from json_writer.cc
        // in Chromium:
        // Ensure that the number has a .0 if there's no decimal or 'e'.  This
        // makes sure that when we read the JSON back, it's interpreted as a
        // real rather than an int.
        if str_value.find_first_of(c".eE".p(), 0) == usize::MAX {
            str_value.append_i8(c".0".p());
        }
        // d_to_str may fail to emit a 0 before the decimal dot. E.g. this is
        // the case in base::NumberToString in Chromium (which is based on
        // dmg_fp). So, much like
        // https://cs.chromium.org/chromium/src/base/json/json_writer.cc
        // we probe for this and emit the leading 0 anyway if necessary.
        if *str_value.index_mut(0) as u8 == b'.' {
            self.emit(b'0' as i8);
            self.emit_string(str_value);
        } else if *str_value.index_mut(0) as u8 == b'-' && *str_value.index_mut(1) as u8 == b'.' {
            self.emit_array::<3>(Ptr::new(rt::literal(b"-0\0")));
            // Skip the '-' from the original string and emit the rest.
            self.out.insert_str(
                __wrap_iter::from_ptr(self.out.end_mut()),
                str_value.begin_mut().add(1),
                str_value.end_mut(),
            );
        } else {
            self.emit_string(str_value);
        }
    }

    #[inline]
    pub unsafe fn handle_error(&self, error: Status) {
        *self.status.m() = error;
        self.out.clear();
    }

    #[inline]
    pub unsafe fn emit(&self, c: i8) { self.out.push_back(c); }

    #[inline]
    pub unsafe fn emit_string(&self, str_: Ptr<string>) {
        self.out.insert_str_str(__wrap_iter::from_ptr(self.out.end_mut()), str_.begin(), str_.end());
    }

    #[inline]
    pub unsafe fn emit_u8(&self, bytes: span<u8>) {
        self.out.insert_str(__wrap_iter::from_ptr(self.out.end_mut()), bytes.begin(), bytes.end());
    }
}

impl JSONEncoder<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_U8_VTABLE));
        self.state.destroy::<64, 64>();
        ParserHandler::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, out: Ptr<vector<u8, allocator<u8>>>, status: Ptr<Status>) {
        *self.p().cast::<ParserHandler>().m() = ParserHandler::new();
        self.m().vptr = Ptr::new(rt::table!(JSON_ENCODER_U8_VTABLE));
        self.m().out = out;
        self.m().status = status;
        self.m().state = stack::<State, deque<State>>::new();
        *self.status.m() = Status::new();
        self.state.emplace(Ptr::to(&mut Container::NONE));
    }

    #[inline]
    pub unsafe fn handle_double(&self, value: f64) {
        if !self.status.ok() {
            return;
        }
        self.state.top_mut::<64>().start_element(self.out);
        // JSON cannot represent NaN or Infinity. So, for compatibility,
        // we behave like the JSON object in web browsers: emit 'null'.
        if !isfinite_f64(value) {
            self.emit_array::<5>(Ptr::new(rt::literal(b"null\0")));
            return;
        }
        // If |value| is a scalar, emit it as an int. Taken from json_writer.cc in
        // Chromium.
        if value < isize::MAX as f64 && value >= isize::MIN as f64 && rt::math::floor(value) == value {
            {
                rt::temp!(t, string);
                self.emit_string({
                    to_string_isize(t.p().raw(), rt::f64_to_isize(value));
                    t.live()
                });
            }
            return;
        }
        rt::object!(string, str_value = d_to_str(value));
        // The following is somewhat paranoid, but also taken from json_writer.cc
        // in Chromium:
        // Ensure that the number has a .0 if there's no decimal or 'e'.  This
        // makes sure that when we read the JSON back, it's interpreted as a
        // real rather than an int.
        if str_value.find_first_of(c".eE".p(), 0) == usize::MAX {
            str_value.append_i8(c".0".p());
        }
        // d_to_str may fail to emit a 0 before the decimal dot. E.g. this is
        // the case in base::NumberToString in Chromium (which is based on
        // dmg_fp). So, much like
        // https://cs.chromium.org/chromium/src/base/json/json_writer.cc
        // we probe for this and emit the leading 0 anyway if necessary.
        if *str_value.index_mut(0) as u8 == b'.' {
            self.emit(b'0' as i8);
            self.emit_string(str_value);
        } else if *str_value.index_mut(0) as u8 == b'-' && *str_value.index_mut(1) as u8 == b'.' {
            self.emit_array::<3>(Ptr::new(rt::literal(b"-0\0")));
            // Skip the '-' from the original string and emit the rest.
            self.out.insert_copy_with_last_wrap_iter_wrap_iter_str(
                __wrap_iter::from_ptr(self.out.end_mut()),
                str_value.begin_mut().add(1),
                str_value.end_mut(),
            );
        } else {
            self.emit_string(str_value);
        }
    }

    #[inline]
    pub unsafe fn handle_error(&self, error: Status) {
        *self.status.m() = error;
        self.out.clear();
    }

    #[inline]
    pub unsafe fn emit(&self, c: i8) { self.out.push_back_move(c as u8); }

    #[inline]
    pub unsafe fn emit_string(&self, str_: Ptr<string>) {
        self.out.insert_copy_with_last_wrap_iter_wrap_iter_str(
            __wrap_iter::from_ptr(self.out.end_mut()),
            str_.begin(),
            str_.end(),
        );
    }

    #[inline]
    pub unsafe fn emit_u8(&self, bytes: span<u8>) {
        self.out.insert_copy_with_last_wrap_iter_wrap_iter_wrap_iter(
            __wrap_iter::from_ptr(self.out.end_mut()),
            bytes.begin(),
            bytes.end(),
        );
    }
}

impl<C: Copy> JSONEncoder<C> {
    #[inline]
    pub unsafe fn handle_map_begin(&self)
    where
        State: StartElement<C>,
        Self: Emit,
    {
        if !self.status.ok() {
            return;
        }
        <State as StartElement<C>>::start_element(&self.state.top_mut::<64>(), self.out);
        self.state.emplace(Ptr::to(&mut Container::MAP));
        <Self as Emit>::emit(self, b'{' as i8);
    }

    #[inline]
    pub unsafe fn handle_map_end(&self)
    where
        Self: Emit,
    {
        if !self.status.ok() {
            return;
        }
        self.state.pop::<64>();
        <Self as Emit>::emit(self, b'}' as i8);
    }

    #[inline]
    pub unsafe fn handle_array_begin(&self)
    where
        State: StartElement<C>,
        Self: Emit,
    {
        if !self.status.ok() {
            return;
        }
        <State as StartElement<C>>::start_element(&self.state.top_mut::<64>(), self.out);
        self.state.emplace(Ptr::to(&mut Container::ARRAY));
        <Self as Emit>::emit(self, b'[' as i8);
    }

    #[inline]
    pub unsafe fn handle_array_end(&self)
    where
        Self: Emit,
    {
        if !self.status.ok() {
            return;
        }
        self.state.pop::<64>();
        <Self as Emit>::emit(self, b']' as i8);
    }

    #[inline]
    pub unsafe fn handle_string16(&self, chars: span<u16>)
    where
        State: StartElement<C>,
        Self: Emit,
        u16: PrintHex<C>,
    {
        if !self.status.ok() {
            return;
        }
        <State as StartElement<C>>::start_element(&self.state.top_mut::<64>(), self.out);
        <Self as Emit>::emit(self, b'"' as i8);
        for ch in rt::values(chars.begin().__i, chars.end().__i) {
            if ch == b'"' as u16 {
                <Self as Emit>::emit(self, 92);
                <Self as Emit>::emit(self, b'"' as i8);
            } else if ch == 92 {
                <Self as Emit>::emit(self, 92);
                <Self as Emit>::emit(self, 92);
            } else if ch >= 32 && ch <= 127 {
                <Self as Emit>::emit(self, ch as i8);
            } else if ch == b'\n' as u16 {
                <Self as Emit>::emit(self, 92);
                <Self as Emit>::emit(self, b'n' as i8);
            } else if ch == 13 {
                <Self as Emit>::emit(self, 92);
                <Self as Emit>::emit(self, b'r' as i8);
            } else if ch == 9 {
                <Self as Emit>::emit(self, 92);
                <Self as Emit>::emit(self, b't' as i8);
            } else if ch == 8 {
                <Self as Emit>::emit(self, 92);
                <Self as Emit>::emit(self, b'b' as i8);
            } else if ch == 12 {
                <Self as Emit>::emit(self, 92);
                <Self as Emit>::emit(self, b'f' as i8);
            } else {
                <Self as Emit>::emit(self, 92);
                <Self as Emit>::emit(self, b'u' as i8);
                <u16 as PrintHex<C>>::print_hex(ch, self.out);
            }
        }
        <Self as Emit>::emit(self, b'"' as i8);
    }

    #[inline]
    pub unsafe fn handle_string8(&self, chars: span<u8>)
    where
        State: StartElement<C>,
        Self: Emit + EmitWithBytes + EmitWithStr<3>,
        u16: PrintHex<C>,
    {
        if !self.status.ok() {
            return;
        }
        <State as StartElement<C>>::start_element(&self.state.top_mut::<64>(), self.out);
        <Self as Emit>::emit(self, b'"' as i8);
        // Fast path for input strings that can be emitted as-is.
        if all_of::<_, u8>(chars.begin(), chars.end(), |c: u8| c != b'"' && c != 92 && c >= 32 && c <= 127) {
            <Self as EmitWithBytes>::emit(self, chars);
            <Self as Emit>::emit(self, b'"' as i8);
            return;
        }
        let mut ii: usize = 0;
        while ii < chars.size() {
            'next: {
                let mut c = *chars.index(ii);
                if c == b'"' {
                    <Self as Emit>::emit(self, 92);
                    <Self as Emit>::emit(self, b'"' as i8);
                } else if c == 92 {
                    <Self as Emit>::emit(self, 92);
                    <Self as Emit>::emit(self, 92);
                } else if c >= 32 && c <= 127 {
                    <Self as Emit>::emit(self, c as i8);
                } else if c == b'\n' {
                    <Self as Emit>::emit(self, 92);
                    <Self as Emit>::emit(self, b'n' as i8);
                } else if c == 13 {
                    <Self as Emit>::emit(self, 92);
                    <Self as Emit>::emit(self, b'r' as i8);
                } else if c == 9 {
                    <Self as Emit>::emit(self, 92);
                    <Self as Emit>::emit(self, b't' as i8);
                } else if c == 8 {
                    <Self as Emit>::emit(self, 92);
                    <Self as Emit>::emit(self, b'b' as i8);
                } else if c == 12 {
                    <Self as Emit>::emit(self, 92);
                    <Self as Emit>::emit(self, b'f' as i8);
                } else if c < 32 {
                    <Self as Emit>::emit(self, 92);
                    <Self as Emit>::emit(self, b'u' as i8);
                    <u16 as PrintHex<C>>::print_hex(c as u16, self.out);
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
                        <Self as EmitWithStr<3>>::emit(self, Ptr::new(rt::literal(b"\\u\0")));
                        <u16 as PrintHex<C>>::print_hex(codepoint as u16, self.out);
                        break 'next;
                    }
                    codepoint -= 0x10000;
                    // high surrogate
                    <Self as EmitWithStr<3>>::emit(self, Ptr::new(rt::literal(b"\\u\0")));
                    <u16 as PrintHex<C>>::print_hex(((codepoint >> 10) + 0xd800) as u16, self.out);
                    // low surrogate
                    <Self as EmitWithStr<3>>::emit(self, Ptr::new(rt::literal(b"\\u\0")));
                    <u16 as PrintHex<C>>::print_hex(((codepoint & 0x3ff) + 0xdc00) as u16, self.out);
                }
            }
            ii = ii.wrapping_add(1);
        }
        <Self as Emit>::emit(self, b'"' as i8);
    }

    #[inline]
    pub unsafe fn handle_binary(&self, bytes: span<u8>)
    where
        State: StartElement<C>,
        Self: Emit,
        Ptr<span<u8>>: Base64Encode<C>,
    {
        if !self.status.ok() {
            return;
        }
        <State as StartElement<C>>::start_element(&self.state.top_mut::<64>(), self.out);
        <Self as Emit>::emit(self, b'"' as i8);
        <Ptr<span<u8>> as Base64Encode<C>>::base64_encode(bytes.p(), self.out);
        <Self as Emit>::emit(self, b'"' as i8);
    }

    #[inline]
    pub unsafe fn handle_int32(&self, value: i32)
    where
        State: StartElement<C>,
        Self: EmitWithStrString,
    {
        if !self.status.ok() {
            return;
        }
        <State as StartElement<C>>::start_element(&self.state.top_mut::<64>(), self.out);
        rt::temp!(t, string);
        <Self as EmitWithStrString>::emit(self, {
            to_string(t.p().raw(), value);
            t.live()
        });
    }

    #[inline]
    pub unsafe fn handle_bool(&self, value: bool)
    where
        State: StartElement<C>,
        Self: EmitWithStr<5> + EmitWithStr<6>,
    {
        if !self.status.ok() {
            return;
        }
        <State as StartElement<C>>::start_element(&self.state.top_mut::<64>(), self.out);
        if value {
            <Self as EmitWithStr<5>>::emit(self, Ptr::new(rt::literal(b"true\0")));
        } else {
            <Self as EmitWithStr<6>>::emit(self, Ptr::new(rt::literal(b"false\0")));
        }
    }

    #[inline]
    pub unsafe fn handle_null(&self)
    where
        State: StartElement<C>,
        Self: EmitWithStr<5>,
    {
        if !self.status.ok() {
            return;
        }
        <State as StartElement<C>>::start_element(&self.state.top_mut::<64>(), self.out);
        <Self as EmitWithStr<5>>::emit(self, Ptr::new(rt::literal(b"null\0")));
    }
}

impl JSONEncoder<string> {
    #[inline]
    pub unsafe fn emit_array<const N: usize>(&self, str_: Ptr<[i8; N]>) {
        self.out.insert_str::<Ptr<i8>>(
            __wrap_iter::from_ptr(self.out.end_mut()),
            str_.cast(),
            str_.cast::<i8>().add(N).sub(1),
        );
    }
}

impl JSONEncoder<vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn emit_array<const N: usize>(&self, str_: Ptr<[i8; N]>) {
        self.out.insert_copy_with_last_wrap_iter(
            __wrap_iter::from_ptr(self.out.end_mut()),
            str_.cast(),
            str_.cast::<i8>().add(N).sub(1),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEncoderVtable<C> {
    pub destroy: unsafe fn(*mut JSONEncoder<C>),
    pub delete: unsafe fn(*mut JSONEncoder<C>),
    pub handle_map_begin: unsafe fn(*mut JSONEncoder<C>),
    pub handle_map_end: unsafe fn(*mut JSONEncoder<C>),
    pub handle_array_begin: unsafe fn(*mut JSONEncoder<C>),
    pub handle_array_end: unsafe fn(*mut JSONEncoder<C>),
    pub handle_string8: unsafe fn(*mut JSONEncoder<C>, span<u8>),
    pub handle_string16: unsafe fn(*mut JSONEncoder<C>, span<u16>),
    pub handle_binary: unsafe fn(*mut JSONEncoder<C>, span<u8>),
    pub handle_double: unsafe fn(*mut JSONEncoder<C>, f64),
    pub handle_int32: unsafe fn(*mut JSONEncoder<C>, i32),
    pub handle_bool: unsafe fn(*mut JSONEncoder<C>, bool),
    pub handle_null: unsafe fn(*mut JSONEncoder<C>),
    pub handle_error: unsafe fn(*mut JSONEncoder<C>, Status),
}

pub static JSON_ENCODER_STRING_VTABLE: rt::Const<(rt::VTable<JSONEncoderVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSONEncoderVtable::<string> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            handle_map_begin: |p0| unsafe { (*p0).handle_map_begin() },
            handle_map_end: |p0| unsafe { (*p0).handle_map_end() },
            handle_array_begin: |p0| unsafe { (*p0).handle_array_begin() },
            handle_array_end: |p0| unsafe { (*p0).handle_array_end() },
            handle_string8: |p0, p1| unsafe { (*p0).handle_string8(p1) },
            handle_string16: |p0, p1| unsafe { (*p0).handle_string16(p1) },
            handle_binary: |p0, p1| unsafe { (*p0).handle_binary(p1) },
            handle_double: |p0, p1| unsafe { (*p0).handle_double(p1) },
            handle_int32: |p0, p1| unsafe { (*p0).handle_int32(p1) },
            handle_bool: |p0, p1| unsafe { (*p0).handle_bool(p1) },
            handle_null: |p0| unsafe { (*p0).handle_null() },
            handle_error: |p0, p1| unsafe { (*p0).handle_error(p1) },
        },
    },));

pub static JSON_ENCODER_U8_VTABLE: rt::Const<(rt::VTable<JSONEncoderVtable<vector<u8, allocator<u8>>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSONEncoderVtable::<vector<u8, allocator<u8>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            handle_map_begin: |p0| unsafe { (*p0).handle_map_begin() },
            handle_map_end: |p0| unsafe { (*p0).handle_map_end() },
            handle_array_begin: |p0| unsafe { (*p0).handle_array_begin() },
            handle_array_end: |p0| unsafe { (*p0).handle_array_end() },
            handle_string8: |p0, p1| unsafe { (*p0).handle_string8(p1) },
            handle_string16: |p0, p1| unsafe { (*p0).handle_string16(p1) },
            handle_binary: |p0, p1| unsafe { (*p0).handle_binary(p1) },
            handle_double: |p0, p1| unsafe { (*p0).handle_double(p1) },
            handle_int32: |p0, p1| unsafe { (*p0).handle_int32(p1) },
            handle_bool: |p0, p1| unsafe { (*p0).handle_bool(p1) },
            handle_null: |p0| unsafe { (*p0).handle_null() },
            handle_error: |p0, p1| unsafe { (*p0).handle_error(p1) },
        },
    },));

pub trait StartElement<T>: Sized {
    unsafe fn start_element(&self, out: Ptr<T>);
}

pub trait Emit: Sized {
    unsafe fn emit(&self, c: i8);
}

pub trait PrintHex<C>: Sized {
    unsafe fn print_hex(value: u16, out: Ptr<C>);
}

pub trait EmitWithStr<const N: usize>: Sized {
    unsafe fn emit(&self, str_: Ptr<[i8; N]>);
}

pub trait EmitWithBytes: Sized {
    unsafe fn emit(&self, bytes: span<u8>);
}

pub trait Base64Encode<C>: Sized {
    unsafe fn base64_encode(in_: Ptr<span<u8>>, out: Ptr<C>);
}

pub trait EmitWithStrString: Sized {
    unsafe fn emit(&self, str_: Ptr<string>);
}

rt::forward!(JSONEncoder<string> as Emit: emit(&self, c: i8) = Self::emit);
rt::forward!(JSONEncoder<vector<u8, allocator<u8>>> as Emit: emit(&self, c: i8) = Self::emit);

impl<const N: usize> EmitWithStr<N> for JSONEncoder<string> {
    #[inline(always)]
    unsafe fn emit(&self, str_: Ptr<[i8; N]>) { JSONEncoder::<string>::emit_array::<N>(self, str_) }
}

impl<const N: usize> EmitWithStr<N> for JSONEncoder<vector<u8, allocator<u8>>> {
    #[inline(always)]
    unsafe fn emit(&self, str_: Ptr<[i8; N]>) { JSONEncoder::<vector<u8, allocator<u8>>>::emit_array::<N>(self, str_) }
}

rt::forward!(JSONEncoder<string> as EmitWithStrString: emit(&self, str_: Ptr<string>) = Self::emit_string);
rt::forward!(JSONEncoder<vector<u8, allocator<u8>>> as EmitWithStrString: emit(&self, str_: Ptr<string>) = Self::emit_string);
rt::forward!(JSONEncoder<string> as EmitWithBytes: emit(&self, bytes: span<u8>) = Self::emit_u8);
rt::forward!(JSONEncoder<vector<u8, allocator<u8>>> as EmitWithBytes: emit(&self, bytes: span<u8>) = Self::emit_u8);

// =============================================================================
// json::new_json_encoder - for encoding streaming parser events as JSON
// =============================================================================

/// Returns a handler object which will write ascii characters to |out|.
/// |status->ok()| will be false iff the handler routine handle_error() is called.
/// In that case, we'll stop emitting output.
/// Except for calling the handle_error routine at any time, the client
/// code must call the Handle* methods in an order in which they'd occur
/// in valid JSON; otherwise we may crash (the code uses assert).
pub unsafe fn new_json_encoder(
    out: Ptr<vector<u8, allocator<u8>>>,
    status: Ptr<Status>,
) -> unique_ptr<ParserHandler, default_delete<ParserHandler>> {
    let p = rt::operator_new(size_of::<JSONEncoder<vector<u8, allocator<u8>>>>())
        .cast::<JSONEncoder<vector<u8, allocator<u8>>>>();
    p.construct(out, status);
    unique_ptr::with_ptr(p.cast())
}

rt::forward!(Ptr<vector<u8, allocator<u8>>> as NewJsonEncoder: new_json_encoder(out: Self, status: Ptr<Status>) -> unique_ptr<ParserHandler, default_delete<ParserHandler>> = new_json_encoder);

pub unsafe fn new_json_encoder_string(
    out: Ptr<string>,
    status: Ptr<Status>,
) -> unique_ptr<ParserHandler, default_delete<ParserHandler>> {
    let p = rt::operator_new(size_of::<JSONEncoder<string>>()).cast::<JSONEncoder<string>>();
    p.construct(out, status);
    unique_ptr::with_ptr(p.cast())
}

rt::forward!(Ptr<string> as NewJsonEncoder: new_json_encoder(out: Self, status: Ptr<Status>) -> unique_ptr<ParserHandler, default_delete<ParserHandler>> = new_json_encoder_string);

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

pub static NULL_STRING: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"null".as_ptr()));

pub static TRUE_STRING: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"true".as_ptr()));

pub static FALSE_STRING: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"false".as_ptr()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser<Char> {
    pub start_pos: Ptr<Char>,
    pub error: bool,
    pub handler: Ptr<ParserHandler>,
}

impl<Char: Copy> JsonParser<Char> {
    #[inline]
    pub unsafe fn new(handler: Ptr<ParserHandler>) -> Self { Self { start_pos: Ptr::null(), error: false, handler } }

    #[inline]
    pub unsafe fn parse(&self, start: Ptr<Char>, length: usize)
    where
        Self: ParseToken<Char> + CharsToDouble<Char> + DecodeString<Char> + SkipWhitespaceAndComments<Char>,
    {
        self.m().start_pos = start;
        let end = start.add(length);
        let mut token_end: Ptr<Char> = Ptr::null();
        self.parse_value(start, end, token_end.p(), 0);
        if self.error {
            return;
        }
        if token_end != end {
            self.handle_error(Error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS, token_end);
        }
    }

    #[inline]
    pub unsafe fn parse_value(&self, mut start: Ptr<Char>, end: Ptr<Char>, value_token_end: Ptr<Ptr<Char>>, depth: i32)
    where
        Self: ParseToken<Char> + CharsToDouble<Char> + DecodeString<Char> + SkipWhitespaceAndComments<Char>,
    {
        if depth > STACK_LIMIT {
            self.handle_error(Error::JSON_PARSER_STACK_LIMIT_EXCEEDED, start);
            return;
        }
        let mut token_start: Ptr<Char> = Ptr::null();
        let mut token_end: Ptr<Char> = Ptr::null();
        let mut token = <Self as ParseToken<Char>>::parse_token(start, end, token_start.p(), token_end.p());
        match token {
            Token::NoInput => {
                self.handle_error(Error::JSON_PARSER_NO_INPUT, token_start);
                return;
            }
            Token::InvalidToken => {
                self.handle_error(Error::JSON_PARSER_INVALID_TOKEN, token_start);
                return;
            }
            Token::NullToken => {
                self.handler.handle_null();
            }
            Token::BoolTrue => {
                self.handler.handle_bool(true);
            }
            Token::BoolFalse => {
                self.handler.handle_bool(false);
            }
            Token::Number => {
                let mut value = 0.0f64;
                if !<Self as CharsToDouble<Char>>::chars_to_double(
                    self,
                    token_start,
                    rt::ptr_diff(token_end, token_start) as usize,
                    value.p(),
                ) {
                    self.handle_error(Error::JSON_PARSER_INVALID_NUMBER, token_start);
                    return;
                }
                if value >= i32::MIN as f64 && value <= i32::MAX as f64 && rt::f64_to_i32(value) as f64 == value {
                    self.handler.handle_int32(rt::f64_to_i32(value));
                } else {
                    self.handler.handle_double(value);
                }
            }
            Token::StringLiteral => {
                rt::scoped!(vector<u16, allocator<u16>>, value = vector::<u16, allocator<u16>>::new());
                let ok = <Self as DecodeString<Char>>::decode_string(token_start.add(1), token_end.sub(1), value.p());
                if !ok {
                    self.handle_error(Error::JSON_PARSER_INVALID_STRING, token_start);
                    return;
                }
                self.handler.handle_string16(span::from_value_vector_ref(value.p()));
            }
            Token::ArrayBegin => {
                self.handler.handle_array_begin();
                start = token_end;
                token = <Self as ParseToken<Char>>::parse_token(start, end, token_start.p(), token_end.p());
                while !matches!(token, Token::ArrayEnd) {
                    self.parse_value(start, end, token_end.p(), depth + 1);
                    if self.error {
                        return;
                    }
                    // After a list value, we expect a comma or the end of the list.
                    start = token_end;
                    token = <Self as ParseToken<Char>>::parse_token(start, end, token_start.p(), token_end.p());
                    if matches!(token, Token::ListSeparator) {
                        start = token_end;
                        token = <Self as ParseToken<Char>>::parse_token(start, end, token_start.p(), token_end.p());
                        if matches!(token, Token::ArrayEnd) {
                            self.handle_error(Error::JSON_PARSER_UNEXPECTED_ARRAY_END, token_start);
                            return;
                        }
                    } else if !matches!(token, Token::ArrayEnd) {
                        // Unexpected value after list value. Bail out.
                        self.handle_error(Error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED, token_start);
                        return;
                    }
                }
                self.handler.handle_array_end();
            }
            Token::ObjectBegin => {
                self.handler.handle_map_begin();
                start = token_end;
                token = <Self as ParseToken<Char>>::parse_token(start, end, token_start.p(), token_end.p());
                while !matches!(token, Token::ObjectEnd) {
                    if !matches!(token, Token::StringLiteral) {
                        self.handle_error(Error::JSON_PARSER_STRING_LITERAL_EXPECTED, token_start);
                        return;
                    }
                    rt::scoped!(vector<u16, allocator<u16>>, key = vector::<u16, allocator<u16>>::new());
                    if !<Self as DecodeString<Char>>::decode_string(token_start.add(1), token_end.sub(1), key.p()) {
                        self.handle_error(Error::JSON_PARSER_INVALID_STRING, token_start);
                        return;
                    }
                    self.handler.handle_string16(span::from_value_vector_ref(key.p()));
                    start = token_end;
                    token = <Self as ParseToken<Char>>::parse_token(start, end, token_start.p(), token_end.p());
                    if !matches!(token, Token::ObjectPairSeparator) {
                        self.handle_error(Error::JSON_PARSER_COLON_EXPECTED, token_start);
                        return;
                    }
                    start = token_end;
                    self.parse_value(start, end, token_end.p(), depth + 1);
                    if self.error {
                        return;
                    }
                    start = token_end;
                    // After a key/value pair, we expect a comma or the end of the
                    // object.
                    token = <Self as ParseToken<Char>>::parse_token(start, end, token_start.p(), token_end.p());
                    if matches!(token, Token::ListSeparator) {
                        start = token_end;
                        token = <Self as ParseToken<Char>>::parse_token(start, end, token_start.p(), token_end.p());
                        if matches!(token, Token::ObjectEnd) {
                            self.handle_error(Error::JSON_PARSER_UNEXPECTED_MAP_END, token_start);
                            return;
                        }
                    } else if !matches!(token, Token::ObjectEnd) {
                        // Unexpected value after last object value. Bail out.
                        self.handle_error(Error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED, token_start);
                        return;
                    }
                }
                self.handler.handle_map_end();
            }
            _ => {
                // We got a token that's not a value.
                self.handle_error(Error::JSON_PARSER_VALUE_EXPECTED, token_start);
                return;
            }
        }
        <Self as SkipWhitespaceAndComments<Char>>::skip_whitespace_and_comments(token_end, end, value_token_end);
    }

    #[inline]
    pub unsafe fn handle_error(&self, error: Error, pos: Ptr<Char>) {
        if !self.error {
            self.handler.handle_error(Status::with_error(error, rt::ptr_diff(pos, self.start_pos) as usize));
            self.m().error = true;
        }
    }
}

impl JsonParser<u16> {
    #[inline]
    pub unsafe fn chars_to_double(&self, chars: Ptr<u16>, length: usize, result: Ptr<f64>) -> bool {
        rt::scoped!(string, buffer = string::new());
        buffer.reserve(length.wrapping_add(1));
        for ii in 0..length {
            let is_ascii = (*chars.add(ii) as i32 & !0x7F) == 0;
            if !is_ascii {
                return false;
            }
            buffer.push_back(*chars.add(ii) as i8);
        }
        str_to_d(buffer.c_str(), result)
    }

    #[inline]
    pub unsafe fn parse_const_token(
        mut start: Ptr<u16>,
        end: Ptr<u16>,
        token_end: Ptr<Ptr<u16>>,
        mut token: Ptr<i8>,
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
        *token_end.m() = start;
        true
    }

    #[inline]
    pub unsafe fn read_int(
        mut start: Ptr<u16>,
        end: Ptr<u16>,
        token_end: Ptr<Ptr<u16>>,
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
        *token_end.m() = start;
        true
    }

    #[inline]
    pub unsafe fn parse_number_token(mut start: Ptr<u16>, end: Ptr<u16>, token_end: Ptr<Ptr<u16>>) -> bool {
        // We just grab the number here. We validate the size in DecodeNumber.
        // According to RFC4627, a valid number is: [minus] int [frac] [exp]
        if start == end {
            return false;
        }
        let mut c = *start;
        if b'-' as u16 == c {
            start = start.add(1);
        }
        if !Self::read_int(start, end, start.p(), /* allow_leading_zeros= */ false) {
            return false;
        }
        if start == end {
            *token_end.m() = start;
            return true;
        }
        // Optional fraction part
        c = *start;
        if b'.' as u16 == c {
            start = start.add(1);
            if !Self::read_int(start, end, start.p(), /* allow_leading_zeros= */ true) {
                return false;
            }
            if start == end {
                *token_end.m() = start;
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
            if !Self::read_int(start, end, start.p(), /* allow_leading_zeros= */ true) {
                return false;
            }
        }
        *token_end.m() = start;
        true
    }

    #[inline]
    pub unsafe fn read_hex_digits(mut start: Ptr<u16>, end: Ptr<u16>, token_end: Ptr<Ptr<u16>>, digits: i32) -> bool {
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
        *token_end.m() = start;
        true
    }

    #[inline]
    pub unsafe fn parse_string_token(mut start: Ptr<u16>, end: Ptr<u16>, token_end: Ptr<Ptr<u16>>) -> bool {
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
                        if !Self::read_hex_digits(start, end, start.p(), 2) {
                            return false;
                        }
                    }
                    117 /* 'u' */ => {
                        if !Self::read_hex_digits(start, end, start.p(), 4) {
                            return false;
                        }
                    }
                    92 /* '\\' */ | 47 /* '/' */ | 98 /* 'b' */ | 102 /* 'f' */ | 110 /* 'n' */ | 114 /* 'r' */ | 116 /* 't' */ | 118 /* 'v' */ | 34 /* '"' */ => {}
                    _ => return false,
                }
            } else if b'"' as u16 == c {
                *token_end.m() = start;
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn skip_comment(mut start: Ptr<u16>, end: Ptr<u16>, comment_end: Ptr<Ptr<u16>>) -> bool {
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
                    *comment_end.m() = start.add(1);
                    return true;
                }
                start = start.add(1);
            }
            *comment_end.m() = end;
            // Comment reaches end-of-input, which is fine.
            return true;
        }
        if *start == b'*' as u16 {
            let mut previous: u16 = 0;
            // Block comment, read until end marker.
            start = start.add(1);
            while start < end {
                if previous == b'*' as u16 && *start == b'/' as u16 {
                    *comment_end.m() = start.add(1);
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
    pub unsafe fn skip_whitespace_and_comments(mut start: Ptr<u16>, end: Ptr<u16>, whitespace_end: Ptr<Ptr<u16>>) {
        while start < end {
            if Self::is_space_or_new_line(*start) {
                start = start.add(1);
            } else if *start == b'/' as u16 {
                let mut comment_end: Ptr<u16> = Ptr::null();
                if !Self::skip_comment(start, end, comment_end.p()) {
                    break;
                }
                start = comment_end;
            } else {
                break;
            }
        }
        *whitespace_end.m() = start;
    }

    #[inline]
    pub unsafe fn parse_token(
        mut start: Ptr<u16>,
        end: Ptr<u16>,
        token_start: Ptr<Ptr<u16>>,
        token_end: Ptr<Ptr<u16>>,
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
                *token_end.m() = start.add(1);
                return Token::ArrayBegin;
            }
            93 /* ']' */ => {
                *token_end.m() = start.add(1);
                return Token::ArrayEnd;
            }
            44 /* ',' */ => {
                *token_end.m() = start.add(1);
                return Token::ListSeparator;
            }
            123 /* '{' */ => {
                *token_end.m() = start.add(1);
                return Token::ObjectBegin;
            }
            125 /* '}' */ => {
                *token_end.m() = start.add(1);
                return Token::ObjectEnd;
            }
            58 /* ':' */ => {
                *token_end.m() = start.add(1);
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
    pub unsafe fn decode_string(mut start: Ptr<u16>, end: Ptr<u16>, output: Ptr<vector<u16, allocator<u16>>>) -> bool {
        if start == end {
            return true;
        }
        if start > end {
            return false;
        }
        output.reserve(rt::ptr_diff(end, start) as usize);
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
                    output.push_back_move(codepoint as u16);
                    continue;
                }
                codepoint -= 0x10000;
                output.push_back_move(((codepoint >> 10) + 0xd800) as u16); // high surrogate
                output.push_back_move(((codepoint & 0x3ff) + 0xdc00) as u16); // low surrogate
                continue;
            }
            if 92 != c {
                output.push_back_copy(c);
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
            output.push_back_copy(c);
        }
        true
    }
}

impl JsonParser<u8> {
    #[inline]
    pub unsafe fn chars_to_double_str(&self, chars: Ptr<u8>, length: usize, result: Ptr<f64>) -> bool {
        rt::scoped!(string, buffer = string::with_value_and_n(chars.cast(), length, rt::zeroed!(allocator<i8>)));
        str_to_d(buffer.c_str(), result)
    }

    #[inline]
    pub unsafe fn parse_const_token(
        mut start: Ptr<u8>,
        end: Ptr<u8>,
        token_end: Ptr<Ptr<u8>>,
        mut token: Ptr<i8>,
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
        *token_end.m() = start;
        true
    }

    #[inline]
    pub unsafe fn read_int(
        mut start: Ptr<u8>,
        end: Ptr<u8>,
        token_end: Ptr<Ptr<u8>>,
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
        *token_end.m() = start;
        true
    }

    #[inline]
    pub unsafe fn parse_number_token(mut start: Ptr<u8>, end: Ptr<u8>, token_end: Ptr<Ptr<u8>>) -> bool {
        // We just grab the number here. We validate the size in DecodeNumber.
        // According to RFC4627, a valid number is: [minus] int [frac] [exp]
        if start == end {
            return false;
        }
        let mut c = *start;
        if b'-' == c {
            start = start.add(1);
        }
        if !Self::read_int(start, end, start.p(), /* allow_leading_zeros= */ false) {
            return false;
        }
        if start == end {
            *token_end.m() = start;
            return true;
        }
        // Optional fraction part
        c = *start;
        if b'.' == c {
            start = start.add(1);
            if !Self::read_int(start, end, start.p(), /* allow_leading_zeros= */ true) {
                return false;
            }
            if start == end {
                *token_end.m() = start;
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
            if !Self::read_int(start, end, start.p(), /* allow_leading_zeros= */ true) {
                return false;
            }
        }
        *token_end.m() = start;
        true
    }

    #[inline]
    pub unsafe fn read_hex_digits(mut start: Ptr<u8>, end: Ptr<u8>, token_end: Ptr<Ptr<u8>>, digits: i32) -> bool {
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
        *token_end.m() = start;
        true
    }

    #[inline]
    pub unsafe fn parse_string_token(mut start: Ptr<u8>, end: Ptr<u8>, token_end: Ptr<Ptr<u8>>) -> bool {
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
                        if !Self::read_hex_digits(start, end, start.p(), 2) {
                            return false;
                        }
                    }
                    b'u' => {
                        if !Self::read_hex_digits(start, end, start.p(), 4) {
                            return false;
                        }
                    }
                    b'\\' | b'/' | b'b' | b'f' | b'n' | b'r' | b't' | b'v' | b'"' => {}
                    _ => return false,
                }
            } else if b'"' == c {
                *token_end.m() = start;
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn skip_comment(mut start: Ptr<u8>, end: Ptr<u8>, comment_end: Ptr<Ptr<u8>>) -> bool {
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
                    *comment_end.m() = start.add(1);
                    return true;
                }
                start = start.add(1);
            }
            *comment_end.m() = end;
            // Comment reaches end-of-input, which is fine.
            return true;
        }
        if *start == b'*' {
            let mut previous: u8 = 0;
            // Block comment, read until end marker.
            start = start.add(1);
            while start < end {
                if previous == b'*' && *start == b'/' {
                    *comment_end.m() = start.add(1);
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
    pub unsafe fn skip_whitespace_and_comments(mut start: Ptr<u8>, end: Ptr<u8>, whitespace_end: Ptr<Ptr<u8>>) {
        while start < end {
            if Self::is_space_or_new_line(*start) {
                start = start.add(1);
            } else if *start == b'/' {
                let mut comment_end: Ptr<u8> = Ptr::null();
                if !Self::skip_comment(start, end, comment_end.p()) {
                    break;
                }
                start = comment_end;
            } else {
                break;
            }
        }
        *whitespace_end.m() = start;
    }

    #[inline]
    pub unsafe fn parse_token(
        mut start: Ptr<u8>,
        end: Ptr<u8>,
        token_start: Ptr<Ptr<u8>>,
        token_end: Ptr<Ptr<u8>>,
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
                *token_end.m() = start.add(1);
                return Token::ArrayBegin;
            }
            b']' => {
                *token_end.m() = start.add(1);
                return Token::ArrayEnd;
            }
            b',' => {
                *token_end.m() = start.add(1);
                return Token::ListSeparator;
            }
            b'{' => {
                *token_end.m() = start.add(1);
                return Token::ObjectBegin;
            }
            b'}' => {
                *token_end.m() = start.add(1);
                return Token::ObjectEnd;
            }
            b':' => {
                *token_end.m() = start.add(1);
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
    pub unsafe fn decode_string(mut start: Ptr<u8>, end: Ptr<u8>, output: Ptr<vector<u16, allocator<u16>>>) -> bool {
        if start == end {
            return true;
        }
        if start > end {
            return false;
        }
        output.reserve(rt::ptr_diff(end, start) as usize);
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
                    output.push_back_move(codepoint as u16);
                    continue;
                }
                codepoint -= 0x10000;
                output.push_back_move(((codepoint >> 10) + 0xd800) as u16); // high surrogate
                output.push_back_move(((codepoint & 0x3ff) + 0xdc00) as u16); // low surrogate
                continue;
            }
            if 92 != c {
                output.push_back_copy(c);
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
            output.push_back_copy(c);
        }
        true
    }
}

rt::forward!(JsonParser<u16> as CharsToDouble<u16>: chars_to_double(&self, chars: Ptr<u16>, length: usize, result: Ptr<f64>) -> bool = Self::chars_to_double);
rt::forward!(JsonParser<u8> as CharsToDouble<u8>: chars_to_double(&self, chars: Ptr<u8>, length: usize, result: Ptr<f64>) -> bool = Self::chars_to_double_str);
rt::forward!(JsonParser<u8> as SkipWhitespaceAndComments<u8>: skip_whitespace_and_comments(start: Ptr<u8>, end: Ptr<u8>, whitespace_end: Ptr<Ptr<u8>>) = Self::skip_whitespace_and_comments);
rt::forward!(JsonParser<u16> as SkipWhitespaceAndComments<u16>: skip_whitespace_and_comments(start: Ptr<u16>, end: Ptr<u16>, whitespace_end: Ptr<Ptr<u16>>) = Self::skip_whitespace_and_comments);
rt::forward!(JsonParser<u8> as ParseToken<u8>: parse_token(start: Ptr<u8>, end: Ptr<u8>, token_start: Ptr<Ptr<u8>>, token_end: Ptr<Ptr<u8>>) -> Token = Self::parse_token);
rt::forward!(JsonParser<u16> as ParseToken<u16>: parse_token(start: Ptr<u16>, end: Ptr<u16>, token_start: Ptr<Ptr<u16>>, token_end: Ptr<Ptr<u16>>) -> Token = Self::parse_token);
rt::forward!(JsonParser<u8> as DecodeString<u8>: decode_string(start: Ptr<u8>, end: Ptr<u8>, output: Ptr<vector<u16, allocator<u16>>>) -> bool = Self::decode_string);
rt::forward!(JsonParser<u16> as DecodeString<u16>: decode_string(start: Ptr<u16>, end: Ptr<u16>, output: Ptr<vector<u16, allocator<u16>>>) -> bool = Self::decode_string);

pub trait CharsToDouble<Char>: Sized {
    unsafe fn chars_to_double(&self, chars: Ptr<Char>, length: usize, result: Ptr<f64>) -> bool;
}

pub trait SkipWhitespaceAndComments<Char>: Sized {
    unsafe fn skip_whitespace_and_comments(start: Ptr<Char>, end: Ptr<Char>, whitespace_end: Ptr<Ptr<Char>>);
}

pub trait ParseToken<Char>: Sized {
    unsafe fn parse_token(
        start: Ptr<Char>,
        end: Ptr<Char>,
        token_start: Ptr<Ptr<Char>>,
        token_end: Ptr<Ptr<Char>>,
    ) -> Token;
}

pub trait DecodeString<Char>: Sized {
    unsafe fn decode_string(start: Ptr<Char>, end: Ptr<Char>, output: Ptr<vector<u16, allocator<u16>>>) -> bool;
}

// =============================================================================
// json::parse_json - for receiving streaming parser events for JSON
// =============================================================================

pub unsafe fn parse_json(chars: span<u8>, handler: Ptr<ParserHandler>) {
    let parser = JsonParser::<u8>::new(handler);
    parser.parse(chars.data(), chars.size());
}

rt::forward!(span<u8> as ParseJson: parse_json(chars: Self, handler: Ptr<ParserHandler>) = parse_json);

pub unsafe fn parse_json_u16(chars: span<u16>, handler: Ptr<ParserHandler>) {
    let parser = JsonParser::<u16>::new(handler);
    parser.parse(chars.data(), chars.size());
}

rt::forward!(span<u16> as ParseJson: parse_json(chars: Self, handler: Ptr<ParserHandler>) = parse_json_u16);

pub trait NewJsonEncoder: Sized {
    unsafe fn new_json_encoder(
        out: Self,
        status: Ptr<Status>,
    ) -> unique_ptr<ParserHandler, default_delete<ParserHandler>>;
}

/// =============================================================================
/// json::convert_cbor_to_json, json::convert_json_to_cbor - for transcoding
/// =============================================================================
pub unsafe fn convert_cbor_to_json_tmpl<C: Copy>(cbor: span<u8>, json: Ptr<C>) -> Status
where
    Ptr<C>: NewJsonEncoder,
{
    let mut status = Status::new();
    rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, json_writer = <Ptr<C> as NewJsonEncoder>::new_json_encoder(json, status.p()));
    parse_cbor(cbor, json_writer.get());
    status
}

pub unsafe fn convert_cbor_to_json(cbor: span<u8>, json: Ptr<vector<u8, allocator<u8>>>) -> Status {
    convert_cbor_to_json_tmpl(cbor, json)
}

// =============================================================================
// json::convert_cbor_to_json, json::convert_json_to_cbor - for transcoding
// =============================================================================

pub unsafe fn convert_cbor_to_json_string(cbor: span<u8>, json: Ptr<string>) -> Status {
    convert_cbor_to_json_tmpl(cbor, json)
}

pub trait ParseJson: Sized {
    unsafe fn parse_json(chars: Self, handler: Ptr<ParserHandler>);
}

pub unsafe fn convert_json_to_cbor_tmpl<T: Copy>(json: span<T>, cbor: Ptr<vector<u8, allocator<u8>>>) -> Status
where
    span<T>: ParseJson,
{
    let mut status = Status::new();
    rt::scoped!(unique_ptr<ParserHandler, default_delete<ParserHandler>>, encoder = new_cbor_encoder(cbor, status.p()));
    <span<T> as ParseJson>::parse_json(json, encoder.get());
    status
}

pub unsafe fn convert_json_to_cbor(json: span<u8>, cbor: Ptr<vector<u8, allocator<u8>>>) -> Status {
    convert_json_to_cbor_tmpl(json, cbor)
}

pub unsafe fn convert_json_to_cbor_u16(json: span<u16>, cbor: Ptr<vector<u8, allocator<u8>>>) -> Status {
    convert_json_to_cbor_tmpl(json, cbor)
}
