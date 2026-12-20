// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/strings.cc, src/base/strings.h

use crate::builtin::__va_list_tag;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::platform::platform::OS;

pub unsafe fn VSNPrintF(str_: __Cr_span_af3c9<i8, *mut i8>, format: *const i8, args: *mut __va_list_tag) -> i32 {
    OS::VSNPrintF(str_.data(), str_.size(), format, args)
}

pub unsafe fn SNPrintF(str_: __Cr_span_af3c9<i8, *mut i8>, format: *const i8, va_: rt::Varargs) -> i32 {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(&raw mut args as *mut rt::VaList, va_);
    let result = VSNPrintF(str_, format, &raw mut args as *mut __va_list_tag);
    result
}

pub unsafe fn StrNCpy(dest: __Cr_span_af3c9<i8, *mut i8>, src: *const i8, n: u32) {
    OS::StrNCpy(dest.data(), dest.size(), src, n as usize);
}

pub const kUC16Size: i32 = size_of::<u16>() as i32;

/// Returns the value (0 .. 15) of a hexadecimal character c.
/// If c is not a legal hexadecimal character, returns a value < 0.
#[inline]
pub unsafe fn HexValue(mut c: u32) -> i32 {
    c = c.wrapping_sub(b'0' as u32);
    if c <= 9 {
        return c as i32;
    }
    c = (c | 0x20).wrapping_sub((b'a' as i32 - b'0' as i32) as u32); // detect 0x11..0x16 and 0x31..0x36.
    if c <= 5 {
        return c.wrapping_add(10) as i32;
    }
    -1
}

#[inline]
pub unsafe fn HexCharOfValue(value: i32) -> i8 {
    if value < 10 {
        return value.wrapping_add(b'0' as i32) as i8;
    }
    value.wrapping_sub(10).wrapping_add(b'A' as i32) as i8
}
