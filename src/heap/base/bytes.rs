// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/bytes.h

use crate::imports::exp2;
use crate::lib::algorithm::{max, min};
use crate::lib::compare::{CmpUnspecifiedParam, ge};
use crate::lib::optional::{NULLOPT, optional};
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::ring_buffer::RingBuffer;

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
    buffer: *const RingBuffer<BytesAndDuration>,
    initial: BytesAndDuration,
    selected_duration: optional<TimeDelta>,
    min_non_empty_speed: usize,
    max_speed: usize,
) -> optional<f64> {
    let sum = RingBuffer::<BytesAndDuration>::reduce(buffer, AverageSpeedClosure { selected_duration }, initial);
    let duration = sum.duration;
    if duration.is_zero() {
        return optional::<f64>::from_nullopt_t_f64(NULLOPT);
    }
    optional::from_v_2(*max::<f64>(
        min::<f64>(&(sum.bytes as f64 / TimeDelta::in_milliseconds_f(&raw const duration)), &(max_speed as f64)),
        &(min_non_empty_speed as f64),
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AverageSpeedClosure {
    pub selected_duration: optional<TimeDelta>,
}

impl AverageSpeedClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const BytesAndDuration, b: *const BytesAndDuration) -> BytesAndDuration {
        if (*this).selected_duration.base.base.base.base.base.has_value()
            && ge(
                (*a).duration.cmp(*optional::<TimeDelta>::value(&raw const (*this).selected_duration)),
                CmpUnspecifiedParam { _empty: 0 },
            )
        {
            return *a;
        }
        BytesAndDuration::with_bytes((*a).bytes.wrapping_add((*b).bytes), (*a).duration.add((*b).duration))
    }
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
    pub unsafe fn update(this: *mut Self, bytes_and_duration: BytesAndDuration) {
        if bytes_and_duration.duration.is_zero() {
            return;
        }
        let new_throughput =
            bytes_and_duration.bytes as f64 / TimeDelta::in_milliseconds_f(&raw const bytes_and_duration.duration);
        let decay: TimeDelta =
            if new_throughput >= (*this).throughput { (*this).increase_decay } else { (*this).decrease_decay };
        (*this).throughput =
            new_throughput + Self::decay(this, (*this).throughput - new_throughput, bytes_and_duration.duration, decay);
    }

    /// Return throughput of memory (in bytes) over time (in millis).
    #[inline]
    pub unsafe fn get_throughput(this: *const Self) -> f64 { (*this).throughput }

    /// Returns throughput decayed as if `delay` passed. The new allocation
    /// throughput is assumed to be 0, so this only tests decay of the current
    /// throughput. This is why we use `decrease_decay` here.
    #[inline]
    pub unsafe fn get_throughput_for_testing(this: *const Self, delay: TimeDelta) -> f64 {
        Self::decay(this, (*this).throughput, delay, (*this).decrease_decay)
    }

    #[inline]
    pub unsafe fn decay(this: *const Self, throughput: f64, delay: TimeDelta, decay: TimeDelta) -> f64 {
        throughput
            * exp2(-TimeDelta::in_milliseconds_f(&raw const delay) / TimeDelta::in_milliseconds_f(&raw const decay))
    }
}
