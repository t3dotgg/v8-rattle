// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/time.h

use crate::src::base::platform::time::{ThreadTicks, Time, TimeBase, TimeDelta, TimeTicks};
use rt::{Place as _, Ptr, Text as _};

impl TimeBase<TimeTicks> {
    #[inline]
    pub unsafe fn assign(&self, other: TimeTicks) -> Ptr<TimeTicks> {
        self.m().us = other.us;
        self.p().cast()
    }

    #[inline]
    pub unsafe fn sub_assign(&self, delta: TimeDelta) -> Ptr<TimeTicks> { self.assign((*self).sub_time_delta(delta)) }
}

impl TimeBase<ThreadTicks> {
    /// Compute the difference between two times.
    #[inline]
    pub unsafe fn sub(self, other: ThreadTicks) -> TimeDelta {
        TimeDelta::from_microseconds(self.us.wrapping_sub(other.us))
    }
}

impl TimeBase<Time> {
    #[inline]
    pub unsafe fn sub(self, other: Time) -> TimeDelta { TimeDelta::from_microseconds(self.us.wrapping_sub(other.us)) }
}
