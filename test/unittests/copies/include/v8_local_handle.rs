// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_local_handle::LocalVector;
use crate::include::v8_value::Value;
use crate::lib::__vector::vector::vector_LocalUnchecked_Value;

impl LocalVector<Value> {
    #[inline]
    pub unsafe fn clear(this: *mut Self) { vector_LocalUnchecked_Value::__Cr_clear_b473f(&raw mut (*this).backing_); }
}
