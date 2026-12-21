// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.h

use rt::{Place as _, Ptr, Text as _};

/// Define SetTraceValue for each allowed type. It stores the type and
/// value in the return arguments. This allows this API to avoid declaring any
/// structures so that it is portable to third_party libraries.
/// This is the base implementation for integer types (including bool) and enums.
#[inline(always)]
pub unsafe fn set_trace_value(arg: i32, type_: Ptr<u8>, value: Ptr<usize>) {
    *type_.m() = 3;
    *value.m() = arg as usize;
}
