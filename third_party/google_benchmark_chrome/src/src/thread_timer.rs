// From third_party/google_benchmark_chrome/src/src/thread_timer.h

use crate::third_party::google_benchmark_chrome::src::src::log::GetNullLogInstance;
use crate::third_party::google_benchmark_chrome::src::src::timers::{ChronoClockNow, ProcessCPUUsage, ThreadCPUUsage};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTimer {
    /// should the thread, or the process, time be measured?
    pub measure_process_cpu_time: bool,
    /// Is the timer running
    pub running_: bool,
    /// If running_
    pub start_real_time_: f64,
    /// If running_
    pub start_cpu_time_: f64,
    /// Accumulated time so far (does not contain current slice if running_)
    pub real_time_used_: f64,
    pub cpu_time_used_: f64,
    /// Manually set iteration time. User sets this with SetIterationTime(seconds).
    pub manual_time_used_: f64,
}

impl ThreadTimer {
    #[inline]
    pub unsafe fn new(measure_process_cpu_time_: bool) -> Self {
        Self {
            measure_process_cpu_time: measure_process_cpu_time_,
            running_: false,
            start_real_time_: 0.0,
            start_cpu_time_: 0.0,
            real_time_used_: 0.0,
            cpu_time_used_: 0.0,
            manual_time_used_: 0.0,
        }
    }

    #[inline]
    pub unsafe fn Create() -> Self {
        Self::new(/* measure_process_cpu_time_= */ false)
    }

    #[inline]
    pub unsafe fn CreateProcessCpuTime() -> Self {
        Self::new(/* measure_process_cpu_time_= */ true)
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn StartTimer(this: *mut Self) {
        (*this).running_ = true;
        (*this).start_real_time_ = ChronoClockNow();
        (*this).start_cpu_time_ = Self::ReadCpuTimerOfChoice(this);
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn StopTimer(this: *mut Self) {
        GetNullLogInstance();
        (*this).running_ = false;
        (*this).real_time_used_ += ChronoClockNow() - (*this).start_real_time_;
        // Floating point error can result in the subtraction producing a negative
        // time. Guard against that.
        (*this).cpu_time_used_ += rt::max(Self::ReadCpuTimerOfChoice(this) - (*this).start_cpu_time_, 0.0f64);
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn SetIterationTime(this: *mut Self, seconds: f64) { (*this).manual_time_used_ += seconds; }

    #[inline]
    pub unsafe fn running(this: *const Self) -> bool { (*this).running_ }

    /// REQUIRES: timer is not running
    #[inline]
    pub unsafe fn real_time_used(this: *const Self) -> f64 {
        GetNullLogInstance();
        (*this).real_time_used_
    }

    /// REQUIRES: timer is not running
    #[inline]
    pub unsafe fn cpu_time_used(this: *const Self) -> f64 {
        GetNullLogInstance();
        (*this).cpu_time_used_
    }

    /// REQUIRES: timer is not running
    #[inline]
    pub unsafe fn manual_time_used(this: *const Self) -> f64 {
        GetNullLogInstance();
        (*this).manual_time_used_
    }

    #[inline]
    pub unsafe fn ReadCpuTimerOfChoice(this: *const Self) -> f64 {
        if (*this).measure_process_cpu_time {
            return ProcessCPUUsage();
        }
        ThreadCPUUsage()
    }
}
