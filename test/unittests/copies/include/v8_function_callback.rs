// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::ReturnValue;
use crate::include::v8_primitive::Boolean;

impl ReturnValue<Boolean> {
    #[inline(always)]
    pub unsafe fn set_false(this: *mut Self) { Self::set_internal(this, crate::static_roots::FalseValue as usize); }
}
