// From third_party/google_benchmark_chrome/src/src/thread_timer.h

use crate::third_party::google_benchmark_chrome::src::src::log::get_null_log_instance;
use crate::third_party::google_benchmark_chrome::src::src::timers::{chrono_clock_now, process_cpu_usage, thread_cpu_usage};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadTimer {
    /// should the thread, or the process, time be measured?
    pub measure_process_cpu_time: bool,
    /// Is the timer running
    pub running: bool,
    /// If running
    pub start_real_time: f64,
    /// If running
    pub start_cpu_time: f64,
    /// Accumulated time so far (does not contain current slice if running)
    pub real_time_used: f64,
    pub cpu_time_used: f64,
    /// Manually set iteration time. User sets this with set_iteration_time(seconds).
    pub manual_time_used: f64,
}

impl ThreadTimer {
    #[inline]
    pub unsafe fn new(measure_process_cpu_time_: bool) -> Self {
        Self {
            measure_process_cpu_time: measure_process_cpu_time_,
            running: false,
            start_real_time: 0.0,
            start_cpu_time: 0.0,
            real_time_used: 0.0,
            cpu_time_used: 0.0,
            manual_time_used: 0.0,
        }
    }

    #[inline]
    pub unsafe fn create() -> Self {
        Self::new(/* measure_process_cpu_time= */ false)
    }

    #[inline]
    pub unsafe fn create_process_cpu_time() -> Self {
        Self::new(/* measure_process_cpu_time= */ true)
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn start_timer(this: *mut Self) {
        (*this).running = true;
        (*this).start_real_time = chrono_clock_now();
        (*this).start_cpu_time = Self::read_cpu_timer_of_choice(this);
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn stop_timer(this: *mut Self) {
        get_null_log_instance();
        (*this).running = false;
        (*this).real_time_used += chrono_clock_now() - (*this).start_real_time;
        // Floating point error can result in the subtraction producing a negative
        // time. Guard against that.
        (*this).cpu_time_used += rt::max(Self::read_cpu_timer_of_choice(this) - (*this).start_cpu_time, 0.0f64);
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn set_iteration_time(this: *mut Self, seconds: f64) { (*this).manual_time_used += seconds; }

    #[inline]
    pub unsafe fn running(this: *const Self) -> bool { (*this).running }

    /// REQUIRES: timer is not running
    #[inline]
    pub unsafe fn real_time_used(this: *const Self) -> f64 {
        get_null_log_instance();
        (*this).real_time_used
    }

    /// REQUIRES: timer is not running
    #[inline]
    pub unsafe fn cpu_time_used(this: *const Self) -> f64 {
        get_null_log_instance();
        (*this).cpu_time_used
    }

    /// REQUIRES: timer is not running
    #[inline]
    pub unsafe fn manual_time_used(this: *const Self) -> f64 {
        get_null_log_instance();
        (*this).manual_time_used
    }

    #[inline]
    pub unsafe fn read_cpu_timer_of_choice(this: *const Self) -> f64 {
        if (*this).measure_process_cpu_time {
            return process_cpu_usage();
        }
        thread_cpu_usage()
    }
}
