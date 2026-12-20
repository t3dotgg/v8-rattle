// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::include::v8_local_handle::Local_Value;
use crate::src::base::macros::Use;

impl Use {
    #[inline]
    pub unsafe fn new_Local_Value(p1: *mut Local_Value) -> Self { Self { _empty: 0 } }
}
