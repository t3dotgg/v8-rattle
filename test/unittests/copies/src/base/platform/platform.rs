// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform.h

use crate::lib::__compare::ordering::strong_ordering;
use crate::src::base::platform::platform::Stack_StackSlot;

#[inline]
pub unsafe fn op_cmp_void_ptr(slot: Stack_StackSlot, other: *mut rt::c_void) -> strong_ordering {
    let r_1 = Stack_StackSlot::new(other).value;
    if slot.value < r_1 {
        strong_ordering::less
    } else if slot.value > r_1 {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}
