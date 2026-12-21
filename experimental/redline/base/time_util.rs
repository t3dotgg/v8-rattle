// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/base/time_util.h

use crate::imports::clock_gettime;
use crate::lib::x86_64_linux_gnu::bits::types::struct_timespec::timespec;
use rt::{Place as _, Ptr, Text as _};

/// Monotonic clock in microseconds.
#[inline]
pub unsafe fn monotonic_now_us() -> usize {
    let mut ts = rt::room!(timespec);
    clock_gettime(1, ts.p().raw());
    (ts.tv_sec as usize).wrapping_mul(1000000).wrapping_add(ts.tv_nsec as usize / 1000)
}

/// Wall clock in milliseconds since the epoch (for event timestamps).
#[inline]
pub unsafe fn wall_clock_now_ms() -> usize {
    let mut ts = rt::room!(timespec);
    clock_gettime(0, ts.p().raw());
    (ts.tv_sec as usize).wrapping_mul(1000).wrapping_add(ts.tv_nsec as usize / 1000000)
}

/// Simple stopwatch.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stopwatch {
    pub start: usize,
}

impl Stopwatch {
    #[inline]
    pub unsafe fn new() -> Self { Self { start: monotonic_now_us() } }

    #[inline]
    pub unsafe fn elapsed_us(&self) -> usize { monotonic_now_us().wrapping_sub(self.start) }

    #[inline]
    pub unsafe fn elapsed_seconds(&self) -> f64 { self.elapsed_us() as f64 / 1e6 }

    #[inline]
    pub unsafe fn restart(&self) { self.m().start = monotonic_now_us(); }
}
