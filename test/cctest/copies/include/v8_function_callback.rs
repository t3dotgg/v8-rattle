// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{Boolean, Primitive, Undefined};
use crate::include::v8_value::Value;

impl ReturnValue<Boolean> {
    #[inline(always)]
    pub unsafe fn Set_Boolean(this: *mut Self, handle: Local<Boolean>) {
        if handle.base.base.IsEmpty() {
            Self::v8_SetDefaultValue_18de9(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    /// Default value depends on <T>:
    ///  - <void> -> true_value,
    ///  - <v8::Boolean> -> true_value,
    ///  - <v8::Integer> -> 0,
    ///  - <v8::Value> -> undefined_value,
    ///  - <v8::Array> -> undefined_value.
    #[inline(always)]
    pub unsafe fn v8_SetDefaultValue_18de9(this: *mut Self) { Self::Set_bool(this, true); }
}

impl ReturnValue<Value> {
    #[inline(always)]
    pub unsafe fn SetEmptyString(this: *mut Self) {
        Self::SetInternal(this, crate::static_roots::empty_string as usize);
    }
}

impl FunctionCallbackInfo<Value> {
    /// * For construct calls, this returns the "new.target" value.
    #[inline(always)]
    pub unsafe fn NewTarget(this: *const Self) -> Local<Value> {
        if Self::IsConstructCall(this) {
            // Can't use &values_[kNewTargetIndex] because of "array index -1 is
            // before the beginning of the array" error.
            let values = &raw mut (*(this as *mut Self)).values_[0];
            return Local::<Value>::FromSlot(
                values.offset(Self::FunctionCallbackInfo_Value_Enum_kNewTargetIndex as isize),
            );
        }
        Local::<Value>::new_T_373::<Primitive>(Undefined(Self::GetIsolate::<
            { Self::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(this)))
    }
}
