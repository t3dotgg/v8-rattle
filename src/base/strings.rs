// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/strings.cc, src/base/strings.h

use crate::builtin::__va_list_tag;
use crate::lib::span::span;
use crate::src::base::platform::platform::OS;
use rt::{Place as _, Ptr, Text as _};

pub const UC16_SIZE: i32 = size_of::<u16>() as i32;

/// Returns the value (0 .. 15) of a hexadecimal character c.
/// If c is not a legal hexadecimal character, returns a value < 0.
#[inline]
pub unsafe fn hex_value(mut c: u32) -> i32 {
    c = c.wrapping_sub(b'0' as u32);
    if c <= 9 {
        return c as i32;
    }
    c = (c | 0x20).wrapping_sub((b'a' as u32).wrapping_sub(b'0' as u32)); // detect 0x11..0x16 and 0x31..0x36.
    if c <= 5 {
        return c.wrapping_add(10) as i32;
    }
    -1
}

#[inline]
pub unsafe fn hex_char_of_value(value: i32) -> i8 {
    rt::dcheck!(0 <= value && value <= 16);
    if value < 10 {
        return (value + b'0' as i32) as i8;
    }
    (value - 10).wrapping_add(b'A' as i32) as i8
}

pub unsafe fn vsnprintf(str_: span<i8>, format: Ptr<i8>, args: Ptr<__va_list_tag>) -> i32 {
    OS::vsnprintf(str_.data(), str_.size(), format, args)
}

#[cfg(not(feature = "libv8.so"))]
pub unsafe fn snprintf(str_: span<i8>, format: Ptr<i8>, va_: rt::Varargs) -> i32 {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start(args.p().cast::<rt::VaList>(), va_);
    let result = vsnprintf(str_, format, args.p().cast());
    result
}

pub unsafe fn str_n_cpy(dest: span<i8>, src: Ptr<i8>, n: u32) {
    OS::str_n_cpy(dest.data(), dest.size(), src, n as usize);
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/strings.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
