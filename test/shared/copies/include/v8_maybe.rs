// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-maybe.h

use crate::include::v8_maybe::Maybe_i32;

impl Maybe_i32 {
    #[inline(always)]
    pub unsafe fn ToChecked(this: *const Self) -> i32 { Self::FromJust_const(this) }
}
