// Copyright 2006-2009 the V8 project authors. All rights reserved.
// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/log-file.cc, src/logging/log-file.h
// What libv8.so has in another form than src/logging/log_file.rs, or alone.

use super::*;

impl LogFileMessageBuilder {
    pub unsafe fn append_format_string(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut args as *mut rt::VaList, va_);
        let length = Self::format_string_into_buffer(this, format, &raw mut args as *mut __va_list_tag);
        for i in 0..length {
            Self::append_character(this, *(*(*this).log).format_buffer.index(i as usize));
        }
    }

    pub unsafe fn append_raw_format_string(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut args as *mut rt::VaList, va_);
        let length = Self::format_string_into_buffer(this, format, &raw mut args as *mut __va_list_tag);
        for i in 0..length {
            Self::append_raw_character(this, *(*(*this).log).format_buffer.index(i as usize));
        }
    }
}
