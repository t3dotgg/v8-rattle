// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator.h

use crate::src::compiler::backend::register_allocator::DoubleEndedSplitVector;
use rt::{Place as _, Ptr, Text as _};

impl DoubleEndedSplitVector<i32> {
    #[inline]
    // DCHECK_LT(position, size());
    pub unsafe fn index(&self, position: usize) -> Ptr<i32> { self.data_begin.add(position) }
}
