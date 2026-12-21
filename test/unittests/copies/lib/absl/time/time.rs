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

use crate::imports::{append, div_assign, format_duration, mul_assign, mul_assign_f64};
use crate::lib::absl::log::internal::log_message::StringifySink;
use crate::lib::absl::strings::internal::stringify_sink;
use crate::lib::absl::time::time::{Duration, TICKS_PER_NANOSECOND, from_int64_ratio, make_normalized_duration};
use crate::lib::ratio::ratio;
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

impl Duration {
    /// Overloads that forward to either the int64_t or double overloads above.
    /// Integer operands must be representable as int64_t. Integer division is
    /// truncating, so values less than the resolution will be returned as zero.
    /// Floating-point multiplication and division is rounding (halfway cases
    /// rounding away from zero), so values less than the resolution may be
    /// returned as either the resolution or zero.  In particular, `d / 2.0`
    /// can produce `d` when it is the resolution and "even".
    #[inline]
    pub unsafe fn mul_assign(&self, r: i32) -> Ptr<Self> {
        let x = r as isize;
        Ptr::new(mul_assign(self.p().raw(), x))
    }

    #[inline]
    pub unsafe fn div_assign(&self, r: usize) -> Ptr<Self> {
        let x = r as isize;
        Ptr::new(div_assign(self.p().raw(), x))
    }

    #[inline]
    pub unsafe fn mul_assign_f32(&self, r: f32) -> Ptr<Self> {
        let x = r as f64;
        Ptr::new(mul_assign_f64(self.p().raw(), x))
    }
}

/// Multiplicative Operators
/// Integer operands must be representable as int64_t.
pub unsafe fn mul(lhs: Duration, rhs: i32) -> Duration { *lhs.mul_assign(rhs) }

pub unsafe fn mul_f32(lhs: f32, rhs: Duration) -> Duration { *rhs.mul_assign_f32(lhs) }

pub unsafe fn div(lhs: Duration, rhs: usize) -> Duration { *lhs.div_assign(rhs) }

#[inline]
pub unsafe fn seconds_i32(n: i32) -> Duration { from_int64(n as isize, ratio::<1, 1> { _empty: 0 }) }

#[inline]
pub unsafe fn seconds_isize(n: isize) -> Duration { from_int64(n, ratio::<1, 1> { _empty: 0 }) }

#[inline]
pub unsafe fn minutes(n: i32) -> Duration { from_int64_ratio(n as isize, ratio::<60, 1> { _empty: 0 }) }

/// Support for str_format(), str_cat() etc.
pub unsafe fn absl_stringify(sink: Ptr<StringifySink>, d: Duration) {
    rt::temp!(t, string);
    sink.append(
        ({
            format_duration(t.p().raw(), d);
            t.live()
        })
        .to_basic_string_view(),
    );
}

pub unsafe fn absl_stringify_2(sink: Ptr<stringify_sink::StringifySink>, d: Duration) {
    rt::temp!(t, string);
    format_duration(t.p().raw(), d);
    append(sink.raw(), rt::same_bytes(t.live().to_basic_string_view()));
}

#[inline]
pub unsafe fn from_int64(v: isize, p2: ratio<1>) -> Duration {
    // Subsecond ratios cannot overflow.
    make_normalized_duration(
        v,
        (v % 1).wrapping_mul(TICKS_PER_NANOSECOND).wrapping_mul(1000).wrapping_mul(1000).wrapping_mul(1000),
    )
}
