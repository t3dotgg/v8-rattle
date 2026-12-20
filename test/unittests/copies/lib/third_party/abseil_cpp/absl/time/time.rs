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

use crate::imports::{Append, FormatDuration, op_div_assign, op_mul_assign, op_mul_assign_isize};
use crate::lib::ratio::ratio;
use crate::lib::string::basic_string;
use crate::lib::third_party::abseil_cpp::absl::log::internal::log_message::StringifySink;
use crate::lib::third_party::abseil_cpp::absl::time::time::{
    Duration, FromInt64, MakeNormalizedDuration, kTicksPerNanosecond,
};

impl Duration {
    /// Overloads that forward to either the int64_t or double overloads above.
    /// Integer operands must be representable as int64_t. Integer division is
    /// truncating, so values less than the resolution will be returned as zero.
    /// Floating-point multiplication and division is rounding (halfway cases
    /// rounding away from zero), so values less than the resolution may be
    /// returned as either the resolution or zero.  In particular, `d / 2.0`
    /// can produce `d` when it is the resolution and "even".
    #[inline]
    pub unsafe fn op_mul_assign_i32_0(this: *mut Self, r: i32) -> *mut Self {
        let x = r as isize;
        op_mul_assign_isize(this, x)
    }

    #[inline]
    pub unsafe fn op_div_assign_usize_0(this: *mut Self, r: usize) -> *mut Self {
        let x = r as isize;
        op_div_assign(this, x)
    }

    #[inline]
    pub unsafe fn op_mul_assign_f32_0(this: *mut Self, r: f32) -> *mut Self {
        let x = r as f64;
        op_mul_assign(this, x)
    }
}

/// Multiplicative Operators
/// Integer operands must be representable as int64_t.
pub unsafe fn op_mul_i32(mut lhs: Duration, rhs: i32) -> Duration { *Duration::op_mul_assign_i32_0(&raw mut lhs, rhs) }

pub unsafe fn op_mul_f32(lhs: f32, mut rhs: Duration) -> Duration { *Duration::op_mul_assign_f32_0(&raw mut rhs, lhs) }

pub unsafe fn op_div_usize(mut lhs: Duration, rhs: usize) -> Duration {
    *Duration::op_div_assign_usize_0(&raw mut lhs, rhs)
}

#[inline]
pub unsafe fn Seconds_i32_0(n: i32) -> Duration { FromInt64_1(n as isize, ratio::<1, 1> { _empty: 0 }) }

#[inline]
pub unsafe fn Seconds_isize_0(n: isize) -> Duration { FromInt64_1(n, ratio::<1, 1> { _empty: 0 }) }

#[inline]
pub unsafe fn Minutes_i32_0(n: i32) -> Duration { FromInt64(n as isize, ratio::<60, 1> { _empty: 0 }) }

/// Support for StrFormat(), StrCat() etc.
pub unsafe fn absl_AbslStringify_StringifySink_StringifySink_ref_Duration_714_ff222(
    sink: *mut StringifySink,
    d: Duration,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        FormatDuration(t_1.p(), d);
        StringifySink::Append(sink, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

pub unsafe fn absl_AbslStringify_StringifySink_StringifySink_ref_Duration_714_6e41f(
    sink: *mut crate::lib::third_party::abseil_cpp::absl::strings::internal::stringify_sink::StringifySink,
    d: Duration,
) {
    {
        rt::temp!(t_1, basic_string<i8>);
        FormatDuration(t_1.p(), d);
        Append(sink, <basic_string<i8>>::to_string_view(t_1.live()));
    }
}

#[inline]
pub unsafe fn FromInt64_1(v: isize, p2: ratio<1>) -> Duration {
    // Subsecond ratios cannot overflow.
    MakeNormalizedDuration(
        v,
        (v % 1).wrapping_mul(kTicksPerNanosecond).wrapping_mul(1000).wrapping_mul(1000).wrapping_mul(1000),
    )
}
