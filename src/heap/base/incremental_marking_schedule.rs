// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/incremental-marking-schedule.cc, src/heap/base/incremental-marking-schedule.h

use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::optional::{OptionalDestructBaseTrue, optional};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};

/// Incremental marking schedule that assumes a fixed time window for scheduling
/// incremental marking steps.
///
/// Usage:
/// 1. NotifyIncrementalMarkingStart()
/// 2. Any combination of:
///   -> UpdateMutatorThreadMarkedBytes(mutator_marked_bytes)
///   -> add_concurrently_marked_bytes(concurrently_marked_bytes_delta)
///   -> MarkSynchronously(get_next_incremental_step_duration(estimated_live_size))
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingSchedule {
    pub incremental_marking_start_time: TimeTicks,
    pub mutator_thread_marked_bytes: usize,
    pub concurrently_marked_bytes: atomic<usize, AtomicBaseTrue<usize>>,
    pub last_estimated_live_bytes: usize,
    pub ephemeron_pairs_flushing_ratio_target: f64,
    pub current_step: StepInfo,
    pub min_marked_bytes_per_step: usize,
    pub predictable_schedule: bool,
    pub elapsed_time_override: optional<TimeDelta>,
    pub last_concurrently_marked_bytes: usize,
    pub last_concurrently_marked_bytes_update: TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StepInfo {
    pub mutator_marked_bytes: usize,
    pub concurrent_marked_bytes: usize,
    pub estimated_live_bytes: usize,
    pub expected_marked_bytes: usize,
    pub elapsed_time: TimeDelta,
}

impl StepInfo {
    #[inline]
    pub unsafe fn marked_bytes(this: *const Self) -> usize {
        (*this).mutator_marked_bytes.wrapping_add((*this).concurrent_marked_bytes)
    }

    /// Returns the schedule delta in bytes. Positive and negative delta values
    /// indicate that the marked bytes are ahead and behind the expected
    /// schedule, respectively.
    #[inline]
    pub unsafe fn scheduled_delta_bytes(this: *const Self) -> isize {
        Self::marked_bytes(this).wrapping_sub((*this).expected_marked_bytes) as isize
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            mutator_marked_bytes: 0,
            concurrent_marked_bytes: 0,
            estimated_live_bytes: 0,
            expected_marked_bytes: 0,
            elapsed_time: TimeDelta::new(),
        }
    }
}

impl IncrementalMarkingSchedule {
    /// Estimated walltime duration of incremental marking per GC cycle. This value
    /// determines how the mutator thread will try to catch up on incremental
    /// marking steps.
    pub const ESTIMATED_MARKING_TIME: TimeDelta = TimeDelta { delta: 500000 };
}

pub static ESTIMATED_MARKING_TIME_STATIC: rt::Const<TimeDelta> =
    rt::Const::new(IncrementalMarkingSchedule::ESTIMATED_MARKING_TIME);

impl IncrementalMarkingSchedule {
    /// Step size used when no progress is being made. This step size should allow
    /// for finalizing marking.
    pub const STEP_SIZE_WHEN_NOT_MAKING_PROGRESS: usize = 64 * 1024;

    pub const EPHEMERON_PAIRS_FLUSHING_RATIO_INCREMENTS: f64 = 0.25;
}

pub const TIME_DELTA_FOR_PREDICTABLE_SCHEDULE: TimeDelta = TimeDelta { delta: 1000 };

pub static TIME_DELTA_FOR_PREDICTABLE_SCHEDULE_STATIC: rt::Const<TimeDelta> =
    rt::Const::new(TIME_DELTA_FOR_PREDICTABLE_SCHEDULE);

impl IncrementalMarkingSchedule {
    pub unsafe fn create(predictable_schedule: bool) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, 0, predictable_schedule);
        unique_ptr::with_p(p)
    }

    pub unsafe fn create_with_marked_bytes_per_step_for_testing(
        min_marked_bytes_per_step: usize,
        predictable_schedule: bool,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p, min_marked_bytes_per_step, predictable_schedule);
        unique_ptr::with_p(p)
    }

    pub unsafe fn construct(this: *mut Self, min_marked_bytes_per_step: usize, predictable_schedule: bool) {
        (*this).incremental_marking_start_time = TimeTicks::new();
        (*this).mutator_thread_marked_bytes = 0;
        (*this).concurrently_marked_bytes = atomic::<usize, AtomicBaseTrue<usize>>::from_d(0);
        (*this).last_estimated_live_bytes = 0;
        (*this).ephemeron_pairs_flushing_ratio_target = 0.25;
        (*this).current_step = StepInfo::new();
        (*this).min_marked_bytes_per_step = min_marked_bytes_per_step;
        (*this).predictable_schedule = predictable_schedule;
        (*this).elapsed_time_override = optional::<TimeDelta>::new();
        (*this).last_concurrently_marked_bytes = 0;
        (*this).last_concurrently_marked_bytes_update = TimeTicks::new();
        if (*this).predictable_schedule {
            optional::<TimeDelta>::emplace_0_2(
                &raw mut (*this).elapsed_time_override,
                TIME_DELTA_FOR_PREDICTABLE_SCHEDULE_STATIC.p(),
            );
        }
    }

    /// Notifies the schedule that incremental marking has been started. Can be
    /// called multiple times and is a nop after the first notification.
    pub unsafe fn notify_incremental_marking_start(this: *mut Self) {
        if !(*this).incremental_marking_start_time.base.is_null() {
            return;
        }
        (*this).incremental_marking_start_time = TimeTicks::now();
    }

    /// Notifies the schedule that concurrent marking has been started. Can be
    /// called multiple times and is a nop after the first notification.
    pub unsafe fn notify_concurrent_marking_start(this: *mut Self) {
        if !(*this).last_concurrently_marked_bytes_update.base.is_null() {
            return;
        }
        (*this).last_concurrently_marked_bytes_update = TimeTicks::now();
    }

    /// Adds or removes bytes marked on the mutator thread. Must be called from the
    /// thread owning the schedule. The schedule supports marked bytes being
    /// adjusted downwards, i.e., going backwards in the schedule.
    pub unsafe fn add_mutator_thread_marked_bytes(this: *mut Self, marked_bytes: usize) {
        (*this).mutator_thread_marked_bytes = (*this).mutator_thread_marked_bytes.wrapping_add(marked_bytes);
    }

    /// Adds concurrently marked bytes. May be called from any thread. Not required
    /// to be complete, i.e., it is okay to not report bytes already marked for the
    /// schedule.
    pub unsafe fn add_concurrently_marked_bytes(this: *mut Self, marked_bytes: usize) {
        AtomicBaseTrue::<usize>::fetch_add(
            &raw mut (*this).concurrently_marked_bytes.base,
            marked_bytes,
            MEMORY_ORDER_RELAXED,
        );
    }

    /// Returns the reported overall marked bytes including those marked by the
    /// mutator and concurrently.
    pub unsafe fn get_overall_marked_bytes(this: *const Self) -> usize {
        (*this).mutator_thread_marked_bytes.wrapping_add(Self::get_concurrently_marked_bytes(this))
    }

    /// Returns the reported concurrently marked bytes. Only as accurate as
    /// `add_concurrently_marked_bytes()` is.
    pub unsafe fn get_concurrently_marked_bytes(this: *const Self) -> usize {
        __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
            &raw const (*this).concurrently_marked_bytes.base.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    pub unsafe fn get_elapsed_time_since_marking_start(this: *mut Self) -> TimeDelta {
        if (*this).elapsed_time_override.base.base.base.base.base.has_value() {
            let elapsed_time = *optional::<TimeDelta>::deref_mut(&raw mut (*this).elapsed_time_override);
            if (*this).predictable_schedule {
                optional::<TimeDelta>::assign_v(
                    &raw mut (*this).elapsed_time_override,
                    TIME_DELTA_FOR_PREDICTABLE_SCHEDULE,
                );
            } else {
                OptionalDestructBaseTrue::<TimeDelta>::reset(
                    &raw mut (*this).elapsed_time_override.base.base.base.base.base.base,
                );
            }
            return elapsed_time;
        }
        TimeTicks::now().base.sub((*this).incremental_marking_start_time)
    }

    /// Returns the step info for the current step. This function is most useful
    /// after calling `get_next_incremental_step_duration()` to report scheduling
    /// details.
    pub unsafe fn get_current_step_info(this: *const Self) -> StepInfo { (*this).current_step }

    /// Computes the next step duration based on reported marked bytes and the
    /// current `estimated_live_bytes`.
    pub unsafe fn get_next_incremental_step_duration(this: *mut Self, estimated_live_bytes: usize) -> usize {
        (*this).last_estimated_live_bytes = estimated_live_bytes;
        let elapsed_time = Self::get_elapsed_time_since_marking_start(this);
        let last_marked_bytes = StepInfo::marked_bytes(&raw const (*this).current_step);
        let actual_marked_bytes = Self::get_overall_marked_bytes(this);
        let expected_marked_bytes: usize = rt::f64_to_usize(rt::math::ceil(
            estimated_live_bytes as f64 * TimeDelta::in_milliseconds_f(&raw const elapsed_time)
                / TimeDelta::in_milliseconds_f(ESTIMATED_MARKING_TIME_STATIC.p()),
        ));
        // Stash away the current data for others to access.
        (*this).current_step = StepInfo {
            mutator_marked_bytes: (*this).mutator_thread_marked_bytes,
            concurrent_marked_bytes: Self::get_concurrently_marked_bytes(this),
            estimated_live_bytes,
            expected_marked_bytes,
            elapsed_time,
        };
        if actual_marked_bytes >= last_marked_bytes
            && actual_marked_bytes.wrapping_sub(last_marked_bytes) < Self::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS
        {
            return Self::STEP_SIZE_WHEN_NOT_MAKING_PROGRESS.max((*this).min_marked_bytes_per_step);
        }
        if expected_marked_bytes < actual_marked_bytes {
            // Marking is ahead of schedule, incremental marking should do the minimum.
            return (*this).min_marked_bytes_per_step;
        }
        // Assuming marking will take |ESTIMATED_MARKING_TIME|, overall there will
        // be |estimated_live_bytes| live bytes to mark, and that marking speed is
        // constant, after |elapsed_time| the number of marked_bytes should be
        // |estimated_live_bytes| * (|elapsed_time| / |ESTIMATED_MARKING_TIME|),
        // denoted as |expected_marked_bytes|.  If |actual_marked_bytes| is less,
        // i.e. marking is behind schedule, incremental marking should help "catch
        // up" by marking (|expected_marked_bytes| - |actual_marked_bytes|).
        (*this).min_marked_bytes_per_step.max(expected_marked_bytes.wrapping_sub(actual_marked_bytes))
    }

    /// Returns whether locally cached ephemerons should be flushed and made
    /// available globally. Will only return true once every
    /// `EPHEMERON_PAIRS_FLUSHING_RATIO_INCREMENTS` percent of overall marked bytes.
    pub unsafe fn should_flush_ephemeron_pairs(this: *mut Self) -> bool {
        if (Self::get_overall_marked_bytes(this) as f64)
            < (*this).ephemeron_pairs_flushing_ratio_target * (*this).last_estimated_live_bytes as f64
        {
            return false;
        }
        (*this).ephemeron_pairs_flushing_ratio_target += Self::EPHEMERON_PAIRS_FLUSHING_RATIO_INCREMENTS;
        true
    }

    /// Returns the time span since concurrent marking has added marked bytes via
    /// `add_concurrently_marked_bytes()`. Note that instead of updating the time on
    /// adding bytes we only update time in
    /// `get_time_since_last_concurrent_marking_update()`.
    pub unsafe fn get_time_since_last_concurrent_marking_update(this: *mut Self) -> TimeDelta {
        let current_concurrently_marked_bytes = Self::get_concurrently_marked_bytes(this);
        if current_concurrently_marked_bytes > (*this).last_concurrently_marked_bytes {
            (*this).last_concurrently_marked_bytes = current_concurrently_marked_bytes;
            (*this).last_concurrently_marked_bytes_update = TimeTicks::now();
            return TimeDelta::new();
        }
        // In case `notify_concurrent_marking_start()` was not called we just return an
        // empty time delta, providing the same signal as making progress.
        if (*this).last_concurrently_marked_bytes_update.base.is_null() {
            return TimeDelta::new();
        }
        TimeTicks::now().base.sub((*this).last_concurrently_marked_bytes_update)
    }

    /// Sets the elapsed time for testing purposes. Is reset after calling
    /// `get_next_incremental_step_duration()`.
    pub unsafe fn set_elapsed_time_for_testing(this: *mut Self, mut elapsed_time: TimeDelta) {
        optional::<TimeDelta>::emplace(&raw mut (*this).elapsed_time_override, &raw mut elapsed_time);
    }
}
