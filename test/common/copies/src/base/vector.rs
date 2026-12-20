// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::src::base::vector::ConstVector;

impl ConstVector<i8> {
    #[inline]
    pub unsafe fn cbegin(self) -> *const i8 { self.span.data() }
}
