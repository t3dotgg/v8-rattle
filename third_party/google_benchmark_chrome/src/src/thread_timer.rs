// From third_party/google_benchmark_chrome/src/src/thread_timer.h

use crate::third_party::google_benchmark_chrome::src::src::log::get_null_log_instance;
use crate::third_party::google_benchmark_chrome::src::src::timers::{chrono_clock_now, process_cpu_usage, thread_cpu_usage};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn start_timer(&self) {
        self.m().running = true;
        self.m().start_real_time = chrono_clock_now();
        self.m().start_cpu_time = self.read_cpu_timer_of_choice();
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn stop_timer(&self) {
        get_null_log_instance();
        self.m().running = false;
        self.m().real_time_used += chrono_clock_now() - self.start_real_time;
        // Floating point error can result in the subtraction producing a negative
        // time. Guard against that.
        self.m().cpu_time_used += rt::max(self.read_cpu_timer_of_choice() - self.start_cpu_time, 0.0f64);
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn set_iteration_time(&self, seconds: f64) { self.m().manual_time_used += seconds; }

    #[inline]
    pub unsafe fn running(&self) -> bool { self.running }

    /// REQUIRES: timer is not running
    #[inline]
    pub unsafe fn real_time_used(&self) -> f64 {
        get_null_log_instance();
        self.real_time_used
    }

    /// REQUIRES: timer is not running
    #[inline]
    pub unsafe fn cpu_time_used(&self) -> f64 {
        get_null_log_instance();
        self.cpu_time_used
    }

    /// REQUIRES: timer is not running
    #[inline]
    pub unsafe fn manual_time_used(&self) -> f64 {
        get_null_log_instance();
        self.manual_time_used
    }

    #[inline]
    pub unsafe fn read_cpu_timer_of_choice(&self) -> f64 {
        if self.measure_process_cpu_time {
            return process_cpu_usage();
        }
        thread_cpu_usage()
    }
}
