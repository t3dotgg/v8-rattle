// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function.h

use crate::include::v8_local_handle::{Local_Context, Local_Value, MaybeLocal_Object};
use crate::include::v8_value::Value;

// *
// A JavaScript function object (ECMA-262, 15.3).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub _empty: u8,
}

impl Function {
    #[inline]
    pub unsafe fn NewInstance(this: *const Self, context: Local_Context) -> MaybeLocal_Object {
        Self::NewInstance_i32(this, context, 0, std::ptr::null_mut::<Local_Value>())
    }

    #[inline(always)]
    pub unsafe fn Cast(value: *mut Value) -> *mut Self { value as *mut Self }
}
