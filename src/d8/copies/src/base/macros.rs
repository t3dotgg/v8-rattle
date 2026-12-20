// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::include::v8_local_handle::MaybeLocal_Number;
use crate::lib::__bit_reference::__bit_reference_vector_bool_1;
use crate::src::base::macros::Use;

impl Use {
    #[inline]
    pub unsafe fn new___bit_reference_vector_bool_1(p1: *mut __bit_reference_vector_bool_1) -> Self {
        Self { _empty: 0 }
    }

    #[inline]
    pub unsafe fn new_MaybeLocal_Number(p1: *mut MaybeLocal_Number) -> Self { Self { _empty: 0 } }
}
