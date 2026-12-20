// From third_party/google_benchmark_chrome/src/src/thread_manager.h

use crate::lib::map::UserCounters;
use crate::lib::string::basic_string;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::{NotSkipped, Skipped};
use crate::third_party::google_benchmark_chrome::src::src::mutex::{Barrier, Mutex};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadManager {
    pub results: ThreadManager_Result_,
    pub benchmark_mutex_: Mutex,
    pub start_stop_barrier_: Barrier,
}

impl ThreadManager {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Barrier::dtor(&raw mut (*this).start_stop_barrier_);
        ThreadManager_Result_::dtor(&raw mut (*this).results);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_threads: i32) {
        ThreadManager_Result_::ctor(&raw mut (*this).results);
        (*this).benchmark_mutex_ = Mutex::new();
        (*this).start_stop_barrier_ = Barrier::new(num_threads);
    }

    #[inline]
    pub unsafe fn GetBenchmarkMutex(this: *const Self) -> *mut Mutex {
        &raw mut (*(this as *mut Self)).benchmark_mutex_
    }

    #[inline]
    pub unsafe fn StartStopBarrier(this: *mut Self) -> bool { Barrier::wait(&raw mut (*this).start_stop_barrier_) }

    #[inline]
    pub unsafe fn NotifyThreadComplete(this: *mut Self) { Barrier::removeThread(&raw mut (*this).start_stop_barrier_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadManager_Result_ {
    pub iterations: isize,
    pub real_time_used: f64,
    pub cpu_time_used: f64,
    pub manual_time_used: f64,
    pub complexity_n: isize,
    pub report_label_: basic_string<i8>,
    pub skip_message_: basic_string<i8>,
    pub skipped_: Skipped,
    pub counters: UserCounters,
}

impl ThreadManager_Result_ {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).iterations = 0;
        (*this).real_time_used = 0.0;
        (*this).cpu_time_used = 0.0;
        (*this).manual_time_used = 0.0;
        (*this).complexity_n = 0;
        <basic_string<i8>>::ctor(&raw mut (*this).report_label_);
        <basic_string<i8>>::ctor(&raw mut (*this).skip_message_);
        (*this).skipped_ = NotSkipped;
        UserCounters::ctor(&raw mut (*this).counters);
    }

    #[inline]
    pub unsafe fn internal_op_assign_Result__ref_2160d(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).iterations = (*p1).iterations;
        (*this).real_time_used = (*p1).real_time_used;
        (*this).cpu_time_used = (*p1).cpu_time_used;
        (*this).manual_time_used = (*p1).manual_time_used;
        (*this).complexity_n = (*p1).complexity_n;
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).report_label_,
            &raw const (*p1).report_label_,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
            &raw mut (*this).skip_message_,
            &raw const (*p1).skip_message_,
        );
        (*this).skipped_ = (*p1).skipped_;
        UserCounters::__Cr_op_assign_UserCounters_ref_52a0f(&raw mut (*this).counters, &raw const (*p1).counters);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_Result__ref_1c6ff(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).iterations = (*p1).iterations;
        (*this).real_time_used = (*p1).real_time_used;
        (*this).cpu_time_used = (*p1).cpu_time_used;
        (*this).manual_time_used = (*p1).manual_time_used;
        (*this).complexity_n = (*p1).complexity_n;
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).report_label_,
            &raw mut (*p1).report_label_,
        );
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(
            &raw mut (*this).skip_message_,
            &raw mut (*p1).skip_message_,
        );
        (*this).skipped_ = (*p1).skipped_;
        UserCounters::__Cr_op_assign_UserCounters_ref_bd135(&raw mut (*this).counters, &raw mut (*p1).counters);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UserCounters::__Cr_dtor_10063(&raw mut (*this).counters);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).skip_message_);
        <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).report_label_);
    }
}
