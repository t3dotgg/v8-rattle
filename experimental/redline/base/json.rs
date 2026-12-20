// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/json.cc, experimental/redline/base/json.h

use crate::experimental::redline::base::log::{Log, StringPrintf, log_level};
use crate::imports::{fclose, fflush, fopen, fputc, fwrite};
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__vector::vector::vector_string;
use crate::lib::mutex::scoped_lock_mutex;
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690, string};
use crate::lib::string_view::string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::_IO_FILE;
use crate::src::copies::lib::__vector::vector::vector_u32;

// Length of the well-formed UTF-8 sequence of 2 to 4 bytes that starts at
// text[i], or 0 if there is none (RFC 3629: no overlong forms, no
// surrogates, nothing above U+10FFFF).
pub unsafe fn Utf8SequenceLength(text: string_view, i: usize) -> usize {
    let lead = *text.__Cr_op_index_usize_const_fff00(i) as u8 as u32;
    let mut length: usize = 0;
    let mut low: u32 = 0x80;
    let mut high: u32 = 0xbf;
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
    if i.wrapping_add(length) > text.__Cr_size_const_ed89c() {
        return 0;
    }
    for k in 1..length {
        let c = *text.__Cr_op_index_usize_const_fff00(i.wrapping_add(k)) as u8 as u32;
        if c < if k == 1 { low } else { 0x80 } || c > if k == 1 { high } else { 0xbf } {
            return 0;
        }
    }
    length
}

pub unsafe fn JsonQuote(ret: *mut string, text: string_view) {
    string::ctor(ret);
    let _out = rt::guard(ret);
    string::reserve(ret, text.__Cr_size_const_ed89c().wrapping_add(2));
    string::push_back(ret, b'"' as i8);
    let mut i: usize = 0;
    while i < text.__Cr_size_const_ed89c() {
        let c = *text.__Cr_op_index_usize_const_fff00(i) as u8;
        match c {
            b'"' => {
                string::op_add_assign_i8_ptr(ret, c"\\\"".as_ptr());
            }
            b'\\' => {
                string::op_add_assign_i8_ptr(ret, c"\\\\".as_ptr());
            }
            b'\n' => {
                string::op_add_assign_i8_ptr(ret, c"\\n".as_ptr());
            }
            b'\r' => {
                string::op_add_assign_i8_ptr(ret, c"\\r".as_ptr());
            }
            b'\t' => {
                string::op_add_assign_i8_ptr(ret, c"\\t".as_ptr());
            }
            8 => {
                string::op_add_assign_i8_ptr(ret, c"\\b".as_ptr());
            }
            12 => {
                string::op_add_assign_i8_ptr(ret, c"\\f".as_ptr());
            }
            _ => {
                if c < 0x20 || c == 0x7f {
                    rt::large!(buffer, [i8; 8]);
                    rt::snprintf(buffer as *mut i8, size_of::<[i8; 8]>(), c"\\u%04x".as_ptr(), rt::va!(c as i32));
                    string::op_add_assign_i8_ptr(ret, buffer as *const i8);
                } else if c < 0x80 {
                    string::push_back(ret, c as i8);
                } else {
                    let length = Utf8SequenceLength(text, i);
                    if length > 0 {
                        string::append_string_view_0(ret, text.__Cr_substr_usize_usize_const_620df(i, length));
                        i = i.wrapping_add(length.wrapping_sub(1));
                    } else {
                        // Not UTF-8 (for example a lone surrogate from a string
                        // literal): the output must stay valid JSON text.
                        string::op_add_assign_i8_ptr(ret, c"\\ufffd".as_ptr());
                    }
                }
            }
        }
        i = i.wrapping_add(1);
    }
    string::push_back(ret, b'"' as i8);
    _out.forget();
}

pub unsafe fn JsonPretty(ret: *mut string, json: string_view, mut indent: i32) {
    string::ctor(ret);
    let _out = rt::guard(ret);
    string::reserve(ret, json.__Cr_size_const_ed89c().wrapping_mul(2));
    let mut depth: i32 = 0;
    let mut array_depth: i32 = 0;
    let mut in_string: bool = false;
    let newline = JsonPretty_Lambda { out: ret, depth: &raw mut depth, indent: &raw mut indent };
    let mut i: usize = 0;
    while i < json.__Cr_size_const_ed89c() {
        'next: {
            let c = *json.__Cr_op_index_usize_const_fff00(i);
            if in_string {
                string::push_back(ret, c);
                if c == 92 && i.wrapping_add(1) < json.__Cr_size_const_ed89c() {
                    i = i.wrapping_add(1);
                    string::push_back(ret, *json.__Cr_op_index_usize_const_fff00(i));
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
                    if i.wrapping_add(1) < json.__Cr_size_const_ed89c()
                        && *json.__Cr_op_index_usize_const_fff00(i.wrapping_add(1)) as u8 == b'}'
                    {
                        i = i.wrapping_add(1);
                        string::push_back(ret, *json.__Cr_op_index_usize_const_fff00(i));
                        break 'switch;
                    }
                    depth = depth.wrapping_add(1);
                    JsonPretty_Lambda::call(&raw const newline);
                }
                b'}' => {
                    depth = depth.wrapping_sub(1);
                    JsonPretty_Lambda::call(&raw const newline);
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
                        JsonPretty_Lambda::call(&raw const newline);
                    }
                }
                b':' => {
                    string::op_add_assign_i8_ptr(ret, c": ".as_ptr());
                }
                b' ' | b'\n' | b'\t' | b'\r' => {}
                _ => {
                    string::push_back(ret, c);
                }
            }
        }
        i = i.wrapping_add(1);
    }
    _out.forget();
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonPretty_Lambda {
    pub out: *mut string,
    pub depth: *mut i32,
    pub indent: *mut i32,
}

impl JsonPretty_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        string::push_back((*this).out, b'\n' as i8);
        string::append_usize_i8(
            (*this).out,
            (*(*this).depth as usize).wrapping_mul(*(*this).indent as usize),
            b' ' as i8,
        );
    }
}

impl JsonObject {
    pub unsafe fn AppendKey(this: *mut Self, key: string_view) {
        string::op_add_assign_i8_ptr(
            &raw mut (*this).buffer_,
            if string::empty(&raw const (*this).buffer_) {
                c"{".as_ptr() as *const [i8; 2]
            } else {
                c",".as_ptr() as *const [i8; 2]
            } as *const i8,
        );
        {
            rt::temp!(t_1, string);
            JsonQuote(t_1.p(), key);
            string::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live())
        };
        string::push_back(&raw mut (*this).buffer_, b':' as i8);
    }

    pub unsafe fn Add_string_view(this: *mut Self, key: string_view, value: string_view) -> *mut Self {
        Self::AppendKey(this, key);
        {
            rt::temp!(t_1, string);
            JsonQuote(t_1.p(), value);
            string::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live())
        };
        this
    }

    pub unsafe fn Add_i8_ptr(this: *mut Self, key: string_view, value: *const i8) -> *mut Self {
        Self::Add_string_view(this, key, string_view::__Cr_new_i8_ptr_1bb49(value))
    }

    pub unsafe fn Add_isize(this: *mut Self, key: string_view, value: isize) -> *mut Self {
        Self::AppendKey(this, key);
        {
            rt::temp!(t_1, string);
            StringPrintf(t_1.p(), c"%ld".as_ptr(), rt::va!(value));
            string::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live())
        };
        this
    }

    pub unsafe fn Add_usize(this: *mut Self, key: string_view, value: usize) -> *mut Self {
        Self::AppendKey(this, key);
        {
            rt::temp!(t_1, string);
            StringPrintf(t_1.p(), c"%lu".as_ptr(), rt::va!(value));
            string::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live())
        };
        this
    }

    pub unsafe fn Add_i32(this: *mut Self, key: string_view, value: i32) -> *mut Self {
        Self::Add_isize(this, key, value as isize)
    }

    pub unsafe fn Add_u32(this: *mut Self, key: string_view, value: u32) -> *mut Self {
        Self::Add_usize(this, key, value as usize)
    }

    pub unsafe fn Add(this: *mut Self, key: string_view, value: f64) -> *mut Self {
        Self::AppendKey(this, key);
        if isfinite_f64(value) {
            {
                rt::temp!(t_1, string);
                StringPrintf(t_1.p(), c"%.6g".as_ptr(), rt::va!(value));
                string::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live())
            };
        } else {
            string::op_add_assign_i8_ptr(&raw mut (*this).buffer_, c"null".as_ptr());
        }
        this
    }

    pub unsafe fn Add_bool(this: *mut Self, key: string_view, value: bool) -> *mut Self {
        Self::AppendKey(this, key);
        string::op_add_assign_i8_ptr(
            &raw mut (*this).buffer_,
            if value { c"true".as_ptr() } else { c"false".as_ptr() },
        );
        this
    }

    pub unsafe fn AddRaw(this: *mut Self, key: string_view, json: string_view) -> *mut Self {
        Self::AppendKey(this, key);
        string::op_add_assign_string_view_0(&raw mut (*this).buffer_, json);
        this
    }

    pub unsafe fn AddArray(this: *mut Self, key: string_view, v: *const vector_u32) -> *mut Self {
        Self::AppendKey(this, key);
        string::push_back(&raw mut (*this).buffer_, b'[' as i8);
        let mut i: usize = 0;
        while i < vector_u32::size(v) {
            if i > 0 {
                string::push_back(&raw mut (*this).buffer_, b',' as i8);
            }
            {
                rt::temp!(t_1, string);
                StringPrintf(t_1.p(), c"%u".as_ptr(), rt::va!(*vector_u32::op_index_const(v, i)));
                string::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live())
            };
            i = i.wrapping_add(1);
        }
        string::push_back(&raw mut (*this).buffer_, b']' as i8);
        this
    }

    pub unsafe fn AddArray_vector_string_ref(this: *mut Self, key: string_view, v: *const vector_string) -> *mut Self {
        Self::AppendKey(this, key);
        string::push_back(&raw mut (*this).buffer_, b'[' as i8);
        let mut i: usize = 0;
        while i < vector_string::__Cr_size_const_b1cb9(v) {
            if i > 0 {
                string::push_back(&raw mut (*this).buffer_, b',' as i8);
            }
            {
                rt::temp!(t_1, string);
                JsonQuote(t_1.p(), string::to_string_view(vector_string::__Cr_op_index_usize_const_b1690(v, i)));
                string::op_add_assign_string_ref(&raw mut (*this).buffer_, t_1.live())
            };
            i = i.wrapping_add(1);
        }
        string::push_back(&raw mut (*this).buffer_, b']' as i8);
        this
    }

    pub unsafe fn ToString(ret: *mut string, this: *const Self) {
        if string::empty(&raw const (*this).buffer_) {
            string::ctor_0(ret, c"{}".as_ptr(), rt::zeroed!(allocator_i8));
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

    pub unsafe fn Open(this: *mut Self, path: *const string, truncate: bool) -> bool {
        let mut guard = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut guard, &raw mut (*this).mutex_);
        let _guard = rt::guard(&raw mut guard);
        if !(*this).file_.is_null() {
            fclose((*this).file_);
        }
        (*this).file_ = fopen(
            string::c_str(path),
            if truncate { c"w".as_ptr() as *const [i8; 2] } else { c"a".as_ptr() as *const [i8; 2] } as *const i8,
        );
        if (*this).file_.is_null() {
            Log(
                log_level::kError,
                c"jsonl".as_ptr(),
                c"Cannot open %s for writing".as_ptr(),
                rt::va!(string::c_str(path)),
            );
            return false;
        }
        true
    }

    pub unsafe fn Write(this: *mut Self, object: *const JsonObject) {
        {
            rt::temp!(t_1, string);
            JsonObject::ToString(t_1.p(), object);
            Self::WriteLine(this, string::to_string_view(t_1.live()));
        }
    }

    pub unsafe fn WriteLine(this: *mut Self, json_line: string_view) {
        let mut guard = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut guard, &raw mut (*this).mutex_);
        let _guard = rt::guard(&raw mut guard);
        if (*this).file_.is_null() {
            return;
        }
        fwrite(
            json_line.__Cr_data_const_6cc5d() as *const rt::c_void,
            1,
            json_line.__Cr_size_const_ed89c(),
            (*this).file_,
        );
        fputc(b'\n' as i32, (*this).file_);
    }

    pub unsafe fn Flush(this: *mut Self) {
        let mut guard = rt::room!(scoped_lock_mutex);
        scoped_lock_mutex::ctor(&raw mut guard, &raw mut (*this).mutex_);
        let _guard = rt::guard(&raw mut guard);
        if !(*this).file_.is_null() {
            fflush((*this).file_);
        }
    }
}

// Builds a single flat JSON object. Values are emitted in insertion order.
// Example:
//   JsonObject o;
//   o.Add("file", name).Add("edges", 42);
//   std::string line = o.ToString();  // {"file":"a.js","edges":42}
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JsonObject {
    pub buffer_: string,
}

impl rt::Destroy for JsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonObject) { JsonObject::dtor(this) }
}

impl JsonObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { string::ctor(&raw mut (*this).buffer_); }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).buffer_); }
}

// Appends one JSON object per line to a file ("JSON Lines"). Thread-safe.
// Every redline command that produces data writes it through this class so
// that runs can be compared and replayed from their event logs.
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
