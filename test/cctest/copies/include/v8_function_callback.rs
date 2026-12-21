// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::{FunctionCallbackInfo, ReturnValue};
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{Boolean, undefined};
use crate::include::v8_value::Value;
use rt::{Place as _, Ptr, Text as _};

impl ReturnValue<Boolean> {
    /// Default value depends on <T>:
    ///  - <void> -> true_value,
    ///  - <v8::Boolean> -> true_value,
    ///  - <v8::Integer> -> 0,
    ///  - <v8::Value> -> undefined_value,
    ///  - <v8::Array> -> undefined_value.
    #[inline(always)]
    pub unsafe fn set_default_value_boolean(&self) { self.set_bool(true); }
}

impl ReturnValue<Value> {
    #[inline(always)]
    pub unsafe fn set_empty_string(&self) { self.set_internal(crate::static_roots::empty_string as usize); }
}

impl FunctionCallbackInfo<Value> {
    /// For construct calls, this returns the "new.target" value.
    #[inline(always)]
    pub unsafe fn new_target(&self) -> Local<Value> {
        if self.is_construct_call() {
            // Can't use &values[NEW_TARGET_INDEX] because of "array index -1 is
            // before the beginning of the array" error.
            let values = self.values[0].p();
            return Local::from_slot(values.offset(Self::NEW_TARGET_INDEX as isize));
        }
        Local::from_local_primitive(undefined(self.get_isolate()))
    }
}
