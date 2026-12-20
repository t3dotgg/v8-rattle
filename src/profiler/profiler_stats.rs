// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profiler-stats.cc, src/profiler/profiler-stats.h

use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::src::base::platform::platform::OS;

/// Stats are used to diagnose the reasons for dropped or unnattributed frames.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerStats {
    pub counts: [atomic<i32, AtomicBaseTrue<i32>>; ProfilerStatsReason::NumberOfReasons as usize],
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
    pub unsafe fn instance() -> *mut Self { INSTANCE_STATS.p() }
}

pub static INSTANCE_STATS: rt::Global<ProfilerStats> = rt::Global::zeroed();

impl ProfilerStats {
    pub unsafe fn add_reason(this: *mut Self, reason: ProfilerStatsReason) {
        AtomicBaseTrue::<i32>::fetch_add(
            (&raw mut (*this).counts as *mut atomic<i32, AtomicBaseTrue<i32>>).offset(reason as isize)
                as *mut AtomicBaseTrue<i32>,
            1,
            MEMORY_ORDER_RELAXED,
        );
    }

    pub unsafe fn clear(this: *mut Self) {
        for i in 0..ProfilerStatsReason::NumberOfReasons as i32 {
            __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::store(
                &raw mut (*(&raw mut (*this).counts as *mut atomic<i32, AtomicBaseTrue<i32>>).offset(i as isize))
                    .base
                    .base,
                0,
                MEMORY_ORDER_RELAXED,
            );
        }
    }

    pub unsafe fn print(this: *const Self) {
        OS::print(c"ProfilerStats:\n".as_ptr(), rt::va!());
        for i in 0..ProfilerStatsReason::NumberOfReasons as i32 {
            OS::print(
                c"  %-30s\t\t %d\n".as_ptr(),
                rt::va!(
                    Self::reason_to_string(ProfilerStatsReason::from_raw(i as u32)),
                    __atomic_base::<i32, __cxx_atomic_base_impl<i32>>::load(
                        &raw const (*(&raw const (*this).counts as *const atomic<i32, AtomicBaseTrue<i32>>)
                            .offset(i as isize))
                        .base
                        .base,
                        MEMORY_ORDER_RELAXED
                    )
                ),
            );
        }
    }

    pub unsafe fn reason_to_string(reason: ProfilerStatsReason) -> *const i8 {
        match reason {
            ProfilerStatsReason::TickBufferFull => c"kTickBufferFull".as_ptr(),
            ProfilerStatsReason::IsolateNotLocked => c"kIsolateNotLocked".as_ptr(),
            ProfilerStatsReason::SimulatorFillRegistersFailed => c"kSimulatorFillRegistersFailed".as_ptr(),
            ProfilerStatsReason::NoFrameRegion => c"kNoFrameRegion".as_ptr(),
            ProfilerStatsReason::InCallOrApply => c"kInCallOrApply".as_ptr(),
            ProfilerStatsReason::NoSymbolizedFrames => c"kNoSymbolizedFrames".as_ptr(),
            ProfilerStatsReason::NullPC => c"kNullPC".as_ptr(),
            ProfilerStatsReason::NumberOfReasons => c"kNumberOfReasons".as_ptr(),
        }
    }
}
