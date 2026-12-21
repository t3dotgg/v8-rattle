// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters-scopes.h

use crate::include::v8_callbacks::LogEventStatus;
use crate::lib::memory::NewWith3Values;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{NestedTimedHistogram, TimedHistogram};
use crate::src::logging::log::V8FileLogger;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::logging::counters::Histogram};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseTimedHistogramScope {
    pub timer: ElapsedTimer,
    pub histogram: Ptr<TimedHistogram>,
}

impl BaseTimedHistogramScope {
    #[inline]
    pub unsafe fn new(histogram: Ptr<TimedHistogram>) -> Self { Self { timer: ElapsedTimer::new(), histogram } }

    #[inline]
    pub unsafe fn start_internal(&self) {
        // DCHECK(histogram->ToggleRunningState(true));
        self.timer.start();
    }

    #[inline]
    pub unsafe fn stop_internal(&self) -> TimeDelta {
        // DCHECK(histogram->ToggleRunningState(false));
        let elapsed = self.timer.elapsed();
        self.histogram.add_timed_sample(elapsed);
        self.timer.stop();
        elapsed
    }

    #[inline(always)]
    pub unsafe fn start(&self) {
        if self.histogram.enabled() {
            self.start_internal();
        }
    }

    /// Stops the timer, records the elapsed time in the histogram, and also
    /// returns the elapsed time if the histogram was enabled. Otherwise, returns
    /// a time of -1 microsecond. This behavior should match TIME_NOT_MEASURED in
    /// v8-script.h.
    #[inline(always)]
    pub unsafe fn stop(&self) -> TimeDelta {
        if !self.histogram.is_null() && self.histogram.enabled() {
            return self.stop_internal();
        }
        TimeDelta::from_microseconds(-1)
    }

    #[inline(always)]
    pub unsafe fn log_start(&self, isolate: Ptr<Isolate>) {
        V8FileLogger::call_event_logger(isolate, self.histogram.name(), LogEventStatus::Start, true);
    }

    #[inline(always)]
    pub unsafe fn log_end(&self, isolate: Ptr<Isolate>) {
        V8FileLogger::call_event_logger(isolate, self.histogram.name(), LogEventStatus::End, true);
    }
}

/// Helper class for scoping a TimedHistogram.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub isolate: Ptr<Isolate>,
    pub result_in_microseconds: Ptr<isize>,
}

rt::derives!(TimedHistogramScope, base: BaseTimedHistogramScope);

impl TimedHistogramScope {
    #[inline]
    pub unsafe fn new(
        histogram: Ptr<TimedHistogram>,
        isolate: Ptr<Isolate>,
        result_in_microseconds: Ptr<isize>,
    ) -> Self {
        let mut this = Self { base: BaseTimedHistogramScope::new(histogram), isolate, result_in_microseconds };
        this.start();
        if !this.isolate.is_null() {
            this.log_start(this.isolate);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        let elapsed = self.stop().in_microseconds();
        if !self.isolate.is_null() {
            self.log_end(self.isolate);
        }
        if !self.result_in_microseconds.is_null() {
            *self.result_in_microseconds.m() = elapsed;
        }
    }
}

impl rt::Destroy for TimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimedHistogramScope) { TimedHistogramScope::destroy(&*this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OptionalTimedHistogramScopeMode {
    TAKE_TIME,
    DONT_TAKE_TIME,
}

/// Helper class for scoping a TimedHistogram.
/// It will not take time for mode = DONT_TAKE_TIME.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalTimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub isolate: Ptr<Isolate>,
    pub mode: OptionalTimedHistogramScopeMode,
}

rt::derives!(OptionalTimedHistogramScope, base: BaseTimedHistogramScope);

impl OptionalTimedHistogramScope {
    #[inline]
    pub unsafe fn new(
        histogram: Ptr<TimedHistogram>,
        isolate: Ptr<Isolate>,
        mode: OptionalTimedHistogramScopeMode,
    ) -> Self {
        let mut this = Self { base: BaseTimedHistogramScope::new(histogram), isolate, mode };
        if !matches!(mode, OptionalTimedHistogramScopeMode::TAKE_TIME) {
            return this;
        }
        this.start();
        this.log_start(this.isolate);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !matches!(self.mode, OptionalTimedHistogramScopeMode::TAKE_TIME) {
            return;
        }
        self.stop();
        self.log_end(self.isolate);
    }
}

rt::forward!(OptionalTimedHistogramScope as NewWith3Values<Ptr<TimedHistogram>, Ptr<Isolate>, OptionalTimedHistogramScopeMode>: new(histogram: Ptr<TimedHistogram>, isolate: Ptr<Isolate>, mode: OptionalTimedHistogramScopeMode) -> Self = Self::new);

/// Helper class for scoping a TimedHistogram, where the histogram is selected at
/// stop time rather than start time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyTimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub result_in_microseconds: Ptr<isize>,
}

rt::derives!(LazyTimedHistogramScope, base: BaseTimedHistogramScope);

impl LazyTimedHistogramScope {
    #[inline]
    pub unsafe fn new(result_in_microseconds: Ptr<isize>) -> Self {
        let this = Self { base: BaseTimedHistogramScope::new(Ptr::null()), result_in_microseconds };
        this.timer.start();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // We should set the histogram before this scope exits.
        let elapsed = self.stop().in_microseconds();
        if !self.result_in_microseconds.is_null() {
            *self.result_in_microseconds.m() = elapsed;
        }
    }

    #[inline]
    pub unsafe fn set_histogram(&self, histogram: Ptr<TimedHistogram>) {
        // DCHECK_IMPLIES(histogram->enabled(), histogram->ToggleRunningState(true));
        self.m().histogram = histogram;
    }
}

impl rt::Destroy for LazyTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyTimedHistogramScope) { LazyTimedHistogramScope::destroy(&*this) }
}

/// Helper class for scoping a NestedHistogramTimer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedTimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub previous_scope: Ptr<NestedTimedHistogramScope>,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(NestedTimedHistogramScope, base: BaseTimedHistogramScope);

impl NestedTimedHistogramScope {
    #[inline]
    pub unsafe fn construct(&self, histogram: Ptr<NestedTimedHistogram>, isolate: Ptr<Isolate>) {
        *self.p().cast::<BaseTimedHistogramScope>().m() = BaseTimedHistogramScope::new(histogram.cast());
        self.m().isolate = isolate;
        self.start();
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.stop(); }

    #[inline]
    pub unsafe fn start_interal(&self) {
        self.m().previous_scope = self.timed_histogram().enter(self.p());
        let now = TimeTicks::now();
        if !self.previous_scope.is_null() {
            self.previous_scope.pause(now);
        }
        self.timer.start_with_now(now);
    }

    #[inline]
    pub unsafe fn stop_internal(&self) {
        self.timed_histogram().leave(self.previous_scope);
        let now = TimeTicks::now();
        let elapsed = self.timer.elapsed_with_now(now);
        self.histogram.add_timed_sample(elapsed);
        if !self.isolate.is_null() {
            self.record_long_task_time(elapsed);
        }
        if !self.previous_scope.is_null() {
            self.previous_scope.resume(now);
        }
    }

    #[inline(always)]
    pub unsafe fn start(&self) {
        if self.histogram.enabled() {
            self.start_interal();
        }
        self.log_start(self.timed_histogram().counters().isolate());
    }

    #[inline(always)]
    pub unsafe fn stop(&self) {
        if self.histogram.enabled() {
            self.stop_internal();
        }
        self.log_end(self.timed_histogram().counters().isolate());
    }

    #[inline]
    pub unsafe fn pause(&self, now: TimeTicks) {
        rt::dcheck!(Histogram::enabled(&*self.histogram));
        self.timer.pause_with_now(now);
    }

    #[inline]
    pub unsafe fn resume(&self, now: TimeTicks) {
        rt::dcheck!(Histogram::enabled(&*self.histogram));
        self.timer.resume_with_now(now);
    }

    #[inline]
    pub unsafe fn record_long_task_time(&self, elapsed: TimeDelta) {
        if self.histogram == self.isolate.counters().execute().cast() {
            let v = elapsed.in_microseconds();
            let p = self.isolate.get_current_long_task_stats().v8_execute_us.p();
            *p.m() = (*p).wrapping_add(v);
        }
    }

    #[inline]
    pub unsafe fn timed_histogram(&self) -> Ptr<NestedTimedHistogram> { self.histogram.cast() }
}

impl rt::Destroy for NestedTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NestedTimedHistogramScope) { NestedTimedHistogramScope::destroy(&*this) }
}

/// Temporarily pause a NestedTimedHistogram when for instance leaving V8 for
/// external callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseNestedTimedHistogramScope {
    pub histogram: Ptr<NestedTimedHistogram>,
    pub previous_scope: Ptr<NestedTimedHistogramScope>,
}

impl PauseNestedTimedHistogramScope {
    #[inline]
    pub unsafe fn new(histogram: Ptr<NestedTimedHistogram>) -> Self {
        let mut this = Self { histogram, previous_scope: Ptr::null() };
        this.previous_scope = this.histogram.enter(Ptr::null());
        if this.is_enabled() {
            this.previous_scope.pause(TimeTicks::now());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.histogram.leave(self.previous_scope);
        if self.is_enabled() {
            self.previous_scope.resume(TimeTicks::now());
        }
    }

    #[inline]
    pub unsafe fn is_enabled(&self) -> bool { !self.previous_scope.is_null() && self.histogram.enabled() }
}

impl rt::Destroy for PauseNestedTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseNestedTimedHistogramScope) { PauseNestedTimedHistogramScope::destroy(&*this) }
}
