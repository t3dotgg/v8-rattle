// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/stats-collector.h

use crate::src::base::platform::time::{TimeBase_TimeTicks, TimeDelta};
use crate::src::heap::cppgc_internal::stats_collector::{
    StatsCollector_InternalScope_0_0, StatsCollector_InternalScope_0_1,
};

impl StatsCollector_InternalScope_0_1 {
    #[inline]
    pub unsafe fn DecreaseStartTimeForTesting(this: *mut Self, delta: TimeDelta) {
        TimeBase_TimeTicks::op_sub_assign(&raw mut (*this).start_time_.base, delta);
    }
}

impl StatsCollector_InternalScope_0_0 {
    #[inline]
    pub unsafe fn DecreaseStartTimeForTesting(this: *mut Self, delta: TimeDelta) {
        TimeBase_TimeTicks::op_sub_assign(&raw mut (*this).start_time_.base, delta);
    }
}
