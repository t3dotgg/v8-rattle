// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/register-allocator.h

use crate::src::compiler::backend::register_allocator::DoubleEndedSplitVector;

impl DoubleEndedSplitVector<i32> {
    #[inline]
    // DCHECK_LT(position, size());
    pub unsafe fn index(this: *mut Self, position: usize) -> *mut i32 { (*this).data_begin.add(position) }
}
