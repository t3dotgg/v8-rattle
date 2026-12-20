// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-isolate.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Value;
use crate::include::v8_primitive::{String_, new_string_type};

impl Isolate {
    // *
    // Schedules a v8::Exception::Error with the given message.
    // See ThrowException for more details. Templatized to provide compile-time
    // errors in case of too long strings (see v8::String::NewFromUtf8Literal).
    #[inline]
    pub unsafe fn ThrowError_16(this: *mut Self, message: *const [i8; 16]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_16(this, message, new_string_type::kNormal))
    }

    #[inline]
    pub unsafe fn ThrowError_26(this: *mut Self, message: *const [i8; 26]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_26(this, message, new_string_type::kNormal))
    }
}
