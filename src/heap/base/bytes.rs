// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/bytes.h

use crate::imports::exp2;
use crate::lib::algorithm::{max, min};
use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::ring_buffer::BytesAndDurationBuffer;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDuration {
    pub bytes: usize,
    pub duration: TimeDelta,
}

impl BytesAndDuration {
    #[inline]
    pub unsafe fn new() -> Self { Self { bytes: 0, duration: TimeDelta::new() } }

    #[inline]
    pub unsafe fn with_bytes(bytes: usize, duration: TimeDelta) -> Self { Self { bytes, duration } }
}

/// Returns the average speed of events recorded in `buffer` including an
/// `initial` event in Bytes/ms. If provided, `selected_duration` will bound the
/// events considered (which uses the order of events in
/// `BytesAndDurationBuffer`). The bounds are in Bytes/ms and can be used to
/// bound non-zero speeds.
#[inline]
pub unsafe fn average_speed(
    buffer: Ptr<BytesAndDurationBuffer>,
    initial: BytesAndDuration,
    selected_duration: optional_3<TimeDelta>,
    min_non_empty_speed: usize,
    max_speed: usize,
) -> optional_2<f64> {
    let sum = buffer.reduce(
        move |a: Ptr<BytesAndDuration>, b: Ptr<BytesAndDuration>| -> BytesAndDuration {
            if selected_duration.base.has_value()
                && ge(a.duration.cmp(*selected_duration.value()), CmpUnspecifiedParam { _empty: 0 })
            {
                return *a;
            }
            BytesAndDuration::with_bytes(a.bytes.wrapping_add(b.bytes), a.duration.add(b.duration))
        },
        initial,
    );
    let duration = sum.duration;
    if duration.is_zero() {
        return optional_2::from_nullopt_t(NULLOPT);
    }
    optional_2::from_value_2(*max(
        min(Ptr::to(&mut (sum.bytes as f64 / duration.in_milliseconds_f())), Ptr::to(&mut (max_speed as f64))),
        Ptr::to(&mut (min_non_empty_speed as f64)),
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDuration {
    pub throughput: f64,
    /// Possibly distinct decay rates for increasing/decreasing throughput. This
    /// allows us to react e.g. faster to a growing allocation rate relative to a
    /// decreasing one.
    pub increase_decay: TimeDelta,
    pub decrease_decay: TimeDelta,
}

impl SmoothedBytesAndDuration {
    #[inline]
    pub unsafe fn new(increase_decay: TimeDelta, decrease_decay: TimeDelta) -> Self {
        Self { throughput: 0.0, increase_decay, decrease_decay }
    }

    #[inline]
    pub unsafe fn update(&self, bytes_and_duration: BytesAndDuration) {
        if bytes_and_duration.duration.is_zero() {
            return;
        }
        let new_throughput = bytes_and_duration.bytes as f64 / bytes_and_duration.duration.in_milliseconds_f();
        let decay: TimeDelta =
            if new_throughput >= self.throughput { self.increase_decay } else { self.decrease_decay };
        self.m().throughput =
            new_throughput + self.decay(self.throughput - new_throughput, bytes_and_duration.duration, decay);
    }

    /// Return throughput of memory (in bytes) over time (in millis).
    #[inline]
    pub unsafe fn get_throughput(&self) -> f64 { self.throughput }

    /// Returns throughput decayed as if `delay` passed. The new allocation
    /// throughput is assumed to be 0, so this only tests decay of the current
    /// throughput. This is why we use `decrease_decay` here.
    #[inline]
    pub unsafe fn get_throughput_for_testing(&self, delay: TimeDelta) -> f64 {
        self.decay(self.throughput, delay, self.decrease_decay)
    }

    #[inline]
    pub unsafe fn decay(&self, throughput: f64, delay: TimeDelta, decay: TimeDelta) -> f64 {
        throughput * exp2(-delay.in_milliseconds_f() / decay.in_milliseconds_f())
    }
}
