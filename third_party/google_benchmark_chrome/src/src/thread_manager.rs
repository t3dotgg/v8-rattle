// From third_party/google_benchmark_chrome/src/src/thread_manager.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::lib::map::MapCounter;
use crate::lib::memory::UniquePtrStringValueTypeTreeNodeCounter;
use crate::lib::string::basic_string;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Skipped;
use crate::third_party::google_benchmark_chrome::src::src::mutex::{Barrier, Mutex};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadManager {
    pub results: ThreadManagerResult,
    pub benchmark_mutex: Mutex,
    pub start_stop_barrier: Barrier,
}

impl ThreadManager {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Barrier::destroy(&raw mut (*this).start_stop_barrier);
        ThreadManagerResult::destroy(&raw mut (*this).results);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for ThreadManager {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ThreadManager::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadManagerResult {
    pub iterations: isize,
    pub real_time_used: f64,
    pub cpu_time_used: f64,
    pub manual_time_used: f64,
    pub complexity_n: isize,
    pub report_label: basic_string<i8>,
    pub skip_message: basic_string<i8>,
    pub skipped: Skipped,
    pub counters: MapCounter,
}

impl ThreadManager {
    #[inline]
    pub unsafe fn construct(this: *mut Self, num_threads: i32) {
        ThreadManagerResult::construct(&raw mut (*this).results);
        (*this).benchmark_mutex = Mutex::new();
        (*this).start_stop_barrier = Barrier::new(num_threads);
    }

    #[inline]
    pub unsafe fn get_benchmark_mutex(this: *const Self) -> *mut Mutex {
        &raw mut (*(this as *mut Self)).benchmark_mutex
    }

    #[inline]
    pub unsafe fn start_stop_barrier(this: *mut Self) -> bool { Barrier::wait(&raw mut (*this).start_stop_barrier) }

    #[inline]
    pub unsafe fn notify_thread_complete(this: *mut Self) {
        Barrier::remove_thread(&raw mut (*this).start_stop_barrier);
    }
}

impl ThreadManagerResult {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).iterations = 0;
        (*this).real_time_used = 0.0;
        (*this).cpu_time_used = 0.0;
        (*this).manual_time_used = 0.0;
        (*this).complexity_n = 0;
        <basic_string<i8>>::construct(&raw mut (*this).report_label);
        <basic_string<i8>>::construct(&raw mut (*this).skip_message);
        (*this).skipped = Skipped::NotSkipped;
        MapCounter::construct(&raw mut (*this).counters);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).iterations = (*p1).iterations;
        (*this).real_time_used = (*p1).real_time_used;
        (*this).cpu_time_used = (*p1).cpu_time_used;
        (*this).manual_time_used = (*p1).manual_time_used;
        (*this).complexity_n = (*p1).complexity_n;
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).report_label, &raw const (*p1).report_label);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).skip_message, &raw const (*p1).skip_message);
        (*this).skipped = (*p1).skipped;
        MapCounter::assign::<UniquePtrStringValueTypeTreeNodeCounter>(
            &raw mut (*this).counters,
            &raw const (*p1).counters,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).iterations = (*p1).iterations;
        (*this).real_time_used = (*p1).real_time_used;
        (*this).cpu_time_used = (*p1).cpu_time_used;
        (*this).manual_time_used = (*p1).manual_time_used;
        (*this).complexity_n = (*p1).complexity_n;
        <basic_string<i8>>::assign_move(&raw mut (*this).report_label, &raw mut (*p1).report_label);
        <basic_string<i8>>::assign_move(&raw mut (*this).skip_message, &raw mut (*p1).skip_message);
        (*this).skipped = (*p1).skipped;
        MapCounter::assign_move(&raw mut (*this).counters, &raw mut (*p1).counters);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapCounter::destroy_7(&raw mut (*this).counters);
        <basic_string<i8>>::destroy(&raw mut (*this).skip_message);
        <basic_string<i8>>::destroy(&raw mut (*this).report_label);
    }
}
