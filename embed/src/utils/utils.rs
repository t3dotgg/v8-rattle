// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/utils/utils-inl.h, src/utils/utils.cc, src/utils/utils.h
// What libv8.so has in another form than src/utils/utils.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

impl TimedScope {
    #[inline]
    pub unsafe fn timestamp_ms() -> f64 {
        let object = V8::get_current_platform();
        ((**(object as *const *const PlatformVtable)).monotonically_increasing_time)(object)
            * TimeConstants::MILLISECONDS_PER_SECOND as f64
    }
}

pub unsafe fn print_f(format: *const i8, va_: rt::Varargs) {
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
}

pub unsafe fn print_f_io_file(out: *mut IOFILE, format: *const i8, va_: rt::Varargs) {
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
    OS::vf_print(out, format, &raw mut arguments as *mut __va_list_tag);
}

/// Prepends the current process ID to the output.
pub unsafe fn print_pid(format: *const i8, va_: rt::Varargs) {
    OS::print(c"[%d] ".as_ptr(), rt::va!(OS::get_current_process_id()));
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
}

/// Prepends the current process ID and given isolate pointer to the output.
pub unsafe fn print_isolate(isolate: *mut rt::c_void, format: *const i8, va_: rt::Varargs) {
    OS::print(c"[%d:%p] ".as_ptr(), rt::va!(OS::get_current_process_id(), isolate));
    let mut arguments = rt::room!([__va_list_tag; 1]);
    rt::va_start_of_any(&raw mut arguments as *mut rt::VaList, va_);
    OS::v_print(format, &raw mut arguments as *mut __va_list_tag);
}
