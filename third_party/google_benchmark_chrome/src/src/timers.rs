// Copyright 2015 Google Inc. All rights reserved.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/google_benchmark_chrome/src/src/timers.cc, third_party/google_benchmark_chrome/src/src/timers.h

use std::ptr;
use crate::imports::{
    cerr, clock_gettime, exit, gmtime_r, localtime_r, now_2, now_3, strftime, strncat, strncpy, strtol, to_time_t,
};
use crate::lib::chrono::{duration, microseconds, nanoseconds, steady_clock, system_clock, time_point};
use crate::lib::memory::allocator;
use crate::lib::ostream::{flush, print_i8, print_str};
use crate::lib::ratio::ratio;
use crate::lib::string::string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::third_party::google_benchmark_chrome::src::src::log::get_null_log_instance;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn chrono_clock_now() -> f64 {
    duration::<f64, ratio<1>>::from_0_nano(
        rt::same_bytes::<_, time_point<steady_clock, nanoseconds>>(now_2()).time_since_epoch(),
    )
    .count()
}

pub unsafe fn make_time(ts: timespec) -> f64 { ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9 }

pub unsafe fn diagnose_and_exit(msg: Ptr<i8>) -> ! {
    print_i8(print_str(print_str(cerr.p(), c"ERROR: ".p()), msg), b'\n' as i8);
    flush(cerr.p());
    exit(1)
}

/// Return the CPU usage of the current process
pub unsafe fn process_cpu_usage() -> f64 {
    // FIXME We want to use clock_gettime, but its not available in MacOS 10.11.
    // See https://github.com/google/benchmark/pull/292
    let mut spec_ = timespec { tv_sec: 0, tv_nsec: 0 };
    if clock_gettime(2, spec_.p().raw()) == 0 {
        return make_time(spec_);
    }
    diagnose_and_exit(c"clock_gettime(CLOCK_PROCESS_CPUTIME_ID, ...) failed".p())
}

/// Return the CPU usage of the current thread
pub unsafe fn thread_cpu_usage() -> f64 {
    let mut ts = timespec { tv_sec: 0, tv_nsec: 0 };
    if clock_gettime(3, ts.p().raw()) == 0 {
        return make_time(ts);
    }
    diagnose_and_exit(c"clock_gettime(CLOCK_THREAD_CPUTIME_ID, ...) failed".p())
}

pub unsafe fn local_date_time_string(ret: Ptr<string>) {
    // Write the local time in RFC3339 format yyyy-mm-ddTHH:MM:SS+/-HH:MM.
    let mut now = to_time_t(Ptr::to(&mut rt::same_bytes::<_, time_point<system_clock, microseconds>>(now_3())).raw());
    let tz_offset_len: usize = 6;
    let mut offset_minutes: isize = 0;
    let mut tz_offset_sign = b'+' as i8;
    // tz_offset is set in one of three ways:
    // * strftime with %z - This either returns empty or the ISO 8601 time.  The
    // maximum length an
    //   ISO 8601 string can be is 7 (e.g. -03:30, plus trailing zero).
    // * snprintf with %c%02li:%02li - The maximum length is 41 (one for %c, up to
    // 19 for %02li,
    //   one for :, up to 19 %02li, plus trailing zero).
    // * A fixed string of "-00:00".  The maximum length is 7 (-00:00, plus
    // trailing zero).
    //
    // Thus, the maximum size this needs to be is 41.
    rt::local!(tz_offset, [i8; 41]);
    // Long enough buffer to avoid format-overflow warnings
    rt::local!(storage, [i8; 128]);
    let mut timeinfo = tm {
        tm_sec: 0,
        tm_min: 0,
        tm_hour: 0,
        tm_mday: 0,
        tm_mon: 0,
        tm_year: 0,
        tm_wday: 0,
        tm_yday: 0,
        tm_isdst: 0,
        tm_gmtoff: 0,
        tm_zone: Ptr::null(),
    };
    let timeinfo_p = timeinfo.p();
    localtime_r(now.p().raw(), timeinfo.p().raw());
    let mut tz_len = strftime(tz_offset.raw() as *mut i8, rt::len(tz_offset), c"%z".as_ptr(), timeinfo_p.raw());
    if tz_len < tz_offset_len && tz_len > 1 {
        // Timezone offset was written. strftime writes offset as +HHMM or -HHMM,
        // RFC3339 specifies an offset as +HH:MM or -HH:MM. To convert, we parse
        // the offset as an integer, then reprint it to a string.

        offset_minutes = strtol(tz_offset.raw() as *const i8, ptr::null_mut(), 10);
        if offset_minutes < 0 {
            offset_minutes = offset_minutes.wrapping_mul(-1);
            tz_offset_sign = b'-' as i8;
        }
        tz_len = rt::snprintf(
            tz_offset.cast::<i8>(),
            rt::len(tz_offset),
            c"%c%02li:%02li".p(),
            rt::va!(tz_offset_sign as i32, offset_minutes / 100, offset_minutes % 100),
        ) as usize;
        get_null_log_instance();
    } else {
        gmtime_r(now.p().raw(), timeinfo.p().raw());
        strncpy(tz_offset.raw() as *mut i8, c"-00:00".as_ptr(), tz_offset_len + 1);
    }
    let timestamp_len =
        strftime(storage.raw() as *mut i8, rt::len(storage), c"%Y-%m-%dT%H:%M:%S".as_ptr(), timeinfo_p.raw());
    get_null_log_instance();
    // Prevent unused variable warning in optimized build.
    strncat(
        storage.raw() as *mut i8,
        tz_offset.raw() as *const i8,
        rt::len(storage).wrapping_sub(timestamp_len).wrapping_sub(1),
    );
    *ret.m() = string::with_value(storage.cast(), rt::zeroed!(allocator<i8>));
}
