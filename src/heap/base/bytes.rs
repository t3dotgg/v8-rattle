// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/bytes.h

use crate::imports::exp2;
use crate::lib::__algorithm::max::max_f64;
use crate::lib::__algorithm::min::min_f64;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, op_ge_strong_ordering};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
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
    pub unsafe fn new_usize(bytes: usize, duration: TimeDelta) -> Self { Self { bytes, duration } }
}

/// Returns the average speed of events recorded in `buffer` including an
/// `initial` event in Bytes/ms. If provided, `selected_duration` will bound the
/// events considered (which uses the order of events in
/// `BytesAndDurationBuffer`). The bounds are in Bytes/ms and can be used to
/// bound non-zero speeds.
#[inline]
pub unsafe fn AverageSpeed(
    buffer: *const RingBuffer<BytesAndDuration>,
    initial: BytesAndDuration,
    selected_duration: __Cr_optional_15d95<TimeDelta>,
    min_non_empty_speed: usize,
    max_speed: usize,
) -> __Cr_optional_15d95<f64> {
    let sum = RingBuffer::<BytesAndDuration>::Reduce_Lambda_BytesAndDuration_ref(
        buffer,
        AverageSpeed_Lambda { selected_duration },
        initial,
    );
    let duration = sum.duration;
    if duration.IsZero() {
        return __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt);
    }
    __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(*max_f64(
        min_f64(&(sum.bytes as f64 / TimeDelta::InMillisecondsF(&raw const duration)), &(max_speed as f64)),
        &(min_non_empty_speed as f64),
    ))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AverageSpeed_Lambda {
    pub selected_duration: __Cr_optional_15d95<TimeDelta>,
}

impl AverageSpeed_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: *const BytesAndDuration, b: *const BytesAndDuration) -> BytesAndDuration {
        if (*this).selected_duration.base.base.base.base.base.__Cr_has_value_const_bef97()
            && op_ge_strong_ordering(
                (*a).duration.op_cmp(*__Cr_optional_15d95::<TimeDelta>::__Cr_value_const_f94f7(
                    &raw const (*this).selected_duration,
                )),
                _CmpUnspecifiedParam { _empty: 0 },
            )
        {
            return *a;
        }
        BytesAndDuration::new_usize((*a).bytes.wrapping_add((*b).bytes), (*a).duration.op_add((*b).duration))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDuration {
    pub throughput_: f64,
    /// Possibly distinct decay rates for increasing/decreasing throughput. This
    /// allows us to react e.g. faster to a growing allocation rate relative to a
    /// decreasing one.
    pub increase_decay_: TimeDelta,
    pub decrease_decay_: TimeDelta,
}

impl SmoothedBytesAndDuration {
    #[inline]
    pub unsafe fn new(increase_decay: TimeDelta, decrease_decay: TimeDelta) -> Self {
        Self { throughput_: 0.0, increase_decay_: increase_decay, decrease_decay_: decrease_decay }
    }

    #[inline]
    pub unsafe fn Update(this: *mut Self, bytes_and_duration: BytesAndDuration) {
        if bytes_and_duration.duration.IsZero() {
            return;
        }
        let new_throughput =
            bytes_and_duration.bytes as f64 / TimeDelta::InMillisecondsF(&raw const bytes_and_duration.duration);
        let decay: TimeDelta =
            if new_throughput >= (*this).throughput_ { (*this).increase_decay_ } else { (*this).decrease_decay_ };
        (*this).throughput_ = new_throughput
            + Self::Decay(this, (*this).throughput_ - new_throughput, bytes_and_duration.duration, decay);
    }

    /// Return throughput of memory (in bytes) over time (in millis).
    #[inline]
    pub unsafe fn GetThroughput(this: *const Self) -> f64 { (*this).throughput_ }

    /// Returns throughput decayed as if `delay` passed. The new allocation
    /// throughput is assumed to be 0, so this only tests decay of the current
    /// throughput. This is why we use `decrease_decay_` here.
    #[inline]
    pub unsafe fn GetThroughputForTesting(this: *const Self, delay: TimeDelta) -> f64 {
        Self::Decay(this, (*this).throughput_, delay, (*this).decrease_decay_)
    }

    #[inline]
    pub unsafe fn Decay(this: *const Self, throughput: f64, delay: TimeDelta, decay: TimeDelta) -> f64 {
        throughput * exp2(-TimeDelta::InMillisecondsF(&raw const delay) / TimeDelta::InMillisecondsF(&raw const decay))
    }
}
