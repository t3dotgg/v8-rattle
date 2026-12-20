// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/profiler-stats.cc, src/profiler/profiler-stats.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::platform::OS;

impl ProfilerStats {
    pub unsafe fn AddReason(this: *mut Self, reason: ProfilerStats_Reason) {
        __Cr___atomic_base_b8bb1::<i32>::fetch_add(
            (&raw mut (*this).counts_ as *mut atomic_i32).offset(reason as isize) as *mut __Cr___atomic_base_b8bb1<i32>,
            1,
            memory_order_relaxed,
        );
    }

    pub unsafe fn Clear(this: *mut Self) {
        for i in 0..Self::kNumberOfReasons as i32 {
            <__Cr___atomic_base_65f19<i32>>::store(
                &raw mut (*(&raw mut (*this).counts_ as *mut atomic_i32).offset(i as isize)).base.base,
                0,
                memory_order_relaxed,
            );
        }
    }

    pub unsafe fn Print(this: *const Self) {
        OS::Print(c"ProfilerStats:\n".as_ptr(), rt::va!());
        for i in 0..Self::kNumberOfReasons as i32 {
            OS::Print(
                c"  %-30s\t\t %d\n".as_ptr(),
                rt::va!(
                    Self::ReasonToString(i as ProfilerStats_Reason),
                    <__Cr___atomic_base_65f19<i32>>::__Cr_load_memory_order_const_a0a8f(
                        &raw const (*(&raw const (*this).counts_ as *const atomic_i32).offset(i as isize)).base.base,
                        memory_order_relaxed
                    )
                ),
            );
        }
    }

    pub unsafe fn ReasonToString(reason: ProfilerStats_Reason) -> *const i8 {
        match reason {
            Self::kTickBufferFull => return c"kTickBufferFull".as_ptr(),
            Self::kIsolateNotLocked => return c"kIsolateNotLocked".as_ptr(),
            Self::kSimulatorFillRegistersFailed => return c"kSimulatorFillRegistersFailed".as_ptr(),
            Self::kNoFrameRegion => return c"kNoFrameRegion".as_ptr(),
            Self::kInCallOrApply => return c"kInCallOrApply".as_ptr(),
            Self::kNoSymbolizedFrames => return c"kNoSymbolizedFrames".as_ptr(),
            Self::kNullPC => return c"kNullPC".as_ptr(),
            Self::kNumberOfReasons => return c"kNumberOfReasons".as_ptr(),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

/// Stats are used to diagnose the reasons for dropped or unnattributed frames.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerStats {
    pub counts_: [atomic_i32; ProfilerStats::kNumberOfReasons as usize],
}

pub type ProfilerStats_Reason = u32;
impl ProfilerStats {
    /// Reasons we fail to record a TickSample.
    pub const kTickBufferFull: ProfilerStats_Reason = 0;
    pub const kIsolateNotLocked: ProfilerStats_Reason = 1;
    /// These all generate a TickSample.
    pub const kSimulatorFillRegistersFailed: ProfilerStats_Reason = 2;
    pub const kNoFrameRegion: ProfilerStats_Reason = 3;
    pub const kInCallOrApply: ProfilerStats_Reason = 4;
    pub const kNoSymbolizedFrames: ProfilerStats_Reason = 5;
    pub const kNullPC: ProfilerStats_Reason = 6;
    pub const kNumberOfReasons: ProfilerStats_Reason = 7;

    #[inline]
    pub unsafe fn Instance() -> *mut Self { ProfilerStats_Instance_stats.p() }
}

pub static ProfilerStats_Instance_stats: rt::Global<ProfilerStats> = rt::Global::zeroed();
