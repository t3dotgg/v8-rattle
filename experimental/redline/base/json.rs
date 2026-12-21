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
use crate::lib::string::{add_string_copy, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn destroy(&self) { self.buffer.destroy(); }
}

impl rt::Destroy for JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonObject) { JsonObject::destroy(&*this) }
}

/// Appends one JSON object per line to a file ("JSON Lines"). Thread-safe.
/// Every redline command that produces data writes it through this class so
/// that runs can be compared and replayed from their event logs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonlWriter {
    pub mutex: mutex,
    pub file: Ptr<IOFILE>,
}

impl JsonlWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { mutex: mutex::new(), file: Ptr::null() } }

    #[inline]
    pub unsafe fn is_open(&self) -> bool { !self.file.is_null() }
}

impl rt::Destroy for JsonlWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonlWriter) { JsonlWriter::destroy(&*this) }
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
pub unsafe fn json_quote(ret: Ptr<string>, text: string_view) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    ret.reserve(text.size().wrapping_add(2));
    ret.push_back(b'"' as i8);
    let mut i: usize = 0;
    while i < text.size() {
        let c = *text.index(i) as u8;
        match c {
            b'"' => {
                ret.add_assign_2(c"\\\"".p());
            }
            b'\\' => {
                ret.add_assign_2(c"\\\\".p());
            }
            b'\n' => {
                ret.add_assign_2(c"\\n".p());
            }
            b'\r' => {
                ret.add_assign_2(c"\\r".p());
            }
            b'\t' => {
                ret.add_assign_2(c"\\t".p());
            }
            8 => {
                ret.add_assign_2(c"\\b".p());
            }
            12 => {
                ret.add_assign_2(c"\\f".p());
            }
            _ => {
                if c < 0x20 || c == 0x7f {
                    rt::local!(buffer, [i8; 8]);
                    rt::snprintf(buffer.cast::<i8>(), rt::len(buffer), c"\\u%04x".p(), rt::va!(c as i32));
                    ret.add_assign_2(buffer.cast());
                } else if c < 0x80 {
                    ret.push_back(c as i8);
                } else {
                    let length = utf8_sequence_length(text, i);
                    if length > 0 {
                        ret.append_string_view(text.substr_i8(i, length));
                        i = i.wrapping_add(length - 1);
                    } else {
                        // Not UTF-8 (for example a lone surrogate from a string
                        // literal): the output must stay valid JSON text.
                        ret.add_assign_2(c"\\ufffd".p());
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    ret.push_back(b'"' as i8);
    core::mem::forget(_out);
}

/// Re-indents compact JSON for humans: one member per line, `indent` spaces
/// per level; arrays stay on one line. The input must be valid JSON.
pub unsafe fn json_pretty(ret: Ptr<string>, json: string_view, indent: i32) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    ret.reserve(json.size().wrapping_mul(2));
    let mut depth: i32 = 0;
    let mut array_depth: i32 = 0; // > 0 while inside an array: stay on one line
    let mut in_string = false;
    let newline = {
        let depth = depth.p();
        move || {
            ret.push_back(b'\n' as i8);
            ret.append_usize((*depth as usize).wrapping_mul(indent as usize), b' ' as i8);
        }
    };
    let mut i: usize = 0;
    while i < json.size() {
        'next: {
            let c = *json.index(i);
            if in_string {
                ret.push_back(c);
                if c == 92 && i.wrapping_add(1) < json.size() {
                    i += 1;
                    ret.push_back(*json.index(i)); // escaped character, including \"
                } else if c as u8 == b'"' {
                    in_string = false;
                }
                break 'next;
            }
            match c as u8 {
                b'"' => {
                    in_string = true;
                    ret.push_back(c);
                }
                b'{' => 'switch: {
                    ret.push_back(c);
                    if i.wrapping_add(1) < json.size() && *json.index(i.wrapping_add(1)) as u8 == b'}' {
                        i = i.wrapping_add(1);
                        ret.push_back(*json.index(i)); // empty object stays "{}"
                        break 'switch;
                    }
                    depth = depth.wrapping_add(1);
                    newline();
                }
                b'}' => {
                    depth = depth.wrapping_sub(1);
                    newline();
                    ret.push_back(c);
                }
                b'[' => {
                    array_depth = array_depth.wrapping_add(1);
                    ret.push_back(c);
                }
                b']' => {
                    array_depth = array_depth.wrapping_sub(1);
                    ret.push_back(c);
                }
                b',' => {
                    ret.push_back(c);
                    if array_depth > 0 {
                        ret.push_back(b' ' as i8);
                    } else {
                        newline();
                    }
                }
                b':' => {
                    ret.add_assign_2(c": ".p());
                }
                b' ' | b'\n' | b'\t' | b'\r' => {
                    // the compact form has none; drop any anyway
                }
                _ => {
                    ret.push_back(c);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    core::mem::forget(_out);
}

impl JsonObject {
    pub unsafe fn append_key(&self, key: string_view) {
        self.buffer.add_assign_2(
            (if self.buffer.empty() { Ptr::new(rt::literal(b"{\0")) } else { Ptr::new(rt::literal(b",\0")) }).cast(),
        );
        {
            rt::object!(string, t = json_quote(key));
            self.buffer.add_assign(t);
        }
        self.buffer.push_back(b':' as i8);
    }

    pub unsafe fn add(&self, key: string_view, value: string_view) -> Ptr<Self> {
        self.append_key(key);
        {
            rt::object!(string, t = json_quote(value));
            self.buffer.add_assign(t);
        }
        self.p()
    }

    pub unsafe fn add_str(&self, key: string_view, value: Ptr<i8>) -> Ptr<Self> {
        self.add(key, string_view::from_value(value))
    }

    pub unsafe fn add_isize(&self, key: string_view, value: isize) -> Ptr<Self> {
        self.append_key(key);
        {
            rt::object!(string, t = string_printf(c"%ld".p(), rt::va!(value)));
            self.buffer.add_assign(t);
        }
        self.p()
    }

    pub unsafe fn add_usize(&self, key: string_view, value: usize) -> Ptr<Self> {
        self.append_key(key);
        {
            rt::object!(string, t = string_printf(c"%lu".p(), rt::va!(value)));
            self.buffer.add_assign(t);
        }
        self.p()
    }

    pub unsafe fn add_i32(&self, key: string_view, value: i32) -> Ptr<Self> { self.add_isize(key, value as isize) }

    pub unsafe fn add_u32(&self, key: string_view, value: u32) -> Ptr<Self> { self.add_usize(key, value as usize) }

    pub unsafe fn add_f64(&self, key: string_view, value: f64) -> Ptr<Self> {
        self.append_key(key);
        if isfinite_f64(value) {
            rt::object!(string, t = string_printf(c"%.6g".p(), rt::va!(value)));
            self.buffer.add_assign(t);
        } else {
            self.buffer.add_assign_2(c"null".p());
        }
        self.p()
    }

    pub unsafe fn add_bool(&self, key: string_view, value: bool) -> Ptr<Self> {
        self.append_key(key);
        self.buffer.add_assign_2(if value { c"true".p() } else { c"false".p() });
        self.p()
    }

    /// Adds an already serialized JSON value (array, object, ...).
    pub unsafe fn add_raw(&self, key: string_view, json: string_view) -> Ptr<Self> {
        self.append_key(key);
        self.buffer.add_assign_string_view(json);
        self.p()
    }

    pub unsafe fn add_array(&self, key: string_view, v: Ptr<vector<u32, allocator<u32>>>) -> Ptr<Self> {
        self.append_key(key);
        self.buffer.push_back(b'[' as i8);
        let mut i: usize = 0;
        while i < v.size() {
            {
                if i > 0 {
                    self.buffer.push_back(b',' as i8);
                }
                rt::object!(string, t = string_printf(c"%u".p(), rt::va!(*v.index(i))));
                self.buffer.add_assign(t);
            }
            i += 1;
        }
        self.buffer.push_back(b']' as i8);
        self.p()
    }

    pub unsafe fn add_array_string(&self, key: string_view, v: Ptr<vector<string, allocator<string>>>) -> Ptr<Self> {
        self.append_key(key);
        self.buffer.push_back(b'[' as i8);
        let mut i: usize = 0;
        while i < v.size() {
            {
                if i > 0 {
                    self.buffer.push_back(b',' as i8);
                }
                rt::object!(string, t = json_quote(v.index(i).to_basic_string_view()));
                self.buffer.add_assign(t);
            }
            i += 1;
        }
        self.buffer.push_back(b']' as i8);
        self.p()
    }

    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        if self.buffer.empty() {
            *ret.m() = string::with_value(c"{}".p(), rt::zeroed!(allocator<i8>));
            return;
        }
        add_string_copy(ret, self.buffer.p(), c"}".p());
    }
}

impl JsonlWriter {
    pub unsafe fn destroy(&self) {
        if !self.file.is_null() {
            fclose(self.file.raw());
        }
    }

    /// Opens `path` for appending (or truncating when `truncate` is set).
    /// Returns false and leaves the writer disabled on failure.
    pub unsafe fn open(&self, path: Ptr<string>, truncate: bool) -> bool {
        rt::object!(guard = scoped_lock::construct(self.mutex.p()));
        if !self.file.is_null() {
            fclose(self.file.raw());
        }
        self.m().file = Ptr::new(fopen(
            path.c_str().raw(),
            (if truncate { Ptr::new(rt::literal(b"w\0")) } else { Ptr::new(rt::literal(b"a\0")) }).raw() as *const i8,
        ));
        if self.file.is_null() {
            redline_error!(c"jsonl".p(), c"Cannot open %s for writing".p(), path.c_str());
            return false;
        }
        true
    }

    pub unsafe fn write(&self, object: Ptr<JsonObject>) {
        rt::object!(string, t = object.to_string());
        self.write_line(t.to_basic_string_view());
    }

    pub unsafe fn write_line(&self, json_line: string_view) {
        rt::object!(guard = scoped_lock::construct(self.mutex.p()));
        if self.file.is_null() {
            return;
        }
        fwrite(json_line.data().raw() as *const rt::c_void, 1, json_line.size(), self.file.raw());
        fputc(b'\n' as i32, self.file.raw());
    }

    pub unsafe fn flush(&self) {
        rt::object!(guard = scoped_lock::construct(self.mutex.p()));
        if !self.file.is_null() {
            fflush(self.file.raw());
        }
    }
}
