// From third_party/google_benchmark_chrome/src/src/thread_manager.h

use crate::include::v8_maybe::Dtor;
use crate::lib::map::UserCounters;
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCounter, __tree_node_destructor};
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

rt::forward!(ThreadManager as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadManagerResult {
    pub iterations: isize,
    pub real_time_used: f64,
    pub cpu_time_used: f64,
    pub manual_time_used: f64,
    pub complexity_n: isize,
    pub report_label: string,
    pub skip_message: string,
    pub skipped: Skipped,
    pub counters: UserCounters,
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
        (*this).report_label = string::new();
        (*this).skip_message = string::new();
        (*this).skipped = Skipped::NotSkipped;
        UserCounters::construct(&raw mut (*this).counters);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).iterations = (*other).iterations;
        (*this).real_time_used = (*other).real_time_used;
        (*this).cpu_time_used = (*other).cpu_time_used;
        (*this).manual_time_used = (*other).manual_time_used;
        (*this).complexity_n = (*other).complexity_n;
        string::assign_str_str_2(&raw mut (*this).report_label, &raw const (*other).report_label);
        string::assign_str_str_2(&raw mut (*this).skip_message, &raw const (*other).skip_message);
        (*this).skipped = (*other).skipped;
        UserCounters::assign::<unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>(
            &raw mut (*this).counters,
            &raw const (*other).counters,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).iterations = (*other).iterations;
        (*this).real_time_used = (*other).real_time_used;
        (*this).cpu_time_used = (*other).cpu_time_used;
        (*this).manual_time_used = (*other).manual_time_used;
        (*this).complexity_n = (*other).complexity_n;
        string::assign_move(&raw mut (*this).report_label, &raw mut (*other).report_label);
        string::assign_move(&raw mut (*this).skip_message, &raw mut (*other).skip_message);
        (*this).skipped = (*other).skipped;
        UserCounters::assign_move(&raw mut (*this).counters, &raw mut (*other).counters);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UserCounters::destroy_3(&raw mut (*this).counters);
        string::destroy(&raw mut (*this).skip_message);
        string::destroy(&raw mut (*this).report_label);
    }
}
