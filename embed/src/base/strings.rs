// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/strings.cc, src/base/strings.h
// What libv8.so has in another form than src/base/strings.rs, or alone.

use super::*;

pub unsafe fn snprintf(str_: span<i8>, format: Ptr<i8>, va_: rt::Varargs) -> i32 {
    let mut args = rt::room!([__va_list_tag; 1]);
    rt::va_start_of_any(args.p().cast::<rt::VaList>(), va_);
    let result = vsnprintf(str_, format, args.p().cast());
    result
}
