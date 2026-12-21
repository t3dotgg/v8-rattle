// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform-posix.cc, src/base/platform/platform-posix.h
// What libv8.so has in another form than src/base/platform/platform_posix.rs, or alone.

use super::*;

impl OS {
    /// Print output to console. This is mostly used for debugging output.
    /// On platforms that has standard terminal output, the output
    /// should go to stdout.
    pub unsafe fn print(format: Ptr<i8>, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
        Self::v_print(format, args.p().cast());
    }

    /// Print output to a file. This is mostly used for debugging output.
    pub unsafe fn f_print(out: Ptr<IOFILE>, format: Ptr<i8>, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
        Self::vf_print(out, format, args.p().cast());
    }

    /// Print error output to console. This is mostly used for error message
    /// output. On platforms that has standard terminal output, the output
    /// should go to stderr.
    pub unsafe fn print_error(format: Ptr<i8>, va_: rt::Varargs) {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
        Self::v_print_error(format, args.p().cast());
        fflush((*stderr.p()).raw());
    }

    /// Safe formatting print. Ensures that str is always null-terminated.
    /// Returns the number of chars written, or -1 if output was truncated.
    pub unsafe fn snprintf(str_: Ptr<i8>, length: usize, format: Ptr<i8>, va_: rt::Varargs) -> i32 {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
        let result = Self::vsnprintf(str_, length, format, args.p().cast());
        result
    }
}
