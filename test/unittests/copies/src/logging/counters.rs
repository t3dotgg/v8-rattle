// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters.h

use crate::src::flags::flags::V8_FLAGS;
use crate::test_::unittests::logging::counters_unittest::MockHistogram;

/// AggretatedMemoryHistogram collects (time, value) sample pairs and turns
/// them into time-uniform samples for the backing histogram, such that the
/// backing histogram receives one sample every T ms, where the T is controlled
/// by the v8_flags.histogram_interval.
///
/// More formally: let F be a real-valued function that maps time to sample
/// values. We define F as a linear interpolation between adjacent samples. For
/// each time interval [x; x + T) the backing histogram gets one sample value
/// that is the average of F(t) in the interval.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AggregatedMemoryHistogram {
    pub is_initialized: bool,
    pub start_ms: f64,
    pub last_ms: f64,
    pub aggregate_value: f64,
    pub last_value: f64,
    pub backing_histogram: *mut MockHistogram,
}

impl AggregatedMemoryHistogram {
    /// Note: public for testing purposes only.
    #[inline]
    pub unsafe fn with_backing_histogram(backing_histogram: *mut MockHistogram) -> Self {
        let mut this = Self::new();
        this.backing_histogram = backing_histogram;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            is_initialized: false,
            start_ms: 0.0,
            last_ms: 0.0,
            aggregate_value: 0.0,
            last_value: 0.0,
            backing_histogram: std::ptr::null_mut::<MockHistogram>(),
        }
    }

    /// Invariants that hold before and after add_sample if
    /// is_initialized is true:
    ///
    /// 1) For we processed samples that came in before start_ms and sent the
    /// corresponding aggregated samples to backing histogram.
    /// 2) (last_ms, last_value) is the last received sample.
    /// 3) last_ms < start_ms + v8_flags.histogram_interval.
    /// 4) aggregate_value is the average of the function that is constructed by
    /// linearly interpolating samples received between start_ms and last_ms.
    pub unsafe fn add_sample(this: *mut Self, current_ms: f64, current_value: f64) {
        if !(*this).is_initialized {
            (*this).aggregate_value = current_value;
            (*this).start_ms = current_ms;
            (*this).last_value = current_value;
            (*this).last_ms = current_ms;
            (*this).is_initialized = true;
        } else {
            let epsilon: f64 = 1e-6;
            let max_samples: i32 = 1000;
            if current_ms < (*this).last_ms + epsilon {
                // Two samples have the same time, remember the last one.
                (*this).last_value = current_value;
            } else {
                let sample_interval_ms = (*V8_FLAGS.p()).histogram_interval.to_i32() as f64;
                let mut end_ms = (*this).start_ms + sample_interval_ms;
                if end_ms <= current_ms + epsilon {
                    // Linearly interpolate between the last_ms and the current_ms.
                    let slope = (current_value - (*this).last_value) / (current_ms - (*this).last_ms);
                    // Send aggregated samples to the backing histogram from the start_ms
                    // to the current_ms.
                    let mut i: i32 = 0;
                    while i < max_samples && end_ms <= current_ms + epsilon {
                        let end_value = (*this).last_value + (end_ms - (*this).last_ms) * slope;
                        let sample_value: f64 = if i == 0 {
                            // Take aggregate_value into account.
                            Self::aggregate(this, end_ms, end_value)
                        } else {
                            // There is no aggregate_value for i > 0.
                            ((*this).last_value + end_value) / 2.0
                        };
                        MockHistogram::add_sample((*this).backing_histogram, rt::f64_to_i32(sample_value + 0.5));
                        (*this).last_value = end_value;
                        (*this).last_ms = end_ms;
                        end_ms += sample_interval_ms;
                        i += 1;
                    }
                    if i == max_samples {
                        // We hit the sample limit, ignore the remaining samples.
                        (*this).aggregate_value = current_value;
                        (*this).start_ms = current_ms;
                    } else {
                        (*this).aggregate_value = (*this).last_value;
                        (*this).start_ms = (*this).last_ms;
                    }
                }
                (*this).aggregate_value = if current_ms > (*this).start_ms + epsilon {
                    Self::aggregate(this, current_ms, current_value)
                } else {
                    (*this).aggregate_value
                };
                (*this).last_value = current_value;
                (*this).last_ms = current_ms;
            }
        }
    }

    pub unsafe fn aggregate(this: *mut Self, current_ms: f64, current_value: f64) -> f64 {
        let interval_ms = current_ms - (*this).start_ms;
        let value = (current_value + (*this).last_value) / 2.0;
        // The aggregate_value is the average for [start_ms; last_ms].
        // The value is the average for [last_ms; current_ms].
        // Return the weighted average of the aggregate_value and the value.
        (*this).aggregate_value * (((*this).last_ms - (*this).start_ms) / interval_ms)
            + value * ((current_ms - (*this).last_ms) / interval_ms)
    }
}
