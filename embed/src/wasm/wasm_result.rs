// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.cc, src/wasm/wasm-result.h
// What libv8.so has in another form than src/wasm/wasm_result.rs, or alone.

use super::*;

impl WasmError {
    #[inline]
    pub unsafe fn with_offset_and_format(offset: u32, format: *const i8, va_: rt::Varargs) -> Self {
        let mut this = Self { offset, message: string::new() };
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut args as *mut rt::VaList, va_);
        {
            rt::temp!(t, string);
            Self::format_error(t.p(), format, &raw mut args as *mut __va_list_tag);
            string::assign_move(&raw mut this.message, t.live());
        }
        this
    }
}

pub unsafe fn print_f_to_string(str_: *mut string, str_offset: usize, format: *const i8, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start_of_any(&raw mut args as *mut rt::VaList, va_);
    v_print_f_to_string(str_, str_offset, format, &raw mut args as *mut __va_list_tag);
}

impl ErrorThrower {
    pub unsafe fn type_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::TypeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn range_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::RangeError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn compile_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::CompileError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn link_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::LinkError, format, &raw mut arguments as *mut __va_list_tag);
    }

    pub unsafe fn runtime_error(this: *mut Self, format: *const i8, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
        Self::format(this, ErrorType::RuntimeError, format, &raw mut arguments as *mut __va_list_tag);
    }
}
