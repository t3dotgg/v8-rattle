// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::ReturnValue_Value;
use crate::include::v8_internal::Internals;
use crate::include::v8_local_handle::Local_Object;

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn SetNonEmpty_Object(this: *mut Self, handle: Local_Object) {
        Self::SetInternal(this, handle.base.base.ptr());
    }

    #[inline(always)]
    pub unsafe fn Set_u16(this: *mut Self, i: u16) { Self::SetInternal(this, Internals::IntegralToSmi_u16(i)); }
}
