// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters-scopes.h

use crate::include::v8_callbacks::{kEnd, kStart};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, Histogram, NestedTimedHistogram, TimedHistogram};
use crate::src::logging::log::V8FileLogger;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseTimedHistogramScope {
    pub timer_: ElapsedTimer,
    pub histogram_: *mut TimedHistogram,
}

impl BaseTimedHistogramScope {
    #[inline]
    pub unsafe fn new(histogram: *mut TimedHistogram) -> Self {
        Self { timer_: ElapsedTimer::new(), histogram_: histogram }
    }

    #[inline]
    pub unsafe fn StartInternal(this: *mut Self) { ElapsedTimer::Start(&raw mut (*this).timer_); }

    #[inline]
    pub unsafe fn StopInternal(this: *mut Self) -> TimeDelta {
        let elapsed = ElapsedTimer::Elapsed(&raw const (*this).timer_);
        TimedHistogram::AddTimedSample((*this).histogram_, elapsed);
        ElapsedTimer::Stop(&raw mut (*this).timer_);
        elapsed
    }

    #[inline(always)]
    pub unsafe fn Start(this: *mut Self) {
        if Histogram::Enabled((*this).histogram_ as *mut Histogram) {
            Self::StartInternal(this);
        }
    }

    /// Stops the timer, records the elapsed time in the histogram, and also
    /// returns the elapsed time if the histogram was enabled. Otherwise, returns
    /// a time of -1 microsecond. This behavior should match kTimeNotMeasured in
    /// v8-script.h.
    #[inline(always)]
    pub unsafe fn Stop(this: *mut Self) -> TimeDelta {
        if !(*this).histogram_.is_null() && Histogram::Enabled((*this).histogram_ as *mut Histogram) {
            return Self::StopInternal(this);
        }
        TimeDelta::FromMicroseconds(-1)
    }

    #[inline(always)]
    pub unsafe fn LogStart(this: *mut Self, isolate: *mut Isolate) {
        V8FileLogger::CallEventLogger(isolate, Histogram::name((*this).histogram_ as *const Histogram), kStart, true);
    }

    #[inline(always)]
    pub unsafe fn LogEnd(this: *mut Self, isolate: *mut Isolate) {
        V8FileLogger::CallEventLogger(isolate, Histogram::name((*this).histogram_ as *const Histogram), kEnd, true);
    }
}

/// Helper class for scoping a TimedHistogram.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub isolate_: *mut Isolate,
    pub result_in_microseconds_: *mut isize,
}

impl rt::Destroy for TimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut TimedHistogramScope) { TimedHistogramScope::dtor(this) }
}

impl TimedHistogramScope {
    #[inline]
    pub unsafe fn new(
        histogram: *mut TimedHistogram,
        isolate: *mut Isolate,
        result_in_microseconds: *mut isize,
    ) -> Self {
        let mut this = Self {
            base: BaseTimedHistogramScope::new(histogram),
            isolate_: isolate,
            result_in_microseconds_: result_in_microseconds,
        };
        BaseTimedHistogramScope::Start(&raw mut this as *mut BaseTimedHistogramScope);
        if !this.isolate_.is_null() {
            BaseTimedHistogramScope::LogStart(&raw mut this as *mut BaseTimedHistogramScope, this.isolate_);
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let elapsed = TimeDelta::InMicroseconds(&BaseTimedHistogramScope::Stop(this as *mut BaseTimedHistogramScope));
        if !(*this).isolate_.is_null() {
            BaseTimedHistogramScope::LogEnd(this as *mut BaseTimedHistogramScope, (*this).isolate_);
        }
        if !(*this).result_in_microseconds_.is_null() {
            *(*this).result_in_microseconds_ = elapsed;
        }
    }
}

pub type OptionalTimedHistogramScopeMode = i32;
pub mod optional_timed_histogram_scope_mode {
    pub const TAKE_TIME: i32 = 0;
    pub const DONT_TAKE_TIME: i32 = 1;
}

/// Helper class for scoping a TimedHistogram.
/// It will not take time for mode = DONT_TAKE_TIME.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionalTimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub isolate_: *mut Isolate,
    pub mode_: OptionalTimedHistogramScopeMode,
}

impl OptionalTimedHistogramScope {
    #[inline]
    pub unsafe fn new(
        histogram: *mut TimedHistogram,
        isolate: *mut Isolate,
        mode: OptionalTimedHistogramScopeMode,
    ) -> Self {
        let mut this = Self { base: BaseTimedHistogramScope::new(histogram), isolate_: isolate, mode_: mode };
        if mode != optional_timed_histogram_scope_mode::TAKE_TIME {
            return this;
        }
        BaseTimedHistogramScope::Start(&raw mut this as *mut BaseTimedHistogramScope);
        BaseTimedHistogramScope::LogStart(&raw mut this as *mut BaseTimedHistogramScope, this.isolate_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).mode_ != optional_timed_histogram_scope_mode::TAKE_TIME {
            return;
        }
        BaseTimedHistogramScope::Stop(this as *mut BaseTimedHistogramScope);
        BaseTimedHistogramScope::LogEnd(this as *mut BaseTimedHistogramScope, (*this).isolate_);
    }
}

/// Helper class for scoping a TimedHistogram, where the histogram is selected at
/// stop time rather than start time.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LazyTimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub result_in_microseconds_: *mut isize,
}

impl rt::Destroy for LazyTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut LazyTimedHistogramScope) { LazyTimedHistogramScope::dtor(this) }
}

impl LazyTimedHistogramScope {
    #[inline]
    pub unsafe fn new(result_in_microseconds: *mut isize) -> Self {
        let mut this = Self {
            base: BaseTimedHistogramScope::new(std::ptr::null_mut::<TimedHistogram>()),
            result_in_microseconds_: result_in_microseconds,
        };
        ElapsedTimer::Start(&raw mut this.base.timer_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // We should set the histogram before this scope exits.
        let elapsed = TimeDelta::InMicroseconds(&BaseTimedHistogramScope::Stop(this as *mut BaseTimedHistogramScope));
        if !(*this).result_in_microseconds_.is_null() {
            *(*this).result_in_microseconds_ = elapsed;
        }
    }

    #[inline]
    pub unsafe fn set_histogram(this: *mut Self, histogram: *mut TimedHistogram) {
        (*this).base.histogram_ = histogram;
    }
}

/// Helper class for scoping a NestedHistogramTimer.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NestedTimedHistogramScope {
    pub base: BaseTimedHistogramScope,
    pub previous_scope_: *mut NestedTimedHistogramScope,
    pub isolate_: *mut Isolate,
}

impl rt::Destroy for NestedTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut NestedTimedHistogramScope) { NestedTimedHistogramScope::dtor(this) }
}

impl NestedTimedHistogramScope {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, histogram: *mut NestedTimedHistogram, isolate: *mut Isolate) {
        *(this as *mut BaseTimedHistogramScope) = BaseTimedHistogramScope::new(histogram as *mut TimedHistogram);
        (*this).isolate_ = isolate;
        Self::Start(this);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Stop(this); }

    #[inline]
    pub unsafe fn StartInteral(this: *mut Self) {
        (*this).previous_scope_ = NestedTimedHistogram::Enter(Self::timed_histogram(this), this);
        let now = TimeTicks::Now();
        if !(*this).previous_scope_.is_null() {
            Self::Pause((*this).previous_scope_, now);
        }
        ElapsedTimer::Start_TimeTicks(&raw mut (*this).base.timer_, now);
    }

    #[inline]
    pub unsafe fn StopInternal(this: *mut Self) {
        NestedTimedHistogram::Leave(Self::timed_histogram(this), (*this).previous_scope_);
        let now = TimeTicks::Now();
        let elapsed = (*this).base.timer_.Elapsed_TimeTicks(now);
        TimedHistogram::AddTimedSample((*this).base.histogram_, elapsed);
        if !(*this).isolate_.is_null() {
            Self::RecordLongTaskTime(this, elapsed);
        }
        if !(*this).previous_scope_.is_null() {
            Self::Resume((*this).previous_scope_, now);
        }
    }

    #[inline(always)]
    pub unsafe fn Start(this: *mut Self) {
        if Histogram::Enabled((*this).base.histogram_ as *mut Histogram) {
            Self::StartInteral(this);
        }
        BaseTimedHistogramScope::LogStart(
            this as *mut BaseTimedHistogramScope,
            Counters::isolate(Histogram::counters(&raw const (*Self::timed_histogram(this)).base.base)),
        );
    }

    #[inline(always)]
    pub unsafe fn Stop(this: *mut Self) {
        if Histogram::Enabled((*this).base.histogram_ as *mut Histogram) {
            Self::StopInternal(this);
        }
        BaseTimedHistogramScope::LogEnd(
            this as *mut BaseTimedHistogramScope,
            Counters::isolate(Histogram::counters(&raw const (*Self::timed_histogram(this)).base.base)),
        );
    }

    #[inline]
    pub unsafe fn Pause(this: *mut Self, now: TimeTicks) {
        ElapsedTimer::Pause_TimeTicks(&raw mut (*this).base.timer_, now);
    }

    #[inline]
    pub unsafe fn Resume(this: *mut Self, now: TimeTicks) {
        ElapsedTimer::Resume_TimeTicks(&raw mut (*this).base.timer_, now);
    }

    #[inline]
    pub unsafe fn RecordLongTaskTime(this: *const Self, elapsed: TimeDelta) {
        if (*this).base.histogram_ == Counters::execute(Isolate::counters((*this).isolate_)) as *mut TimedHistogram {
            let v_1 = TimeDelta::InMicroseconds(&raw const elapsed);
            let p_2 = &raw mut (*Isolate::GetCurrentLongTaskStats((*this).isolate_)).v8_execute_us;
            *p_2 = (*p_2).wrapping_add(v_1);
        }
    }

    #[inline]
    pub unsafe fn timed_histogram(this: *mut Self) -> *mut NestedTimedHistogram {
        (*this).base.histogram_ as *mut NestedTimedHistogram
    }
}

/// Temporarily pause a NestedTimedHistogram when for instance leaving V8 for
/// external callbacks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PauseNestedTimedHistogramScope {
    pub histogram_: *mut NestedTimedHistogram,
    pub previous_scope_: *mut NestedTimedHistogramScope,
}

impl rt::Destroy for PauseNestedTimedHistogramScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut PauseNestedTimedHistogramScope) { PauseNestedTimedHistogramScope::dtor(this) }
}

impl PauseNestedTimedHistogramScope {
    #[inline]
    pub unsafe fn new(histogram: *mut NestedTimedHistogram) -> Self {
        let mut this =
            Self { histogram_: histogram, previous_scope_: std::ptr::null_mut::<NestedTimedHistogramScope>() };
        this.previous_scope_ =
            NestedTimedHistogram::Enter(this.histogram_, std::ptr::null_mut::<NestedTimedHistogramScope>());
        if Self::isEnabled(&raw const this) {
            NestedTimedHistogramScope::Pause(this.previous_scope_, TimeTicks::Now());
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        NestedTimedHistogram::Leave((*this).histogram_, (*this).previous_scope_);
        if Self::isEnabled(this) {
            NestedTimedHistogramScope::Resume((*this).previous_scope_, TimeTicks::Now());
        }
    }

    #[inline]
    pub unsafe fn isEnabled(this: *const Self) -> bool {
        !(*this).previous_scope_.is_null() && Histogram::Enabled(&raw mut (*(*this).histogram_).base.base)
    }
}
