// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/macros.h

use crate::src::base::macros::Use;

impl Use {
    #[inline]
    pub unsafe fn new_i32(p1: *mut i32) -> Self { Self { _empty: 0 } }
}
