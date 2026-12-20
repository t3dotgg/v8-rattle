// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::ReturnValue_Value;
use crate::include::v8_local_handle::{Local_WasmMemoryMapDescriptor, Local_WasmModuleObject};

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn Set_WasmMemoryMapDescriptor(this: *mut Self, handle: Local_WasmMemoryMapDescriptor) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_WasmModuleObject(this: *mut Self, handle: Local_WasmModuleObject) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }
}
