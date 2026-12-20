// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/strings-storage.cc, src/profiler/strings-storage.h
// What libv8.so has in another form than src/profiler/strings_storage.rs, or alone.

use super::*;

impl StringsStorage {
    /// Returns a formatted string, de-duplicated via the storage.
    pub unsafe fn get_formatted(this: *mut Self, format: *const i8, va_: rt::Varargs) -> *const i8 {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(&raw mut args as *mut rt::VaList, va_);
        let result = Self::get_v_formatted(this, format, &raw mut args as *mut __va_list_tag);
        result
    }
}
