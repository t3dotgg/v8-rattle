// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/json.cc, experimental/redline/base/json.h

use std::ptr;
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::copies::lib::mutex::scoped_lock;
use crate::imports::{fclose, fflush, fopen, fputc, fwrite};
use crate::lib::math::isfinite_f64;
use crate::lib::memory::allocator;
use crate::lib::mutex::mutex;
use crate::lib::string::{add_string_copy, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;

/// Builds a single flat JSON object. Values are emitted in insertion order.
/// Example:
///   JsonObject o;
///   o.Add("file", name).Add("edges", 42);
///   std::string line = o.ToString();  // {"file":"a.js","edges":42}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonObject {
    pub buffer: string,
}

impl JsonObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { buffer: string::new() } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).buffer); }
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
    pub unsafe fn new() -> Self { Self { mutex: mutex::new(), file: ptr::null_mut() } }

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
pub unsafe fn utf8_sequence_length(text: string_view, i: usize) -> usize {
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
pub unsafe fn json_quote(ret: *mut string, text: string_view) {
    *ret = string::new();
    let _out = rt::guard(ret);
    string::reserve(ret, text.size().wrapping_add(2));
    string::push_back(ret, b'"' as i8);
    let mut i: usize = 0;
    while i < text.size() {
        let c = *text.index(i) as u8;
        match c {
            b'"' => {
                string::add_assign_2(ret, c"\\\"".as_ptr());
            }
            b'\\' => {
                string::add_assign_2(ret, c"\\\\".as_ptr());
            }
            b'\n' => {
                string::add_assign_2(ret, c"\\n".as_ptr());
            }
            b'\r' => {
                string::add_assign_2(ret, c"\\r".as_ptr());
            }
            b'\t' => {
                string::add_assign_2(ret, c"\\t".as_ptr());
            }
            8 => {
                string::add_assign_2(ret, c"\\b".as_ptr());
            }
            12 => {
                string::add_assign_2(ret, c"\\f".as_ptr());
            }
            _ => {
                if c < 0x20 || c == 0x7f {
                    rt::local!(buffer, [i8; 8]);
                    rt::snprintf(buffer as *mut i8, rt::len(buffer), c"\\u%04x".as_ptr(), rt::va!(c as i32));
                    string::add_assign_2(ret, buffer as *const i8);
                } else if c < 0x80 {
                    string::push_back(ret, c as i8);
                } else {
                    let length = utf8_sequence_length(text, i);
                    if length > 0 {
                        string::append_string_view(ret, text.substr_i8(i, length));
                        i = i.wrapping_add(length - 1);
                    } else {
                        // Not UTF-8 (for example a lone surrogate from a string
                        // literal): the output must stay valid JSON text.
                        string::add_assign_2(ret, c"\\ufffd".as_ptr());
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    string::push_back(ret, b'"' as i8);
    core::mem::forget(_out);
}

/// Re-indents compact JSON for humans: one member per line, `indent` spaces
/// per level; arrays stay on one line. The input must be valid JSON.
pub unsafe fn json_pretty(ret: *mut string, json: string_view, indent: i32) {
    *ret = string::new();
    let _out = rt::guard(ret);
    string::reserve(ret, json.size().wrapping_mul(2));
    let mut depth: i32 = 0;
    let mut array_depth: i32 = 0; // > 0 while inside an array: stay on one line
    let mut in_string = false;
    let newline = {
        let depth = &raw const depth;
        move || {
            string::push_back(ret, b'\n' as i8);
            string::append_usize(ret, (*depth as usize).wrapping_mul(indent as usize), b' ' as i8);
        }
    };
    let mut i: usize = 0;
    while i < json.size() {
        'next: {
            let c = *json.index(i);
            if in_string {
                string::push_back(ret, c);
                if c == 92 && i.wrapping_add(1) < json.size() {
                    i += 1;
                    string::push_back(ret, *json.index(i)); // escaped character, including \"
                } else if c as u8 == b'"' {
                    in_string = false;
                }
                break 'next;
            }
            match c as u8 {
                b'"' => {
                    in_string = true;
                    string::push_back(ret, c);
                }
                b'{' => 'switch: {
                    string::push_back(ret, c);
                    if i.wrapping_add(1) < json.size() && *json.index(i.wrapping_add(1)) as u8 == b'}' {
                        i = i.wrapping_add(1);
                        string::push_back(ret, *json.index(i)); // empty object stays "{}"
                        break 'switch;
                    }
                    depth = depth.wrapping_add(1);
                    newline();
                }
                b'}' => {
                    depth = depth.wrapping_sub(1);
                    newline();
                    string::push_back(ret, c);
                }
                b'[' => {
                    array_depth = array_depth.wrapping_add(1);
                    string::push_back(ret, c);
                }
                b']' => {
                    array_depth = array_depth.wrapping_sub(1);
                    string::push_back(ret, c);
                }
                b',' => {
                    string::push_back(ret, c);
                    if array_depth > 0 {
                        string::push_back(ret, b' ' as i8);
                    } else {
                        newline();
                    }
                }
                b':' => {
                    string::add_assign_2(ret, c": ".as_ptr());
                }
                b' ' | b'\n' | b'\t' | b'\r' => {
                    // the compact form has none; drop any anyway
                }
                _ => {
                    string::push_back(ret, c);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_out);
}

impl JsonObject {
    pub unsafe fn append_key(this: *mut Self, key: string_view) {
        string::add_assign_2(
            &raw mut (*this).buffer,
            if string::empty(&raw const (*this).buffer) { rt::literal(b"{\0") } else { rt::literal(b",\0") }
                as *const i8,
        );
        {
            rt::temp!(t, string);
            json_quote(t.p(), key);
            string::add_assign(&raw mut (*this).buffer, t.live());
        }
        string::push_back(&raw mut (*this).buffer, b':' as i8);
    }

    pub unsafe fn add(this: *mut Self, key: string_view, value: string_view) -> *mut Self {
        Self::append_key(this, key);
        {
            rt::temp!(t, string);
            json_quote(t.p(), value);
            string::add_assign(&raw mut (*this).buffer, t.live());
        }
        this
    }

    pub unsafe fn add_str(this: *mut Self, key: string_view, value: *const i8) -> *mut Self {
        Self::add(this, key, string_view::from_value(value))
    }

    pub unsafe fn add_isize(this: *mut Self, key: string_view, value: isize) -> *mut Self {
        Self::append_key(this, key);
        {
            rt::temp!(t, string);
            string_printf(t.p(), c"%ld".as_ptr(), rt::va!(value));
            string::add_assign(&raw mut (*this).buffer, t.live());
        }
        this
    }

    pub unsafe fn add_usize(this: *mut Self, key: string_view, value: usize) -> *mut Self {
        Self::append_key(this, key);
        {
            rt::temp!(t, string);
            string_printf(t.p(), c"%lu".as_ptr(), rt::va!(value));
            string::add_assign(&raw mut (*this).buffer, t.live());
        }
        this
    }

    pub unsafe fn add_i32(this: *mut Self, key: string_view, value: i32) -> *mut Self {
        Self::add_isize(this, key, value as isize)
    }

    pub unsafe fn add_u32(this: *mut Self, key: string_view, value: u32) -> *mut Self {
        Self::add_usize(this, key, value as usize)
    }

    pub unsafe fn add_f64(this: *mut Self, key: string_view, value: f64) -> *mut Self {
        Self::append_key(this, key);
        if isfinite_f64(value) {
            {
                rt::temp!(t, string);
                string_printf(t.p(), c"%.6g".as_ptr(), rt::va!(value));
                string::add_assign(&raw mut (*this).buffer, t.live());
            }
        } else {
            string::add_assign_2(&raw mut (*this).buffer, c"null".as_ptr());
        }
        this
    }

    pub unsafe fn add_bool(this: *mut Self, key: string_view, value: bool) -> *mut Self {
        Self::append_key(this, key);
        string::add_assign_2(&raw mut (*this).buffer, if value { c"true".as_ptr() } else { c"false".as_ptr() });
        this
    }

    /// Adds an already serialized JSON value (array, object, ...).
    pub unsafe fn add_raw(this: *mut Self, key: string_view, json: string_view) -> *mut Self {
        Self::append_key(this, key);
        string::add_assign_string_view(&raw mut (*this).buffer, json);
        this
    }

    pub unsafe fn add_array(this: *mut Self, key: string_view, v: *const vector<u32, allocator<u32>>) -> *mut Self {
        Self::append_key(this, key);
        string::push_back(&raw mut (*this).buffer, b'[' as i8);
        let mut i: usize = 0;
        while i < vector::<u32, allocator<u32>>::size_u32(v) {
            if i > 0 {
                string::push_back(&raw mut (*this).buffer, b',' as i8);
            }
            {
                rt::temp!(t, string);
                string_printf(t.p(), c"%u".as_ptr(), rt::va!(*vector::<u32, allocator<u32>>::index_u32(v, i)));
                string::add_assign(&raw mut (*this).buffer, t.live());
            }
            i += 1;
        }
        string::push_back(&raw mut (*this).buffer, b']' as i8);
        this
    }

    pub unsafe fn add_array_string(
        this: *mut Self,
        key: string_view,
        v: *const vector<string, allocator<string>>,
    ) -> *mut Self {
        Self::append_key(this, key);
        string::push_back(&raw mut (*this).buffer, b'[' as i8);
        let mut i: usize = 0;
        while i < vector::<string, allocator<string>>::size_string(v) {
            if i > 0 {
                string::push_back(&raw mut (*this).buffer, b',' as i8);
            }
            {
                rt::temp!(t, string);
                json_quote(
                    t.p(),
                    string::to_basic_string_view(vector::<string, allocator<string>>::index_string(v, i)),
                );
                string::add_assign(&raw mut (*this).buffer, t.live());
            }
            i += 1;
        }
        string::push_back(&raw mut (*this).buffer, b']' as i8);
        this
    }

    pub unsafe fn to_string(ret: *mut string, this: *const Self) {
        if string::empty(&raw const (*this).buffer) {
            *ret = string::with_value(c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        add_string_copy(ret, &raw const (*this).buffer, c"}".as_ptr());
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
    pub unsafe fn open(this: *mut Self, path: *const string, truncate: bool) -> bool {
        rt::object!(guard = scoped_lock::construct(&raw mut (*this).mutex));
        if !(*this).file.is_null() {
            fclose((*this).file);
        }
        (*this).file = fopen(
            string::c_str_i8(path),
            if truncate { rt::literal(b"w\0") } else { rt::literal(b"a\0") } as *const i8,
        );
        if (*this).file.is_null() {
            redline_error!(c"jsonl".as_ptr(), c"Cannot open %s for writing".as_ptr(), string::c_str_i8(path));
            return false;
        }
        true
    }

    pub unsafe fn write(this: *mut Self, object: *const JsonObject) {
        {
            rt::temp!(t, string);
            JsonObject::to_string(t.p(), object);
            Self::write_line(this, string::to_basic_string_view(t.live()));
        }
    }

    pub unsafe fn write_line(this: *mut Self, json_line: string_view) {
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
