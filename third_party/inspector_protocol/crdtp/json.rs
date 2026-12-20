// Copyright 2019 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/json.cc

use crate::lib::__algorithm::all_of::all_of___wrap_iter_const_u8_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_ParserHandler;
use crate::lib::__vector::vector::{vector_JsType, vector_u16};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::stack::__Cr_stack_State_7d893;
use crate::lib::string::basic_string;
use crate::third_party::inspector_protocol::crdtp::cbor::{NewCBOREncoder, ParseCBOR};
use crate::third_party::inspector_protocol::crdtp::json_platform_v8::{DToStr, StrToD};
use crate::third_party::inspector_protocol::crdtp::parser_handler::{ParserHandler, ParserHandler_vtable};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status, error};
use crate::third_party::libc__::src::src::string::{to_string_i32, to_string_isize};

// =============================================================================
// json::NewJSONEncoder - for encoding streaming parser events as JSON
// =============================================================================

/// Prints |value| to |out| with 4 hex digits, most significant chunk first.
pub unsafe fn PrintHex_string(value: u16, out: *mut basic_string<i8>) {
    let mut ii: i32 = 3;
    while ii >= 0 {
        let four_bits: i32 = 0xf & (value as i32).wrapping_shr(4i32.wrapping_mul(ii) as u32);
        <basic_string<i8>>::push_back(
            out,
            four_bits.wrapping_add(if four_bits <= 9 { b'0' as i32 } else { b'a' as i32 - 10 }) as i8,
        );
        ii = ii.wrapping_sub(1);
    }
}

pub unsafe fn PrintHex_vector_u8(value: u16, out: *mut vector_JsType) {
    let mut ii: i32 = 3;
    while ii >= 0 {
        let four_bits: i32 = 0xf & (value as i32).wrapping_shr(4i32.wrapping_mul(ii) as u32);
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            four_bits.wrapping_add(if four_bits <= 9 { b'0' as i32 } else { b'a' as i32 - 10 }) as u8,
        );
        ii = ii.wrapping_sub(1);
    }
}

/// In the writer below, we maintain a stack of State instances.
/// It is just enough to emit the appropriate delimiters and brackets
/// in JSON.
pub type Container = i32;
pub mod container {
    /// Used for the top-level, initial state.
    pub const NONE: i32 = 0;
    /// Inside a JSON object.
    pub const MAP: i32 = 1;
    /// Inside a JSON array.
    pub const ARRAY: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct State {
    pub container_: Container,
    pub size_: i32,
}

impl State {
    #[inline]
    pub unsafe fn new(container: Container) -> Self { Self { container_: container, size_: 0 } }

    #[inline]
    pub unsafe fn StartElement_vector_u8_ptr(this: *mut Self, out: *mut vector_JsType) {
        Self::StartElementTmpl_vector_u8(this, out);
    }

    #[inline]
    pub unsafe fn StartElement(this: *mut Self, out: *mut basic_string<i8>) {
        Self::StartElementTmpl_string(this, out);
    }

    #[inline]
    pub unsafe fn StartElementTmpl_string(this: *mut Self, out: *mut basic_string<i8>) {
        if (*this).size_ != 0 {
            let delim: i8 = if ((*this).size_ & 1) == 0 || (*this).container_ == container::ARRAY {
                b',' as i8
            } else {
                b':' as i8
            };
            <basic_string<i8>>::push_back(out, delim);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn StartElementTmpl_vector_u8(this: *mut Self, out: *mut vector_JsType) {
        if (*this).size_ != 0 {
            let delim: i8 = if ((*this).size_ & 1) == 0 || (*this).container_ == container::ARRAY {
                b',' as i8
            } else {
                b':' as i8
            };
            vector_JsType::__Cr_push_back_T_780bf(out, delim as u8);
        }
        (*this).size_ = (*this).size_.wrapping_add(1);
    }
}

pub static kBase64Table: rt::Const<[i8; 65]> =
    rt::Const::new(rt::chars(b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"));

pub unsafe fn Base64Encode_string(in_: *const __Cr_span_af3c9<u8, *const u8>, out: *mut basic_string<i8>) {
    // The following three cases are based on the tables in the example
    // section in https://en.wikipedia.org/wiki/Base64. We process three
    // input bytes at a time, emitting 4 output bytes at a time.
    let mut ii: usize = 0;
    // While possible, process three input bytes.
    while ii.wrapping_add(3) <= (*in_).size() {
        let twentyfour_bits = ((*(*in_).__Cr_op_index_usize_const_0f167(ii) as u32) << 16)
            | ((*(*in_).__Cr_op_index_usize_const_0f167(ii.wrapping_add(1)) as u32) << 8)
            | *(*in_).__Cr_op_index_usize_const_0f167(ii.wrapping_add(2)) as u32;
        <basic_string<i8>>::push_back(out, *(kBase64Table.p() as *const i8).offset((twentyfour_bits >> 18) as isize));
        <basic_string<i8>>::push_back(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 6) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(out, *(kBase64Table.p() as *const i8).offset((twentyfour_bits & 0x3f) as isize));
        ii = ii.wrapping_add(3);
    }
    if ii.wrapping_add(2) <= (*in_).size() {
        // Process two input bytes.
        let twentyfour_bits = ((*(*in_).__Cr_op_index_usize_const_0f167(ii) as u32) << 16)
            | ((*(*in_).__Cr_op_index_usize_const_0f167(ii.wrapping_add(1)) as u32) << 8);
        <basic_string<i8>>::push_back(out, *(kBase64Table.p() as *const i8).offset((twentyfour_bits >> 18) as isize));
        <basic_string<i8>>::push_back(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 6) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(out, b'=' as i8); // Emit padding.
        return;
    }
    if ii.wrapping_add(1) <= (*in_).size() {
        // Process a single input byte.
        let twentyfour_bits = (*(*in_).__Cr_op_index_usize_const_0f167(ii) as u32) << 16;
        <basic_string<i8>>::push_back(out, *(kBase64Table.p() as *const i8).offset((twentyfour_bits >> 18) as isize));
        <basic_string<i8>>::push_back(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize),
        );
        <basic_string<i8>>::push_back(out, b'=' as i8); // Emit padding.
        <basic_string<i8>>::push_back(out, b'=' as i8); // Emit padding.
    }
}

pub unsafe fn Base64Encode_vector_u8(in_: *const __Cr_span_af3c9<u8, *const u8>, out: *mut vector_JsType) {
    // The following three cases are based on the tables in the example
    // section in https://en.wikipedia.org/wiki/Base64. We process three
    // input bytes at a time, emitting 4 output bytes at a time.
    let mut ii: usize = 0;
    // While possible, process three input bytes.
    while ii.wrapping_add(3) <= (*in_).size() {
        let twentyfour_bits = ((*(*in_).__Cr_op_index_usize_const_0f167(ii) as u32) << 16)
            | ((*(*in_).__Cr_op_index_usize_const_0f167(ii.wrapping_add(1)) as u32) << 8)
            | *(*in_).__Cr_op_index_usize_const_0f167(ii.wrapping_add(2)) as u32;
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            *(kBase64Table.p() as *const i8).offset((twentyfour_bits >> 18) as isize) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 6) & 0x3f) as isize) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            *(kBase64Table.p() as *const i8).offset((twentyfour_bits & 0x3f) as isize) as u8,
        );
        ii = ii.wrapping_add(3);
    }
    if ii.wrapping_add(2) <= (*in_).size() {
        // Process two input bytes.
        let twentyfour_bits = ((*(*in_).__Cr_op_index_usize_const_0f167(ii) as u32) << 16)
            | ((*(*in_).__Cr_op_index_usize_const_0f167(ii.wrapping_add(1)) as u32) << 8);
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            *(kBase64Table.p() as *const i8).offset((twentyfour_bits >> 18) as isize) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 6) & 0x3f) as isize) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(out, b'='); // Emit padding.
        return;
    }
    if ii.wrapping_add(1) <= (*in_).size() {
        // Process a single input byte.
        let twentyfour_bits = (*(*in_).__Cr_op_index_usize_const_0f167(ii) as u32) << 16;
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            *(kBase64Table.p() as *const i8).offset((twentyfour_bits >> 18) as isize) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(
            out,
            *(kBase64Table.p() as *const i8).offset(((twentyfour_bits >> 12) & 0x3f) as isize) as u8,
        );
        vector_JsType::__Cr_push_back_T_780bf(out, b'='); // Emit padding.
        vector_JsType::__Cr_push_back_T_780bf(out, b'='); // Emit padding.
    }
}

/// Implements a handler for JSON parser events to emit a JSON string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEncoder<C> {
    pub base: ParserHandler,
    pub out_: *mut C,
    pub status_: *mut Status,
    pub state_: __Cr_stack_State_7d893,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEncoder_vtable<C> {
    pub destroy: unsafe fn(*mut JSONEncoder<C>),
    pub delete: unsafe fn(*mut JSONEncoder<C>),
    pub HandleMapBegin: unsafe fn(*mut JSONEncoder<C>),
    pub HandleMapEnd: unsafe fn(*mut JSONEncoder<C>),
    pub HandleArrayBegin: unsafe fn(*mut JSONEncoder<C>),
    pub HandleArrayEnd: unsafe fn(*mut JSONEncoder<C>),
    pub HandleString8: unsafe fn(*mut JSONEncoder<C>, __Cr_span_af3c9<u8, *const u8>),
    pub HandleString16: unsafe fn(*mut JSONEncoder<C>, __Cr_span_af3c9<u16, *const u16>),
    pub HandleBinary: unsafe fn(*mut JSONEncoder<C>, __Cr_span_af3c9<u8, *const u8>),
    pub HandleDouble: unsafe fn(*mut JSONEncoder<C>, f64),
    pub HandleInt32: unsafe fn(*mut JSONEncoder<C>, i32),
    pub HandleBool: unsafe fn(*mut JSONEncoder<C>, bool),
    pub HandleNull: unsafe fn(*mut JSONEncoder<C>),
    pub HandleError: unsafe fn(*mut JSONEncoder<C>, Status),
}

pub static JSONEncoder_string_VTABLE: rt::Const<(rt::VTable<JSONEncoder_vtable<basic_string<i8>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSONEncoder_vtable::<basic_string<i8>> {
            destroy: JSONEncoder::<basic_string<i8>>::local_dtor_8046e,
            delete: |p0| unsafe {
                JSONEncoder::<basic_string<i8>>::local_dtor_8046e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            HandleMapBegin: JSONEncoder::<basic_string<i8>>::local_HandleMapBegin_46fe8,
            HandleMapEnd: JSONEncoder::<basic_string<i8>>::local_HandleMapEnd_e76ce,
            HandleArrayBegin: JSONEncoder::<basic_string<i8>>::local_HandleArrayBegin_ca6af,
            HandleArrayEnd: JSONEncoder::<basic_string<i8>>::local_HandleArrayEnd_3ce88,
            HandleString8: JSONEncoder::<basic_string<i8>>::local_HandleString8_span_const_u8_bd122,
            HandleString16: JSONEncoder::<basic_string<i8>>::local_HandleString16_span_const_u16_0f61f,
            HandleBinary: JSONEncoder::<basic_string<i8>>::local_HandleBinary_span_const_u8_8fbaf,
            HandleDouble: JSONEncoder::<basic_string<i8>>::local_HandleDouble_f64_c8e31,
            HandleInt32: JSONEncoder::<basic_string<i8>>::local_HandleInt32_i32_17e8b,
            HandleBool: JSONEncoder::<basic_string<i8>>::local_HandleBool_bool_0ce82,
            HandleNull: JSONEncoder::<basic_string<i8>>::local_HandleNull_e1362,
            HandleError: JSONEncoder::<basic_string<i8>>::local_HandleError_Status_45627,
        },
    },));

impl JSONEncoder<basic_string<i8>> {
    #[inline]
    pub unsafe fn local_dtor_8046e(this: *mut Self) {
        (*this).base.vptr = &raw const JSONEncoder_string_VTABLE.0.0.slots as *const rt::Table;
        __Cr_stack_State_7d893::__Cr_dtor_1f129::<64, 64>(&raw mut (*this).state_);
        ParserHandler::dtor(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, out: *mut basic_string<i8>, status: *mut Status) {
        *(this as *mut ParserHandler) = ParserHandler::new();
        (*this).base.vptr = &raw const JSONEncoder_string_VTABLE.0.0.slots as *const rt::Table;
        (*this).out_ = out;
        (*this).status_ = status;
        (*this).state_ = __Cr_stack_State_7d893::new();
        *(*this).status_ = Status::new();
        __Cr_stack_State_7d893::emplace_Container(&raw mut (*this).state_, &mut container::NONE);
    }

    #[inline]
    pub unsafe fn local_HandleMapBegin_46fe8(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement(__Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_), (*this).out_);
        __Cr_stack_State_7d893::emplace_Container(&raw mut (*this).state_, &mut container::MAP);
        Self::local_Emit_i8_a8569(this, b'{' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleMapEnd_e76ce(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        __Cr_stack_State_7d893::__Cr_pop_60571::<64>(&raw mut (*this).state_);
        Self::local_Emit_i8_a8569(this, b'}' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleArrayBegin_ca6af(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement(__Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_), (*this).out_);
        __Cr_stack_State_7d893::emplace_Container(&raw mut (*this).state_, &mut container::ARRAY);
        Self::local_Emit_i8_a8569(this, b'[' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleArrayEnd_3ce88(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        __Cr_stack_State_7d893::__Cr_pop_60571::<64>(&raw mut (*this).state_);
        Self::local_Emit_i8_a8569(this, b']' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleString16_span_const_u16_0f61f(this: *mut Self, chars: __Cr_span_af3c9<u16, *const u16>) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement(__Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_), (*this).out_);
        Self::local_Emit_i8_a8569(this, b'"' as i8);
        for ch in rt::values(chars.begin().__i_, chars.__Cr_end_const_2c54d().__i_) {
            if ch == b'"' as u16 {
                Self::local_Emit_i8_a8569(this, 92);
                Self::local_Emit_i8_a8569(this, b'"' as i8);
            } else if ch == 92 {
                Self::local_Emit_i8_a8569(this, 92);
                Self::local_Emit_i8_a8569(this, 92);
            } else if ch >= 32 && ch <= 127 {
                Self::local_Emit_i8_a8569(this, ch as i8);
            } else if ch == b'\n' as u16 {
                Self::local_Emit_i8_a8569(this, 92);
                Self::local_Emit_i8_a8569(this, b'n' as i8);
            } else if ch == 13 {
                Self::local_Emit_i8_a8569(this, 92);
                Self::local_Emit_i8_a8569(this, b'r' as i8);
            } else if ch == 9 {
                Self::local_Emit_i8_a8569(this, 92);
                Self::local_Emit_i8_a8569(this, b't' as i8);
            } else if ch == 8 {
                Self::local_Emit_i8_a8569(this, 92);
                Self::local_Emit_i8_a8569(this, b'b' as i8);
            } else if ch == 12 {
                Self::local_Emit_i8_a8569(this, 92);
                Self::local_Emit_i8_a8569(this, b'f' as i8);
            } else {
                Self::local_Emit_i8_a8569(this, 92);
                Self::local_Emit_i8_a8569(this, b'u' as i8);
                PrintHex_string(ch, (*this).out_);
            }
        }
        Self::local_Emit_i8_a8569(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleString8_span_const_u8_bd122(this: *mut Self, chars: __Cr_span_af3c9<u8, *const u8>) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement(__Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_), (*this).out_);
        Self::local_Emit_i8_a8569(this, b'"' as i8);
        // Fast path for input strings that can be emitted as-is.
        if all_of___wrap_iter_const_u8_ptr::<basic_string<i8>>(
            chars.begin(),
            chars.__Cr_end_const_2c54d(),
            JSONEncoder_HandleString8_Lambda::<basic_string<i8>> { _empty: 0, _of: std::marker::PhantomData },
        ) {
            Self::local_Emit_span_const_u8_ref_b2958(this, chars);
            Self::local_Emit_i8_a8569(this, b'"' as i8);
            return;
        }
        let mut ii: usize = 0;
        while ii < chars.size() {
            'next: {
                let mut c = *chars.__Cr_op_index_usize_const_0f167(ii);
                if c == b'"' {
                    Self::local_Emit_i8_a8569(this, 92);
                    Self::local_Emit_i8_a8569(this, b'"' as i8);
                } else if c == 92 {
                    Self::local_Emit_i8_a8569(this, 92);
                    Self::local_Emit_i8_a8569(this, 92);
                } else if c >= 32 && c <= 127 {
                    Self::local_Emit_i8_a8569(this, c as i8);
                } else if c == b'\n' {
                    Self::local_Emit_i8_a8569(this, 92);
                    Self::local_Emit_i8_a8569(this, b'n' as i8);
                } else if c == 13 {
                    Self::local_Emit_i8_a8569(this, 92);
                    Self::local_Emit_i8_a8569(this, b'r' as i8);
                } else if c == 9 {
                    Self::local_Emit_i8_a8569(this, 92);
                    Self::local_Emit_i8_a8569(this, b't' as i8);
                } else if c == 8 {
                    Self::local_Emit_i8_a8569(this, 92);
                    Self::local_Emit_i8_a8569(this, b'b' as i8);
                } else if c == 12 {
                    Self::local_Emit_i8_a8569(this, 92);
                    Self::local_Emit_i8_a8569(this, b'f' as i8);
                } else if c < 32 {
                    Self::local_Emit_i8_a8569(this, 92);
                    Self::local_Emit_i8_a8569(this, b'u' as i8);
                    PrintHex_string(c as u16, (*this).out_);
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
                        c = *chars.__Cr_op_index_usize_const_0f167(ii);
                        num_bytes_left = num_bytes_left.wrapping_sub(1);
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
                        Self::local_Emit_i8_array_ref_380_8eac7::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                        PrintHex_string(codepoint as u16, (*this).out_);
                        break 'next;
                    }
                    codepoint = codepoint.wrapping_sub(0x10000);
                    // high surrogate
                    Self::local_Emit_i8_array_ref_380_8eac7::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                    PrintHex_string((codepoint >> 10).wrapping_add(0xd800) as u16, (*this).out_);
                    // low surrogate
                    Self::local_Emit_i8_array_ref_380_8eac7::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                    PrintHex_string((codepoint & 0x3ff).wrapping_add(0xdc00) as u16, (*this).out_);
                }
            }
            ii = ii.wrapping_add(1);
        }
        Self::local_Emit_i8_a8569(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleBinary_span_const_u8_8fbaf(this: *mut Self, bytes: __Cr_span_af3c9<u8, *const u8>) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement(__Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_), (*this).out_);
        Self::local_Emit_i8_a8569(this, b'"' as i8);
        Base64Encode_string(&raw const bytes, (*this).out_);
        Self::local_Emit_i8_a8569(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleDouble_f64_c8e31(this: *mut Self, value: f64) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement(__Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_), (*this).out_);
        // JSON cannot represent NaN or Infinity. So, for compatibility,
        // we behave like the JSON object in web browsers: emit 'null'.
        if !isfinite_f64(value) {
            Self::local_Emit_i8_array_ref_380_8eac7::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            return;
        }
        // If |value| is a scalar, emit it as an int. Taken from json_writer.cc in
        // Chromium.
        if value < isize::MAX as f64 && value >= isize::MIN as f64 && rt::math::floor(value) == value {
            {
                rt::temp!(t_1, basic_string<i8>);
                to_string_isize(t_1.p(), rt::f64_to_isize(value));
                Self::local_Emit_string_ref_d0b48(this, t_1.live());
            }
            return;
        }
        rt::local!(str_value, basic_string<i8>);
        DToStr(str_value, value);
        let _str_value = rt::guard(str_value);
        // The following is somewhat paranoid, but also taken from json_writer.cc
        // in Chromium:
        // Ensure that the number has a .0 if there's no decimal or 'e'.  This
        // makes sure that when we read the JSON back, it's interpreted as a
        // real rather than an int.
        if <basic_string<i8>>::find_first_of(str_value, c".eE".as_ptr(), 0) == usize::MAX {
            <basic_string<i8>>::append(str_value, c".0".as_ptr());
        }
        // DToStr may fail to emit a 0 before the decimal dot. E.g. this is
        // the case in base::NumberToString in Chromium (which is based on
        // dmg_fp). So, much like
        // https://cs.chromium.org/chromium/src/base/json/json_writer.cc
        // we probe for this and emit the leading 0 anyway if necessary.
        if *<basic_string<i8>>::__Cr_op_index_usize_7901d(str_value, 0) as u8 == b'.' {
            Self::local_Emit_i8_a8569(this, b'0' as i8);
            Self::local_Emit_string_ref_d0b48(this, str_value);
        } else if *<basic_string<i8>>::__Cr_op_index_usize_7901d(str_value, 0) as u8 == b'-'
            && *<basic_string<i8>>::__Cr_op_index_usize_7901d(str_value, 1) as u8 == b'.'
        {
            Self::local_Emit_i8_array_ref_380_8eac7::<3>(this, c"-0".as_ptr() as *const [i8; 3]);
            // Skip the '-' from the original string and emit the rest.
            <basic_string<i8>>::insert___wrap_iter_i8_ptr_0(
                (*this).out_,
                __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::end((*this).out_)),
                <basic_string<i8>>::__Cr_begin_97e26(str_value).__Cr_op_add_isize_const_972f5(1),
                <basic_string<i8>>::end(str_value),
            );
        } else {
            Self::local_Emit_string_ref_d0b48(this, str_value);
        }
    }

    #[inline]
    pub unsafe fn local_HandleInt32_i32_17e8b(this: *mut Self, value: i32) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement(__Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_), (*this).out_);
        {
            rt::temp!(t_1, basic_string<i8>);
            to_string_i32(t_1.p(), value);
            Self::local_Emit_string_ref_d0b48(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn local_HandleBool_bool_0ce82(this: *mut Self, value: bool) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement(__Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_), (*this).out_);
        if value {
            Self::local_Emit_i8_array_ref_380_8eac7::<5>(this, c"true".as_ptr() as *const [i8; 5]);
        } else {
            Self::local_Emit_i8_array_ref_380_8eac7::<6>(this, c"false".as_ptr() as *const [i8; 6]);
        }
    }

    #[inline]
    pub unsafe fn local_HandleNull_e1362(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement(__Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_), (*this).out_);
        Self::local_Emit_i8_array_ref_380_8eac7::<5>(this, c"null".as_ptr() as *const [i8; 5]);
    }

    #[inline]
    pub unsafe fn local_HandleError_Status_45627(this: *mut Self, error: Status) {
        *(*this).status_ = error;
        <basic_string<i8>>::clear((*this).out_);
    }

    #[inline]
    pub unsafe fn local_Emit_i8_a8569(this: *mut Self, c: i8) { <basic_string<i8>>::push_back((*this).out_, c); }

    #[inline]
    pub unsafe fn local_Emit_string_ref_d0b48(this: *mut Self, str_: *const basic_string<i8>) {
        <basic_string<i8>>::insert___wrap_iter_const_i8_ptr_0(
            (*this).out_,
            __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::end((*this).out_)),
            <basic_string<i8>>::__Cr_begin_const_a7072(str_),
            <basic_string<i8>>::__Cr_end_const_83253(str_),
        );
    }

    #[inline]
    pub unsafe fn local_Emit_span_const_u8_ref_b2958(this: *mut Self, bytes: __Cr_span_af3c9<u8, *const u8>) {
        <basic_string<i8>>::insert___wrap_iter_const_u8_ptr_0(
            (*this).out_,
            __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::end((*this).out_)),
            bytes.begin(),
            bytes.__Cr_end_const_2c54d(),
        );
    }
}

pub static JSONEncoder_vector_u8_VTABLE: rt::Const<(rt::VTable<JSONEncoder_vtable<vector_JsType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSONEncoder_vtable::<vector_JsType> {
            destroy: JSONEncoder::<vector_JsType>::local_dtor_d5101,
            delete: |p0| unsafe {
                JSONEncoder::<vector_JsType>::local_dtor_d5101(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            HandleMapBegin: JSONEncoder::<vector_JsType>::local_HandleMapBegin_a054e,
            HandleMapEnd: JSONEncoder::<vector_JsType>::local_HandleMapEnd_2efab,
            HandleArrayBegin: JSONEncoder::<vector_JsType>::local_HandleArrayBegin_9a31c,
            HandleArrayEnd: JSONEncoder::<vector_JsType>::local_HandleArrayEnd_5517e,
            HandleString8: JSONEncoder::<vector_JsType>::local_HandleString8_span_const_u8_3db8e,
            HandleString16: JSONEncoder::<vector_JsType>::local_HandleString16_span_const_u16_43887,
            HandleBinary: JSONEncoder::<vector_JsType>::local_HandleBinary_span_const_u8_c778c,
            HandleDouble: JSONEncoder::<vector_JsType>::local_HandleDouble_f64_9ac69,
            HandleInt32: JSONEncoder::<vector_JsType>::local_HandleInt32_i32_085e4,
            HandleBool: JSONEncoder::<vector_JsType>::local_HandleBool_bool_840e4,
            HandleNull: JSONEncoder::<vector_JsType>::local_HandleNull_2f8cd,
            HandleError: JSONEncoder::<vector_JsType>::local_HandleError_Status_7f982,
        },
    },));

impl JSONEncoder<vector_JsType> {
    #[inline]
    pub unsafe fn local_dtor_d5101(this: *mut Self) {
        (*this).base.vptr = &raw const JSONEncoder_vector_u8_VTABLE.0.0.slots as *const rt::Table;
        __Cr_stack_State_7d893::__Cr_dtor_1f129::<64, 64>(&raw mut (*this).state_);
        ParserHandler::dtor(this as *mut ParserHandler);
    }

    #[inline]
    pub unsafe fn ctor_vector_u8_ptr(this: *mut Self, out: *mut vector_JsType, status: *mut Status) {
        *(this as *mut ParserHandler) = ParserHandler::new();
        (*this).base.vptr = &raw const JSONEncoder_vector_u8_VTABLE.0.0.slots as *const rt::Table;
        (*this).out_ = out;
        (*this).status_ = status;
        (*this).state_ = __Cr_stack_State_7d893::new();
        *(*this).status_ = Status::new();
        __Cr_stack_State_7d893::emplace_Container(&raw mut (*this).state_, &mut container::NONE);
    }

    #[inline]
    pub unsafe fn local_HandleMapBegin_a054e(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement_vector_u8_ptr(
            __Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_),
            (*this).out_,
        );
        __Cr_stack_State_7d893::emplace_Container(&raw mut (*this).state_, &mut container::MAP);
        Self::local_Emit_i8_a15d7(this, b'{' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleMapEnd_2efab(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        __Cr_stack_State_7d893::__Cr_pop_60571::<64>(&raw mut (*this).state_);
        Self::local_Emit_i8_a15d7(this, b'}' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleArrayBegin_9a31c(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement_vector_u8_ptr(
            __Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_),
            (*this).out_,
        );
        __Cr_stack_State_7d893::emplace_Container(&raw mut (*this).state_, &mut container::ARRAY);
        Self::local_Emit_i8_a15d7(this, b'[' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleArrayEnd_5517e(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        __Cr_stack_State_7d893::__Cr_pop_60571::<64>(&raw mut (*this).state_);
        Self::local_Emit_i8_a15d7(this, b']' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleString16_span_const_u16_43887(this: *mut Self, chars: __Cr_span_af3c9<u16, *const u16>) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement_vector_u8_ptr(
            __Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_),
            (*this).out_,
        );
        Self::local_Emit_i8_a15d7(this, b'"' as i8);
        for ch in rt::values(chars.begin().__i_, chars.__Cr_end_const_2c54d().__i_) {
            if ch == b'"' as u16 {
                Self::local_Emit_i8_a15d7(this, 92);
                Self::local_Emit_i8_a15d7(this, b'"' as i8);
            } else if ch == 92 {
                Self::local_Emit_i8_a15d7(this, 92);
                Self::local_Emit_i8_a15d7(this, 92);
            } else if ch >= 32 && ch <= 127 {
                Self::local_Emit_i8_a15d7(this, ch as i8);
            } else if ch == b'\n' as u16 {
                Self::local_Emit_i8_a15d7(this, 92);
                Self::local_Emit_i8_a15d7(this, b'n' as i8);
            } else if ch == 13 {
                Self::local_Emit_i8_a15d7(this, 92);
                Self::local_Emit_i8_a15d7(this, b'r' as i8);
            } else if ch == 9 {
                Self::local_Emit_i8_a15d7(this, 92);
                Self::local_Emit_i8_a15d7(this, b't' as i8);
            } else if ch == 8 {
                Self::local_Emit_i8_a15d7(this, 92);
                Self::local_Emit_i8_a15d7(this, b'b' as i8);
            } else if ch == 12 {
                Self::local_Emit_i8_a15d7(this, 92);
                Self::local_Emit_i8_a15d7(this, b'f' as i8);
            } else {
                Self::local_Emit_i8_a15d7(this, 92);
                Self::local_Emit_i8_a15d7(this, b'u' as i8);
                PrintHex_vector_u8(ch, (*this).out_);
            }
        }
        Self::local_Emit_i8_a15d7(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleString8_span_const_u8_3db8e(this: *mut Self, chars: __Cr_span_af3c9<u8, *const u8>) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement_vector_u8_ptr(
            __Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_),
            (*this).out_,
        );
        Self::local_Emit_i8_a15d7(this, b'"' as i8);
        // Fast path for input strings that can be emitted as-is.
        if all_of___wrap_iter_const_u8_ptr::<vector_JsType>(
            chars.begin(),
            chars.__Cr_end_const_2c54d(),
            JSONEncoder_HandleString8_Lambda::<vector_JsType> { _empty: 0, _of: std::marker::PhantomData },
        ) {
            Self::local_Emit_span_const_u8_ref_a0e27(this, chars);
            Self::local_Emit_i8_a15d7(this, b'"' as i8);
            return;
        }
        let mut ii: usize = 0;
        while ii < chars.size() {
            'next: {
                let mut c = *chars.__Cr_op_index_usize_const_0f167(ii);
                if c == b'"' {
                    Self::local_Emit_i8_a15d7(this, 92);
                    Self::local_Emit_i8_a15d7(this, b'"' as i8);
                } else if c == 92 {
                    Self::local_Emit_i8_a15d7(this, 92);
                    Self::local_Emit_i8_a15d7(this, 92);
                } else if c >= 32 && c <= 127 {
                    Self::local_Emit_i8_a15d7(this, c as i8);
                } else if c == b'\n' {
                    Self::local_Emit_i8_a15d7(this, 92);
                    Self::local_Emit_i8_a15d7(this, b'n' as i8);
                } else if c == 13 {
                    Self::local_Emit_i8_a15d7(this, 92);
                    Self::local_Emit_i8_a15d7(this, b'r' as i8);
                } else if c == 9 {
                    Self::local_Emit_i8_a15d7(this, 92);
                    Self::local_Emit_i8_a15d7(this, b't' as i8);
                } else if c == 8 {
                    Self::local_Emit_i8_a15d7(this, 92);
                    Self::local_Emit_i8_a15d7(this, b'b' as i8);
                } else if c == 12 {
                    Self::local_Emit_i8_a15d7(this, 92);
                    Self::local_Emit_i8_a15d7(this, b'f' as i8);
                } else if c < 32 {
                    Self::local_Emit_i8_a15d7(this, 92);
                    Self::local_Emit_i8_a15d7(this, b'u' as i8);
                    PrintHex_vector_u8(c as u16, (*this).out_);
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
                        c = *chars.__Cr_op_index_usize_const_0f167(ii);
                        num_bytes_left = num_bytes_left.wrapping_sub(1);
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
                        Self::local_Emit_i8_array_ref_380_3cdc9::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                        PrintHex_vector_u8(codepoint as u16, (*this).out_);
                        break 'next;
                    }
                    codepoint = codepoint.wrapping_sub(0x10000);
                    // high surrogate
                    Self::local_Emit_i8_array_ref_380_3cdc9::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                    PrintHex_vector_u8((codepoint >> 10).wrapping_add(0xd800) as u16, (*this).out_);
                    // low surrogate
                    Self::local_Emit_i8_array_ref_380_3cdc9::<3>(this, c"\\u".as_ptr() as *const [i8; 3]);
                    PrintHex_vector_u8((codepoint & 0x3ff).wrapping_add(0xdc00) as u16, (*this).out_);
                }
            }
            ii = ii.wrapping_add(1);
        }
        Self::local_Emit_i8_a15d7(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleBinary_span_const_u8_c778c(this: *mut Self, bytes: __Cr_span_af3c9<u8, *const u8>) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement_vector_u8_ptr(
            __Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_),
            (*this).out_,
        );
        Self::local_Emit_i8_a15d7(this, b'"' as i8);
        Base64Encode_vector_u8(&raw const bytes, (*this).out_);
        Self::local_Emit_i8_a15d7(this, b'"' as i8);
    }

    #[inline]
    pub unsafe fn local_HandleDouble_f64_9ac69(this: *mut Self, value: f64) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement_vector_u8_ptr(
            __Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_),
            (*this).out_,
        );
        // JSON cannot represent NaN or Infinity. So, for compatibility,
        // we behave like the JSON object in web browsers: emit 'null'.
        if !isfinite_f64(value) {
            Self::local_Emit_i8_array_ref_380_3cdc9::<5>(this, c"null".as_ptr() as *const [i8; 5]);
            return;
        }
        // If |value| is a scalar, emit it as an int. Taken from json_writer.cc in
        // Chromium.
        if value < isize::MAX as f64 && value >= isize::MIN as f64 && rt::math::floor(value) == value {
            {
                rt::temp!(t_1, basic_string<i8>);
                to_string_isize(t_1.p(), rt::f64_to_isize(value));
                Self::local_Emit_string_ref_f1f5f(this, t_1.live());
            }
            return;
        }
        rt::local!(str_value, basic_string<i8>);
        DToStr(str_value, value);
        let _str_value = rt::guard(str_value);
        // The following is somewhat paranoid, but also taken from json_writer.cc
        // in Chromium:
        // Ensure that the number has a .0 if there's no decimal or 'e'.  This
        // makes sure that when we read the JSON back, it's interpreted as a
        // real rather than an int.
        if <basic_string<i8>>::find_first_of(str_value, c".eE".as_ptr(), 0) == usize::MAX {
            <basic_string<i8>>::append(str_value, c".0".as_ptr());
        }
        // DToStr may fail to emit a 0 before the decimal dot. E.g. this is
        // the case in base::NumberToString in Chromium (which is based on
        // dmg_fp). So, much like
        // https://cs.chromium.org/chromium/src/base/json/json_writer.cc
        // we probe for this and emit the leading 0 anyway if necessary.
        if *<basic_string<i8>>::__Cr_op_index_usize_7901d(str_value, 0) as u8 == b'.' {
            Self::local_Emit_i8_a15d7(this, b'0' as i8);
            Self::local_Emit_string_ref_f1f5f(this, str_value);
        } else if *<basic_string<i8>>::__Cr_op_index_usize_7901d(str_value, 0) as u8 == b'-'
            && *<basic_string<i8>>::__Cr_op_index_usize_7901d(str_value, 1) as u8 == b'.'
        {
            Self::local_Emit_i8_array_ref_380_3cdc9::<3>(this, c"-0".as_ptr() as *const [i8; 3]);
            // Skip the '-' from the original string and emit the rest.
            vector_JsType::insert___wrap_iter_i8_ptr_0(
                (*this).out_,
                __wrap_iter::<*const u8>::new_T_56(vector_JsType::end((*this).out_)),
                <basic_string<i8>>::__Cr_begin_97e26(str_value).__Cr_op_add_isize_const_972f5(1),
                <basic_string<i8>>::end(str_value),
            );
        } else {
            Self::local_Emit_string_ref_f1f5f(this, str_value);
        }
    }

    #[inline]
    pub unsafe fn local_HandleInt32_i32_085e4(this: *mut Self, value: i32) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement_vector_u8_ptr(
            __Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_),
            (*this).out_,
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            to_string_i32(t_1.p(), value);
            Self::local_Emit_string_ref_f1f5f(this, t_1.live());
        }
    }

    #[inline]
    pub unsafe fn local_HandleBool_bool_840e4(this: *mut Self, value: bool) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement_vector_u8_ptr(
            __Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_),
            (*this).out_,
        );
        if value {
            Self::local_Emit_i8_array_ref_380_3cdc9::<5>(this, c"true".as_ptr() as *const [i8; 5]);
        } else {
            Self::local_Emit_i8_array_ref_380_3cdc9::<6>(this, c"false".as_ptr() as *const [i8; 6]);
        }
    }

    #[inline]
    pub unsafe fn local_HandleNull_2f8cd(this: *mut Self) {
        if !(*(*this).status_).ok() {
            return;
        }
        State::StartElement_vector_u8_ptr(
            __Cr_stack_State_7d893::__Cr_top_f4e57::<64>(&raw mut (*this).state_),
            (*this).out_,
        );
        Self::local_Emit_i8_array_ref_380_3cdc9::<5>(this, c"null".as_ptr() as *const [i8; 5]);
    }

    #[inline]
    pub unsafe fn local_HandleError_Status_7f982(this: *mut Self, error: Status) {
        *(*this).status_ = error;
        vector_JsType::__Cr_clear_b473f((*this).out_);
    }

    #[inline]
    pub unsafe fn local_Emit_i8_a15d7(this: *mut Self, c: i8) {
        vector_JsType::__Cr_push_back_T_780bf((*this).out_, c as u8);
    }

    #[inline]
    pub unsafe fn local_Emit_string_ref_f1f5f(this: *mut Self, str_: *const basic_string<i8>) {
        vector_JsType::insert___wrap_iter_const_i8_ptr_0(
            (*this).out_,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end((*this).out_)),
            <basic_string<i8>>::__Cr_begin_const_a7072(str_),
            <basic_string<i8>>::__Cr_end_const_83253(str_),
        );
    }

    #[inline]
    pub unsafe fn local_Emit_span_const_u8_ref_a0e27(this: *mut Self, bytes: __Cr_span_af3c9<u8, *const u8>) {
        vector_JsType::__Cr_insert_T_T_T_542_3e311(
            (*this).out_,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end((*this).out_)),
            bytes.begin(),
            bytes.__Cr_end_const_2c54d(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONEncoder_HandleString8_Lambda<C> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<C>,
}

impl<C: Copy> JSONEncoder_HandleString8_Lambda<C> {
    #[inline]
    pub unsafe fn call(this: *const Self, c: u8) -> bool { c != b'"' && c != 92 && c >= 32 && c <= 127 }
}

impl JSONEncoder<basic_string<i8>> {
    #[inline]
    pub unsafe fn local_Emit_i8_array_ref_380_8eac7<const N: usize>(this: *mut Self, str_: *const [i8; N]) {
        <basic_string<i8>>::insert_const_i8_ptr_0(
            (*this).out_,
            __wrap_iter::<*const i8>::new_T_56(<basic_string<i8>>::end((*this).out_)),
            str_ as *const i8,
            (str_ as *const i8).add(N).sub(1),
        );
    }
}

impl JSONEncoder<vector_JsType> {
    #[inline]
    pub unsafe fn local_Emit_i8_array_ref_380_3cdc9<const N: usize>(this: *mut Self, str_: *const [i8; N]) {
        vector_JsType::insert_const_i8_ptr_0(
            (*this).out_,
            __wrap_iter::<*const u8>::new_T_56(vector_JsType::end((*this).out_)),
            str_ as *const i8,
            (str_ as *const i8).add(N).sub(1),
        );
    }
}

// =============================================================================
// json::NewJSONEncoder - for encoding streaming parser events as JSON
// =============================================================================

/// Returns a handler object which will write ascii characters to |out|.
/// |status->ok()| will be false iff the handler routine HandleError() is called.
/// In that case, we'll stop emitting output.
/// Except for calling the HandleError routine at any time, the client
/// code must call the Handle* methods in an order in which they'd occur
/// in valid JSON; otherwise we may crash (the code uses assert).
pub unsafe fn NewJSONEncoder_vector_u8_ptr(out: *mut vector_JsType, status: *mut Status) -> unique_ptr_ParserHandler {
    let p_1 = rt::operator_new(size_of::<JSONEncoder<vector_JsType>>()) as *mut JSONEncoder<vector_JsType>;
    JSONEncoder::<vector_JsType>::ctor_vector_u8_ptr(p_1, out, status);
    unique_ptr_ParserHandler::new_165(p_1 as *mut ParserHandler)
}

pub unsafe fn NewJSONEncoder(out: *mut basic_string<i8>, status: *mut Status) -> unique_ptr_ParserHandler {
    let p_1 = rt::operator_new(size_of::<JSONEncoder<basic_string<i8>>>()) as *mut JSONEncoder<basic_string<i8>>;
    JSONEncoder::<basic_string<i8>>::ctor(p_1, out, status);
    unique_ptr_ParserHandler::new_165(p_1 as *mut ParserHandler)
}

// =============================================================================
// json::ParseJSON - for receiving streaming parser events for JSON.
// =============================================================================

pub const kStackLimit: i32 = 300;

pub type Token = u32;
pub const ObjectBegin: Token = 0;
pub const ObjectEnd: Token = 1;
pub const ArrayBegin: Token = 2;
pub const ArrayEnd: Token = 3;
pub const StringLiteral: Token = 4;
pub const Number: Token = 5;
pub const BoolTrue: Token = 6;
pub const BoolFalse: Token = 7;
pub const NullToken: Token = 8;
pub const ListSeparator: Token = 9;
pub const ObjectPairSeparator: Token = 10;
pub const InvalidToken: Token = 11;
pub const NoInput: Token = 12;

pub static kNullString: rt::Const<*const i8> = rt::Const::new(c"null".as_ptr());

pub static kTrueString: rt::Const<*const i8> = rt::Const::new(c"true".as_ptr());

pub static kFalseString: rt::Const<*const i8> = rt::Const::new(c"false".as_ptr());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonParser<Char> {
    pub start_pos_: *const Char,
    pub error_: bool,
    pub handler_: *mut ParserHandler,
}

impl<Char: Copy> JsonParser<Char> {
    #[inline]
    pub unsafe fn new(handler: *mut ParserHandler) -> Self {
        Self { start_pos_: std::ptr::null::<Char>(), error_: false, handler_: handler }
    }

    #[inline]
    pub unsafe fn HandleError(this: *mut Self, error: Error, pos: *const Char) {
        if !(*this).error_ {
            ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleError)(
                (*this).handler_,
                Status::new_Error(error, rt::ptr_diff(pos, (*this).start_pos_) as usize),
            );
            (*this).error_ = true;
        }
    }
}

impl JsonParser<u8> {
    #[inline]
    pub unsafe fn Parse(this: *mut Self, start: *const u8, length: usize) {
        (*this).start_pos_ = start;
        let end = start.add(length);
        let mut tokenEnd: *const u8 = std::ptr::null::<u8>();
        Self::ParseValue(this, start, end, &raw mut tokenEnd, 0);
        if (*this).error_ {
            return;
        }
        if tokenEnd != end {
            Self::HandleError(this, error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS, tokenEnd);
        }
    }

    #[inline]
    pub unsafe fn CharsToDouble(this: *mut Self, chars: *const u8, length: usize, result: *mut f64) -> bool {
        rt::local!(buffer, basic_string<i8>);
        <basic_string<i8>>::ctor_i8_ptr(buffer, chars as *const i8, length, rt::zeroed!(allocator<i8>));
        let _buffer = rt::guard(buffer);
        StrToD(<basic_string<i8>>::__Cr_c_str_const_e0295(buffer), result)
    }

    #[inline]
    pub unsafe fn ParseConstToken(
        mut start: *const u8,
        end: *const u8,
        token_end: *mut *const u8,
        mut token: *const i8,
    ) -> bool {
        // |token| is \0 terminated, it's one of the constants at top of the file.
        while start < end
            && *token != 0
            && *{
                let v_1 = start;
                start = v_1.add(1);
                v_1
            } as i32
                == *{
                    let v_2 = token;
                    token = v_2.add(1);
                    v_2
                } as i32
        {}
        if *token != 0 {
            return false;
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn ReadInt(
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
    pub unsafe fn ParseNumberToken(mut start: *const u8, end: *const u8, token_end: *mut *const u8) -> bool {
        // We just grab the number here. We validate the size in DecodeNumber.
        // According to RFC4627, a valid number is: [minus] int [frac] [exp]
        if start == end {
            return false;
        }
        let mut c = *start;
        if b'-' == c {
            start = start.add(1);
        }
        if !Self::ReadInt(start, end, &raw mut start, /* allow_leading_zeros= */ false) {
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
            if !Self::ReadInt(start, end, &raw mut start, /* allow_leading_zeros= */ true) {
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
            if !Self::ReadInt(start, end, &raw mut start, /* allow_leading_zeros= */ true) {
                return false;
            }
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn ReadHexDigits(mut start: *const u8, end: *const u8, token_end: *mut *const u8, digits: i32) -> bool {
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
    pub unsafe fn ParseStringToken(mut start: *const u8, end: *const u8, token_end: *mut *const u8) -> bool {
        while start < end {
            let v_1 = start;
            start = v_1.add(1);
            let mut c = *v_1;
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
                        if !Self::ReadHexDigits(start, end, &raw mut start, 2) {
                            return false;
                        }
                    }
                    b'u' => {
                        if !Self::ReadHexDigits(start, end, &raw mut start, 4) {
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
    pub unsafe fn SkipComment(mut start: *const u8, end: *const u8, comment_end: *mut *const u8) -> bool {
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
    pub unsafe fn IsSpaceOrNewLine(c: u8) -> bool {
        // \v = vertial tab; \f = form feed page break.
        c == b' ' || c == b'\n' || c == 11 || c == 12 || c == 13 || c == 9
    }

    #[inline]
    pub unsafe fn SkipWhitespaceAndComments(mut start: *const u8, end: *const u8, whitespace_end: *mut *const u8) {
        while start < end {
            if Self::IsSpaceOrNewLine(*start) {
                start = start.add(1);
            } else if *start == b'/' {
                let mut comment_end: *const u8 = std::ptr::null::<u8>();
                if !Self::SkipComment(start, end, &raw mut comment_end) {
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
    pub unsafe fn ParseToken(
        mut start: *const u8,
        end: *const u8,
        tokenStart: *mut *const u8,
        token_end: *mut *const u8,
    ) -> Token {
        Self::SkipWhitespaceAndComments(start, end, tokenStart);
        start = *tokenStart;
        if start == end {
            return NoInput;
        }
        match *start {
            b'n' => {
                if Self::ParseConstToken(start, end, token_end, *kNullString.p()) {
                    return NullToken;
                }
            }
            b't' => {
                if Self::ParseConstToken(start, end, token_end, *kTrueString.p()) {
                    return BoolTrue;
                }
            }
            b'f' => {
                if Self::ParseConstToken(start, end, token_end, *kFalseString.p()) {
                    return BoolFalse;
                }
            }
            b'[' => {
                *token_end = start.add(1);
                return ArrayBegin;
            }
            b']' => {
                *token_end = start.add(1);
                return ArrayEnd;
            }
            b',' => {
                *token_end = start.add(1);
                return ListSeparator;
            }
            b'{' => {
                *token_end = start.add(1);
                return ObjectBegin;
            }
            b'}' => {
                *token_end = start.add(1);
                return ObjectEnd;
            }
            b':' => {
                *token_end = start.add(1);
                return ObjectPairSeparator;
            }
            b'0' | b'1' | b'2' | b'3' | b'4' | b'5' | b'6' | b'7' | b'8' | b'9' | b'-' => {
                if Self::ParseNumberToken(start, end, token_end) {
                    return Number;
                }
            }
            b'"' => {
                if Self::ParseStringToken(start.add(1), end, token_end) {
                    return StringLiteral;
                }
            }
            _ => {}
        }
        InvalidToken
    }

    #[inline]
    pub unsafe fn HexToInt(c: u8) -> i32 {
        if b'0' <= c && c <= b'9' {
            return (c as i32).wrapping_sub(b'0' as i32);
        }
        if b'A' <= c && c <= b'F' {
            return (c as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        }
        if b'a' <= c && c <= b'f' {
            return (c as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        }
        0
    }

    #[inline]
    pub unsafe fn DecodeString(mut start: *const u8, end: *const u8, output: *mut vector_u16) -> bool {
        if start == end {
            return true;
        }
        if start > end {
            return false;
        }
        vector_u16::__Cr_reserve_usize_4df19(output, rt::ptr_diff(end, start) as usize);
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
                    num_bytes_left = num_bytes_left.wrapping_sub(1);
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
                    vector_u16::__Cr_push_back_T_780bf(output, codepoint as u16);
                    continue;
                }
                codepoint = codepoint.wrapping_sub(0x10000);
                vector_u16::__Cr_push_back_T_780bf(output, (codepoint >> 10).wrapping_add(0xd800) as u16); // high surrogate
                vector_u16::__Cr_push_back_T_780bf(output, (codepoint & 0x3ff).wrapping_add(0xdc00) as u16); // low surrogate
                continue;
            }
            if 92 != c {
                vector_u16::__Cr_push_back_T_7444b(output, c);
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
                    c = (Self::HexToInt(*start) << 12).wrapping_add(Self::HexToInt(*start.add(1)) << 8).wrapping_add(Self::HexToInt(*start.add(2)) << 4).wrapping_add(Self::HexToInt(*start.add(3))) as u16;
                    start = start.add(4);
                }
                _ => return false,
            }
            vector_u16::__Cr_push_back_T_7444b(output, c);
        }
        true
    }

    #[inline]
    pub unsafe fn ParseValue(
        this: *mut Self,
        mut start: *const u8,
        end: *const u8,
        value_token_end: *mut *const u8,
        depth: i32,
    ) {
        if depth > kStackLimit {
            Self::HandleError(this, error::JSON_PARSER_STACK_LIMIT_EXCEEDED, start);
            return;
        }
        let mut token_start: *const u8 = std::ptr::null::<u8>();
        let mut token_end: *const u8 = std::ptr::null::<u8>();
        let mut token = Self::ParseToken(start, end, &raw mut token_start, &raw mut token_end);
        match token {
            NoInput => {
                Self::HandleError(this, error::JSON_PARSER_NO_INPUT, token_start);
                return;
            }
            InvalidToken => {
                Self::HandleError(this, error::JSON_PARSER_INVALID_TOKEN, token_start);
                return;
            }
            NullToken => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleNull)((*this).handler_);
            }
            BoolTrue => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleBool)((*this).handler_, true);
            }
            BoolFalse => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleBool)((*this).handler_, false);
            }
            Number => {
                let mut value = 0.0f64;
                if !Self::CharsToDouble(
                    this,
                    token_start,
                    rt::ptr_diff(token_end, token_start) as usize,
                    &raw mut value,
                ) {
                    Self::HandleError(this, error::JSON_PARSER_INVALID_NUMBER, token_start);
                    return;
                }
                if value >= i32::MIN as f64 && value <= i32::MAX as f64 && rt::f64_to_i32(value) as f64 == value {
                    ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleInt32)(
                        (*this).handler_,
                        rt::f64_to_i32(value),
                    );
                } else {
                    ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleDouble)(
                        (*this).handler_,
                        value,
                    );
                }
            }
            StringLiteral => {
                let mut value = vector_u16::new();
                let _value = rt::guard(&raw mut value);
                let ok = Self::DecodeString(token_start.add(1), token_end.sub(1), &raw mut value);
                if !ok {
                    Self::HandleError(this, error::JSON_PARSER_INVALID_STRING, token_start);
                    return;
                }
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleString16)(
                    (*this).handler_,
                    __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(&raw mut value),
                );
            }
            ArrayBegin => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleArrayBegin)((*this).handler_);
                start = token_end;
                token = Self::ParseToken(start, end, &raw mut token_start, &raw mut token_end);
                while token != ArrayEnd {
                    Self::ParseValue(this, start, end, &raw mut token_end, depth.wrapping_add(1));
                    if (*this).error_ {
                        return;
                    }
                    // After a list value, we expect a comma or the end of the list.
                    start = token_end;
                    token = Self::ParseToken(start, end, &raw mut token_start, &raw mut token_end);
                    if token == ListSeparator {
                        start = token_end;
                        token = Self::ParseToken(start, end, &raw mut token_start, &raw mut token_end);
                        if token == ArrayEnd {
                            Self::HandleError(this, error::JSON_PARSER_UNEXPECTED_ARRAY_END, token_start);
                            return;
                        }
                    } else if token != ArrayEnd {
                        // Unexpected value after list value. Bail out.
                        Self::HandleError(this, error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED, token_start);
                        return;
                    }
                }
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleArrayEnd)((*this).handler_);
            }
            ObjectBegin => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleMapBegin)((*this).handler_);
                start = token_end;
                token = Self::ParseToken(start, end, &raw mut token_start, &raw mut token_end);
                while token != ObjectEnd {
                    if token != StringLiteral {
                        Self::HandleError(this, error::JSON_PARSER_STRING_LITERAL_EXPECTED, token_start);
                        return;
                    }
                    let mut key = vector_u16::new();
                    let _key = rt::guard(&raw mut key);
                    if !Self::DecodeString(token_start.add(1), token_end.sub(1), &raw mut key) {
                        Self::HandleError(this, error::JSON_PARSER_INVALID_STRING, token_start);
                        return;
                    }
                    ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleString16)(
                        (*this).handler_,
                        __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(&raw mut key),
                    );
                    start = token_end;
                    token = Self::ParseToken(start, end, &raw mut token_start, &raw mut token_end);
                    if token != ObjectPairSeparator {
                        Self::HandleError(this, error::JSON_PARSER_COLON_EXPECTED, token_start);
                        return;
                    }
                    start = token_end;
                    Self::ParseValue(this, start, end, &raw mut token_end, depth.wrapping_add(1));
                    if (*this).error_ {
                        return;
                    }
                    start = token_end;
                    // After a key/value pair, we expect a comma or the end of the
                    // object.
                    token = Self::ParseToken(start, end, &raw mut token_start, &raw mut token_end);
                    if token == ListSeparator {
                        start = token_end;
                        token = Self::ParseToken(start, end, &raw mut token_start, &raw mut token_end);
                        if token == ObjectEnd {
                            Self::HandleError(this, error::JSON_PARSER_UNEXPECTED_MAP_END, token_start);
                            return;
                        }
                    } else if token != ObjectEnd {
                        // Unexpected value after last object value. Bail out.
                        Self::HandleError(this, error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED, token_start);
                        return;
                    }
                }
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleMapEnd)((*this).handler_);
            }
            _ => {
                // We got a token that's not a value.
                Self::HandleError(this, error::JSON_PARSER_VALUE_EXPECTED, token_start);
                return;
            }
        }
        Self::SkipWhitespaceAndComments(token_end, end, value_token_end);
    }
}

impl JsonParser<u16> {
    #[inline]
    pub unsafe fn Parse_u16_ptr(this: *mut Self, start: *const u16, length: usize) {
        (*this).start_pos_ = start;
        let end = start.add(length);
        let mut tokenEnd: *const u16 = std::ptr::null::<u16>();
        Self::ParseValue_u16_ptr(this, start, end, &raw mut tokenEnd, 0);
        if (*this).error_ {
            return;
        }
        if tokenEnd != end {
            Self::HandleError(this, error::JSON_PARSER_UNPROCESSED_INPUT_REMAINS, tokenEnd);
        }
    }

    #[inline]
    pub unsafe fn CharsToDouble_u16_ptr(this: *mut Self, chars: *const u16, length: usize, result: *mut f64) -> bool {
        rt::local!(buffer, basic_string<i8>);
        <basic_string<i8>>::ctor(buffer);
        let _buffer = rt::guard(buffer);
        <basic_string<i8>>::__Cr_reserve_usize_7eeac(buffer, length.wrapping_add(1));
        for ii in 0..length {
            let is_ascii = (*chars.add(ii) as i32 & !0x7F) == 0;
            if !is_ascii {
                return false;
            }
            <basic_string<i8>>::push_back(buffer, *chars.add(ii) as i8);
        }
        StrToD(<basic_string<i8>>::__Cr_c_str_const_e0295(buffer), result)
    }

    #[inline]
    pub unsafe fn ParseConstToken_u16_ptr(
        mut start: *const u16,
        end: *const u16,
        token_end: *mut *const u16,
        mut token: *const i8,
    ) -> bool {
        // |token| is \0 terminated, it's one of the constants at top of the file.
        while start < end
            && *token != 0
            && *{
                let v_1 = start;
                start = v_1.add(1);
                v_1
            } as i32
                == *{
                    let v_2 = token;
                    token = v_2.add(1);
                    v_2
                } as i32
        {}
        if *token != 0 {
            return false;
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn ReadInt_u16_ptr(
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
    pub unsafe fn ParseNumberToken_u16_ptr(mut start: *const u16, end: *const u16, token_end: *mut *const u16) -> bool {
        // We just grab the number here. We validate the size in DecodeNumber.
        // According to RFC4627, a valid number is: [minus] int [frac] [exp]
        if start == end {
            return false;
        }
        let mut c = *start;
        if b'-' as u16 == c {
            start = start.add(1);
        }
        if !Self::ReadInt_u16_ptr(start, end, &raw mut start, /* allow_leading_zeros= */ false) {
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
            if !Self::ReadInt_u16_ptr(start, end, &raw mut start, /* allow_leading_zeros= */ true) {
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
            if !Self::ReadInt_u16_ptr(start, end, &raw mut start, /* allow_leading_zeros= */ true) {
                return false;
            }
        }
        *token_end = start;
        true
    }

    #[inline]
    pub unsafe fn ReadHexDigits_u16_ptr(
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
    pub unsafe fn ParseStringToken_u16_ptr(mut start: *const u16, end: *const u16, token_end: *mut *const u16) -> bool {
        while start < end {
            let v_1 = start;
            start = v_1.add(1);
            let mut c = *v_1;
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
                        if !Self::ReadHexDigits_u16_ptr(start, end, &raw mut start, 2) {
                            return false;
                        }
                    }
                    117 /* 'u' */ => {
                        if !Self::ReadHexDigits_u16_ptr(start, end, &raw mut start, 4) {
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
    pub unsafe fn SkipComment_u16_ptr(mut start: *const u16, end: *const u16, comment_end: *mut *const u16) -> bool {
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
    pub unsafe fn IsSpaceOrNewLine_u16(c: u16) -> bool {
        // \v = vertial tab; \f = form feed page break.
        c == b' ' as u16 || c == b'\n' as u16 || c == 11 || c == 12 || c == 13 || c == 9
    }

    #[inline]
    pub unsafe fn SkipWhitespaceAndComments_u16_ptr(
        mut start: *const u16,
        end: *const u16,
        whitespace_end: *mut *const u16,
    ) {
        while start < end {
            if Self::IsSpaceOrNewLine_u16(*start) {
                start = start.add(1);
            } else if *start == b'/' as u16 {
                let mut comment_end: *const u16 = std::ptr::null::<u16>();
                if !Self::SkipComment_u16_ptr(start, end, &raw mut comment_end) {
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
    pub unsafe fn ParseToken_u16_ptr(
        mut start: *const u16,
        end: *const u16,
        tokenStart: *mut *const u16,
        token_end: *mut *const u16,
    ) -> Token {
        Self::SkipWhitespaceAndComments_u16_ptr(start, end, tokenStart);
        start = *tokenStart;
        if start == end {
            return NoInput;
        }
        match *start {
            110 /* 'n' */ => {
                if Self::ParseConstToken_u16_ptr(start, end, token_end, *kNullString.p()) {
                    return NullToken;
                }
            }
            116 /* 't' */ => {
                if Self::ParseConstToken_u16_ptr(start, end, token_end, *kTrueString.p()) {
                    return BoolTrue;
                }
            }
            102 /* 'f' */ => {
                if Self::ParseConstToken_u16_ptr(start, end, token_end, *kFalseString.p()) {
                    return BoolFalse;
                }
            }
            91 /* '[' */ => {
                *token_end = start.add(1);
                return ArrayBegin;
            }
            93 /* ']' */ => {
                *token_end = start.add(1);
                return ArrayEnd;
            }
            44 /* ',' */ => {
                *token_end = start.add(1);
                return ListSeparator;
            }
            123 /* '{' */ => {
                *token_end = start.add(1);
                return ObjectBegin;
            }
            125 /* '}' */ => {
                *token_end = start.add(1);
                return ObjectEnd;
            }
            58 /* ':' */ => {
                *token_end = start.add(1);
                return ObjectPairSeparator;
            }
            48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ | 45 /* '-' */ => {
                if Self::ParseNumberToken_u16_ptr(start, end, token_end) {
                    return Number;
                }
            }
            34 /* '"' */ => {
                if Self::ParseStringToken_u16_ptr(start.add(1), end, token_end) {
                    return StringLiteral;
                }
            }
            _ => {}
        }
        InvalidToken
    }

    #[inline]
    pub unsafe fn HexToInt_u16(c: u16) -> i32 {
        if b'0' as u16 <= c && c <= b'9' as u16 {
            return (c as i32).wrapping_sub(b'0' as i32);
        }
        if b'A' as u16 <= c && c <= b'F' as u16 {
            return (c as i32).wrapping_sub(b'A' as i32).wrapping_add(10);
        }
        if b'a' as u16 <= c && c <= b'f' as u16 {
            return (c as i32).wrapping_sub(b'a' as i32).wrapping_add(10);
        }
        0
    }

    #[inline]
    pub unsafe fn DecodeString_u16_ptr(mut start: *const u16, end: *const u16, output: *mut vector_u16) -> bool {
        if start == end {
            return true;
        }
        if start > end {
            return false;
        }
        vector_u16::__Cr_reserve_usize_4df19(output, rt::ptr_diff(end, start) as usize);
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
                    num_bytes_left = num_bytes_left.wrapping_sub(1);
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
                    vector_u16::__Cr_push_back_T_780bf(output, codepoint as u16);
                    continue;
                }
                codepoint = codepoint.wrapping_sub(0x10000);
                vector_u16::__Cr_push_back_T_780bf(output, (codepoint >> 10).wrapping_add(0xd800) as u16); // high surrogate
                vector_u16::__Cr_push_back_T_780bf(output, (codepoint & 0x3ff).wrapping_add(0xdc00) as u16); // low surrogate
                continue;
            }
            if 92 != c {
                vector_u16::__Cr_push_back_T_7444b(output, c);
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
                    c = (Self::HexToInt_u16(*start) << 12).wrapping_add(Self::HexToInt_u16(*start.add(1)) << 8).wrapping_add(Self::HexToInt_u16(*start.add(2)) << 4).wrapping_add(Self::HexToInt_u16(*start.add(3))) as u16;
                    start = start.add(4);
                }
                _ => return false,
            }
            vector_u16::__Cr_push_back_T_7444b(output, c);
        }
        true
    }

    #[inline]
    pub unsafe fn ParseValue_u16_ptr(
        this: *mut Self,
        mut start: *const u16,
        end: *const u16,
        value_token_end: *mut *const u16,
        depth: i32,
    ) {
        if depth > kStackLimit {
            Self::HandleError(this, error::JSON_PARSER_STACK_LIMIT_EXCEEDED, start);
            return;
        }
        let mut token_start: *const u16 = std::ptr::null::<u16>();
        let mut token_end: *const u16 = std::ptr::null::<u16>();
        let mut token = Self::ParseToken_u16_ptr(start, end, &raw mut token_start, &raw mut token_end);
        match token {
            NoInput => {
                Self::HandleError(this, error::JSON_PARSER_NO_INPUT, token_start);
                return;
            }
            InvalidToken => {
                Self::HandleError(this, error::JSON_PARSER_INVALID_TOKEN, token_start);
                return;
            }
            NullToken => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleNull)((*this).handler_);
            }
            BoolTrue => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleBool)((*this).handler_, true);
            }
            BoolFalse => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleBool)((*this).handler_, false);
            }
            Number => {
                let mut value = 0.0f64;
                if !Self::CharsToDouble_u16_ptr(
                    this,
                    token_start,
                    rt::ptr_diff(token_end, token_start) as usize,
                    &raw mut value,
                ) {
                    Self::HandleError(this, error::JSON_PARSER_INVALID_NUMBER, token_start);
                    return;
                }
                if value >= i32::MIN as f64 && value <= i32::MAX as f64 && rt::f64_to_i32(value) as f64 == value {
                    ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleInt32)(
                        (*this).handler_,
                        rt::f64_to_i32(value),
                    );
                } else {
                    ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleDouble)(
                        (*this).handler_,
                        value,
                    );
                }
            }
            StringLiteral => {
                let mut value = vector_u16::new();
                let _value = rt::guard(&raw mut value);
                let ok = Self::DecodeString_u16_ptr(token_start.add(1), token_end.sub(1), &raw mut value);
                if !ok {
                    Self::HandleError(this, error::JSON_PARSER_INVALID_STRING, token_start);
                    return;
                }
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleString16)(
                    (*this).handler_,
                    __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(&raw mut value),
                );
            }
            ArrayBegin => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleArrayBegin)((*this).handler_);
                start = token_end;
                token = Self::ParseToken_u16_ptr(start, end, &raw mut token_start, &raw mut token_end);
                while token != ArrayEnd {
                    Self::ParseValue_u16_ptr(this, start, end, &raw mut token_end, depth.wrapping_add(1));
                    if (*this).error_ {
                        return;
                    }
                    // After a list value, we expect a comma or the end of the list.
                    start = token_end;
                    token = Self::ParseToken_u16_ptr(start, end, &raw mut token_start, &raw mut token_end);
                    if token == ListSeparator {
                        start = token_end;
                        token = Self::ParseToken_u16_ptr(start, end, &raw mut token_start, &raw mut token_end);
                        if token == ArrayEnd {
                            Self::HandleError(this, error::JSON_PARSER_UNEXPECTED_ARRAY_END, token_start);
                            return;
                        }
                    } else if token != ArrayEnd {
                        // Unexpected value after list value. Bail out.
                        Self::HandleError(this, error::JSON_PARSER_COMMA_OR_ARRAY_END_EXPECTED, token_start);
                        return;
                    }
                }
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleArrayEnd)((*this).handler_);
            }
            ObjectBegin => {
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleMapBegin)((*this).handler_);
                start = token_end;
                token = Self::ParseToken_u16_ptr(start, end, &raw mut token_start, &raw mut token_end);
                while token != ObjectEnd {
                    if token != StringLiteral {
                        Self::HandleError(this, error::JSON_PARSER_STRING_LITERAL_EXPECTED, token_start);
                        return;
                    }
                    let mut key = vector_u16::new();
                    let _key = rt::guard(&raw mut key);
                    if !Self::DecodeString_u16_ptr(token_start.add(1), token_end.sub(1), &raw mut key) {
                        Self::HandleError(this, error::JSON_PARSER_INVALID_STRING, token_start);
                        return;
                    }
                    ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleString16)(
                        (*this).handler_,
                        __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_465_12c53(&raw mut key),
                    );
                    start = token_end;
                    token = Self::ParseToken_u16_ptr(start, end, &raw mut token_start, &raw mut token_end);
                    if token != ObjectPairSeparator {
                        Self::HandleError(this, error::JSON_PARSER_COLON_EXPECTED, token_start);
                        return;
                    }
                    start = token_end;
                    Self::ParseValue_u16_ptr(this, start, end, &raw mut token_end, depth.wrapping_add(1));
                    if (*this).error_ {
                        return;
                    }
                    start = token_end;
                    // After a key/value pair, we expect a comma or the end of the
                    // object.
                    token = Self::ParseToken_u16_ptr(start, end, &raw mut token_start, &raw mut token_end);
                    if token == ListSeparator {
                        start = token_end;
                        token = Self::ParseToken_u16_ptr(start, end, &raw mut token_start, &raw mut token_end);
                        if token == ObjectEnd {
                            Self::HandleError(this, error::JSON_PARSER_UNEXPECTED_MAP_END, token_start);
                            return;
                        }
                    } else if token != ObjectEnd {
                        // Unexpected value after last object value. Bail out.
                        Self::HandleError(this, error::JSON_PARSER_COMMA_OR_MAP_END_EXPECTED, token_start);
                        return;
                    }
                }
                ((**((*this).handler_ as *const *const ParserHandler_vtable)).HandleMapEnd)((*this).handler_);
            }
            _ => {
                // We got a token that's not a value.
                Self::HandleError(this, error::JSON_PARSER_VALUE_EXPECTED, token_start);
                return;
            }
        }
        Self::SkipWhitespaceAndComments_u16_ptr(token_end, end, value_token_end);
    }
}

// =============================================================================
// json::ParseJSON - for receiving streaming parser events for JSON
// =============================================================================

pub unsafe fn ParseJSON(chars: __Cr_span_af3c9<u8, *const u8>, handler: *mut ParserHandler) {
    let mut parser = JsonParser::<u8>::new(handler);
    JsonParser::<u8>::Parse(&raw mut parser, chars.data(), chars.size());
}

pub unsafe fn ParseJSON_span_const_u16(chars: __Cr_span_af3c9<u16, *const u16>, handler: *mut ParserHandler) {
    let mut parser = JsonParser::<u16>::new(handler);
    JsonParser::<u16>::Parse_u16_ptr(&raw mut parser, chars.data(), chars.size());
}

/// =============================================================================
/// json::ConvertCBORToJSON, json::ConvertJSONToCBOR - for transcoding
/// =============================================================================
pub unsafe fn ConvertCBORToJSONTmpl_string(
    cbor: __Cr_span_af3c9<u8, *const u8>,
    json: *mut basic_string<i8>,
) -> Status {
    let mut status = Status::new();
    let mut json_writer = NewJSONEncoder(json, &raw mut status);
    let _json_writer = rt::guard(&raw mut json_writer);
    ParseCBOR(cbor, json_writer.get());
    status
}

pub unsafe fn ConvertCBORToJSONTmpl_vector_u8(
    cbor: __Cr_span_af3c9<u8, *const u8>,
    json: *mut vector_JsType,
) -> Status {
    let mut status = Status::new();
    let mut json_writer = NewJSONEncoder_vector_u8_ptr(json, &raw mut status);
    let _json_writer = rt::guard(&raw mut json_writer);
    ParseCBOR(cbor, json_writer.get());
    status
}

pub unsafe fn ConvertCBORToJSON_vector_u8_ptr(
    cbor: __Cr_span_af3c9<u8, *const u8>,
    json: *mut vector_JsType,
) -> Status {
    ConvertCBORToJSONTmpl_vector_u8(cbor, json)
}

// =============================================================================
// json::ConvertCBORToJSON, json::ConvertJSONToCBOR - for transcoding
// =============================================================================

pub unsafe fn ConvertCBORToJSON(cbor: __Cr_span_af3c9<u8, *const u8>, json: *mut basic_string<i8>) -> Status {
    ConvertCBORToJSONTmpl_string(cbor, json)
}

pub unsafe fn ConvertJSONToCBORTmpl_u8(json: __Cr_span_af3c9<u8, *const u8>, cbor: *mut vector_JsType) -> Status {
    let mut status = Status::new();
    let mut encoder = NewCBOREncoder(cbor, &raw mut status);
    let _encoder = rt::guard(&raw mut encoder);
    ParseJSON(json, encoder.get());
    status
}

pub unsafe fn ConvertJSONToCBORTmpl_u16(json: __Cr_span_af3c9<u16, *const u16>, cbor: *mut vector_JsType) -> Status {
    let mut status = Status::new();
    let mut encoder = NewCBOREncoder(cbor, &raw mut status);
    let _encoder = rt::guard(&raw mut encoder);
    ParseJSON_span_const_u16(json, encoder.get());
    status
}

pub unsafe fn ConvertJSONToCBOR(json: __Cr_span_af3c9<u8, *const u8>, cbor: *mut vector_JsType) -> Status {
    ConvertJSONToCBORTmpl_u8(json, cbor)
}

pub unsafe fn ConvertJSONToCBOR_span_const_u16(
    json: __Cr_span_af3c9<u16, *const u16>,
    cbor: *mut vector_JsType,
) -> Status {
    ConvertJSONToCBORTmpl_u16(json, cbor)
}
