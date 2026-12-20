// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/time.h

use crate::src::base::platform::time::{ThreadTicks, Time, TimeBase, TimeDelta, TimeTicks};

impl TimeBase<TimeTicks> {
    #[inline]
    pub unsafe fn assign(this: *mut Self, other: TimeTicks) -> *mut TimeTicks {
        (*this).us = other.base.us;
        this as *mut TimeTicks
    }

    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, delta: TimeDelta) -> *mut TimeTicks {
        Self::assign(this, (*this).sub_time_delta(delta))
    }
}

impl TimeBase<ThreadTicks> {
    /// Compute the difference between two times.
    #[inline]
    pub unsafe fn sub(self, other: ThreadTicks) -> TimeDelta {
        TimeDelta::from_microseconds(self.us.wrapping_sub(other.base.us))
    }
}

impl TimeBase<Time> {
    #[inline]
    pub unsafe fn sub(self, other: Time) -> TimeDelta {
        TimeDelta::from_microseconds(self.us.wrapping_sub(other.base.us))
    }
}
