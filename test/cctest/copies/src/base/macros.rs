// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::include::v8_local_handle::{Local_ArrayBufferBase, Local_String_, MaybeLocal_String_};
use crate::src::base::macros::Use;

impl Use {
    #[inline]
    pub unsafe fn new_Local_ArrayBufferBase(p1: *mut Local_ArrayBufferBase) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_Local_String_(p1: *mut Local_String_) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn new_MaybeLocal_String_(p1: *mut MaybeLocal_String_) -> Self { Self { _empty: 0 } }
}
