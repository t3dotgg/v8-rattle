// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function.h

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_object::Object;
use crate::include::v8_value::Value;

/// *
/// A JavaScript function object (ECMA-262, 15.3).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Function {
    pub _empty: u8,
}

impl Function {
    #[inline]
    pub unsafe fn new_instance(this: *const Self, context: Local<Context>) -> MaybeLocal<Object> {
        Self::new_instance_with_argc(this, context, 0, std::ptr::null_mut::<Local<Value>>())
    }

    #[inline(always)]
    pub unsafe fn cast(value: *mut Value) -> *mut Self { value as *mut Self }
}
