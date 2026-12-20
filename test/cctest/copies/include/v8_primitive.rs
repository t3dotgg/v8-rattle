// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-primitive.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_Number, Local_String_};
use crate::include::v8_primitive::{NewStringType, Number, String_};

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
    pub unsafe fn NewFromUtf8Literal_26(
        isolate: *mut Isolate,
        literal: *const [i8; 26],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 26 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_390(
        isolate: *mut Isolate,
        literal: *const [i8; 390],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 390 - 1)
    }
}

impl Number {
    #[inline(always)]
    pub unsafe fn v8_New_i8_Isolate_ptr_i8_852_1a422(isolate: *mut Isolate, value: i8) -> Local_Number {
        Self::NewFromInt32(isolate, value as i32)
    }

    #[inline(always)]
    pub unsafe fn New_i16(isolate: *mut Isolate, value: i16) -> Local_Number {
        Self::NewFromInt32(isolate, value as i32)
    }

    #[inline(always)]
    pub unsafe fn v8_New_i8_Isolate_ptr_i8_852_7b11d(isolate: *mut Isolate, value: i8) -> Local_Number {
        Self::NewFromInt32(isolate, value as i32)
    }

    #[inline(always)]
    pub unsafe fn New_u8(isolate: *mut Isolate, value: u8) -> Local_Number {
        Self::NewFromUint32(isolate, value as u32)
    }

    #[inline(always)]
    pub unsafe fn New_u16(isolate: *mut Isolate, value: u16) -> Local_Number {
        Self::NewFromUint32(isolate, value as u32)
    }
}
