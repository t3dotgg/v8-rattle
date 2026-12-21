// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::ReturnValue;
use crate::include::v8_primitive::Boolean;
use rt::{Place as _, Ptr, Text as _};

impl ReturnValue<Boolean> {
    #[inline(always)]
    pub unsafe fn set_false(&self) { self.set_internal(crate::static_roots::FalseValue as usize); }
}
