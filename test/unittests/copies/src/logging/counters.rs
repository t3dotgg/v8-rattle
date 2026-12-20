// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/counters.h

use crate::src::flags::flags::v8_flags;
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
pub struct AggregatedMemoryHistogram_MockHistogram {
    pub is_initialized_: bool,
    pub start_ms_: f64,
    pub last_ms_: f64,
    pub aggregate_value_: f64,
    pub last_value_: f64,
    pub backing_histogram_: *mut MockHistogram,
}

impl AggregatedMemoryHistogram_MockHistogram {
    /// Note: public for testing purposes only.
    #[inline]
    pub unsafe fn new_MockHistogram_ptr(backing_histogram: *mut MockHistogram) -> Self {
        let mut this = Self::new();
        this.backing_histogram_ = backing_histogram;
        this
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            is_initialized_: false,
            start_ms_: 0.0,
            last_ms_: 0.0,
            aggregate_value_: 0.0,
            last_value_: 0.0,
            backing_histogram_: std::ptr::null_mut::<MockHistogram>(),
        }
    }

    /// Invariants that hold before and after AddSample if
    /// is_initialized_ is true:
    ///
    /// 1) For we processed samples that came in before start_ms_ and sent the
    /// corresponding aggregated samples to backing histogram.
    /// 2) (last_ms_, last_value_) is the last received sample.
    /// 3) last_ms_ < start_ms_ + v8_flags.histogram_interval.
    /// 4) aggregate_value_ is the average of the function that is constructed by
    /// linearly interpolating samples received between start_ms_ and last_ms_.
    pub unsafe fn AddSample(this: *mut Self, current_ms: f64, current_value: f64) {
        if !(*this).is_initialized_ {
            (*this).aggregate_value_ = current_value;
            (*this).start_ms_ = current_ms;
            (*this).last_value_ = current_value;
            (*this).last_ms_ = current_ms;
            (*this).is_initialized_ = true;
        } else {
            let kEpsilon: f64 = 1e-6;
            let kMaxSamples: i32 = 1000;
            if current_ms < (*this).last_ms_ + kEpsilon {
                // Two samples have the same time, remember the last one.
                (*this).last_value_ = current_value;
            } else {
                let sample_interval_ms = (*v8_flags.p()).histogram_interval.to_i32() as f64;
                let mut end_ms = (*this).start_ms_ + sample_interval_ms;
                if end_ms <= current_ms + kEpsilon {
                    // Linearly interpolate between the last_ms_ and the current_ms.
                    let slope = (current_value - (*this).last_value_) / (current_ms - (*this).last_ms_);
                    // Send aggregated samples to the backing histogram from the start_ms
                    // to the current_ms.
                    let mut i: i32 = 0;
                    while i < kMaxSamples && end_ms <= current_ms + kEpsilon {
                        let end_value = (*this).last_value_ + (end_ms - (*this).last_ms_) * slope;
                        let sample_value: f64 = if i == 0 {
                            // Take aggregate_value_ into account.
                            Self::Aggregate(this, end_ms, end_value)
                        } else {
                            // There is no aggregate_value_ for i > 0.
                            ((*this).last_value_ + end_value) / 2.0
                        };
                        MockHistogram::AddSample((*this).backing_histogram_, rt::f64_to_i32(sample_value + 0.5));
                        (*this).last_value_ = end_value;
                        (*this).last_ms_ = end_ms;
                        end_ms += sample_interval_ms;
                        i = i.wrapping_add(1);
                    }
                    if i == kMaxSamples {
                        // We hit the sample limit, ignore the remaining samples.
                        (*this).aggregate_value_ = current_value;
                        (*this).start_ms_ = current_ms;
                    } else {
                        (*this).aggregate_value_ = (*this).last_value_;
                        (*this).start_ms_ = (*this).last_ms_;
                    }
                }
                (*this).aggregate_value_ = if current_ms > (*this).start_ms_ + kEpsilon {
                    Self::Aggregate(this, current_ms, current_value)
                } else {
                    (*this).aggregate_value_
                };
                (*this).last_value_ = current_value;
                (*this).last_ms_ = current_ms;
            }
        }
    }

    pub unsafe fn Aggregate(this: *mut Self, current_ms: f64, current_value: f64) -> f64 {
        let interval_ms = current_ms - (*this).start_ms_;
        let value = (current_value + (*this).last_value_) / 2.0;
        // The aggregate_value_ is the average for [start_ms_; last_ms_].
        // The value is the average for [last_ms_; current_ms].
        // Return the weighted average of the aggregate_value_ and the value.
        (*this).aggregate_value_ * (((*this).last_ms_ - (*this).start_ms_) / interval_ms)
            + value * ((current_ms - (*this).last_ms_) / interval_ms)
    }
}
