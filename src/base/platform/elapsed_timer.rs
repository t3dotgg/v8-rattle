// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/elapsed-timer.h

use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimer {
    pub start_ticks: TimeTicks,
}

impl ElapsedTimer {
    #[inline(always)]
    pub unsafe fn paused_elapsed_value(&self) -> *mut TimeDelta { &raw const self.start_ticks as *mut TimeDelta }
}

impl ElapsedTimer {
    #[inline]
    pub unsafe fn new() -> Self { Self { start_ticks: TimeTicks::new() } }

    /// Starts this timer. Once started a timer can be checked with
    /// |elapsed()| or |has_expired()|, and may be restarted using |restart()|.
    /// This method must not be called on an already started timer.
    #[inline]
    pub unsafe fn start(this: *mut Self) { Self::start_with_now(this, Self::now()); }

    #[inline]
    pub unsafe fn start_with_now(this: *mut Self, now: TimeTicks) {
        // DCHECK(!now.IsNull());
        rt::dcheck!(!(*this).is_started());
        Self::set_start_ticks(this, now);
        rt::dcheck!((*this).is_started());
    }

    /// Stops this timer. Must not be called on a timer that was not
    /// started before.
    #[inline]
    pub unsafe fn stop(this: *mut Self) {
        rt::dcheck!((*this).is_started());
        Self::set_start_ticks(this, TimeTicks::new());
        rt::dcheck!(!(*this).is_started());
    }

    /// Returns |true| if this timer was started previously.
    #[inline]
    // DCHECK(!paused);
    // DCHECK_NE(started, start_ticks.IsNull());
    pub unsafe fn is_started(self) -> bool { !self.start_ticks.base.is_null() }

    /// Restarts the timer and returns the time elapsed since the previous start.
    /// This method is equivalent to obtaining the elapsed time with |elapsed()|
    /// and then starting the timer again, but does so in one single operation,
    /// avoiding the need to obtain the clock value twice. It may only be called
    /// on a previously started timer.
    #[inline]
    pub unsafe fn restart(this: *mut Self) -> TimeDelta { Self::restart_with_now(this, Self::now()) }

    #[inline]
    pub unsafe fn restart_with_now(this: *mut Self, now: TimeTicks) -> TimeDelta {
        // DCHECK(!now.IsNull());
        rt::dcheck!((*this).is_started());
        let elapsed = now.base.sub((*this).start_ticks);
        rt::dcheck!(TimeDelta::in_microseconds(&raw const elapsed) >= 0);
        Self::set_start_ticks(this, now);
        rt::dcheck!((*this).is_started());
        elapsed
    }

    #[inline]
    pub unsafe fn pause(this: *mut Self) { Self::pause_with_now(this, Self::now()); }

    #[inline]
    pub unsafe fn pause_with_now(this: *mut Self, now: TimeTicks) {
        let elapsed = (*this).elapsed_with_now(now);
        rt::dcheck!((*this).is_started());
        Self::set_paused_elapsed(this, elapsed);
    }

    #[inline]
    pub unsafe fn resume(this: *mut Self) { Self::resume_with_now(this, Self::now()); }

    #[inline]
    pub unsafe fn resume_with_now(this: *mut Self, now: TimeTicks) {
        // DCHECK(!now.IsNull());
        // DCHECK(started);
        // DCHECK(paused);
        let elapsed = Self::paused_elapsed(this);
        Self::set_start_ticks(this, now.base.sub_time_delta(elapsed));
        rt::dcheck!((*this).is_started());
    }

    /// Returns the time elapsed since the previous start. This method may only
    /// be called on a previously started timer.
    #[inline]
    pub unsafe fn elapsed(this: *const Self) -> TimeDelta {
        let a = Self::now();
        (*this).elapsed_with_now(a)
    }

    #[inline]
    pub unsafe fn elapsed_with_now(self, now: TimeTicks) -> TimeDelta {
        // DCHECK(!now.IsNull());
        rt::dcheck!(self.is_started());
        let elapsed = now.base.sub(self.start_ticks());
        rt::dcheck!(TimeDelta::in_microseconds(&raw const elapsed) >= 0);
        elapsed
    }

    /// Returns |true| if the specified |time_delta| has elapsed since the
    /// previous start, or |false| if not. This method may only be called on
    /// a previously started timer.
    #[inline]
    // DCHECK(is_started());
    pub unsafe fn has_expired(this: *const Self, time_delta: TimeDelta) -> bool {
        ge(Self::elapsed(this).cmp(time_delta), CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline(always)]
    pub unsafe fn now() -> TimeTicks {
        let now = TimeTicks::now();
        // DCHECK(!now.IsNull());
        now
    }

    #[inline]
    pub unsafe fn paused_elapsed(this: *mut Self) -> TimeDelta {
        // Only used started since paused_elapsed can be 0.
        // DCHECK(paused);
        // DCHECK(started);
        *(*this).paused_elapsed_value()
    }

    #[inline]
    pub unsafe fn set_paused_elapsed(this: *mut Self, delta: TimeDelta) {
        // DCHECK(paused);
        // DCHECK(started);
        *(*this).paused_elapsed_value() = delta;
    }

    #[inline]
    // DCHECK(!paused);
    pub unsafe fn start_ticks(self) -> TimeTicks { self.start_ticks }

    #[inline]
    pub unsafe fn set_start_ticks(this: *mut Self, start_ticks: TimeTicks) {
        // DCHECK(!paused);
        (*this).start_ticks = start_ticks;
    }
}

/// Helper that times a scoped region and records the elapsed time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTimer {
    pub timer: ElapsedTimer,
    pub location: *mut TimeDelta,
}

impl ScopedTimer {
    #[inline]
    pub unsafe fn new(location: *mut TimeDelta) -> Self {
        let mut this = Self { timer: ElapsedTimer::new(), location };
        if !this.location.is_null() {
            ElapsedTimer::start(&raw mut this.timer);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).location.is_null() {
            let a = ElapsedTimer::elapsed(&raw const (*this).timer);
            TimeDelta::add_assign((*this).location, a);
        }
    }
}

impl rt::Destroy for ScopedTimer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedTimer) { ScopedTimer::destroy(this) }
}
