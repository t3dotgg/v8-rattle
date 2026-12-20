// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-primitive.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_String_;
use crate::include::v8_primitive::{NewStringType, String_};

impl String_ {
    // *
    // Allocates a new string from a UTF-8 literal. This is equivalent to calling
    // String::NewFromUtf(isolate, "...").ToLocalChecked(), but without the check
    // overhead.
    //
    // When called on a string literal containing '\0', the inferred length is the
    // length of the input array minus 1 (for the final '\0') and not the value
    // returned by strlen.
    #[inline]
    pub unsafe fn NewFromUtf8Literal_115(
        isolate: *mut Isolate,
        literal: *const [i8; 115],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 115 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_137(
        isolate: *mut Isolate,
        literal: *const [i8; 137],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 137 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_138(
        isolate: *mut Isolate,
        literal: *const [i8; 138],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 138 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_143(
        isolate: *mut Isolate,
        literal: *const [i8; 143],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 143 - 1)
    }
}
