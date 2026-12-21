// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_function_callback::ReturnValue;
use crate::include::v8_internal::Internals;
use crate::include::v8_value::Value;
use rt::{Place as _, Ptr, Text as _};

impl ReturnValue<Value> {
    #[inline(always)]
    pub unsafe fn set_u16(&self, i: u16) { self.set_internal(Internals::integral_to_smi_u16(i)); }
}
