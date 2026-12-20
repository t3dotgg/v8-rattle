// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/time.h

use crate::src::base::bits::SignedSaturatedSub64;
use crate::src::base::platform::time::{TimeBase, TimeConstants, TimeDelta, TimeTicks};

impl TimeConstants {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { true }
}

impl TimeDelta {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { self.delta_ == p1.delta_ }
}

impl TimeBase<TimeTicks> {
    /// The amount of time since the origin (or "zero") point. This is a syntactic
    /// convenience to aid in code readability, mainly for debugging/testing use
    /// cases.
    ///
    /// Warning: While the Time subclass has a fixed origin point, the origin for
    /// the other subclasses can vary each time the application is restarted.
    #[inline]
    pub unsafe fn since_origin(self) -> TimeDelta { TimeDelta::FromMicroseconds(self.us_) }

    #[inline]
    pub unsafe fn time_internal_op_sub_TimeDelta_const_5745c(self, delta: TimeDelta) -> TimeTicks {
        TimeTicks::new_isize(SignedSaturatedSub64(delta.delta_, self.us_).wrapping_neg())
    }
}
