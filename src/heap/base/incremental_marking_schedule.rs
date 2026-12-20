// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/incremental-marking-schedule.cc, src/heap/base/incremental-marking-schedule.h

use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_usize_0};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__memory::unique_ptr::unique_ptr_IncrementalMarkingSchedule;
use crate::lib::__optional::optional::{__Cr___optional_destruct_base_48189, __Cr_optional_15d95};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};

pub const kTimeDeltaForPredictableSchedule: TimeDelta = TimeDelta { delta_: 1000 };

pub static kTimeDeltaForPredictableSchedule_: rt::Const<TimeDelta> = rt::Const::new(kTimeDeltaForPredictableSchedule);

impl IncrementalMarkingSchedule {
    pub unsafe fn Create(predictable_schedule: bool) -> unique_ptr_IncrementalMarkingSchedule {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, 0, predictable_schedule);
        unique_ptr_IncrementalMarkingSchedule::new_165(p_1)
    }

    pub unsafe fn CreateWithMarkedBytesPerStepForTesting(
        min_marked_bytes_per_step: usize,
        predictable_schedule: bool,
    ) -> unique_ptr_IncrementalMarkingSchedule {
        let p_1 = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::ctor(p_1, min_marked_bytes_per_step, predictable_schedule);
        unique_ptr_IncrementalMarkingSchedule::new_165(p_1)
    }

    pub unsafe fn ctor(this: *mut Self, min_marked_bytes_per_step: usize, predictable_schedule: bool) {
        (*this).incremental_marking_start_time_ = TimeTicks::new();
        (*this).mutator_thread_marked_bytes_ = 0;
        (*this).concurrently_marked_bytes_ =
            __Cr_atomic_d82f7::<usize, __Cr___atomic_base_b8bb1<usize>>::__Cr_new_T_c444d(0);
        (*this).last_estimated_live_bytes_ = 0;
        (*this).ephemeron_pairs_flushing_ratio_target_ = 0.25;
        (*this).current_step_ = IncrementalMarkingSchedule_StepInfo::new();
        (*this).min_marked_bytes_per_step_ = min_marked_bytes_per_step;
        (*this).predictable_schedule_ = predictable_schedule;
        (*this).elapsed_time_override_ = __Cr_optional_15d95::<TimeDelta>::__Cr_new_0c043();
        (*this).last_concurrently_marked_bytes_ = 0;
        (*this).last_concurrently_marked_bytes_update_ = TimeTicks::new();
        if (*this).predictable_schedule_ {
            __Cr_optional_15d95::<TimeDelta>::__Cr_emplace_T_467_d6367(
                &raw mut (*this).elapsed_time_override_,
                kTimeDeltaForPredictableSchedule_.p(),
            );
        }
    }

    /// Notifies the schedule that incremental marking has been started. Can be
    /// called multiple times and is a nop after the first notification.
    pub unsafe fn NotifyIncrementalMarkingStart(this: *mut Self) {
        if !(*this).incremental_marking_start_time_.base.IsNull() {
            return;
        }
        (*this).incremental_marking_start_time_ = TimeTicks::Now();
    }

    /// Notifies the schedule that concurrent marking has been started. Can be
    /// called multiple times and is a nop after the first notification.
    pub unsafe fn NotifyConcurrentMarkingStart(this: *mut Self) {
        if !(*this).last_concurrently_marked_bytes_update_.base.IsNull() {
            return;
        }
        (*this).last_concurrently_marked_bytes_update_ = TimeTicks::Now();
    }

    /// Adds or removes bytes marked on the mutator thread. Must be called from the
    /// thread owning the schedule. The schedule supports marked bytes being
    /// adjusted downwards, i.e., going backwards in the schedule.
    pub unsafe fn AddMutatorThreadMarkedBytes(this: *mut Self, marked_bytes: usize) {
        (*this).mutator_thread_marked_bytes_ = (*this).mutator_thread_marked_bytes_.wrapping_add(marked_bytes);
    }

    /// Adds concurrently marked bytes. May be called from any thread. Not required
    /// to be complete, i.e., it is okay to not report bytes already marked for the
    /// schedule.
    pub unsafe fn AddConcurrentlyMarkedBytes(this: *mut Self, marked_bytes: usize) {
        __Cr___atomic_base_b8bb1::<usize>::fetch_add_usize(
            &raw mut (*this).concurrently_marked_bytes_.base,
            marked_bytes,
            memory_order_relaxed,
        );
    }

    /// Returns the reported overall marked bytes including those marked by the
    /// mutator and concurrently.
    pub unsafe fn GetOverallMarkedBytes(this: *const Self) -> usize {
        (*this).mutator_thread_marked_bytes_.wrapping_add(Self::GetConcurrentlyMarkedBytes(this))
    }

    /// Returns the reported concurrently marked bytes. Only as accurate as
    /// `AddConcurrentlyMarkedBytes()` is.
    pub unsafe fn GetConcurrentlyMarkedBytes(this: *const Self) -> usize {
        __atomic_base_usize_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).concurrently_marked_bytes_.base.base,
            memory_order_relaxed,
        )
    }

    pub unsafe fn GetElapsedTimeSinceMarkingStart(this: *mut Self) -> TimeDelta {
        if (*this).elapsed_time_override_.base.base.base.base.base.__Cr_has_value_const_bef97() {
            let elapsed_time =
                *__Cr_optional_15d95::<TimeDelta>::__Cr_op_deref_67575(&raw mut (*this).elapsed_time_override_);
            if (*this).predictable_schedule_ {
                __Cr_optional_15d95::<TimeDelta>::__Cr_op_assign_T_444_1bbeb(
                    &raw mut (*this).elapsed_time_override_,
                    kTimeDeltaForPredictableSchedule,
                );
            } else {
                __Cr___optional_destruct_base_48189::<TimeDelta>::reset(
                    &raw mut (*this).elapsed_time_override_.base.base.base.base.base.base,
                );
            }
            return elapsed_time;
        }
        TimeTicks::Now().base.op_sub_TimeTicks((*this).incremental_marking_start_time_)
    }

    /// Returns the step info for the current step. This function is most useful
    /// after calling `GetNextIncrementalStepDuration()` to report scheduling
    /// details.
    pub unsafe fn GetCurrentStepInfo(this: *const Self) -> IncrementalMarkingSchedule_StepInfo { (*this).current_step_ }

    /// Computes the next step duration based on reported marked bytes and the
    /// current `estimated_live_bytes`.
    pub unsafe fn GetNextIncrementalStepDuration(this: *mut Self, estimated_live_bytes: usize) -> usize {
        (*this).last_estimated_live_bytes_ = estimated_live_bytes;
        let elapsed_time = Self::GetElapsedTimeSinceMarkingStart(this);
        let last_marked_bytes = IncrementalMarkingSchedule_StepInfo::marked_bytes(&raw const (*this).current_step_);
        let actual_marked_bytes = Self::GetOverallMarkedBytes(this);
        let expected_marked_bytes: usize = rt::f64_to_usize(rt::math::ceil(
            estimated_live_bytes as f64 * TimeDelta::InMillisecondsF(&raw const elapsed_time)
                / TimeDelta::InMillisecondsF(IncrementalMarkingSchedule_kEstimatedMarkingTime_.p()),
        ));
        // Stash away the current data for others to access.
        (*this).current_step_ = IncrementalMarkingSchedule_StepInfo {
            mutator_marked_bytes: (*this).mutator_thread_marked_bytes_,
            concurrent_marked_bytes: Self::GetConcurrentlyMarkedBytes(this),
            estimated_live_bytes,
            expected_marked_bytes,
            elapsed_time,
        };
        if actual_marked_bytes >= last_marked_bytes
            && actual_marked_bytes.wrapping_sub(last_marked_bytes) < Self::kStepSizeWhenNotMakingProgress
        {
            return Self::kStepSizeWhenNotMakingProgress.max((*this).min_marked_bytes_per_step_);
        }
        if expected_marked_bytes < actual_marked_bytes {
            // Marking is ahead of schedule, incremental marking should do the minimum.
            return (*this).min_marked_bytes_per_step_;
        }
        // Assuming marking will take |kEstimatedMarkingTime|, overall there will
        // be |estimated_live_bytes| live bytes to mark, and that marking speed is
        // constant, after |elapsed_time| the number of marked_bytes should be
        // |estimated_live_bytes| * (|elapsed_time| / |kEstimatedMarkingTime|),
        // denoted as |expected_marked_bytes|.  If |actual_marked_bytes| is less,
        // i.e. marking is behind schedule, incremental marking should help "catch
        // up" by marking (|expected_marked_bytes| - |actual_marked_bytes|).
        (*this).min_marked_bytes_per_step_.max(expected_marked_bytes.wrapping_sub(actual_marked_bytes))
    }

    /// Returns whether locally cached ephemerons should be flushed and made
    /// available globally. Will only return true once every
    /// `kEphemeronPairsFlushingRatioIncrements` percent of overall marked bytes.
    pub unsafe fn ShouldFlushEphemeronPairs(this: *mut Self) -> bool {
        if (Self::GetOverallMarkedBytes(this) as f64)
            < (*this).ephemeron_pairs_flushing_ratio_target_ * (*this).last_estimated_live_bytes_ as f64
        {
            return false;
        }
        (*this).ephemeron_pairs_flushing_ratio_target_ += Self::kEphemeronPairsFlushingRatioIncrements;
        true
    }

    /// Returns the time span since concurrent marking has added marked bytes via
    /// `AddConcurrentlyMarkedBytes()`. Note that instead of updating the time on
    /// adding bytes we only update time in
    /// `GetTimeSinceLastConcurrentMarkingUpdate()`.
    pub unsafe fn GetTimeSinceLastConcurrentMarkingUpdate(this: *mut Self) -> TimeDelta {
        let current_concurrently_marked_bytes = Self::GetConcurrentlyMarkedBytes(this);
        if current_concurrently_marked_bytes > (*this).last_concurrently_marked_bytes_ {
            (*this).last_concurrently_marked_bytes_ = current_concurrently_marked_bytes;
            (*this).last_concurrently_marked_bytes_update_ = TimeTicks::Now();
            return TimeDelta::new();
        }
        // In case `NotifyConcurrentMarkingStart()` was not called we just return an
        // empty time delta, providing the same signal as making progress.
        if (*this).last_concurrently_marked_bytes_update_.base.IsNull() {
            return TimeDelta::new();
        }
        TimeTicks::Now().base.op_sub_TimeTicks((*this).last_concurrently_marked_bytes_update_)
    }

    /// Sets the elapsed time for testing purposes. Is reset after calling
    /// `GetNextIncrementalStepDuration()`.
    pub unsafe fn SetElapsedTimeForTesting(this: *mut Self, mut elapsed_time: TimeDelta) {
        __Cr_optional_15d95::<TimeDelta>::__Cr_emplace_T_467_7cb11(
            &raw mut (*this).elapsed_time_override_,
            &raw mut elapsed_time,
        );
    }
}

/// Incremental marking schedule that assumes a fixed time window for scheduling
/// incremental marking steps.
///
/// Usage:
/// 1. NotifyIncrementalMarkingStart()
/// 2. Any combination of:
///   -> UpdateMutatorThreadMarkedBytes(mutator_marked_bytes)
///   -> AddConcurrentlyMarkedBytes(concurrently_marked_bytes_delta)
///   -> MarkSynchronously(GetNextIncrementalStepDuration(estimated_live_size))
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingSchedule {
    pub incremental_marking_start_time_: TimeTicks,
    pub mutator_thread_marked_bytes_: usize,
    pub concurrently_marked_bytes_: __Cr_atomic_d82f7<usize, __Cr___atomic_base_b8bb1<usize>>,
    pub last_estimated_live_bytes_: usize,
    pub ephemeron_pairs_flushing_ratio_target_: f64,
    pub current_step_: IncrementalMarkingSchedule_StepInfo,
    pub min_marked_bytes_per_step_: usize,
    pub predictable_schedule_: bool,
    pub elapsed_time_override_: __Cr_optional_15d95<TimeDelta>,
    pub last_concurrently_marked_bytes_: usize,
    pub last_concurrently_marked_bytes_update_: TimeTicks,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalMarkingSchedule_StepInfo {
    pub mutator_marked_bytes: usize,
    pub concurrent_marked_bytes: usize,
    pub estimated_live_bytes: usize,
    pub expected_marked_bytes: usize,
    pub elapsed_time: TimeDelta,
}

impl IncrementalMarkingSchedule_StepInfo {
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
}

impl IncrementalMarkingSchedule {
    /// Estimated walltime duration of incremental marking per GC cycle. This value
    /// determines how the mutator thread will try to catch up on incremental
    /// marking steps.
    pub const kEstimatedMarkingTime: TimeDelta = TimeDelta { delta_: 500000 };
}

pub static IncrementalMarkingSchedule_kEstimatedMarkingTime_: rt::Const<TimeDelta> =
    rt::Const::new(IncrementalMarkingSchedule::kEstimatedMarkingTime);

impl IncrementalMarkingSchedule {
    /// Step size used when no progress is being made. This step size should allow
    /// for finalizing marking.
    pub const kStepSizeWhenNotMakingProgress: usize = 64 * 1024;

    pub const kEphemeronPairsFlushingRatioIncrements: f64 = 0.25;
}
