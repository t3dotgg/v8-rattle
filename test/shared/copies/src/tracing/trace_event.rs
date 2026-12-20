// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/trace-event.h

/// Define SetTraceValue for each allowed type. It stores the type and
/// value in the return arguments. This allows this API to avoid declaring any
/// structures so that it is portable to third_party libraries.
/// This is the base implementation for integer types (including bool) and enums.
#[inline(always)]
pub unsafe fn SetTraceValue_i32(arg: i32, type_: *mut u8, value: *mut usize) {
    *type_ = 3;
    *value = arg as usize;
}
