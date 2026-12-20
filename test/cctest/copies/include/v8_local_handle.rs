// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_local_handle::{EscapableHandleScope, Local, MaybeLocal};
use crate::include::v8_persistent_handle::{Persistent, PersistentBase};
use crate::include::v8_primitive::String_;

impl Local<String_> {
    #[inline(always)]
    pub unsafe fn op_ne_String_(this: *const Self, that: *const Persistent<String_>) -> bool {
        !Self::op_eq_396(this, that as *const PersistentBase<String_>)
    }
}

impl EscapableHandleScope {
    #[inline(always)]
    pub unsafe fn EscapeMaybe_String_(this: *mut Self, value: MaybeLocal<String_>) -> MaybeLocal<String_> {
        MaybeLocal::<String_>::v8_new_T_741_65e77(Self::Escape::<String_>(
            this,
            value.FromMaybe(Local::<String_>::new()),
        ))
    }
}
