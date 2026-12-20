// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-isolate.h

use crate::include::v8_internal::ValueHelper_kEmpty;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_FunctionTemplate, Local_Number, Local_ObjectTemplate, Local_Private, Local_Signature, Local_String_,
    Local_Value, MaybeLocal_Number, MaybeLocal_ObjectTemplate, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_primitive::{String_, new_string_type};
use crate::test_::unittests::copies::include::v8_local_handle::{
    MaybeLocal_FunctionTemplate, MaybeLocal_Private, MaybeLocal_Signature,
};

impl Isolate {
    // *
    // Schedules a v8::Exception::Error with the given message.
    // See ThrowException for more details. Templatized to provide compile-time
    // errors in case of too long strings (see v8::String::NewFromUtf8Literal).
    #[inline]
    pub unsafe fn ThrowError_6(this: *mut Self, message: *const [i8; 6]) -> Local_Value {
        Self::ThrowError(this, String_::NewFromUtf8Literal_6(this, message, new_string_type::kNormal))
    }

    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_FunctionTemplate(
        this: *mut Self,
        index: usize,
    ) -> MaybeLocal_FunctionTemplate {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_FunctionTemplate::new_FunctionTemplate(Local_FunctionTemplate::FromRepr(repr));
        }
        MaybeLocal_FunctionTemplate::new()
    }

    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_Number(this: *mut Self, index: usize) -> MaybeLocal_Number {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_Number::new_Number(Local_Number::FromRepr(repr));
        }
        MaybeLocal_Number::new()
    }

    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_ObjectTemplate(this: *mut Self, index: usize) -> MaybeLocal_ObjectTemplate {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_ObjectTemplate::new_ObjectTemplate(Local_ObjectTemplate::FromRepr(repr));
        }
        MaybeLocal_ObjectTemplate::new()
    }

    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_Private(this: *mut Self, index: usize) -> MaybeLocal_Private {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_Private::new_Private(Local_Private::FromRepr(repr));
        }
        MaybeLocal_Private::new()
    }

    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_Signature(this: *mut Self, index: usize) -> MaybeLocal_Signature {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_Signature::new_Signature(Local_Signature::FromRepr(repr));
        }
        MaybeLocal_Signature::new()
    }

    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_String_(this: *mut Self, index: usize) -> MaybeLocal_String_ {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_String_::new_String_(Local_String_::FromRepr(repr));
        }
        MaybeLocal_String_::new()
    }

    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_Value(this: *mut Self, index: usize) -> MaybeLocal_Value {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_Value::new_Value(Local_Value::FromRepr(repr));
        }
        MaybeLocal_Value::new()
    }
}
