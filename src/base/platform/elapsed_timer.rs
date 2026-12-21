// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/elapsed-timer.h

use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElapsedTimer {
    pub start_ticks: TimeTicks,
}

impl ElapsedTimer {
    #[inline(always)]
    pub unsafe fn paused_elapsed_value(&self) -> Ptr<TimeDelta> {
        Ptr::new(&raw const self.start_ticks as *mut TimeDelta)
    }
}

impl ElapsedTimer {
    #[inline]
    pub unsafe fn new() -> Self { Self { start_ticks: TimeTicks::new() } }

    /// Starts this timer. Once started a timer can be checked with
    /// |elapsed()| or |has_expired()|, and may be restarted using |restart()|.
    /// This method must not be called on an already started timer.
    #[inline]
    pub unsafe fn start(&self) { self.start_with_now(Self::now()); }

    #[inline]
    pub unsafe fn start_with_now(&self, now: TimeTicks) {
        // DCHECK(!now.is_null());
        rt::dcheck!(!self.is_started());
        self.set_start_ticks(now);
        rt::dcheck!(self.is_started());
    }

    /// Stops this timer. Must not be called on a timer that was not
    /// started before.
    #[inline]
    pub unsafe fn stop(&self) {
        rt::dcheck!(self.is_started());
        self.set_start_ticks(TimeTicks::new());
        rt::dcheck!(!self.is_started());
    }

    /// Returns |true| if this timer was started previously.
    #[inline]
    // DCHECK(!paused);
    // DCHECK_NE(started, start_ticks.is_null());
    pub unsafe fn is_started(self) -> bool { !self.start_ticks.is_null() }

    /// Restarts the timer and returns the time elapsed since the previous start.
    /// This method is equivalent to obtaining the elapsed time with |elapsed()|
    /// and then starting the timer again, but does so in one single operation,
    /// avoiding the need to obtain the clock value twice. It may only be called
    /// on a previously started timer.
    #[inline]
    pub unsafe fn restart(&self) -> TimeDelta { self.restart_with_now(Self::now()) }

    #[inline]
    pub unsafe fn restart_with_now(&self, now: TimeTicks) -> TimeDelta {
        // DCHECK(!now.is_null());
        rt::dcheck!(self.is_started());
        let elapsed = now.sub(self.start_ticks);
        rt::dcheck!(elapsed.in_microseconds() >= 0);
        self.set_start_ticks(now);
        rt::dcheck!(self.is_started());
        elapsed
    }

    #[inline]
    pub unsafe fn pause(&self) { self.pause_with_now(Self::now()); }

    #[inline]
    pub unsafe fn pause_with_now(&self, now: TimeTicks) {
        let elapsed = self.elapsed_with_now(now);
        rt::dcheck!(self.is_started());
        self.set_paused_elapsed(elapsed);
    }

    #[inline]
    pub unsafe fn resume(&self) { self.resume_with_now(Self::now()); }

    #[inline]
    pub unsafe fn resume_with_now(&self, now: TimeTicks) {
        // DCHECK(!now.is_null());
        // DCHECK(started);
        // DCHECK(paused);
        let elapsed = self.paused_elapsed();
        self.set_start_ticks(now.sub_time_delta(elapsed));
        rt::dcheck!(self.is_started());
    }

    /// Returns the time elapsed since the previous start. This method may only
    /// be called on a previously started timer.
    #[inline]
    pub unsafe fn elapsed(&self) -> TimeDelta {
        let a = Self::now();
        self.elapsed_with_now(a)
    }

    #[inline]
    pub unsafe fn elapsed_with_now(self, now: TimeTicks) -> TimeDelta {
        // DCHECK(!now.is_null());
        rt::dcheck!(self.is_started());
        let elapsed = now.sub(self.start_ticks());
        rt::dcheck!(elapsed.in_microseconds() >= 0);
        elapsed
    }

    /// Returns |true| if the specified |time_delta| has elapsed since the
    /// previous start, or |false| if not. This method may only be called on
    /// a previously started timer.
    #[inline]
    // DCHECK(is_started());
    pub unsafe fn has_expired(&self, time_delta: TimeDelta) -> bool {
        ge(self.elapsed().cmp(time_delta), CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline(always)]
    pub unsafe fn now() -> TimeTicks {
        let now = TimeTicks::now();
        // DCHECK(!now.is_null());
        now
    }

    #[inline]
    pub unsafe fn paused_elapsed(&self) -> TimeDelta {
        // Only used started since paused_elapsed can be 0.
        // DCHECK(paused);
        // DCHECK(started);
        *self.paused_elapsed_value()
    }

    #[inline]
    pub unsafe fn set_paused_elapsed(&self, delta: TimeDelta) {
        // DCHECK(paused);
        // DCHECK(started);
        *self.paused_elapsed_value().m() = delta;
    }

    #[inline]
    // DCHECK(!paused);
    pub unsafe fn start_ticks(self) -> TimeTicks { self.start_ticks }

    #[inline]
    pub unsafe fn set_start_ticks(&self, start_ticks: TimeTicks) {
        // DCHECK(!paused);
        self.m().start_ticks = start_ticks;
    }
}

/// Helper that times a scoped region and records the elapsed time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopedTimer {
    pub timer: ElapsedTimer,
    pub location: Ptr<TimeDelta>,
}

impl ScopedTimer {
    #[inline]
    pub unsafe fn new(location: Ptr<TimeDelta>) -> Self {
        let this = Self { timer: ElapsedTimer::new(), location };
        if !this.location.is_null() {
            this.timer.start();
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.location.is_null() {
            let a = self.timer.elapsed();
            self.location.add_assign(a);
        }
    }
}

impl rt::Destroy for ScopedTimer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopedTimer) { ScopedTimer::destroy(&*this) }
}
