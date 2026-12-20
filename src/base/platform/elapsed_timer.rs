// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/elapsed-timer.h

use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, op_ge_strong_ordering};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimer {
    pub start_ticks_: TimeTicks,
}

impl ElapsedTimer {
    #[inline(always)]
    pub unsafe fn paused_elapsed_(&self) -> *mut TimeDelta { &raw const self.start_ticks_ as *mut TimeDelta }
}

impl ElapsedTimer {
    #[inline]
    pub unsafe fn new() -> Self { Self { start_ticks_: TimeTicks::new() } }

    /// Starts this timer. Once started a timer can be checked with
    /// |Elapsed()| or |HasExpired()|, and may be restarted using |Restart()|.
    /// This method must not be called on an already started timer.
    #[inline]
    pub unsafe fn Start(this: *mut Self) { Self::Start_TimeTicks(this, Self::Now()); }

    #[inline]
    pub unsafe fn Start_TimeTicks(this: *mut Self, now: TimeTicks) { Self::set_start_ticks(this, now); }

    /// Stops this timer. Must not be called on a timer that was not
    /// started before.
    #[inline]
    pub unsafe fn Stop(this: *mut Self) { Self::set_start_ticks(this, TimeTicks::new()); }

    /// Returns |true| if this timer was started previously.
    #[inline]
    pub unsafe fn IsStarted(self) -> bool { !self.start_ticks_.base.IsNull() }

    /// Restarts the timer and returns the time elapsed since the previous start.
    /// This method is equivalent to obtaining the elapsed time with |Elapsed()|
    /// and then starting the timer again, but does so in one single operation,
    /// avoiding the need to obtain the clock value twice. It may only be called
    /// on a previously started timer.
    #[inline]
    pub unsafe fn Restart(this: *mut Self) -> TimeDelta { Self::Restart_TimeTicks(this, Self::Now()) }

    #[inline]
    pub unsafe fn Restart_TimeTicks(this: *mut Self, now: TimeTicks) -> TimeDelta {
        let elapsed = now.base.op_sub_TimeTicks((*this).start_ticks_);
        Self::set_start_ticks(this, now);
        elapsed
    }

    #[inline]
    pub unsafe fn Pause(this: *mut Self) { Self::Pause_TimeTicks(this, Self::Now()); }

    #[inline]
    pub unsafe fn Pause_TimeTicks(this: *mut Self, now: TimeTicks) {
        let elapsed = (*this).Elapsed_TimeTicks(now);
        Self::set_paused_elapsed(this, elapsed);
    }

    #[inline]
    pub unsafe fn Resume(this: *mut Self) { Self::Resume_TimeTicks(this, Self::Now()); }

    #[inline]
    pub unsafe fn Resume_TimeTicks(this: *mut Self, now: TimeTicks) {
        let elapsed = Self::paused_elapsed(this);
        Self::set_start_ticks(this, now.base.time_internal_op_sub_TimeDelta_const_5745c(elapsed));
    }

    /// Returns the time elapsed since the previous start. This method may only
    /// be called on a previously started timer.
    #[inline]
    pub unsafe fn Elapsed(this: *const Self) -> TimeDelta {
        let a_1 = Self::Now();
        (*this).Elapsed_TimeTicks(a_1)
    }

    #[inline]
    pub unsafe fn Elapsed_TimeTicks(self, now: TimeTicks) -> TimeDelta {
        let elapsed = now.base.op_sub_TimeTicks(self.start_ticks());
        elapsed
    }

    /// Returns |true| if the specified |time_delta| has elapsed since the
    /// previous start, or |false| if not. This method may only be called on
    /// a previously started timer.
    #[inline]
    pub unsafe fn HasExpired(this: *const Self, time_delta: TimeDelta) -> bool {
        op_ge_strong_ordering(Self::Elapsed(this).op_cmp(time_delta), _CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline(always)]
    pub unsafe fn Now() -> TimeTicks {
        let now = TimeTicks::Now();
        now
    }

    #[inline]
    pub unsafe fn paused_elapsed(this: *mut Self) -> TimeDelta {
        // Only used started_ since paused_elapsed_ can be 0.
        *(*this).paused_elapsed_()
    }

    #[inline]
    pub unsafe fn set_paused_elapsed(this: *mut Self, delta: TimeDelta) { *(*this).paused_elapsed_() = delta; }

    #[inline]
    pub unsafe fn start_ticks(self) -> TimeTicks { self.start_ticks_ }

    #[inline]
    pub unsafe fn set_start_ticks(this: *mut Self, start_ticks: TimeTicks) { (*this).start_ticks_ = start_ticks; }
}

/// Helper that times a scoped region and records the elapsed time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTimer {
    pub timer_: ElapsedTimer,
    pub location_: *mut TimeDelta,
}

impl rt::Destroy for ScopedTimer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedTimer) { ScopedTimer::dtor(this) }
}

impl ScopedTimer {
    #[inline]
    pub unsafe fn new(location: *mut TimeDelta) -> Self {
        let mut this = Self { timer_: ElapsedTimer::new(), location_: location };
        if !this.location_.is_null() {
            ElapsedTimer::Start(&raw mut this.timer_);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).location_.is_null() {
            let a_1 = ElapsedTimer::Elapsed(&raw const (*this).timer_);
            TimeDelta::op_add_assign((*this).location_, a_1);
        }
    }
}
