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
    pub unsafe fn NewFromUtf8Literal_30(
        isolate: *mut Isolate,
        literal: *const [i8; 30],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 30 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_31(
        isolate: *mut Isolate,
        literal: *const [i8; 31],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 31 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_33(
        isolate: *mut Isolate,
        literal: *const [i8; 33],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 33 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_34(
        isolate: *mut Isolate,
        literal: *const [i8; 34],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 34 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_39(
        isolate: *mut Isolate,
        literal: *const [i8; 39],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 39 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_40(
        isolate: *mut Isolate,
        literal: *const [i8; 40],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 40 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_44(
        isolate: *mut Isolate,
        literal: *const [i8; 44],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 44 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_45(
        isolate: *mut Isolate,
        literal: *const [i8; 45],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 45 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_46(
        isolate: *mut Isolate,
        literal: *const [i8; 46],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 46 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_47(
        isolate: *mut Isolate,
        literal: *const [i8; 47],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 47 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_48(
        isolate: *mut Isolate,
        literal: *const [i8; 48],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 48 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_50(
        isolate: *mut Isolate,
        literal: *const [i8; 50],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 50 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_54(
        isolate: *mut Isolate,
        literal: *const [i8; 54],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 54 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_55(
        isolate: *mut Isolate,
        literal: *const [i8; 55],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 55 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_56(
        isolate: *mut Isolate,
        literal: *const [i8; 56],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 56 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_67(
        isolate: *mut Isolate,
        literal: *const [i8; 67],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 67 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_70(
        isolate: *mut Isolate,
        literal: *const [i8; 70],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 70 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_71(
        isolate: *mut Isolate,
        literal: *const [i8; 71],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 71 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_76(
        isolate: *mut Isolate,
        literal: *const [i8; 76],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 76 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_78(
        isolate: *mut Isolate,
        literal: *const [i8; 78],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 78 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_81(
        isolate: *mut Isolate,
        literal: *const [i8; 81],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 81 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_97(
        isolate: *mut Isolate,
        literal: *const [i8; 97],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 97 - 1)
    }

    #[inline]
    pub unsafe fn NewFromUtf8Literal_999(
        isolate: *mut Isolate,
        literal: *const [i8; 999],
        type_: NewStringType,
    ) -> Local_String_ {
        Self::NewFromUtf8Literal(isolate, literal as *const i8, type_, 999 - 1)
    }
}
