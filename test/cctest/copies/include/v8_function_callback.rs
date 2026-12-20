// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, ReturnValue_Boolean, ReturnValue_Value};
use crate::include::v8_internal::Internals_StaticReadOnlyRoot;
use crate::include::v8_local_handle::{Local_Boolean, Local_Name, Local_Symbol, Local_Value};
use crate::include::v8_primitive::Undefined;

impl ReturnValue_Boolean {
    #[inline(always)]
    pub unsafe fn Set_Boolean(this: *mut Self, handle: Local_Boolean) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }
}

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn Set_Name(this: *mut Self, handle: Local_Name) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_Symbol(this: *mut Self, handle: Local_Symbol) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }
}

impl ReturnValue_Boolean {
    #[inline(always)]
    pub unsafe fn SetDefaultValue(this: *mut Self) { Self::Set(this, true); }
}

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn SetEmptyString(this: *mut Self) {
        Self::SetInternal(this, Internals_StaticReadOnlyRoot::kEmptyString as usize);
    }
}

impl FunctionCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn NewTarget(this: *const Self) -> Local_Value {
        if Self::IsConstructCall(this) {
            // Can't use &values_[kNewTargetIndex] because of "array index -1 is
            // before the beginning of the array" error.
            let values: *mut usize = &raw mut (*(this as *mut Self)).values_[0];
            return Local_Value::FromSlot(values.offset(Self::kNewTargetIndex as isize));
        }
        Local_Value::new_Primitive(Undefined(Self::GetIsolate(this)))
    }
}
