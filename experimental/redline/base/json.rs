// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/json.cc, experimental/redline/base/json.h

use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::imports::{fclose, fflush, fopen, fputc, fwrite};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::allocator;
use crate::lib::mutex::mutex;
use crate::lib::string::{CharTraitsI8, add_str_string, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{VectorStringAllocator, VectorU32Allocator};
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;

/// Builds a single flat JSON object. Values are emitted in insertion order.
/// Example:
///   JsonObject o;
///   o.Add("file", name).Add("edges", 42);
///   std::string line = o.ToString();  // {"file":"a.js","edges":42}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonObject {
    pub buffer: basic_string<i8>,
}

impl JsonObject {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { <basic_string<i8>>::construct(&raw mut (*this).buffer); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).buffer); }
}

impl rt::Destroy for JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonObject) { JsonObject::destroy(this) }
}

/// Appends one JSON object per line to a file ("JSON Lines"). Thread-safe.
/// Every redline command that produces data writes it through this class so
/// that runs can be compared and replayed from their event logs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonlWriter {
    pub mutex: mutex,
    pub file: *mut IOFILE,
}

impl JsonlWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { mutex: mutex::new(), file: std::ptr::null_mut::<IOFILE>() } }

    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { !(*this).file.is_null() }
}

impl rt::Destroy for JsonlWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonlWriter) { JsonlWriter::destroy(this) }
}

/// Length of the well-formed UTF-8 sequence of 2 to 4 bytes that starts at
/// text[i], or 0 if there is none (RFC 3629: no overlong forms, no
/// surrogates, nothing above U+10FFFF).
pub unsafe fn utf8_sequence_length(text: basic_string_view<i8, CharTraitsI8>, i: usize) -> usize {
    let lead = *text.index(i) as u8 as u32;
    let mut low: u32 = 0x80; // range of the second byte
    let mut high: u32 = 0xbf;
    let length: usize;
    if lead >= 0xc2 && lead <= 0xdf {
        length = 2;
    } else if lead >= 0xe0 && lead <= 0xef {
        length = 3;
        low = if lead == 0xe0 { 0xa0i32 } else { 0x80i32 } as u32;
        high = if lead == 0xed { 0x9fi32 } else { 0xbfi32 } as u32;
    } else if lead >= 0xf0 && lead <= 0xf4 {
        length = 4;
        low = if lead == 0xf0 { 0x90i32 } else { 0x80i32 } as u32;
        high = if lead == 0xf4 { 0x8fi32 } else { 0xbfi32 } as u32;
    } else {
        return 0;
    }
    if i.wrapping_add(length) > text.size() {
        return 0;
    }
    for k in 1..length {
        let c = *text.index(i.wrapping_add(k)) as u8 as u32;
        if c < if k == 1 { low } else { 0x80 } || c > if k == 1 { high } else { 0xbf } {
            return 0;
        }
    }
    length
}

/// Escapes `text` as the contents of a JSON string literal (quotes included).
pub unsafe fn json_quote(ret: *mut basic_string<i8>, text: basic_string_view<i8, CharTraitsI8>) {
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::reserve(ret, text.size().wrapping_add(2));
    <basic_string<i8>>::push_back(ret, b'"' as i8);
    let mut i: usize = 0;
    while i < text.size() {
        let c = *text.index(i) as u8;
        match c {
            b'"' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\\"".as_ptr());
            }
            b'\\' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\\\".as_ptr());
            }
            b'\n' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\n".as_ptr());
            }
            b'\r' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\r".as_ptr());
            }
            b'\t' => {
                <basic_string<i8>>::add_assign_2(ret, c"\\t".as_ptr());
            }
            8 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\b".as_ptr());
            }
            12 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\f".as_ptr());
            }
            _ => {
                if c < 0x20 || c == 0x7f {
                    rt::local!(buffer, [i8; 8]);
                    rt::snprintf(buffer as *mut i8, size_of::<[i8; 8]>(), c"\\u%04x".as_ptr(), rt::va!(c as i32));
                    <basic_string<i8>>::add_assign_2(ret, buffer as *const i8);
                } else if c < 0x80 {
                    <basic_string<i8>>::push_back(ret, c as i8);
                } else {
                    let length = utf8_sequence_length(text, i);
                    if length > 0 {
                        <basic_string<i8>>::append_string_view(ret, text.substr_i8(i, length));
                        i = i.wrapping_add(length - 1);
                    } else {
                        // Not UTF-8 (for example a lone surrogate from a string
                        // literal): the output must stay valid JSON text.
                        <basic_string<i8>>::add_assign_2(ret, c"\\ufffd".as_ptr());
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    <basic_string<i8>>::push_back(ret, b'"' as i8);
    core::mem::forget(_out);
}

/// Re-indents compact JSON for humans: one member per line, `indent` spaces
/// per level; arrays stay on one line. The input must be valid JSON.
pub unsafe fn json_pretty(ret: *mut basic_string<i8>, json: basic_string_view<i8, CharTraitsI8>, mut indent: i32) {
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::reserve(ret, json.size().wrapping_mul(2));
    let mut depth: i32 = 0;
    let mut array_depth: i32 = 0; // > 0 while inside an array: stay on one line
    let mut in_string = false;
    let newline = JsonPrettyClosure { out: ret, depth: &raw mut depth, indent: &raw mut indent };
    let mut i: usize = 0;
    while i < json.size() {
        'next: {
            let c = *json.index(i);
            if in_string {
                <basic_string<i8>>::push_back(ret, c);
                if c == 92 && i.wrapping_add(1) < json.size() {
                    i += 1;
                    <basic_string<i8>>::push_back(ret, *json.index(i)); // escaped character, including \"
                } else if c as u8 == b'"' {
                    in_string = false;
                }
                break 'next;
            }
            match c as u8 {
                b'"' => {
                    in_string = true;
                    <basic_string<i8>>::push_back(ret, c);
                }
                b'{' => 'switch: {
                    <basic_string<i8>>::push_back(ret, c);
                    if i.wrapping_add(1) < json.size() && *json.index(i.wrapping_add(1)) as u8 == b'}' {
                        i = i.wrapping_add(1);
                        <basic_string<i8>>::push_back(ret, *json.index(i)); // empty object stays "{}"
                        break 'switch;
                    }
                    depth = depth.wrapping_add(1);
                    JsonPrettyClosure::call(&raw const newline);
                }
                b'}' => {
                    depth = depth.wrapping_sub(1);
                    JsonPrettyClosure::call(&raw const newline);
                    <basic_string<i8>>::push_back(ret, c);
                }
                b'[' => {
                    array_depth = array_depth.wrapping_add(1);
                    <basic_string<i8>>::push_back(ret, c);
                }
                b']' => {
                    array_depth = array_depth.wrapping_sub(1);
                    <basic_string<i8>>::push_back(ret, c);
                }
                b',' => {
                    <basic_string<i8>>::push_back(ret, c);
                    if array_depth > 0 {
                        <basic_string<i8>>::push_back(ret, b' ' as i8);
                    } else {
                        JsonPrettyClosure::call(&raw const newline);
                    }
                }
                b':' => {
                    <basic_string<i8>>::add_assign_2(ret, c": ".as_ptr());
                }
                b' ' | b'\n' | b'\t' | b'\r' => {
                    // the compact form has none; drop any anyway
                }
                _ => {
                    <basic_string<i8>>::push_back(ret, c);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_out);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonPrettyClosure {
    pub out: *mut basic_string<i8>,
    pub depth: *mut i32,
    pub indent: *mut i32,
}

impl JsonPrettyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        <basic_string<i8>>::push_back((*this).out, b'\n' as i8);
        <basic_string<i8>>::append_usize(
            (*this).out,
            (*(*this).depth as usize).wrapping_mul(*(*this).indent as usize),
            b' ' as i8,
        );
    }
}

impl JsonObject {
    pub unsafe fn append_key(this: *mut Self, key: basic_string_view<i8, CharTraitsI8>) {
        <basic_string<i8>>::add_assign_2(
            &raw mut (*this).buffer,
            if <basic_string<i8>>::empty(&raw const (*this).buffer) { rt::literal(b"{\0") } else { rt::literal(b",\0") }
                as *const i8,
        );
        {
            rt::temp!(t, basic_string<i8>);
            json_quote(t.p(), key);
            <basic_string<i8>>::add_assign(&raw mut (*this).buffer, t.live());
        }
        <basic_string<i8>>::push_back(&raw mut (*this).buffer, b':' as i8);
    }

    pub unsafe fn add(
        this: *mut Self,
        key: basic_string_view<i8, CharTraitsI8>,
        value: basic_string_view<i8, CharTraitsI8>,
    ) -> *mut Self {
        Self::append_key(this, key);
        {
            rt::temp!(t, basic_string<i8>);
            json_quote(t.p(), value);
            <basic_string<i8>>::add_assign(&raw mut (*this).buffer, t.live());
        }
        this
    }

    pub unsafe fn add_str(this: *mut Self, key: basic_string_view<i8, CharTraitsI8>, value: *const i8) -> *mut Self {
        Self::add(this, key, basic_string_view::<i8, CharTraitsI8>::from_s(value))
    }

    pub unsafe fn add_isize(this: *mut Self, key: basic_string_view<i8, CharTraitsI8>, value: isize) -> *mut Self {
        Self::append_key(this, key);
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(t.p(), c"%ld".as_ptr(), rt::va!(value));
            <basic_string<i8>>::add_assign(&raw mut (*this).buffer, t.live());
        }
        this
    }

    pub unsafe fn add_usize(this: *mut Self, key: basic_string_view<i8, CharTraitsI8>, value: usize) -> *mut Self {
        Self::append_key(this, key);
        {
            rt::temp!(t, basic_string<i8>);
            string_printf(t.p(), c"%lu".as_ptr(), rt::va!(value));
            <basic_string<i8>>::add_assign(&raw mut (*this).buffer, t.live());
        }
        this
    }

    pub unsafe fn add_i32(this: *mut Self, key: basic_string_view<i8, CharTraitsI8>, value: i32) -> *mut Self {
        Self::add_isize(this, key, value as isize)
    }

    pub unsafe fn add_u32(this: *mut Self, key: basic_string_view<i8, CharTraitsI8>, value: u32) -> *mut Self {
        Self::add_usize(this, key, value as usize)
    }

    pub unsafe fn add_f64(this: *mut Self, key: basic_string_view<i8, CharTraitsI8>, value: f64) -> *mut Self {
        Self::append_key(this, key);
        if isfinite_f64(value) {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"%.6g".as_ptr(), rt::va!(value));
                <basic_string<i8>>::add_assign(&raw mut (*this).buffer, t.live());
            }
        } else {
            <basic_string<i8>>::add_assign_2(&raw mut (*this).buffer, c"null".as_ptr());
        }
        this
    }

    pub unsafe fn add_bool(this: *mut Self, key: basic_string_view<i8, CharTraitsI8>, value: bool) -> *mut Self {
        Self::append_key(this, key);
        <basic_string<i8>>::add_assign_2(
            &raw mut (*this).buffer,
            if value { c"true".as_ptr() } else { c"false".as_ptr() },
        );
        this
    }

    /// Adds an already serialized JSON value (array, object, ...).
    pub unsafe fn add_raw(
        this: *mut Self,
        key: basic_string_view<i8, CharTraitsI8>,
        json: basic_string_view<i8, CharTraitsI8>,
    ) -> *mut Self {
        Self::append_key(this, key);
        <basic_string<i8>>::add_assign_string_view(&raw mut (*this).buffer, json);
        this
    }

    pub unsafe fn add_array(
        this: *mut Self,
        key: basic_string_view<i8, CharTraitsI8>,
        v: *const VectorU32Allocator,
    ) -> *mut Self {
        Self::append_key(this, key);
        <basic_string<i8>>::push_back(&raw mut (*this).buffer, b'[' as i8);
        let mut i: usize = 0;
        while i < VectorU32Allocator::size(v) {
            if i > 0 {
                <basic_string<i8>>::push_back(&raw mut (*this).buffer, b',' as i8);
            }
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"%u".as_ptr(), rt::va!(*VectorU32Allocator::index_const(v, i)));
                <basic_string<i8>>::add_assign(&raw mut (*this).buffer, t.live());
            }
            i += 1;
        }
        <basic_string<i8>>::push_back(&raw mut (*this).buffer, b']' as i8);
        this
    }

    pub unsafe fn add_array_string(
        this: *mut Self,
        key: basic_string_view<i8, CharTraitsI8>,
        v: *const VectorStringAllocator,
    ) -> *mut Self {
        Self::append_key(this, key);
        <basic_string<i8>>::push_back(&raw mut (*this).buffer, b'[' as i8);
        let mut i: usize = 0;
        while i < VectorStringAllocator::size(v) {
            if i > 0 {
                <basic_string<i8>>::push_back(&raw mut (*this).buffer, b',' as i8);
            }
            {
                rt::temp!(t, basic_string<i8>);
                json_quote(t.p(), <basic_string<i8>>::to_string_view(VectorStringAllocator::index_const(v, i)));
                <basic_string<i8>>::add_assign(&raw mut (*this).buffer, t.live());
            }
            i += 1;
        }
        <basic_string<i8>>::push_back(&raw mut (*this).buffer, b']' as i8);
        this
    }

    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        if <basic_string<i8>>::empty(&raw const (*this).buffer) {
            <basic_string<i8>>::construct_with_s(ret, c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        add_str_string(ret, &raw const (*this).buffer, c"}".as_ptr());
    }
}

impl JsonlWriter {
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).file.is_null() {
            fclose((*this).file);
        }
    }

    /// Opens `path` for appending (or truncating when `truncate` is set).
    /// Returns false and leaves the writer disabled on failure.
    pub unsafe fn open(this: *mut Self, path: *const basic_string<i8>, truncate: bool) -> bool {
        rt::object!(guard = scoped_lock::construct(&raw mut (*this).mutex));
        if !(*this).file.is_null() {
            fclose((*this).file);
        }
        (*this).file = fopen(
            <basic_string<i8>>::c_str(path),
            if truncate { rt::literal(b"w\0") } else { rt::literal(b"a\0") } as *const i8,
        );
        if (*this).file.is_null() {
            redline_error!(c"jsonl".as_ptr(), c"Cannot open %s for writing".as_ptr(), <basic_string<i8>>::c_str(path));
            return false;
        }
        true
    }

    pub unsafe fn write(this: *mut Self, object: *const JsonObject) {
        {
            rt::temp!(t, basic_string<i8>);
            JsonObject::to_string(t.p(), object);
            Self::write_line(this, <basic_string<i8>>::to_string_view(t.live()));
        }
    }

    pub unsafe fn write_line(this: *mut Self, json_line: basic_string_view<i8, CharTraitsI8>) {
        rt::object!(guard = scoped_lock::construct(&raw mut (*this).mutex));
        if (*this).file.is_null() {
            return;
        }
        fwrite(json_line.data() as *const rt::c_void, 1, json_line.size(), (*this).file);
        fputc(b'\n' as i32, (*this).file);
    }

    pub unsafe fn flush(this: *mut Self) {
        rt::object!(guard = scoped_lock::construct(&raw mut (*this).mutex));
        if !(*this).file.is_null() {
            fflush((*this).file);
        }
    }
}
