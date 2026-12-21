// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-result.cc, src/wasm/wasm-result.h
// What libv8.so has in another form than src/wasm/wasm_result.rs, or alone.

use super::*;

impl WasmError {
    #[inline]
    pub unsafe fn with_offset_and_format(offset: u32, format: Ptr<i8>, va_: rt::Varargs) -> Self {
        let this = Self { offset, message: string::new() };
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
        {
            rt::object!(string, t = Self::format_error(format, args.p().cast()));
            this.message.assign_move(t);
        }
        this
    }
}

pub unsafe fn printf_to_string(str_: Ptr<string>, str_offset: usize, format: Ptr<i8>, va_: rt::Varargs) {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
    vprintf_to_string(str_, str_offset, format, args.p().cast());
}

impl ErrorThrower {
    pub unsafe fn type_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::TypeError, format, arguments.p().cast());
    }

    pub unsafe fn range_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::RangeError, format, arguments.p().cast());
    }

    pub unsafe fn compile_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::CompileError, format, arguments.p().cast());
    }

    pub unsafe fn link_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::LinkError, format, arguments.p().cast());
    }

    pub unsafe fn runtime_error(&self, format: Ptr<i8>, va_: rt::Varargs) {
        let mut arguments = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(arguments.p().cast::<rt::VaList>(), va_);
        self.format(ErrorType::RuntimeError, format, arguments.p().cast());
    }
}
