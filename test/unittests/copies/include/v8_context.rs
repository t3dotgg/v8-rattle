// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-context.h

use crate::include::v8_context::Context;
use crate::include::v8_internal::ValueHelper_kEmpty;
use crate::include::v8_local_handle::{
    Local_Context, Local_Module, Local_Number, Local_Object, Local_ObjectTemplate, Local_String_, Local_Value,
    MaybeLocal_Context, MaybeLocal_Module, MaybeLocal_Number, MaybeLocal_Object, MaybeLocal_ObjectTemplate,
    MaybeLocal_String_, MaybeLocal_Value,
};

impl Context {
    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_Context(this: *mut Self, index: usize) -> MaybeLocal_Context {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_Context::new_Context(Local_Context::FromRepr(repr));
        }
        MaybeLocal_Context::new()
    }

    #[inline(always)]
    pub unsafe fn GetDataFromSnapshotOnce_Module(this: *mut Self, index: usize) -> MaybeLocal_Module {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_Module::new_Module(Local_Module::FromRepr(repr));
        }
        MaybeLocal_Module::new()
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
    pub unsafe fn GetDataFromSnapshotOnce_Object(this: *mut Self, index: usize) -> MaybeLocal_Object {
        let repr = Self::GetDataFromSnapshotOnce(this, index);
        if repr != *ValueHelper_kEmpty.p() {
            return MaybeLocal_Object::new_Object(Local_Object::FromRepr(repr));
        }
        MaybeLocal_Object::new()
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
