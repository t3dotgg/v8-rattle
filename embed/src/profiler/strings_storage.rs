// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/strings-storage.cc, src/profiler/strings-storage.h
// What libv8.so has in another form than src/profiler/strings_storage.rs, or alone.

use super::*;

impl StringsStorage {
    /// Returns a formatted string, de-duplicated via the storage.
    pub unsafe fn get_formatted(&self, format: Ptr<i8>, va_: rt::Varargs) -> Ptr<i8> {
        let mut args = rt::room!([__va_list_tag; 1]);
        rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
        let result = self.get_v_formatted(format, args.p().cast());
        result
    }
}
