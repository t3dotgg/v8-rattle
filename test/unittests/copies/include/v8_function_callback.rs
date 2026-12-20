// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::{ReturnValue_Boolean, ReturnValue_Value};
use crate::include::v8_internal::Internals_StaticReadOnlyRoot;
use crate::include::v8_local_handle::Local_Value;

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn SetNonEmpty_Value(this: *mut Self, handle: Local_Value) {
        Self::SetInternal(this, handle.base.base.ptr());
    }
}

impl ReturnValue_Boolean {
    #[inline(always)]
    pub unsafe fn SetFalse(this: *mut Self) {
        Self::SetInternal(this, Internals_StaticReadOnlyRoot::kFalseValue as usize);
    }
}
