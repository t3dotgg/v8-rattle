// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/time.cc, src/base/platform/time.h

use std::marker::PhantomData;
use std::ptr;
use crate::imports::{clock_gettime, gettimeofday};
use crate::lib::algorithm::Cmp;
use crate::lib::atomic::New_2;
use crate::lib::compare::{CmpUnspecifiedParam, eq_strong_ordering_2, strong_ordering};
use crate::lib::ostream::ostream;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timeval::timeval;
use crate::src::base::bits::{signed_saturated_add64, signed_saturated_sub64};
use crate::src::base::flags::Eq;
use crate::src::base::logging::{cmp_gt_impl_lhs_isize, unreachable, v8_fatal};
use crate::src::compiler::operator::OpShl;
#[cfg(feature = "v8")]
use crate::src::base::numerics::safe_conversions::{SATURATE_FAST_OP_IS_SUPPORTED, SaturateFastOpF64, saturated_cast};
#[cfg(feature = "v8")]
use crate::src::base::numerics::safe_conversions_impl::DstRangeRelationToSrcRangeImpl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeConstants {
    pub _empty: u8,
}

impl TimeConstants {
    pub const HOURS_PER_DAY: isize = 24;

    pub const MILLISECONDS_PER_SECOND: isize = 1000;

    pub const MICROSECONDS_PER_MILLISECOND: isize = 1000;

    pub const MICROSECONDS_PER_SECOND: isize = Self::MICROSECONDS_PER_MILLISECOND * Self::MILLISECONDS_PER_SECOND;

    pub const MICROSECONDS_PER_MINUTE: isize = Self::MICROSECONDS_PER_SECOND * 60;

    pub const MICROSECONDS_PER_HOUR: isize = Self::MICROSECONDS_PER_MINUTE * 60;

    pub const MICROSECONDS_PER_DAY: isize = Self::MICROSECONDS_PER_HOUR * Self::HOURS_PER_DAY;

    pub const NANOSECONDS_PER_MICROSECOND: isize = 1000;

    pub const NANOSECONDS_PER_SECOND: isize = Self::NANOSECONDS_PER_MICROSECOND * Self::MICROSECONDS_PER_SECOND;

    /// Support defaulted comparison of subclasses.
    #[inline]
    pub unsafe fn cmp(self, other: Self) -> strong_ordering { strong_ordering::EQUAL }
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
    pub delta: isize,
}

#[cfg(feature = "v8")]
rt::forward!(TimeDelta as Eq<TimeDelta>: eq(this: Self, other: Self) -> bool = Self::eq);

impl TimeDelta {
    #[inline]
    pub unsafe fn new() -> Self { Self { delta: 0 } }

    /// Converts units of time to TimeDeltas.
    #[inline]
    pub unsafe fn from_days(days: i32) -> Self {
        Self::with_delta((days as isize).wrapping_mul(TimeConstants::MICROSECONDS_PER_DAY))
    }

    #[inline]
    pub unsafe fn from_hours(hours: i32) -> Self {
        Self::with_delta(hours as isize * TimeConstants::MICROSECONDS_PER_HOUR)
    }

    #[inline]
    pub unsafe fn from_minutes(minutes: i32) -> Self {
        Self::with_delta(minutes as isize * TimeConstants::MICROSECONDS_PER_MINUTE)
    }

    #[inline]
    pub unsafe fn from_seconds(seconds: isize) -> Self {
        Self::with_delta(seconds.wrapping_mul(TimeConstants::MICROSECONDS_PER_SECOND))
    }

    #[inline]
    pub unsafe fn from_milliseconds(milliseconds: isize) -> Self {
        Self::with_delta(milliseconds.wrapping_mul(TimeConstants::MICROSECONDS_PER_MILLISECOND))
    }

    #[inline]
    pub unsafe fn from_microseconds(microseconds: isize) -> Self { Self::with_delta(microseconds) }

    #[inline]
    pub unsafe fn from_nanoseconds(nanoseconds: isize) -> Self {
        Self::with_delta(nanoseconds / TimeConstants::NANOSECONDS_PER_MICROSECOND)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_seconds_d(seconds: f64) -> Self {
        Self::from_double(seconds * TimeConstants::MICROSECONDS_PER_SECOND as f64)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_milliseconds_d(milliseconds: f64) -> Self {
        Self::from_double(milliseconds * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64)
    }

    /// Returns true if the time delta is zero.
    #[inline]
    pub unsafe fn is_zero(self) -> bool { self.delta == 0 }

    /// Returns true if the time delta is the maximum/minimum time delta.
    #[inline]
    pub unsafe fn is_max(self) -> bool { self.delta == isize::MAX }

    #[inline]
    pub unsafe fn is_min(self) -> bool { self.delta == isize::MIN }

    /// Computations with other deltas.
    #[inline]
    pub unsafe fn add(self, other: Self) -> Self { Self::with_delta(self.delta.wrapping_add(other.delta)) }

    #[inline]
    pub unsafe fn sub(self, other: Self) -> Self { Self::with_delta(self.delta.wrapping_sub(other.delta)) }

    #[inline]
    pub unsafe fn add_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).delta = (*this).delta.wrapping_add(other.delta);
        this
    }

    #[inline]
    pub unsafe fn sub_assign(this: *mut Self, other: Self) -> *mut Self {
        (*this).delta = (*this).delta.wrapping_sub(other.delta);
        this
    }

    #[inline]
    pub unsafe fn neg(self) -> Self { Self::with_delta(self.delta.wrapping_neg()) }

    #[inline]
    pub unsafe fn times_of(self, other: Self) -> f64 { self.delta as f64 / other.delta as f64 }

    #[inline]
    pub unsafe fn percent_of(self, other: Self) -> f64 { self.times_of(other) * 100.0 }

    /// Computations with ints, note that we only allow multiplicative operations
    /// with ints, and additive operations with other deltas.
    #[inline]
    pub unsafe fn mul(self, a: isize) -> Self { Self::with_delta(self.delta.wrapping_mul(a)) }

    #[inline]
    pub unsafe fn div(self, a: isize) -> Self { Self::with_delta(rt::div(self.delta, a)) }

    #[inline]
    pub unsafe fn mul_assign(this: *mut Self, a: isize) -> *mut Self {
        (*this).delta = (*this).delta.wrapping_mul(a);
        this
    }

    #[inline]
    pub unsafe fn div_assign(this: *mut Self, a: isize) -> *mut Self {
        (*this).delta = rt::div((*this).delta, a);
        this
    }

    #[inline]
    pub unsafe fn cmp(self, other: Self) -> strong_ordering {
        let cmp: strong_ordering = if self.delta < other.delta {
            strong_ordering::LESS
        } else if self.delta > other.delta {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        };
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::EQUAL
    }

    /// Constructs a delta given the duration in microseconds. This is private
    /// to avoid confusion by callers with an integer constructor. Use
    /// from_seconds, from_milliseconds, etc. instead.
    #[inline]
    pub unsafe fn with_delta(delta: isize) -> Self { Self { delta } }
}

rt::forward!(TimeDelta as Cmp: cmp(this: Self, other: Self) -> strong_ordering = Self::cmp);

impl TimeDelta {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn from_double(value: f64) -> Self {
        Self::with_delta(saturated_cast::<
            isize,
            _,
            { SATURATE_FAST_OP_IS_SUPPORTED },
            SaturateFastOpF64<isize>,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(value))
    }

    /// Returns the maximum time delta, which should be greater than any reasonable
    /// time delta we might compare it to. Adding or subtracting the maximum time
    /// delta to a time or another time delta has an undefined result.
    #[inline]
    pub unsafe fn max() -> Self { Self::with_delta(isize::MAX) }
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
    pub us: isize,
    pub _of: PhantomData<TimeClass>,
}

impl<TimeClass: Copy> TimeBase<TimeClass> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool {
        TimeConstants { _empty: 0 }.eq(TimeConstants { _empty: 0 }) && self.us == other.us
    }

    /// Returns true if this object has not been initialized.
    ///
    /// Warning: Be careful when writing code that performs math on time values,
    /// since it's possible to produce a valid "zero" result that should not be
    /// interpreted as a "null" value.
    #[inline]
    pub unsafe fn is_null(self) -> bool { self.us == 0 }

    /// Returns true if this object represents the maximum/minimum time.
    #[inline]
    pub unsafe fn is_max(self) -> bool { self.us == isize::MAX }

    /// For serializing only. Use FromInternalValue() to reconstitute. Please don't
    /// use this and do arithmetic on it, as it is more error prone than using the
    /// provided operators.
    #[inline]
    pub unsafe fn to_internal_value(self) -> isize { self.us }

    /// Return a new time modified by some delta.
    #[inline]
    pub unsafe fn add(self, delta: TimeDelta) -> TimeClass
    where
        TimeClass: New,
    {
        <TimeClass as New>::new(signed_saturated_add64(delta.delta, self.us))
    }

    #[inline]
    pub unsafe fn sub_time_delta(self, delta: TimeDelta) -> TimeClass
    where
        TimeClass: New,
    {
        <TimeClass as New>::new(signed_saturated_sub64(delta.delta, self.us).wrapping_neg())
    }

    #[inline]
    pub unsafe fn cmp(self, other: Self) -> strong_ordering {
        let cmp = TimeConstants { _empty: 0 }.cmp(TimeConstants { _empty: 0 });
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        let cmp: strong_ordering = if self.us < other.us {
            strong_ordering::LESS
        } else if self.us > other.us {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        };
        if !eq_strong_ordering_2(cmp, CmpUnspecifiedParam { _empty: 0 }) {
            return cmp;
        }
        strong_ordering::EQUAL
    }

    #[inline]
    pub unsafe fn new(us: isize) -> Self { Self { us, _of: PhantomData } }
}

impl TimeBase<Time> {
    /// Returns the maximum/minimum times, which should be greater/less than any
    /// reasonable time with which we might compare it.
    #[inline]
    pub unsafe fn max() -> Time { Time::with_us(isize::MAX) }
}

impl TimeBase<TimeTicks> {
    /// Compute the difference between two times.
    #[inline]
    pub unsafe fn sub(self, other: TimeTicks) -> TimeDelta {
        TimeDelta::from_microseconds(self.us.wrapping_sub(other.base.us))
    }
}

pub trait New: Sized {
    unsafe fn new(us: isize) -> Self;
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
    /// Contains the nullptr time. Use Time::now() to get the current time.
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TimeBase::new(0) } }

    /// Returns the time for epoch in Unix-like system (Jan 1, 1970).
    #[inline]
    pub unsafe fn unix_epoch() -> Self { Self::with_us(0) }

    #[inline]
    pub unsafe fn with_us(us: isize) -> Self { Self { base: TimeBase::new(us) } }
}

rt::forward!(Time as New: new(us: isize) -> Self = Self::with_us);

#[inline]
pub unsafe fn add(delta: TimeDelta, time: Time) -> Time { time.base.add(delta) }

// -----------------------------------------------------------------------------
// TimeTicks
//
// This class represents an abstract time that is most of the time incrementing
// for use in measuring time durations. It is internally represented in
// microseconds.  It can not be converted to a human-readable time, but is
// guaranteed not to decrease (if the user changes the computer clock,
// Time::now() may actually decrease or jump).  But note that TimeTicks may
// "stand still", for example if the computer suspended.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeTicks {
    pub base: TimeBase<TimeTicks>,
}

impl TimeTicks {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TimeBase::new(0) } }

    #[inline]
    pub unsafe fn from_ms_ticks_for_testing(ticks: isize) -> Self {
        Self::with_ticks(ticks.wrapping_mul(TimeConstants::MICROSECONDS_PER_MILLISECOND))
    }

    /// Please use now() to create a new object. This is for internal use
    /// and testing. Ticks are in microseconds.
    #[inline]
    pub unsafe fn with_ticks(ticks: isize) -> Self { Self { base: TimeBase::new(ticks) } }
}

rt::forward!(TimeTicks as New_2: new() -> Self = Self::new);
rt::forward!(TimeTicks as New: new(ticks: isize) -> Self = Self::with_ticks);

#[inline]
pub unsafe fn add_time_ticks(delta: TimeDelta, ticks: TimeTicks) -> TimeTicks { ticks.base.add(delta) }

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
    pub unsafe fn new() -> Self { Self { base: TimeBase::new(0) } }

    /// Please use now() or GetForThread() to create a new object. This is for
    /// internal use and testing. Ticks are in microseconds.
    #[inline]
    pub unsafe fn with_ticks(ticks: isize) -> Self { Self { base: TimeBase::new(ticks) } }
}

/// Helper function to get results from clock_gettime() and convert to a
/// microsecond timebase. Minimum requirement is MONOTONIC_CLOCK to be supported
/// on the system. FreeBSD 6 has CLOCK_MONOTONIC but defines
/// _POSIX_MONOTONIC_CLOCK to -1.
#[inline(always)]
pub unsafe fn clock_now(clk_id: i32) -> isize {
    let mut ts = rt::room!(timespec);
    if clock_gettime(clk_id, &raw mut ts) != 0 {
        unreachable!();
    }
    // Multiplying the seconds by {MICROSECONDS_PER_SECOND}, and adding something
    // in [0, MICROSECONDS_PER_SECOND) must result in a valid {int64_t}.
    let _cmp = cmp_gt_impl_lhs_isize(SECONDS_LIMIT, ts.tv_sec);
    rt::check!(_cmp, v8_fatal, c"kSecondsLimit > ts.tv_sec");
    let mut result = ts.tv_sec.wrapping_mul(TimeConstants::MICROSECONDS_PER_SECOND);
    result = result.wrapping_add(ts.tv_nsec / TimeConstants::NANOSECONDS_PER_MICROSECOND);
    result
}

/// Multiplying the seconds by {MICROSECONDS_PER_SECOND}, and adding something
/// in [0, MICROSECONDS_PER_SECOND) must result in a valid {int64_t}.
pub const SECONDS_LIMIT: isize = isize::MAX / TimeConstants::MICROSECONDS_PER_SECOND - 1;

#[inline(always)]
pub unsafe fn nanoseconds_now() -> isize {
    let mut ts = rt::room!(timespec);
    clock_gettime(1, &raw mut ts);
    ts.tv_sec.wrapping_mul(TimeConstants::NANOSECONDS_PER_SECOND).wrapping_add(ts.tv_nsec)
}

#[inline]
pub unsafe fn is_high_resolution_timer(clk_id: i32) -> bool {
    // Currently this is only needed for CLOCK_MONOTONIC. If other clocks need
    // to be checked, care must be taken to support all platforms correctly;
    // see clock_now() above for precedent.
    rt::dcheck!(clk_id == 1);
    let mut previous = nanoseconds_now();
    // There should be enough attempts to make the loop run for more than one
    // microsecond if the early return is not taken -- the elapsed time can't
    // be measured in that situation, so we have to estimate it offline.
    let attempts: i32 = 100;
    for _ in 0..attempts {
        let next = nanoseconds_now();
        let delta = next.wrapping_sub(previous);
        if delta == 0 {
            continue;
        }
        // We expect most systems to take this branch on the first iteration.
        if delta <= TimeConstants::NANOSECONDS_PER_MICROSECOND {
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
    /// in_milliseconds_rounded_up() instead returns an integer that is rounded up
    /// to the next full millisecond.
    pub unsafe fn in_days(this: *const Self) -> i32 {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return i32::MAX;
        }
        ((*this).delta / TimeConstants::MICROSECONDS_PER_DAY) as i32
    }

    pub unsafe fn in_hours(this: *const Self) -> i32 {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return i32::MAX;
        }
        ((*this).delta / TimeConstants::MICROSECONDS_PER_HOUR) as i32
    }

    pub unsafe fn in_minutes(this: *const Self) -> i32 {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return i32::MAX;
        }
        ((*this).delta / TimeConstants::MICROSECONDS_PER_MINUTE) as i32
    }

    pub unsafe fn in_seconds_f(this: *const Self) -> f64 {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return f64::INFINITY;
        }
        (*this).delta as f64 / TimeConstants::MICROSECONDS_PER_SECOND as f64
    }

    pub unsafe fn in_seconds(this: *const Self) -> isize {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta / TimeConstants::MICROSECONDS_PER_SECOND
    }

    pub unsafe fn in_milliseconds_f(this: *const Self) -> f64 {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return f64::INFINITY;
        }
        (*this).delta as f64 / TimeConstants::MICROSECONDS_PER_MILLISECOND as f64
    }

    pub unsafe fn in_milliseconds(this: *const Self) -> isize {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta / TimeConstants::MICROSECONDS_PER_MILLISECOND
    }

    pub unsafe fn in_milliseconds_rounded_up(this: *const Self) -> isize {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta.wrapping_add(TimeConstants::MICROSECONDS_PER_MILLISECOND).wrapping_sub(1)
            / TimeConstants::MICROSECONDS_PER_MILLISECOND
    }

    pub unsafe fn in_microseconds(this: *const Self) -> isize {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta
    }

    pub unsafe fn in_nanoseconds(this: *const Self) -> isize {
        if (*this).is_max() {
            // Preserve max to prevent overflow.
            return isize::MAX;
        }
        (*this).delta.wrapping_mul(TimeConstants::NANOSECONDS_PER_MICROSECOND)
    }

    /// Converts to/from POSIX time specs.
    // DCHECK_GE(ts.tv_nsec, 0);
    // DCHECK_LT(ts.tv_nsec, static_cast<long>(Time::NANOSECONDS_PER_SECOND));  // NOLINT
    pub unsafe fn from_timespec(ts: timespec) -> Self {
        Self::with_delta(
            ts.tv_sec
                .wrapping_mul(TimeConstants::MICROSECONDS_PER_SECOND)
                .wrapping_add(ts.tv_nsec / TimeConstants::NANOSECONDS_PER_MICROSECOND),
        )
    }

    pub unsafe fn to_timespec(this: *const Self) -> timespec {
        let mut ts = rt::room!(timespec);
        ts.tv_sec = (*this).delta / TimeConstants::MICROSECONDS_PER_SECOND;
        ts.tv_nsec =
            (*this).delta % TimeConstants::MICROSECONDS_PER_SECOND * TimeConstants::NANOSECONDS_PER_MICROSECOND;
        ts
    }
}

impl Time {
    /// Returns the current time. Watch out, the system might adjust its clock
    /// in which case time will actually go backwards. We don't guarantee that
    /// times are increasing, or that two calls to now() won't be the same.
    pub unsafe fn now() -> Self {
        let mut tv = rt::room!(timeval);
        gettimeofday(&raw mut tv, ptr::null_mut());
        // DCHECK_EQ(0, result);
        Self::from_timeval(tv)
    }

    /// Returns the current time. Same as now() except that this function always
    /// uses system time so that there are no discrepancies between the returned
    /// time and system time even on virtual environments including our test bot.
    /// For timing sensitive unittests, this function should be used.
    pub unsafe fn now_from_system_time() -> Self { Self::now() }

    /// Converts to/from POSIX time specs.
    pub unsafe fn from_timespec(ts: timespec) -> Self {
        rt::dcheck!(ts.tv_nsec >= 0);
        rt::dcheck!(ts.tv_nsec < TimeConstants::NANOSECONDS_PER_SECOND);
        if ts.tv_nsec == 0 && ts.tv_sec == 0 {
            return Self::new();
        }
        // NOLINT
        if ts.tv_nsec == TimeConstants::NANOSECONDS_PER_SECOND - 1 && ts.tv_sec == isize::MAX {
            return TimeBase::<Self>::max();
        }
        Self::with_us(
            ts.tv_sec
                .wrapping_mul(TimeConstants::MICROSECONDS_PER_SECOND)
                .wrapping_add(ts.tv_nsec / TimeConstants::NANOSECONDS_PER_MICROSECOND),
        )
    }

    pub unsafe fn to_timespec(this: *const Self) -> timespec {
        let mut ts = rt::room!(timespec);
        if (*this).base.is_null() {
            ts.tv_sec = 0;
            ts.tv_nsec = 0;
            return ts;
        }
        if (*this).base.is_max() {
            ts.tv_sec = isize::MAX;
            ts.tv_nsec = TimeConstants::NANOSECONDS_PER_SECOND - 1; // NOLINT
            return ts;
        }
        ts.tv_sec = (*this).base.us / TimeConstants::MICROSECONDS_PER_SECOND;
        ts.tv_nsec =
            (*this).base.us % TimeConstants::MICROSECONDS_PER_SECOND * TimeConstants::NANOSECONDS_PER_MICROSECOND;
        ts
    }

    /// Converts to/from POSIX time values.
    pub unsafe fn from_timeval(tv: timeval) -> Self {
        rt::dcheck!(tv.tv_usec >= 0);
        rt::dcheck!(tv.tv_usec < TimeConstants::MICROSECONDS_PER_SECOND);
        if tv.tv_usec == 0 && tv.tv_sec == 0 {
            return Self::new();
        }
        if tv.tv_usec == TimeConstants::MICROSECONDS_PER_SECOND - 1 && tv.tv_sec == isize::MAX {
            return TimeBase::<Self>::max();
        }
        Self::with_us(tv.tv_sec.wrapping_mul(TimeConstants::MICROSECONDS_PER_SECOND).wrapping_add(tv.tv_usec))
    }

    pub unsafe fn to_timeval(this: *const Self) -> timeval {
        let mut tv = rt::room!(timeval);
        if (*this).base.is_null() {
            tv.tv_sec = 0;
            tv.tv_usec = 0;
            return tv;
        }
        if (*this).base.is_max() {
            tv.tv_sec = isize::MAX;
            tv.tv_usec = TimeConstants::MICROSECONDS_PER_SECOND - 1;
            return tv;
        }
        tv.tv_sec = (*this).base.us / TimeConstants::MICROSECONDS_PER_SECOND;
        tv.tv_usec = (*this).base.us % TimeConstants::MICROSECONDS_PER_SECOND;
        tv
    }

    /// Converts to/from the Javascript convention for times, a number of
    /// milliseconds since the epoch:
    pub unsafe fn from_js_time(ms_since_epoch: f64) -> Self {
        // The epoch is a valid time, so this constructor doesn't interpret
        // 0 as the null time.
        if ms_since_epoch == f64::MAX {
            return TimeBase::<Self>::max();
        }
        Self::with_us(rt::f64_to_isize(ms_since_epoch * TimeConstants::MICROSECONDS_PER_MILLISECOND as f64))
    }

    pub unsafe fn to_js_time(this: *const Self) -> f64 {
        if (*this).base.is_null() {
            // Preserve 0 so the invalid result doesn't depend on the platform.
            return 0.0;
        }
        if (*this).base.is_max() {
            // Preserve max without offset to prevent overflow.
            return f64::MAX;
        }
        (*this).base.us as f64 / TimeConstants::MICROSECONDS_PER_MILLISECOND as f64
    }
}

pub unsafe fn print_time(os: *mut ostream, time: *const Time) -> *mut ostream {
    ostream::shl_f64(os, Time::to_js_time(time))
}

rt::forward!(*mut ostream as OpShl<*const Time>: op_shl(os: Self, time: *const Time) -> Self = print_time);

impl TimeTicks {
    /// Platform-dependent tick count representing "right now." When
    /// is_high_resolution() returns false, the resolution of the clock could be as
    /// coarse as ~15.6ms. Otherwise, the resolution should be no worse than one
    /// microsecond.
    /// This method never returns a null TimeTicks.
    pub unsafe fn now() -> Self {
        let ticks = clock_now(1);
        // Make sure we never return 0 here.
        Self::with_ticks(ticks.wrapping_add(1))
    }

    /// Returns true if the high-resolution clock is working on this system.
    pub unsafe fn is_high_resolution() -> bool {
        if IS_HIGH_RESOLUTION_GUARD.begin() {
            *IS_HIGH_RESOLUTION.start() = is_high_resolution_timer(1);
            IS_HIGH_RESOLUTION_GUARD.end();
        }
        *IS_HIGH_RESOLUTION.p()
    }
}

pub static IS_HIGH_RESOLUTION: rt::Late<bool> = rt::Late::zeroed();

pub static IS_HIGH_RESOLUTION_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl ThreadTicks {
    /// Returns true if ThreadTicks::now() is supported on this system.
    pub unsafe fn is_supported() -> bool { true }

    /// Returns thread-specific CPU-time on systems that support this feature.
    /// Needs to be guarded with a call to is_supported(). Use this timer
    /// to (approximately) measure how much time the calling thread spent doing
    /// actual work vs. being de-scheduled. May return bogus results if the thread
    /// migrates to another CPU between two calls. Returns an empty ThreadTicks
    /// object until the initialization is completed. If a clock reading is
    /// absolutely needed, call WaitUntilInitialized() before this method.
    pub unsafe fn now() -> Self { Self::with_ticks(clock_now(3)) }
}
