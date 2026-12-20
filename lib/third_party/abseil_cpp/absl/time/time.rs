// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: time.h
// -----------------------------------------------------------------------------
//
// This header file defines abstractions for computing with absolute points
// in time, durations of time, and formatting and parsing time within a given
// time zone. The following abstractions are defined:
//
//  * `absl::Time` defines an absolute, specific instance in time
//  * `absl::Duration` defines a signed, fixed-length span of time
//  * `absl::TimeZone` defines geopolitical time zone regions (as collected
//     within the IANA Time Zone database (https://www.iana.org/time-zones)).
//
// Note: Absolute times are distinct from civil times, which refer to the
// human-scale time commonly represented by `YYYY-MM-DD hh:mm:ss`. The mapping
// between absolute and civil times can be specified by use of time zones
// (`absl::TimeZone` within this API). That is:
//
//   Civil Time = F(Absolute Time, Time Zone)
//   Absolute Time = G(Civil Time, Time Zone)
//
// See civil_time.h for abstractions related to constructing and manipulating
// civil time.
//
// Example:
//
//   absl::TimeZone nyc;
//   // LoadTimeZone() may fail so it's always better to check for success.
//   if (!absl::LoadTimeZone("America/New_York", &nyc)) {
//      // handle error case
//   }
//
//   // My flight leaves NYC on Jan 2, 2017 at 03:04:05
//   absl::CivilSecond cs(2017, 1, 2, 3, 4, 5);
//   absl::Time takeoff = absl::FromCivil(cs, nyc);
//
//   absl::Duration flight_duration = absl::Hours(21) + absl::Minutes(35);
//   absl::Time landing = takeoff + flight_duration;
//
//   absl::TimeZone syd;
//   if (!absl::LoadTimeZone("Australia/Sydney", &syd)) {
//      // handle error case
//   }
//   std::string s = absl::FormatTime(
//       "My flight will land in Sydney on %Y-%m-%d at %H:%M:%S",
//       landing, syd);
//
// From third_party/abseil-cpp/absl/time/time.h

use crate::lib::ratio::ratio;
#[cfg(feature = "unittests")]
use crate::imports::{op_add_assign, op_sub_assign};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::time::time::Seconds_isize_0;

pub const kTicksPerNanosecond: isize = 4;

pub const kTicksPerSecond: isize = 1000 * 1000 * 1000 * kTicksPerNanosecond;

/// Duration
///
/// The `absl::Duration` class represents a signed, fixed-length amount of time.
/// A `Duration` is generated using a unit-specific factory function, or is
/// the result of subtracting one `absl::Time` from another. Durations behave
/// like unit-safe integers and they support all the natural integer-like
/// arithmetic operations. Arithmetic overflows and saturates at +/- infinity.
/// `Duration` is trivially destructible and should be passed by value rather
/// than const reference.
///
/// Factory functions `Nanoseconds()`, `Microseconds()`, `Milliseconds()`,
/// `Seconds()`, `Minutes()`, `Hours()` and `InfiniteDuration()` allow for
/// creation of constexpr `Duration` values
///
/// Examples:
///
///   constexpr absl::Duration ten_ns = absl::Nanoseconds(10);
///   constexpr absl::Duration min = absl::Minutes(1);
///   constexpr absl::Duration hour = absl::Hours(1);
///   absl::Duration dur = 60 * min;  // dur == hour
///   absl::Duration half_sec = absl::Milliseconds(500);
///   absl::Duration quarter_sec = 0.25 * absl::Seconds(1);
///
/// `Duration` values can be easily converted to an integral number of units
/// using the division operator.
///
/// Example:
///
///   constexpr absl::Duration dur = absl::Milliseconds(1500);
///   int64_t ns = dur / absl::Nanoseconds(1);   // ns == 1500000000
///   int64_t ms = dur / absl::Milliseconds(1);  // ms == 1500
///   int64_t sec = dur / absl::Seconds(1);    // sec == 1 (subseconds truncated)
///   int64_t min = dur / absl::Minutes(1);    // min == 0
///
/// See the `IDivDuration()` and `FDivDuration()` functions below for details on
/// how to access the fractional parts of the quotient.
///
/// Alternatively, conversions can be performed using helpers such as
/// `ToInt64Microseconds()` and `ToDoubleSeconds()`.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Duration {
    pub rep_hi_: Duration_HiRep,
    pub rep_lo_: u32,
}

impl Duration {
    /// Value semantics.
    /// zero-length duration
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Duration_HiRep::ctor(&raw mut (*this).rep_hi_, 0);
        (*this).rep_lo_ = 0;
    }

    #[inline]
    pub unsafe fn ctor_isize(this: *mut Self, hi: isize, lo: u32) {
        Duration_HiRep::ctor(&raw mut (*this).rep_hi_, hi);
        (*this).rep_lo_ = lo;
    }
}

/// We store `rep_hi_` 4-byte rather than 8-byte aligned to avoid 4 bytes of
/// tail padding.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Duration_HiRep {
    pub lo_: u32,
    pub hi_: u32,
}

impl Duration_HiRep {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, value: isize) {
        (*this).lo_ = 0;
        (*this).hi_ = 0;
        Self::op_assign(this, value);
    }

    #[inline]
    pub unsafe fn Get(self) -> isize {
        let unsigned_value = ((self.hi_ as usize) << 32) | self.lo_ as usize;
        // `static_cast<int64_t>(unsigned_value)` is implementation-defined
        // before c++20. On all supported platforms the behaviour is that mandated
        // by c++20, i.e. "If the destination type is signed, [...] the result is
        // the unique value of the destination type equal to the source value
        // modulo 2^n, where n is the number of bits used to represent the
        // destination type."
        unsigned_value as isize
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: isize) -> *mut Self {
        // "If the destination type is unsigned, the resulting value is the
        // smallest unsigned value equal to the source value modulo 2^n
        // where `n` is the number of bits used to represent the destination
        // type".
        let unsigned_value = value as usize;
        (*this).hi_ = (unsigned_value >> 32) as u32;
        (*this).lo_ = unsigned_value as u32;
        this
    }
}

#[inline]
pub unsafe fn op_gt_Duration(lhs: Duration, rhs: Duration) -> bool { op_lt_Duration(rhs, lhs) }

#[inline]
pub unsafe fn op_le(lhs: Duration, rhs: Duration) -> bool { !op_lt_Duration(rhs, lhs) }

#[inline]
pub unsafe fn op_ne_Duration(lhs: Duration, rhs: Duration) -> bool { !op_eq_Duration(lhs, rhs) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn op_sub_Duration(mut lhs: Duration, rhs: Duration) -> Duration { *op_sub_assign(&raw mut lhs, rhs) }

#[inline]
pub unsafe fn ZeroDuration() -> Duration {
    rt::local!(v_1, Duration);
    Duration::ctor(v_1);
    *v_1
}

/// Nanoseconds()
/// Microseconds()
/// Milliseconds()
/// Seconds()
/// Minutes()
/// Hours()
///
/// Factory functions for constructing `Duration` values from an integral number
/// of the unit indicated by the factory function's name. The number must be
/// representable as int64_t.
///
/// NOTE: no "Days()" factory function exists because "a day" is ambiguous.
/// Civil days are not always 24 hours long, and a 24-hour duration often does
/// not correspond with a civil day. If a 24-hour duration is needed, use
/// `absl::Hours(24)`. If you actually want a civil day, use absl::CivilDay
/// from civil_time.h.
///
/// Example:
///
///   absl::Duration a = absl::Seconds(60);
///   absl::Duration b = absl::Minutes(1);  // b == a
#[inline]
pub unsafe fn Nanoseconds_usize_0(n: usize) -> Duration {
    FromInt64_1000000000(n as isize, ratio::<1, 1000000000> { _empty: 0 })
}

/// Time
///
/// An `absl::Time` represents a specific instant in time. Arithmetic operators
/// are provided for naturally expressing time calculations. Instances are
/// created using `absl::Now()` and the `absl::From*()` factory functions that
/// accept the gamut of other time representations. Formatting and parsing
/// functions are provided for conversion to and from strings. `absl::Time` is
/// trivially destructible and should be passed by value rather than const
/// reference.
///
/// `absl::Time` assumes there are 60 seconds in a minute, which means the
/// underlying time scales must be "smeared" to eliminate leap seconds.
/// See https://developers.google.com/time/smear.
///
/// Even though `absl::Time` supports a wide range of timestamps, exercise
/// caution when using values in the distant past. `absl::Time` uses the
/// Proleptic Gregorian calendar, which extends the Gregorian calendar backward
/// to dates before its introduction in 1582.
/// See https://en.wikipedia.org/wiki/Proleptic_Gregorian_calendar
/// for more information. Use the ICU calendar classes to convert a date in
/// some other calendar (http://userguide.icu-project.org/datetime/calendar).
///
/// Similarly, standardized time zones are a reasonably recent innovation, with
/// the Greenwich prime meridian being established in 1884. The TZ database
/// itself does not profess accurate offsets for timestamps prior to 1970. The
/// breakdown of future timestamps is subject to the whim of regional
/// governments.
///
/// The `absl::Time` class represents an instant in time as a count of clock
/// ticks of some granularity (resolution) from some starting point (epoch).
///
/// `absl::Time` uses a resolution that is high enough to avoid loss in
/// precision, and a range that is wide enough to avoid overflow, when
/// converting between tick counts in most Google time scales (i.e., resolution
/// of at least one nanosecond, and range +/-100 billion years).  Conversions
/// between the time scales are performed by truncating (towards negative
/// infinity) to the nearest representable point.
///
/// Examples:
///
///   absl::Time t1 = ...;
///   absl::Time t2 = t1 + absl::Minutes(2);
///   absl::Duration d = t2 - t1;  // == absl::Minutes(2)
///
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Time {
    pub rep_: Duration,
}

impl Time {
    // Value semantics.

    /// Returns the Unix epoch.  However, those reading your code may not know
    /// or expect the Unix epoch as the default value, so make your code more
    /// readable by explicitly initializing all instances before use.
    ///
    /// Example:
    ///   absl::Time t = absl::UnixEpoch();
    ///   absl::Time t = absl::Now();
    ///   absl::Time t = absl::TimeFromTimeval(tv);
    ///   absl::Time t = absl::InfinitePast();
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Duration::ctor(&raw mut (*this).rep_); }

    /// Assignment operators.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, d: Duration) -> *mut Self {
        op_add_assign(&raw mut (*this).rep_, d);
        this
    }

    #[inline]
    pub unsafe fn new(rep: Duration) -> Self { Self { rep_: rep } }
}

#[inline]
pub unsafe fn op_lt(lhs: Time, rhs: Time) -> bool { op_lt_Duration(lhs.rep_, rhs.rep_) }

#[inline]
pub unsafe fn op_gt(lhs: Time, rhs: Time) -> bool { op_lt(rhs, lhs) }

#[inline]
pub unsafe fn op_eq(lhs: Time, rhs: Time) -> bool { op_eq_Duration(lhs.rep_, rhs.rep_) }

#[inline]
pub unsafe fn op_ne(lhs: Time, rhs: Time) -> bool { !op_eq(lhs, rhs) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn op_add(mut lhs: Time, rhs: Duration) -> Time { *Time::op_add_assign(&raw mut lhs, rhs) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn op_sub(lhs: Time, rhs: Time) -> Duration { op_sub_Duration(lhs.rep_, rhs.rep_) }

#[inline]
pub unsafe fn InfiniteFuture() -> Time { Time::new(MakeDuration(isize::MAX, !0)) }

#[inline]
pub unsafe fn MakeDuration(hi: isize, lo: u32) -> Duration {
    rt::local!(v_1, Duration);
    Duration::ctor_isize(v_1, hi, lo);
    *v_1
}

#[inline]
pub unsafe fn MakeDuration_isize(hi: isize, lo: isize) -> Duration { MakeDuration(hi, lo as u32) }

#[inline]
pub unsafe fn MakeNormalizedDuration(sec: isize, ticks: isize) -> Duration {
    if ticks < 0 {
        MakeDuration_isize(sec.wrapping_sub(1), ticks.wrapping_add(kTicksPerSecond))
    } else {
        MakeDuration_isize(sec, ticks)
    }
}

#[inline]
pub unsafe fn GetRepHi(d: Duration) -> isize { d.rep_hi_.Get() }

#[inline]
pub unsafe fn GetRepLo(d: Duration) -> u32 { d.rep_lo_ }

#[inline]
pub unsafe fn IsInfiniteDuration(d: Duration) -> bool { GetRepLo(d) == !0 }

#[inline]
pub unsafe fn OppositeInfinity(d: Duration) -> Duration {
    if GetRepHi(d) < 0 { MakeDuration(isize::MAX, !0) } else { MakeDuration(isize::MIN, !0) }
}

#[inline]
pub unsafe fn NegateAndSubtractOne(n: isize) -> isize {
    // Note: Good compilers will optimize this expression to ~n when using
    // a two's-complement representation (which is required for int64_t).
    if n < 0 { n.wrapping_add(1).wrapping_neg() } else { n.wrapping_neg().wrapping_sub(1) }
}

#[inline]
pub unsafe fn FromUnixDuration(d: Duration) -> Time { Time::new(d) }

#[inline]
pub unsafe fn FromInt64_1000000000(v: isize, p2: ratio<1, 1000000000>) -> Duration {
    // Subsecond ratios cannot overflow.
    MakeNormalizedDuration(
        v / 1000000000,
        (v % 1000000000).wrapping_mul(kTicksPerNanosecond).wrapping_mul(1000).wrapping_mul(1000).wrapping_mul(1000)
            / 1000000000,
    )
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn FromInt64(v: isize, p2: ratio<60, 1>) -> Duration {
    if v <= isize::MAX / 60 && v >= isize::MIN / 60 {
        MakeDuration(v.wrapping_mul(60), 0)
    } else if v > 0 {
        InfiniteDuration()
    } else {
        op_neg(InfiniteDuration())
    }
}

#[inline]
pub unsafe fn op_lt_Duration(lhs: Duration, rhs: Duration) -> bool {
    if GetRepHi(lhs) != GetRepHi(rhs) {
        GetRepHi(lhs) < GetRepHi(rhs)
    } else if GetRepHi(lhs) == isize::MIN {
        GetRepLo(lhs).wrapping_add(1) < GetRepLo(rhs).wrapping_add(1)
    } else {
        GetRepLo(lhs) < GetRepLo(rhs)
    }
}

#[inline]
pub unsafe fn op_eq_Duration(lhs: Duration, rhs: Duration) -> bool {
    GetRepHi(lhs) == GetRepHi(rhs) && GetRepLo(lhs) == GetRepLo(rhs)
}

#[inline]
pub unsafe fn op_neg(d: Duration) -> Duration {
    // This is a little interesting because of the special cases.
    //
    // If rep_lo_ is zero, we have it easy; it's safe to negate rep_hi_, we're
    // dealing with an integral number of seconds, and the only special case is
    // the maximum negative finite duration, which can't be negated.
    //
    // Infinities stay infinite, and just change direction.
    //
    // Finally we're in the case where rep_lo_ is non-zero, and we can borrow
    // a second's worth of ticks and avoid overflow (as negating int64_t-min + 1
    // is safe).
    if GetRepLo(d) == 0 {
        if GetRepHi(d) == isize::MIN { InfiniteDuration() } else { MakeDuration(GetRepHi(d).wrapping_neg(), 0) }
    } else if IsInfiniteDuration(d) {
        OppositeInfinity(d)
    } else {
        MakeDuration_isize(NegateAndSubtractOne(GetRepHi(d)), kTicksPerSecond.wrapping_sub(GetRepLo(d) as isize))
    }
}

#[inline]
pub unsafe fn InfiniteDuration() -> Duration { MakeDuration(isize::MAX, !0) }

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn FromTimeT(t: isize) -> Time { FromUnixDuration(Seconds_isize_0(t)) }
