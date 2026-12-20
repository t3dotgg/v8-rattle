// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/json.cc, experimental/redline/base/json.h

use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::imports::{fclose, fflush, fopen, fputc, fwrite};
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_BigO, vector_string};
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;

/// Length of the well-formed UTF-8 sequence of 2 to 4 bytes that starts at
/// text[i], or 0 if there is none (RFC 3629: no overlong forms, no
/// surrogates, nothing above U+10FFFF).
pub unsafe fn Utf8SequenceLength(text: basic_string_view<i8, char_traits_i8>, i: usize) -> usize {
    let lead = *text.op_index(i) as u8 as u32;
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
        let c = *text.op_index(i.wrapping_add(k)) as u8 as u32;
        if c < if k == 1 { low } else { 0x80 } || c > if k == 1 { high } else { 0xbf } {
            return 0;
        }
    }
    length
}

/// Escapes `text` as the contents of a JSON string literal (quotes included).
pub unsafe fn JsonQuote(ret: *mut basic_string<i8>, text: basic_string_view<i8, char_traits_i8>) {
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(ret, text.size().wrapping_add(2));
    <basic_string<i8>>::push_back(ret, b'"' as i8);
    let mut i: usize = 0;
    while i < text.size() {
        let c = *text.op_index(i) as u8;
        match c {
            b'"' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\\"".as_ptr());
            }
            b'\\' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\\\".as_ptr());
            }
            b'\n' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\n".as_ptr());
            }
            b'\r' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\r".as_ptr());
            }
            b'\t' => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\t".as_ptr());
            }
            8 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\b".as_ptr());
            }
            12 => {
                <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\f".as_ptr());
            }
            _ => {
                if c < 0x20 || c == 0x7f {
                    rt::local!(buffer, [i8; 8]);
                    rt::snprintf(buffer as *mut i8, size_of::<[i8; 8]>(), c"\\u%04x".as_ptr(), rt::va!(c as i32));
                    <basic_string<i8>>::op_add_assign_i8_ptr(ret, buffer as *const i8);
                } else if c < 0x80 {
                    <basic_string<i8>>::push_back(ret, c as i8);
                } else {
                    let length = Utf8SequenceLength(text, i);
                    if length > 0 {
                        <basic_string<i8>>::append_string_view_0(
                            ret,
                            text.__Cr_substr_usize_usize_const_620df(i, length),
                        );
                        i = i.wrapping_add(length.wrapping_sub(1));
                    } else {
                        // Not UTF-8 (for example a lone surrogate from a string
                        // literal): the output must stay valid JSON text.
                        <basic_string<i8>>::op_add_assign_i8_ptr(ret, c"\\ufffd".as_ptr());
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
pub unsafe fn JsonPretty(ret: *mut basic_string<i8>, json: basic_string_view<i8, char_traits_i8>, mut indent: i32) {
    <basic_string<i8>>::ctor(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::__Cr_reserve_usize_7eeac(ret, json.size().wrapping_mul(2));
    let mut depth: i32 = 0;
    let mut array_depth: i32 = 0; // > 0 while inside an array: stay on one line
    let mut in_string = false;
    let newline = JsonPretty_Lambda { out: ret, depth: &raw mut depth, indent: &raw mut indent };
    let mut i: usize = 0;
    while i < json.size() {
        'next: {
            let c = *json.op_index(i);
            if in_string {
                <basic_string<i8>>::push_back(ret, c);
                if c == 92 && i.wrapping_add(1) < json.size() {
                    i = i.wrapping_add(1);
                    <basic_string<i8>>::push_back(ret, *json.op_index(i)); // escaped character, including \"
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
                    if i.wrapping_add(1) < json.size() && *json.op_index(i.wrapping_add(1)) as u8 == b'}' {
                        i = i.wrapping_add(1);
                        <basic_string<i8>>::push_back(ret, *json.op_index(i)); // empty object stays "{}"
                        break 'switch;
                    }
                    depth = depth.wrapping_add(1);
                    JsonPretty_Lambda::call(&raw const newline);
                }
                b'}' => {
                    depth = depth.wrapping_sub(1);
                    JsonPretty_Lambda::call(&raw const newline);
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
                        JsonPretty_Lambda::call(&raw const newline);
                    }
                }
                b':' => {
                    <basic_string<i8>>::op_add_assign_i8_ptr(ret, c": ".as_ptr());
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
pub struct JsonPretty_Lambda {
    pub out: *mut basic_string<i8>,
    pub depth: *mut i32,
    pub indent: *mut i32,
}

impl JsonPretty_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        <basic_string<i8>>::push_back((*this).out, b'\n' as i8);
        <basic_string<i8>>::append_usize_i8(
            (*this).out,
            (*(*this).depth as usize).wrapping_mul(*(*this).indent as usize),
            b' ' as i8,
        );
    }
}

impl JsonObject {
    pub unsafe fn AppendKey(this: *mut Self, key: basic_string_view<i8, char_traits_i8>) {
        <basic_string<i8>>::op_add_assign_i8_ptr(
            &raw mut (*this).buffer_,
            if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).buffer_) {
                c"{".as_ptr() as *const [i8; 2]
            } else {
                c",".as_ptr() as *const [i8; 2]
            } as *const i8,
        );
        {
            rt::temp!(t_1, basic_string<i8>);
            JsonQuote(t_1.p(), key);
            <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live());
        }
        <basic_string<i8>>::push_back(&raw mut (*this).buffer_, b':' as i8);
    }

    pub unsafe fn Add_string_view(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
        value: basic_string_view<i8, char_traits_i8>,
    ) -> *mut Self {
        Self::AppendKey(this, key);
        {
            rt::temp!(t_1, basic_string<i8>);
            JsonQuote(t_1.p(), value);
            <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live());
        }
        this
    }

    pub unsafe fn Add_i8_ptr(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
        value: *const i8,
    ) -> *mut Self {
        Self::Add_string_view(this, key, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(value))
    }

    pub unsafe fn Add_isize(this: *mut Self, key: basic_string_view<i8, char_traits_i8>, value: isize) -> *mut Self {
        Self::AppendKey(this, key);
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(t_1.p(), c"%ld".as_ptr(), rt::va!(value));
            <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live());
        }
        this
    }

    pub unsafe fn Add_usize(this: *mut Self, key: basic_string_view<i8, char_traits_i8>, value: usize) -> *mut Self {
        Self::AppendKey(this, key);
        {
            rt::temp!(t_1, basic_string<i8>);
            StringPrintf(t_1.p(), c"%lu".as_ptr(), rt::va!(value));
            <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live());
        }
        this
    }

    pub unsafe fn Add_i32(this: *mut Self, key: basic_string_view<i8, char_traits_i8>, value: i32) -> *mut Self {
        Self::Add_isize(this, key, value as isize)
    }

    pub unsafe fn Add_u32(this: *mut Self, key: basic_string_view<i8, char_traits_i8>, value: u32) -> *mut Self {
        Self::Add_usize(this, key, value as usize)
    }

    pub unsafe fn Add(this: *mut Self, key: basic_string_view<i8, char_traits_i8>, value: f64) -> *mut Self {
        Self::AppendKey(this, key);
        if isfinite_f64(value) {
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(t_1.p(), c"%.6g".as_ptr(), rt::va!(value));
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live());
            }
        } else {
            <basic_string<i8>>::op_add_assign_i8_ptr(&raw mut (*this).buffer_, c"null".as_ptr());
        }
        this
    }

    pub unsafe fn Add_bool(this: *mut Self, key: basic_string_view<i8, char_traits_i8>, value: bool) -> *mut Self {
        Self::AppendKey(this, key);
        <basic_string<i8>>::op_add_assign_i8_ptr(
            &raw mut (*this).buffer_,
            if value { c"true".as_ptr() } else { c"false".as_ptr() },
        );
        this
    }

    /// Adds an already serialized JSON value (array, object, ...).
    pub unsafe fn AddRaw(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
        json: basic_string_view<i8, char_traits_i8>,
    ) -> *mut Self {
        Self::AppendKey(this, key);
        <basic_string<i8>>::op_add_assign_string_view_0(&raw mut (*this).buffer_, json);
        this
    }

    pub unsafe fn AddArray(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
        v: *const vector_BigO,
    ) -> *mut Self {
        Self::AppendKey(this, key);
        <basic_string<i8>>::push_back(&raw mut (*this).buffer_, b'[' as i8);
        let mut i: usize = 0;
        while i < vector_BigO::size(v) {
            if i > 0 {
                <basic_string<i8>>::push_back(&raw mut (*this).buffer_, b',' as i8);
            }
            {
                rt::temp!(t_1, basic_string<i8>);
                StringPrintf(t_1.p(), c"%u".as_ptr(), rt::va!(*vector_BigO::op_index_const(v, i)));
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live());
            }
            i = i.wrapping_add(1);
        }
        <basic_string<i8>>::push_back(&raw mut (*this).buffer_, b']' as i8);
        this
    }

    pub unsafe fn AddArray_vector_string_ref(
        this: *mut Self,
        key: basic_string_view<i8, char_traits_i8>,
        v: *const vector_string,
    ) -> *mut Self {
        Self::AppendKey(this, key);
        <basic_string<i8>>::push_back(&raw mut (*this).buffer_, b'[' as i8);
        let mut i: usize = 0;
        while i < vector_string::size(v) {
            if i > 0 {
                <basic_string<i8>>::push_back(&raw mut (*this).buffer_, b',' as i8);
            }
            {
                rt::temp!(t_1, basic_string<i8>);
                JsonQuote(t_1.p(), <basic_string<i8>>::to_string_view(vector_string::op_index_const(v, i)));
                <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live());
            }
            i = i.wrapping_add(1);
        }
        <basic_string<i8>>::push_back(&raw mut (*this).buffer_, b']' as i8);
        this
    }

    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self) {
        if <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).buffer_) {
            <basic_string<i8>>::ctor_0(ret, c"{}".as_ptr(), rt::zeroed!(allocator<i8>));
            return;
        }
        op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(ret, &raw const (*this).buffer_, c"}".as_ptr());
    }
}

impl JsonlWriter {
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).file_.is_null() {
            fclose((*this).file_);
        }
    }

    /// Opens `path` for appending (or truncating when `truncate` is set).
    /// Returns false and leaves the writer disabled on failure.
    pub unsafe fn Open(this: *mut Self, path: *const basic_string<i8>, truncate: bool) -> bool {
        rt::local!(guard, scoped_lock_mutex);
        scoped_lock_mutex::ctor(guard, &raw mut (*this).mutex_);
        let _guard = rt::guard(guard);
        if !(*this).file_.is_null() {
            fclose((*this).file_);
        }
        (*this).file_ = fopen(
            <basic_string<i8>>::__Cr_c_str_const_e0295(path),
            if truncate { c"w".as_ptr() as *const [i8; 2] } else { c"a".as_ptr() as *const [i8; 2] } as *const i8,
        );
        if (*this).file_.is_null() {
            Log(
                log_level::kError,
                c"jsonl".as_ptr(),
                c"Cannot open %s for writing".as_ptr(),
                rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295(path)),
            );
            return false;
        }
        true
    }

    pub unsafe fn Write(this: *mut Self, object: *const JsonObject) {
        {
            rt::temp!(t_1, basic_string<i8>);
            JsonObject::ToString(t_1.p(), object);
            Self::WriteLine(this, <basic_string<i8>>::to_string_view(t_1.live()));
        }
    }

    pub unsafe fn WriteLine(this: *mut Self, json_line: basic_string_view<i8, char_traits_i8>) {
        rt::local!(guard, scoped_lock_mutex);
        scoped_lock_mutex::ctor(guard, &raw mut (*this).mutex_);
        let _guard = rt::guard(guard);
        if (*this).file_.is_null() {
            return;
        }
        fwrite(json_line.data() as *const rt::c_void, 1, json_line.size(), (*this).file_);
        fputc(b'\n' as i32, (*this).file_);
    }

    pub unsafe fn Flush(this: *mut Self) {
        rt::local!(guard, scoped_lock_mutex);
        scoped_lock_mutex::ctor(guard, &raw mut (*this).mutex_);
        let _guard = rt::guard(guard);
        if !(*this).file_.is_null() {
            fflush((*this).file_);
        }
    }
}

/// Builds a single flat JSON object. Values are emitted in insertion order.
/// Example:
///   JsonObject o;
///   o.Add("file", name).Add("edges", 42);
///   std::string line = o.ToString();  // {"file":"a.js","edges":42}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonObject {
    pub buffer_: basic_string<i8>,
}

impl rt::Destroy for JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonObject) { JsonObject::dtor(this) }
}

impl JsonObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { <basic_string<i8>>::ctor(&raw mut (*this).buffer_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).buffer_); }
}

/// Appends one JSON object per line to a file ("JSON Lines"). Thread-safe.
/// Every redline command that produces data writes it through this class so
/// that runs can be compared and replayed from their event logs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonlWriter {
    pub mutex_: mutex,
    pub file_: *mut _IO_FILE,
}

impl rt::Destroy for JsonlWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonlWriter) { JsonlWriter::dtor(this) }
}

impl JsonlWriter {
    #[inline]
    pub unsafe fn new() -> Self { Self { mutex_: mutex::new(), file_: std::ptr::null_mut::<_IO_FILE>() } }

    #[inline]
    pub unsafe fn is_open(this: *const Self) -> bool { !(*this).file_.is_null() }
}
