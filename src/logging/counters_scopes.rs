// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters-scopes.h

use std::ptr;
use crate::include::v8_callbacks::LogEventStatus;
use crate::include::v8_maybe::Dtor;
use crate::lib::memory::NewWith3Values;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, Histogram, NestedTimedHistogram, TimedHistogram};
use crate::src::logging::log::V8FileLogger;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseTimedHistogramScope {
    pub timer: ElapsedTimer,
    pub histogram: *mut TimedHistogram,
}

impl BaseTimedHistogramScope {
    #[inline]
    pub unsafe fn new(histogram: *mut TimedHistogram) -> Self { Self { timer: ElapsedTimer::new(), histogram } }

    #[inline]
    pub unsafe fn start_internal(this: *mut Self) {
        // DCHECK(histogram->ToggleRunningState(true));
        ElapsedTimer::start(&raw mut (*this).timer);
    }

    #[inline]
    pub unsafe fn stop_internal(this: *mut Self) -> TimeDelta {
        // DCHECK(histogram->ToggleRunningState(false));
        let elapsed = ElapsedTimer::elapsed(&raw const (*this).timer);
        TimedHistogram::add_timed_sample((*this).histogram, elapsed);
        ElapsedTimer::stop(&raw mut (*this).timer);
        elapsed
    }

    #[inline(always)]
    pub unsafe fn start(this: *mut Self) {
        if Histogram::enabled((*this).histogram as *mut Histogram) {
            Self::start_internal(this);
        }
    }

    /// Stops the timer, records the elapsed time in the histogram, and also
    /// returns the elapsed time if the histogram was enabled. Otherwise, returns
    /// a time of -1 microsecond. This behavior should match TIME_NOT_MEASURED in
    /// v8-script.h.
    #[inline(always)]
    pub unsafe fn stop(this: *mut Self) -> TimeDelta {
        if !(*this).histogram.is_null() && Histogram::enabled((*this).histogram as *mut Histogram) {
            return Self::stop_internal(this);
        }
        TimeDelta::from_microseconds(-1)
    }

    #[inline(always)]
    pub unsafe fn log_start(this: *mut Self, isolate: *mut Isolate) {
        V8FileLogger::call_event_logger(
            isolate,
            Histogram::name((*this).histogram as *const Histogram),
            LogEventStatus::Start,
            true,
        );
    }

    #[inline(always)]
    pub unsafe fn log_end(this: *mut Self, isolate: *mut Isolate) {
        V8FileLogger::call_event_logger(
            isolate,
            Histogram::name((*this).histogram as *const Histogram),
            LogEventStatus::End,
            true,
        );
    }
}

/// Helper class for scoping a TimedHistogram.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub isolate: *mut Isolate,
    pub result_in_microseconds: *mut isize,
}

impl TimedHistogramScope {
    #[inline]
    pub unsafe fn new(
        histogram: *mut TimedHistogram,
        isolate: *mut Isolate,
        result_in_microseconds: *mut isize,
    ) -> Self {
        let mut this = Self { base: BaseTimedHistogramScope::new(histogram), isolate, result_in_microseconds };
        BaseTimedHistogramScope::start(&raw mut this as *mut BaseTimedHistogramScope);
        if !this.isolate.is_null() {
            BaseTimedHistogramScope::log_start(&raw mut this as *mut BaseTimedHistogramScope, this.isolate);
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let elapsed = TimeDelta::in_microseconds(&BaseTimedHistogramScope::stop(this as *mut BaseTimedHistogramScope));
        if !(*this).isolate.is_null() {
            BaseTimedHistogramScope::log_end(this as *mut BaseTimedHistogramScope, (*this).isolate);
        }
        if !(*this).result_in_microseconds.is_null() {
            *(*this).result_in_microseconds = elapsed;
        }
    }
}

impl rt::Destroy for TimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimedHistogramScope) { TimedHistogramScope::destroy(this) }
}

rt::forward!(TimedHistogramScope as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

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
    pub isolate: *mut Isolate,
    pub mode: OptionalTimedHistogramScopeMode,
}

impl OptionalTimedHistogramScope {
    #[inline]
    pub unsafe fn new(
        histogram: *mut TimedHistogram,
        isolate: *mut Isolate,
        mode: OptionalTimedHistogramScopeMode,
    ) -> Self {
        let mut this = Self { base: BaseTimedHistogramScope::new(histogram), isolate, mode };
        if !matches!(mode, OptionalTimedHistogramScopeMode::TAKE_TIME) {
            return this;
        }
        BaseTimedHistogramScope::start(&raw mut this as *mut BaseTimedHistogramScope);
        BaseTimedHistogramScope::log_start(&raw mut this as *mut BaseTimedHistogramScope, this.isolate);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !matches!((*this).mode, OptionalTimedHistogramScopeMode::TAKE_TIME) {
            return;
        }
        BaseTimedHistogramScope::stop(this as *mut BaseTimedHistogramScope);
        BaseTimedHistogramScope::log_end(this as *mut BaseTimedHistogramScope, (*this).isolate);
    }
}

rt::forward!(OptionalTimedHistogramScope as NewWith3Values<*mut TimedHistogram, *mut Isolate, OptionalTimedHistogramScopeMode, (), ()>: new(histogram: *mut TimedHistogram, isolate: *mut Isolate, mode: OptionalTimedHistogramScopeMode) -> Self = Self::new);
rt::forward!(OptionalTimedHistogramScope as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

/// Helper class for scoping a TimedHistogram, where the histogram is selected at
/// stop time rather than start time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyTimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub result_in_microseconds: *mut isize,
}

impl LazyTimedHistogramScope {
    #[inline]
    pub unsafe fn new(result_in_microseconds: *mut isize) -> Self {
        let mut this = Self { base: BaseTimedHistogramScope::new(ptr::null_mut()), result_in_microseconds };
        ElapsedTimer::start(&raw mut this.base.timer);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // We should set the histogram before this scope exits.
        let elapsed = TimeDelta::in_microseconds(&BaseTimedHistogramScope::stop(this as *mut BaseTimedHistogramScope));
        if !(*this).result_in_microseconds.is_null() {
            *(*this).result_in_microseconds = elapsed;
        }
    }

    #[inline]
    pub unsafe fn set_histogram(this: *mut Self, histogram: *mut TimedHistogram) {
        // DCHECK_IMPLIES(histogram->enabled(), histogram->ToggleRunningState(true));
        (*this).base.histogram = histogram;
    }
}

impl rt::Destroy for LazyTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyTimedHistogramScope) { LazyTimedHistogramScope::destroy(this) }
}

/// Helper class for scoping a NestedHistogramTimer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedTimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub previous_scope: *mut NestedTimedHistogramScope,
    pub isolate: *mut Isolate,
}

impl NestedTimedHistogramScope {
    #[inline]
    pub unsafe fn construct(this: *mut Self, histogram: *mut NestedTimedHistogram, isolate: *mut Isolate) {
        *(this as *mut BaseTimedHistogramScope) = BaseTimedHistogramScope::new(histogram as *mut TimedHistogram);
        (*this).isolate = isolate;
        Self::start(this);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Self::stop(this); }

    #[inline]
    pub unsafe fn start_interal(this: *mut Self) {
        (*this).previous_scope = NestedTimedHistogram::enter(Self::timed_histogram(this), this);
        let now = TimeTicks::now();
        if !(*this).previous_scope.is_null() {
            Self::pause((*this).previous_scope, now);
        }
        ElapsedTimer::start_with_now(&raw mut (*this).base.timer, now);
    }

    #[inline]
    pub unsafe fn stop_internal(this: *mut Self) {
        NestedTimedHistogram::leave(Self::timed_histogram(this), (*this).previous_scope);
        let now = TimeTicks::now();
        let elapsed = (*this).base.timer.elapsed_with_now(now);
        TimedHistogram::add_timed_sample((*this).base.histogram, elapsed);
        if !(*this).isolate.is_null() {
            Self::record_long_task_time(this, elapsed);
        }
        if !(*this).previous_scope.is_null() {
            Self::resume((*this).previous_scope, now);
        }
    }

    #[inline(always)]
    pub unsafe fn start(this: *mut Self) {
        if Histogram::enabled((*this).base.histogram as *mut Histogram) {
            Self::start_interal(this);
        }
        BaseTimedHistogramScope::log_start(
            this as *mut BaseTimedHistogramScope,
            Counters::isolate(Histogram::counters(&raw const (*Self::timed_histogram(this)).base.base)),
        );
    }

    #[inline(always)]
    pub unsafe fn stop(this: *mut Self) {
        if Histogram::enabled((*this).base.histogram as *mut Histogram) {
            Self::stop_internal(this);
        }
        BaseTimedHistogramScope::log_end(
            this as *mut BaseTimedHistogramScope,
            Counters::isolate(Histogram::counters(&raw const (*Self::timed_histogram(this)).base.base)),
        );
    }

    #[inline]
    pub unsafe fn pause(this: *mut Self, now: TimeTicks) {
        rt::dcheck!(Histogram::enabled((*this).base.histogram as *mut Histogram));
        ElapsedTimer::pause_with_now(&raw mut (*this).base.timer, now);
    }

    #[inline]
    pub unsafe fn resume(this: *mut Self, now: TimeTicks) {
        rt::dcheck!(Histogram::enabled((*this).base.histogram as *mut Histogram));
        ElapsedTimer::resume_with_now(&raw mut (*this).base.timer, now);
    }

    #[inline]
    pub unsafe fn record_long_task_time(this: *const Self, elapsed: TimeDelta) {
        if (*this).base.histogram == Counters::execute(Isolate::counters((*this).isolate)) as *mut TimedHistogram {
            let v = TimeDelta::in_microseconds(&raw const elapsed);
            let p = &raw mut (*Isolate::get_current_long_task_stats((*this).isolate)).v8_execute_us;
            *p = (*p).wrapping_add(v);
        }
    }

    #[inline]
    pub unsafe fn timed_histogram(this: *mut Self) -> *mut NestedTimedHistogram {
        (*this).base.histogram as *mut NestedTimedHistogram
    }
}

impl rt::Destroy for NestedTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NestedTimedHistogramScope) { NestedTimedHistogramScope::destroy(this) }
}

/// Temporarily pause a NestedTimedHistogram when for instance leaving V8 for
/// external callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseNestedTimedHistogramScope {
    pub histogram: *mut NestedTimedHistogram,
    pub previous_scope: *mut NestedTimedHistogramScope,
}

impl PauseNestedTimedHistogramScope {
    #[inline]
    pub unsafe fn new(histogram: *mut NestedTimedHistogram) -> Self {
        let mut this = Self { histogram, previous_scope: ptr::null_mut() };
        this.previous_scope = NestedTimedHistogram::enter(this.histogram, ptr::null_mut());
        if Self::is_enabled(&raw const this) {
            NestedTimedHistogramScope::pause(this.previous_scope, TimeTicks::now());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        NestedTimedHistogram::leave((*this).histogram, (*this).previous_scope);
        if Self::is_enabled(this) {
            NestedTimedHistogramScope::resume((*this).previous_scope, TimeTicks::now());
        }
    }

    #[inline]
    pub unsafe fn is_enabled(this: *const Self) -> bool {
        !(*this).previous_scope.is_null() && Histogram::enabled(&raw mut (*(*this).histogram).base.base)
    }
}

impl rt::Destroy for PauseNestedTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseNestedTimedHistogramScope) { PauseNestedTimedHistogramScope::destroy(this) }
}
