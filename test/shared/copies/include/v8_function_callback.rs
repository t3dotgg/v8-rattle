// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::ReturnValue_Integer;
use crate::include::v8_internal::Internals;
use crate::include::v8_local_handle::Local_Integer;
use crate::include::v8_primitive::Integer;
use crate::lib::__optional::optional::optional_usize;

impl ReturnValue_Integer {
    #[inline(always)]
    pub unsafe fn SetNonEmpty_Integer(this: *mut Self, handle: Local_Integer) {
        Self::SetInternal(this, handle.base.base.ptr());
    }

    #[inline(always)]
    pub unsafe fn Set(this: *mut Self, i: i32) {
        let result = Internals::TryIntegralToSmi_i32(i);
        if result.__Cr_to_bool_const_8ddb6() {
            Self::SetInternal(this, *optional_usize::__Cr_op_deref_const_fee27(&raw const result));
            return;
        }
        Self::SetNonEmpty_Integer(this, Integer::New((*this).GetIsolate(), i));
    }
}
