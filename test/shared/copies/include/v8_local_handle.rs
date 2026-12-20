// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-local-handle.h

use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_promise::Promise;
use crate::src::api::api::to_local_empty;

impl MaybeLocal<Promise> {
    /// Converts this MaybeLocal<> to a Local<>. If this MaybeLocal<> is empty,
    /// V8 will crash the process.
    #[inline(always)]
    pub unsafe fn to_local_checked_promise(this: *mut Self) -> Local<Promise> {
        if (*this).is_empty() {
            to_local_empty();
        }
        (*this).local
    }
}
