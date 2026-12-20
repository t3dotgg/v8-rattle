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

use crate::copies::lib::__ostream::basic_ostream::{
    flush_i8_char_traits_i8, op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr,
};
use crate::imports::{
    cerr, chrono_now_0b55f, chrono_now_726c2, clock_gettime, exit, gmtime_r, localtime_r, strftime, strncat, strncpy,
    strtol, to_time_t,
};
use crate::lib::__chrono::duration::{duration_f64, microseconds, nanoseconds};
use crate::lib::__chrono::steady_clock::steady_clock;
use crate::lib::__chrono::system_clock::system_clock;
use crate::lib::__chrono::time_point::time_point;
use crate::lib::__memory::allocator::allocator;
use crate::lib::string::basic_string;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::third_party::google_benchmark_chrome::src::src::log::GetNullLogInstance;

pub unsafe fn MakeTime(ts: timespec) -> f64 { ts.tv_sec as f64 + ts.tv_nsec as f64 * 1e-9 }

pub unsafe fn DiagnoseAndExit(msg: *const i8) -> ! {
    op_shl_char_traits_i8(
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(cerr.p(), c"ERROR: ".as_ptr()), msg),
        b'\n' as i8,
    );
    flush_i8_char_traits_i8(cerr.p());
    exit(1)
}

/// Return the CPU usage of the current process
pub unsafe fn ProcessCPUUsage() -> f64 {
    // FIXME We want to use clock_gettime, but its not available in MacOS 10.11.
    // See https://github.com/google/benchmark/pull/292
    let mut spec_ = timespec { tv_sec: 0, tv_nsec: 0 };
    if clock_gettime(2, &raw mut spec_) == 0 {
        return MakeTime(spec_);
    }
    DiagnoseAndExit(c"clock_gettime(CLOCK_PROCESS_CPUTIME_ID, ...) failed".as_ptr())
}

/// Return the CPU usage of the current thread
pub unsafe fn ThreadCPUUsage() -> f64 {
    let mut ts = timespec { tv_sec: 0, tv_nsec: 0 };
    if clock_gettime(3, &raw mut ts) == 0 {
        return MakeTime(ts);
    }
    DiagnoseAndExit(c"clock_gettime(CLOCK_THREAD_CPUTIME_ID, ...) failed".as_ptr())
}

pub unsafe fn LocalDateTimeString(ret: *mut basic_string<i8>) {
    // Write the local time in RFC3339 format yyyy-mm-ddTHH:MM:SS+/-HH:MM.
    let now = to_time_t(&rt::same_bytes::<_, time_point<system_clock, microseconds>>(chrono_now_0b55f()));
    let kTzOffsetLen: usize = 6;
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
        tm_zone: std::ptr::null::<i8>(),
    };
    let timeinfo_p = &raw mut timeinfo;
    localtime_r(&raw const now, &raw mut timeinfo);
    let mut tz_len = strftime(tz_offset as *mut i8, size_of::<[i8; 41]>(), c"%z".as_ptr(), timeinfo_p);
    if tz_len < kTzOffsetLen && tz_len > 1 {
        // Timezone offset was written. strftime writes offset as +HHMM or -HHMM,
        // RFC3339 specifies an offset as +HH:MM or -HH:MM. To convert, we parse
        // the offset as an integer, then reprint it to a string.

        offset_minutes = strtol(tz_offset as *const i8, std::ptr::null_mut::<*mut i8>(), 10);
        if offset_minutes < 0 {
            offset_minutes = offset_minutes.wrapping_mul(-1);
            tz_offset_sign = b'-' as i8;
        }
        tz_len = rt::snprintf(
            tz_offset as *mut i8,
            size_of::<[i8; 41]>(),
            c"%c%02li:%02li".as_ptr(),
            rt::va!(tz_offset_sign as i32, offset_minutes / 100, offset_minutes % 100),
        ) as usize;
        GetNullLogInstance();
    } else {
        gmtime_r(&raw const now, &raw mut timeinfo);
        strncpy(tz_offset as *mut i8, c"-00:00".as_ptr(), kTzOffsetLen.wrapping_add(1));
    }
    let timestamp_len = strftime(storage as *mut i8, size_of::<[i8; 128]>(), c"%Y-%m-%dT%H:%M:%S".as_ptr(), timeinfo_p);
    GetNullLogInstance();
    // Prevent unused variable warning in optimized build.
    strncat(
        storage as *mut i8,
        tz_offset as *const i8,
        size_of::<[i8; 128]>().wrapping_sub(timestamp_len).wrapping_sub(1),
    );
    <basic_string<i8>>::ctor_0(ret, storage as *const i8, rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn ChronoClockNow() -> f64 {
    duration_f64::new_i64_nano_0(
        rt::same_bytes::<_, time_point<steady_clock, nanoseconds>>(chrono_now_726c2()).time_since_epoch(),
    )
    .count()
}
