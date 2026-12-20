// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/time.h

use crate::src::base::bits::SignedSaturatedSub64;
use crate::src::base::platform::time::{ThreadTicks, Time, TimeBase, TimeDelta, TimeTicks};

impl TimeBase<TimeTicks> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: TimeTicks) -> *mut TimeTicks {
        (*this).us_ = other.base.us_;
        this as *mut TimeTicks
    }

    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, delta: TimeDelta) -> *mut TimeTicks {
        Self::op_assign(this, (*this).time_internal_op_sub_TimeDelta_const_5745c(delta))
    }
}

impl TimeBase<ThreadTicks> {
    /// Compute the difference between two times.
    #[inline]
    pub unsafe fn op_sub_ThreadTicks(self, other: ThreadTicks) -> TimeDelta {
        TimeDelta::FromMicroseconds(self.us_.wrapping_sub(other.base.us_))
    }
}

impl TimeBase<Time> {
    #[inline]
    pub unsafe fn op_sub(self, other: Time) -> TimeDelta {
        TimeDelta::FromMicroseconds(self.us_.wrapping_sub(other.base.us_))
    }

    #[inline]
    pub unsafe fn time_internal_op_sub_TimeDelta_const_ee9ac(self, delta: TimeDelta) -> Time {
        Time::new_isize(SignedSaturatedSub64(delta.delta_, self.us_).wrapping_neg())
    }
}
