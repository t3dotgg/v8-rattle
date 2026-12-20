// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-snapshot.h

use crate::include::v8_internal::ValueHelper;
use crate::include::v8_local_handle::{
    Local_Context, Local_FunctionTemplate, Local_Module, Local_Number, Local_Object, Local_ObjectTemplate,
    Local_Private, Local_Signature, Local_String_, Local_Value,
};
use crate::include::v8_snapshot::SnapshotCreator;

impl SnapshotCreator {
    #[inline(always)]
    pub unsafe fn AddData_Context(this: *mut Self, context: Local_Context, object: Local_Context) -> usize {
        Self::AddData_Local_Context(
            this,
            context,
            ValueHelper::ValueAsAddress_Context(Local_Context::op_deref(&raw const object)),
        )
    }

    #[inline(always)]
    pub unsafe fn AddData_Module(this: *mut Self, context: Local_Context, object: Local_Module) -> usize {
        Self::AddData_Local_Context(
            this,
            context,
            ValueHelper::ValueAsAddress_Module(Local_Module::op_deref(&raw const object)),
        )
    }

    #[inline(always)]
    pub unsafe fn AddData_Number(this: *mut Self, context: Local_Context, object: Local_Number) -> usize {
        Self::AddData_Local_Context(
            this,
            context,
            ValueHelper::ValueAsAddress_Number(Local_Number::op_deref(&raw const object)),
        )
    }

    #[inline(always)]
    pub unsafe fn AddData_Object(this: *mut Self, context: Local_Context, object: Local_Object) -> usize {
        Self::AddData_Local_Context(
            this,
            context,
            ValueHelper::ValueAsAddress_Object(Local_Object::op_deref(&raw const object)),
        )
    }

    #[inline(always)]
    pub unsafe fn AddData_ObjectTemplate_Local_Context(
        this: *mut Self,
        context: Local_Context,
        object: Local_ObjectTemplate,
    ) -> usize {
        Self::AddData_Local_Context(
            this,
            context,
            ValueHelper::ValueAsAddress_ObjectTemplate(Local_ObjectTemplate::op_deref(&raw const object)),
        )
    }

    #[inline(always)]
    pub unsafe fn AddData_String__Local_Context(
        this: *mut Self,
        context: Local_Context,
        object: Local_String_,
    ) -> usize {
        Self::AddData_Local_Context(
            this,
            context,
            ValueHelper::ValueAsAddress_String_(Local_String_::op_deref(&raw const object)),
        )
    }

    #[inline(always)]
    pub unsafe fn AddData_Value_Local_Context(this: *mut Self, context: Local_Context, object: Local_Value) -> usize {
        Self::AddData_Local_Context(
            this,
            context,
            ValueHelper::ValueAsAddress_Value(Local_Value::op_deref(&raw const object)),
        )
    }

    #[inline(always)]
    pub unsafe fn AddData_FunctionTemplate(this: *mut Self, object: Local_FunctionTemplate) -> usize {
        Self::AddData(
            this,
            ValueHelper::ValueAsAddress_FunctionTemplate(Local_FunctionTemplate::op_deref(&raw const object)),
        )
    }

    #[inline(always)]
    pub unsafe fn AddData_ObjectTemplate(this: *mut Self, object: Local_ObjectTemplate) -> usize {
        Self::AddData(
            this,
            ValueHelper::ValueAsAddress_ObjectTemplate(Local_ObjectTemplate::op_deref(&raw const object)),
        )
    }

    #[inline(always)]
    pub unsafe fn AddData_Private(this: *mut Self, object: Local_Private) -> usize {
        Self::AddData(this, ValueHelper::ValueAsAddress_Private(Local_Private::op_deref(&raw const object)))
    }

    #[inline(always)]
    pub unsafe fn AddData_Signature(this: *mut Self, object: Local_Signature) -> usize {
        Self::AddData(this, ValueHelper::ValueAsAddress_Signature(Local_Signature::op_deref(&raw const object)))
    }

    #[inline(always)]
    pub unsafe fn AddData_String_(this: *mut Self, object: Local_String_) -> usize {
        Self::AddData(this, ValueHelper::ValueAsAddress_String_(Local_String_::op_deref(&raw const object)))
    }

    #[inline(always)]
    pub unsafe fn AddData_Value(this: *mut Self, object: Local_Value) -> usize {
        Self::AddData(this, ValueHelper::ValueAsAddress_Value(Local_Value::op_deref(&raw const object)))
    }
}
