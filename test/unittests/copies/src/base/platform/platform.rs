// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/platform.h

use crate::lib::compare::strong_ordering;
use crate::src::base::platform::platform::StackSlot;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn cmp(slot: StackSlot, other: Ptr<rt::c_void>) -> strong_ordering {
    let r = StackSlot::new(other).value;
    if slot.value < r {
        strong_ordering::LESS
    } else if slot.value > r {
        strong_ordering::GREATER
    } else {
        strong_ordering::EQUAL
    }
}
