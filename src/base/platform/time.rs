// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/time.cc, src/base/platform/time.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::{clock_gettime, gettimeofday};
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696, strong_ordering,
};
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::src::base::bits::SignedSaturatedAdd64;
use crate::src::base::logging::{CmpGTImpl_isize_isize, V8_Fatal};
#[cfg(feature = "v8")]
use crate::src::base::numerics::safe_conversions::saturated_cast_isize_0f68;

/// Helper function to get results from clock_gettime() and convert to a
/// microsecond timebase. Minimum requirement is MONOTONIC_CLOCK to be supported
/// on the system. FreeBSD 6 has CLOCK_MONOTONIC but defines
/// _POSIX_MONOTONIC_CLOCK to -1.
#[inline(always)]
pub unsafe fn ClockNow(clk_id: i32) -> isize {
    let mut ts = rt::room!(timespec);
    if clock_gettime(clk_id, &raw mut ts) != 0 {
        rt::fatal!(V8_Fatal, c"unreachable code");
    }
    // Multiplying the seconds by {kMicrosecondsPerSecond}, and adding something
    // in [0, kMicrosecondsPerSecond) must result in a valid {int64_t}.
    let _cmp = CmpGTImpl_isize_isize(ClockNow_kSecondsLimit, ts.tv_sec);
    rt::check!(_cmp, V8_Fatal, c"kSecondsLimit > ts.tv_sec");
    let mut result = ts.tv_sec.wrapping_mul(TimeConstants::kMicrosecondsPerSecond);
    result = result.wrapping_add(ts.tv_nsec / TimeConstants::kNanosecondsPerMicrosecond);
    result
}

/// Multiplying the seconds by {kMicrosecondsPerSecond}, and adding something
/// in [0, kMicrosecondsPerSecond) must result in a valid {int64_t}.
pub const ClockNow_kSecondsLimit: isize = isize::MAX / TimeConstants::kMicrosecondsPerSecond - 1;

#[inline(always)]
pub unsafe fn NanosecondsNow() -> isize {
    let mut ts = rt::room!(timespec);
    clock_gettime(1, &raw mut ts);
    ts.tv_sec.wrapping_mul(TimeConstants::kNanosecondsPerSecond).wrapping_add(ts.tv_nsec)
}

#[inline]
pub unsafe fn IsHighResolutionTimer(clk_id: i32) -> bool {
    // Currently this is only needed for CLOCK_MONOTONIC. If other clocks need
    // to be checked, care must be taken to support all platforms correctly;
    // see ClockNow() above for precedent.
    let mut previous = NanosecondsNow();
    // There should be enough attempts to make the loop run for more than one
    // microsecond if the early return is not taken -- the elapsed time can't
    // be measured in that situation, so we have to estimate it offline.
    let kAttempts: i32 = 100;
    for _ in 0..kAttempts {
        let next = NanosecondsNow();
        let delta = next.wrapping_sub(previous);
        if delta == 0 {
            continue;
        }
        // We expect most systems to take this branch on the first iteration.
        if delta <= TimeConstants::kNanosecondsPerMicrosecond {
            return true;
        }
        previous = next;
    }
    // As of 2022, we expect that the loop above has taken at least 2 μs (on
    // a fast desktop). If we still haven't seen a non-zero clock increment
    // in sub-microsecond range, assume a low resolution timer.
    false
}

impl TimeDelta {
    /// Returns the time delta in some unit. The F versions return a floating
    /// point value, the "regular" versions return a rounded-down value.
    ///
    /// InMillisecondsRoundedUp() instead returns an integer that is rounded up
    /// to the next full millisecond.
    pub unsafe fn InDays(this: *const Self) -> i32 {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return i32::MAX;
        }
        ((*this).delta_ / TimeConstants::kMicrosecondsPerDay) as i32
    }

    pub unsafe fn InHours(this: *const Self) -> i32 {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return i32::MAX;
        }
        ((*this).delta_ / TimeConstants::kMicrosecondsPerHour) as i32
    }

    pub unsafe fn InMinutes(this: *const Self) -> i32 {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return i32::MAX;
        }
        ((*this).delta_ / TimeConstants::kMicrosecondsPerMinute) as i32
    }

    pub unsafe fn InSecondsF(this: *const Self) -> f64 {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return f64::INFINITY;
        }
        (*this).delta_ as f64 / TimeConstants::kMicrosecondsPerSecond as f64
    }

    pub unsafe fn InSeconds(this: *const Self) -> isize {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta_ / TimeConstants::kMicrosecondsPerSecond
    }

    pub unsafe fn InMillisecondsF(this: *const Self) -> f64 {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return f64::INFINITY;
        }
        (*this).delta_ as f64 / TimeConstants::kMicrosecondsPerMillisecond as f64
    }

    pub unsafe fn InMilliseconds(this: *const Self) -> isize {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta_ / TimeConstants::kMicrosecondsPerMillisecond
    }

    pub unsafe fn InMillisecondsRoundedUp(this: *const Self) -> isize {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta_.wrapping_add(TimeConstants::kMicrosecondsPerMillisecond).wrapping_sub(1)
            / TimeConstants::kMicrosecondsPerMillisecond
    }

    pub unsafe fn InMicroseconds(this: *const Self) -> isize {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta_
    }

    pub unsafe fn InNanoseconds(this: *const Self) -> isize {
        if (*this).IsMax() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta_.wrapping_mul(TimeConstants::kNanosecondsPerMicrosecond)
    }

    /// Converts to/from POSIX time specs.
    pub unsafe fn FromTimespec(ts: timespec) -> Self {
        Self::new_isize(
            ts.tv_sec
                .wrapping_mul(TimeConstants::kMicrosecondsPerSecond)
                .wrapping_add(ts.tv_nsec / TimeConstants::kNanosecondsPerMicrosecond),
        )
    }

    pub unsafe fn ToTimespec(this: *const Self) -> timespec {
        let mut ts = rt::room!(timespec);
        ts.tv_sec = (*this).delta_ / TimeConstants::kMicrosecondsPerSecond;
        ts.tv_nsec = ((*this).delta_ % TimeConstants::kMicrosecondsPerSecond)
            .wrapping_mul(TimeConstants::kNanosecondsPerMicrosecond);
        ts
    }
}

impl Time {
    /// Returns the current time. Watch out, the system might adjust its clock
    /// in which case time will actually go backwards. We don't guarantee that
    /// times are increasing, or that two calls to Now() won't be the same.
    pub unsafe fn Now() -> Self {
        let mut tv = rt::room!(timeval);
        gettimeofday(&raw mut tv, std::ptr::null_mut::<rt::c_void>());
        Self::FromTimeval(tv)
    }

    /// Returns the current time. Same as Now() except that this function always
    /// uses system time so that there are no discrepancies between the returned
    /// time and system time even on virtual environments including our test bot.
    /// For timing sensitive unittests, this function should be used.
    pub unsafe fn NowFromSystemTime() -> Self { Self::Now() }

    /// Converts to/from POSIX time specs.
    pub unsafe fn FromTimespec(ts: timespec) -> Self {
        if ts.tv_nsec == 0 && ts.tv_sec == 0 {
            return Self::new();
        }
        // NOLINT
        if ts.tv_nsec == TimeConstants::kNanosecondsPerSecond - 1 && ts.tv_sec == isize::MAX {
            return TimeBase::<Self>::Max();
        }
        Self::new_isize(
            ts.tv_sec
                .wrapping_mul(TimeConstants::kMicrosecondsPerSecond)
                .wrapping_add(ts.tv_nsec / TimeConstants::kNanosecondsPerMicrosecond),
        )
    }

    pub unsafe fn ToTimespec(this: *const Self) -> timespec {
        let mut ts = rt::room!(timespec);
        if (*this).base.IsNull() {
            ts.tv_sec = 0;
            ts.tv_nsec = 0;
            return ts;
        }
        if (*this).base.IsMax() {
            ts.tv_sec = isize::MAX;
            ts.tv_nsec = TimeConstants::kNanosecondsPerSecond - 1; // NOLINT
            return ts;
        }
        ts.tv_sec = (*this).base.us_ / TimeConstants::kMicrosecondsPerSecond;
        ts.tv_nsec = ((*this).base.us_ % TimeConstants::kMicrosecondsPerSecond)
            .wrapping_mul(TimeConstants::kNanosecondsPerMicrosecond);
        ts
    }

    /// Converts to/from POSIX time values.
    pub unsafe fn FromTimeval(tv: timeval) -> Self {
        if tv.tv_usec == 0 && tv.tv_sec == 0 {
            return Self::new();
        }
        if tv.tv_usec == TimeConstants::kMicrosecondsPerSecond - 1 && tv.tv_sec == isize::MAX {
            return TimeBase::<Self>::Max();
        }
        Self::new_isize(tv.tv_sec.wrapping_mul(TimeConstants::kMicrosecondsPerSecond).wrapping_add(tv.tv_usec))
    }

    pub unsafe fn ToTimeval(this: *const Self) -> timeval {
        let mut tv = rt::room!(timeval);
        if (*this).base.IsNull() {
            tv.tv_sec = 0;
            tv.tv_usec = 0;
            return tv;
        }
        if (*this).base.IsMax() {
            tv.tv_sec = isize::MAX;
            tv.tv_usec = TimeConstants::kMicrosecondsPerSecond - 1;
            return tv;
        }
        tv.tv_sec = (*this).base.us_ / TimeConstants::kMicrosecondsPerSecond;
        tv.tv_usec = (*this).base.us_ % TimeConstants::kMicrosecondsPerSecond;
        tv
    }

    /// Converts to/from the Javascript convention for times, a number of
    /// milliseconds since the epoch:
    pub unsafe fn FromJsTime(ms_since_epoch: f64) -> Self {
        // The epoch is a valid time, so this constructor doesn't interpret
        // 0 as the null time.
        if ms_since_epoch == f64::MAX {
            return TimeBase::<Self>::Max();
        }
        Self::new_isize(rt::f64_to_isize(ms_since_epoch * TimeConstants::kMicrosecondsPerMillisecond as f64))
    }

    pub unsafe fn ToJsTime(this: *const Self) -> f64 {
        if (*this).base.IsNull() {
            // Preserve 0 so the invalid result doesn't depend on the platform.
            return 0.0;
        }
        if (*this).base.IsMax() {
            // Preserve max without offset to prevent overflow.
            return f64::MAX;
        }
        (*this).base.us_ as f64 / TimeConstants::kMicrosecondsPerMillisecond as f64
    }
}

pub unsafe fn op_shl(os: *mut ostream, time: *const Time) -> *mut ostream {
    ostream::op_shl_f64(os, Time::ToJsTime(time))
}

impl TimeTicks {
    /// Platform-dependent tick count representing "right now." When
    /// IsHighResolution() returns false, the resolution of the clock could be as
    /// coarse as ~15.6ms. Otherwise, the resolution should be no worse than one
    /// microsecond.
    /// This method never returns a null TimeTicks.
    pub unsafe fn Now() -> Self {
        let ticks = ClockNow(1);
        // Make sure we never return 0 here.
        Self::new_isize(ticks.wrapping_add(1))
    }

    /// Returns true if the high-resolution clock is working on this system.
    pub unsafe fn IsHighResolution() -> bool {
        if TimeTicks_IsHighResolution_is_high_resolution_guard.begin() {
            *TimeTicks_IsHighResolution_is_high_resolution.start() = IsHighResolutionTimer(1);
            TimeTicks_IsHighResolution_is_high_resolution_guard.end();
        }
        *TimeTicks_IsHighResolution_is_high_resolution.p()
    }
}

pub static TimeTicks_IsHighResolution_is_high_resolution: rt::Late<bool> = rt::Late::zeroed();

pub static TimeTicks_IsHighResolution_is_high_resolution_guard: rt::StaticGuard = rt::StaticGuard::new();

impl ThreadTicks {
    /// Returns true if ThreadTicks::Now() is supported on this system.
    pub unsafe fn IsSupported() -> bool { true }

    /// Returns thread-specific CPU-time on systems that support this feature.
    /// Needs to be guarded with a call to IsSupported(). Use this timer
    /// to (approximately) measure how much time the calling thread spent doing
    /// actual work vs. being de-scheduled. May return bogus results if the thread
    /// migrates to another CPU between two calls. Returns an empty ThreadTicks
    /// object until the initialization is completed. If a clock reading is
    /// absolutely needed, call WaitUntilInitialized() before this method.
    pub unsafe fn Now() -> Self { Self::new_isize(ClockNow(3)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeConstants {
    pub _empty: u8,
}

impl TimeConstants {
    pub const kHoursPerDay: isize = 24;

    pub const kMillisecondsPerSecond: isize = 1000;

    pub const kMicrosecondsPerMillisecond: isize = 1000;

    pub const kMicrosecondsPerSecond: isize = Self::kMicrosecondsPerMillisecond * Self::kMillisecondsPerSecond;

    pub const kMicrosecondsPerMinute: isize = Self::kMicrosecondsPerSecond * 60;

    pub const kMicrosecondsPerHour: isize = Self::kMicrosecondsPerMinute * 60;

    pub const kMicrosecondsPerDay: isize = Self::kMicrosecondsPerHour * Self::kHoursPerDay;

    pub const kNanosecondsPerMicrosecond: isize = 1000;

    pub const kNanosecondsPerSecond: isize = Self::kNanosecondsPerMicrosecond * Self::kMicrosecondsPerSecond;

    /// Support defaulted comparison of subclasses.
    #[inline]
    pub unsafe fn op_cmp(self, p1: Self) -> strong_ordering { strong_ordering::equal }
}

// -----------------------------------------------------------------------------
// TimeDelta
//
// This class represents a duration of time, internally represented in
// microseonds.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDelta {
    /// Delta in microseconds.
    pub delta_: isize,
}

impl TimeDelta {
    #[inline]
    pub unsafe fn new() -> Self { Self { delta_: 0 } }

    /// Converts units of time to TimeDeltas.
    #[inline]
    pub unsafe fn FromDays(days: i32) -> Self {
        Self::new_isize((days as isize).wrapping_mul(TimeConstants::kMicrosecondsPerDay))
    }

    #[inline]
    pub unsafe fn FromHours(hours: i32) -> Self {
        Self::new_isize((hours as isize).wrapping_mul(TimeConstants::kMicrosecondsPerHour))
    }

    #[inline]
    pub unsafe fn FromMinutes(minutes: i32) -> Self {
        Self::new_isize((minutes as isize).wrapping_mul(TimeConstants::kMicrosecondsPerMinute))
    }

    #[inline]
    pub unsafe fn FromSeconds(seconds: isize) -> Self {
        Self::new_isize(seconds.wrapping_mul(TimeConstants::kMicrosecondsPerSecond))
    }

    #[inline]
    pub unsafe fn FromMilliseconds(milliseconds: isize) -> Self {
        Self::new_isize(milliseconds.wrapping_mul(TimeConstants::kMicrosecondsPerMillisecond))
    }

    #[inline]
    pub unsafe fn FromMicroseconds(microseconds: isize) -> Self { Self::new_isize(microseconds) }

    #[inline]
    pub unsafe fn FromNanoseconds(nanoseconds: isize) -> Self {
        Self::new_isize(nanoseconds / TimeConstants::kNanosecondsPerMicrosecond)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn FromSecondsD(seconds: f64) -> Self {
        Self::FromDouble(seconds * TimeConstants::kMicrosecondsPerSecond as f64)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn FromMillisecondsD(milliseconds: f64) -> Self {
        Self::FromDouble(milliseconds * TimeConstants::kMicrosecondsPerMillisecond as f64)
    }

    /// Returns true if the time delta is zero.
    #[inline]
    pub unsafe fn IsZero(self) -> bool { self.delta_ == 0 }

    /// Returns true if the time delta is the maximum/minimum time delta.
    #[inline]
    pub unsafe fn IsMax(self) -> bool { self.delta_ == isize::MAX }

    #[inline]
    pub unsafe fn IsMin(self) -> bool { self.delta_ == isize::MIN }

    /// Computations with other deltas.
    #[inline]
    pub unsafe fn op_add(self, other: Self) -> Self { Self::new_isize(self.delta_.wrapping_add(other.delta_)) }

    #[inline]
    pub unsafe fn op_sub(self, other: Self) -> Self { Self::new_isize(self.delta_.wrapping_sub(other.delta_)) }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).delta_ = (*this).delta_.wrapping_add(other.delta_);
        this
    }

    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).delta_ = (*this).delta_.wrapping_sub(other.delta_);
        this
    }

    #[inline]
    pub unsafe fn op_neg(self) -> Self { Self::new_isize(self.delta_.wrapping_neg()) }

    #[inline]
    pub unsafe fn TimesOf(self, other: Self) -> f64 { self.delta_ as f64 / other.delta_ as f64 }

    #[inline]
    pub unsafe fn PercentOf(self, other: Self) -> f64 { self.TimesOf(other) * 100.0 }

    /// Computations with ints, note that we only allow multiplicative operations
    /// with ints, and additive operations with other deltas.
    #[inline]
    pub unsafe fn op_mul(self, a: isize) -> Self { Self::new_isize(self.delta_.wrapping_mul(a)) }

    #[inline]
    pub unsafe fn op_div(self, a: isize) -> Self { Self::new_isize(rt::div(self.delta_, a)) }

    #[inline]
    pub unsafe fn op_mul_assign(this: *mut Self, a: isize) -> *mut Self {
        (*this).delta_ = (*this).delta_.wrapping_mul(a);
        this
    }

    #[inline]
    pub unsafe fn op_div_assign(this: *mut Self, a: isize) -> *mut Self {
        (*this).delta_ = rt::div((*this).delta_, a);
        this
    }

    #[inline]
    pub unsafe fn op_cmp(self, p1: Self) -> strong_ordering {
        let cmp: strong_ordering = if self.delta_ < p1.delta_ {
            strong_ordering::less
        } else if self.delta_ > p1.delta_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::equal
    }

    /// Constructs a delta given the duration in microseconds. This is private
    /// to avoid confusion by callers with an integer constructor. Use
    /// FromSeconds, FromMilliseconds, etc. instead.
    #[inline]
    pub unsafe fn new_isize(delta: isize) -> Self { Self { delta_: delta } }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn FromDouble(value: f64) -> Self { Self::new_isize(saturated_cast_isize_0f68(value)) }

    /// Returns the maximum time delta, which should be greater than any reasonable
    /// time delta we might compare it to. Adding or subtracting the maximum time
    /// delta to a time or another time delta has an undefined result.
    #[inline]
    pub unsafe fn Max() -> Self { Self::new_isize(isize::MAX) }
}

// TimeBase--------------------------------------------------------------------

/// Provides value storage and comparison/math operations common to all time
/// classes. Each subclass provides for strong type-checking to ensure
/// semantically meaningful comparison/math of time values from the same clock
/// source or timeline.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeBase<TimeClass> {
    /// Time value in a microsecond timebase.
    pub us_: isize,
    pub _of: std::marker::PhantomData<TimeClass>,
}

impl<TimeClass: Copy> TimeBase<TimeClass> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool {
        TimeConstants { _empty: 0 }.op_eq(TimeConstants { _empty: 0 }) && self.us_ == p1.us_
    }

    /// Returns true if this object has not been initialized.
    ///
    /// Warning: Be careful when writing code that performs math on time values,
    /// since it's possible to produce a valid "zero" result that should not be
    /// interpreted as a "null" value.
    #[inline]
    pub unsafe fn IsNull(self) -> bool { self.us_ == 0 }

    /// Returns true if this object represents the maximum/minimum time.
    #[inline]
    pub unsafe fn IsMax(self) -> bool { self.us_ == isize::MAX }

    /// For serializing only. Use FromInternalValue() to reconstitute. Please don't
    /// use this and do arithmetic on it, as it is more error prone than using the
    /// provided operators.
    #[inline]
    pub unsafe fn ToInternalValue(self) -> isize { self.us_ }

    #[inline]
    pub unsafe fn op_cmp(self, p1: Self) -> strong_ordering {
        let cmp = TimeConstants { _empty: 0 }.op_cmp(TimeConstants { _empty: 0 });
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        let cmp: strong_ordering = if self.us_ < p1.us_ {
            strong_ordering::less
        } else if self.us_ > p1.us_ {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        };
        if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_5e696(cmp, _CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::equal
    }

    #[inline]
    pub unsafe fn new(us: isize) -> Self { Self { us_: us, _of: std::marker::PhantomData } }
}

impl TimeBase<Time> {
    /// Returns the maximum/minimum times, which should be greater/less than any
    /// reasonable time with which we might compare it.
    #[inline]
    pub unsafe fn Max() -> Time { Time::new_isize(isize::MAX) }

    /// Return a new time modified by some delta.
    #[inline]
    pub unsafe fn time_internal_op_add_TimeDelta_const_a10ed(self, delta: TimeDelta) -> Time {
        Time::new_isize(SignedSaturatedAdd64(delta.delta_, self.us_))
    }
}

impl TimeBase<TimeTicks> {
    /// Compute the difference between two times.
    #[inline]
    pub unsafe fn op_sub_TimeTicks(self, other: TimeTicks) -> TimeDelta {
        TimeDelta::FromMicroseconds(self.us_.wrapping_sub(other.base.us_))
    }

    #[inline]
    pub unsafe fn time_internal_op_add_TimeDelta_const_e8bf3(self, delta: TimeDelta) -> TimeTicks {
        TimeTicks::new_isize(SignedSaturatedAdd64(delta.delta_, self.us_))
    }
}

// -----------------------------------------------------------------------------
// Time
//
// This class represents an absolute point in time, internally represented as
// microseconds (s/1,000,000) since 00:00:00 UTC, January 1, 1970.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time {
    pub base: TimeBase<Time>,
}

impl Time {
    /// Contains the nullptr time. Use Time::Now() to get the current time.
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TimeBase::<Self>::new(0) } }

    /// Returns the time for epoch in Unix-like system (Jan 1, 1970).
    #[inline]
    pub unsafe fn UnixEpoch() -> Self { Self::new_isize(0) }

    #[inline]
    pub unsafe fn new_isize(us: isize) -> Self { Self { base: TimeBase::<Self>::new(us) } }
}

#[inline]
pub unsafe fn op_add(delta: TimeDelta, time: Time) -> Time {
    time.base.time_internal_op_add_TimeDelta_const_a10ed(delta)
}

// -----------------------------------------------------------------------------
// TimeTicks
//
// This class represents an abstract time that is most of the time incrementing
// for use in measuring time durations. It is internally represented in
// microseconds.  It can not be converted to a human-readable time, but is
// guaranteed not to decrease (if the user changes the computer clock,
// Time::Now() may actually decrease or jump).  But note that TimeTicks may
// "stand still", for example if the computer suspended.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicks {
    pub base: TimeBase<TimeTicks>,
}

impl TimeTicks {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TimeBase::<Self>::new(0) } }

    #[inline]
    pub unsafe fn FromMsTicksForTesting(ticks: isize) -> Self {
        Self::new_isize(ticks.wrapping_mul(TimeConstants::kMicrosecondsPerMillisecond))
    }

    /// Please use Now() to create a new object. This is for internal use
    /// and testing. Ticks are in microseconds.
    #[inline]
    pub unsafe fn new_isize(ticks: isize) -> Self { Self { base: TimeBase::<Self>::new(ticks) } }
}

#[inline]
pub unsafe fn op_add_TimeTicks_ref(delta: TimeDelta, ticks: TimeTicks) -> TimeTicks {
    ticks.base.time_internal_op_add_TimeDelta_const_e8bf3(delta)
}

// ThreadTicks ----------------------------------------------------------------

/// Represents a clock, specific to a particular thread, than runs only while the
/// thread is running.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTicks {
    pub base: TimeBase<ThreadTicks>,
}

impl ThreadTicks {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TimeBase::<Self>::new(0) } }

    /// Please use Now() or GetForThread() to create a new object. This is for
    /// internal use and testing. Ticks are in microseconds.
    #[inline]
    pub unsafe fn new_isize(ticks: isize) -> Self { Self { base: TimeBase::<Self>::new(ticks) } }
}
