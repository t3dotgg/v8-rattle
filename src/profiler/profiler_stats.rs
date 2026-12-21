// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profiler-stats.cc, src/profiler/profiler-stats.h

use crate::lib::atomic::{MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::src::base::platform::platform::OS;
use rt::{Place as _, Ptr, Text as _};

/// Stats are used to diagnose the reasons for dropped or unnattributed frames.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerStats {
    pub counts: [atomic<i32, __atomic_base<i32>>; ProfilerStatsReason::NumberOfReasons as usize],
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProfilerStatsReason {
    /// Reasons we fail to record a TickSample.
    TickBufferFull,
    IsolateNotLocked,
    /// These all generate a TickSample.
    SimulatorFillRegistersFailed,
    NoFrameRegion,
    InCallOrApply,
    NoSymbolizedFrames,
    NullPC,
    NumberOfReasons,
}

impl ProfilerStatsReason {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::NumberOfReasons as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ProfilerStats {
    #[inline]
    pub unsafe fn instance() -> Ptr<Self> { INSTANCE_STATS.p() }
}

pub static INSTANCE_STATS: rt::Global<ProfilerStats> = rt::Global::zeroed();

impl ProfilerStats {
    pub unsafe fn add_reason(&self, reason: ProfilerStatsReason) {
        self.counts
            .p()
            .cast::<atomic<i32, __atomic_base<i32>>>()
            .offset(reason as isize)
            .fetch_add(1, MEMORY_ORDER_RELAXED);
    }

    pub unsafe fn clear(&self) {
        for i in 0..ProfilerStatsReason::NumberOfReasons as i32 {
            self.counts.p().cast::<atomic<i32, __atomic_base<i32>>>().offset(i as isize).store(0, MEMORY_ORDER_RELAXED);
        }
    }

    pub unsafe fn print(&self) {
        OS::print(c"ProfilerStats:\n".p(), rt::va!());
        for i in 0..ProfilerStatsReason::NumberOfReasons as i32 {
            OS::print(
                c"  %-30s\t\t %d\n".p(),
                rt::va!(
                    Self::reason_to_string(ProfilerStatsReason::from_raw(i as u32)),
                    self.counts
                        .p()
                        .cast::<atomic<i32, __atomic_base<i32>>>()
                        .offset(i as isize)
                        .load(MEMORY_ORDER_RELAXED)
                ),
            );
        }
    }

    pub unsafe fn reason_to_string(reason: ProfilerStatsReason) -> Ptr<i8> {
        match reason {
            ProfilerStatsReason::TickBufferFull => c"kTickBufferFull".p(),
            ProfilerStatsReason::IsolateNotLocked => c"kIsolateNotLocked".p(),
            ProfilerStatsReason::SimulatorFillRegistersFailed => c"kSimulatorFillRegistersFailed".p(),
            ProfilerStatsReason::NoFrameRegion => c"kNoFrameRegion".p(),
            ProfilerStatsReason::InCallOrApply => c"kInCallOrApply".p(),
            ProfilerStatsReason::NoSymbolizedFrames => c"kNoSymbolizedFrames".p(),
            ProfilerStatsReason::NullPC => c"kNullPC".p(),
            ProfilerStatsReason::NumberOfReasons => c"kNumberOfReasons".p(),
        }
    }
}
