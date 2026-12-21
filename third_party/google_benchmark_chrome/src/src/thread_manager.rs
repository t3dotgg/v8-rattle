// From third_party/google_benchmark_chrome/src/src/thread_manager.h

use crate::lib::map::UserCounters;
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeCounter, __tree_node_destructor};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::statistics::Skipped;
use crate::third_party::google_benchmark_chrome::src::src::mutex::{Barrier, Mutex};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadManager {
    pub results: ThreadManagerResult,
    pub benchmark_mutex: Mutex,
    pub start_stop_barrier: Barrier,
}

impl ThreadManager {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.start_stop_barrier.destroy();
        self.results.destroy();
    }
}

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
    pub unsafe fn construct(&self, num_threads: i32) {
        self.results.construct();
        self.m().benchmark_mutex = Mutex::new();
        self.m().start_stop_barrier = Barrier::new(num_threads);
    }

    #[inline]
    pub unsafe fn get_benchmark_mutex(&self) -> Ptr<Mutex> { self.benchmark_mutex.p() }

    #[inline]
    pub unsafe fn start_stop_barrier(&self) -> bool { self.start_stop_barrier.wait() }

    #[inline]
    pub unsafe fn notify_thread_complete(&self) { self.start_stop_barrier.remove_thread(); }
}

impl ThreadManagerResult {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().iterations = 0;
        self.m().real_time_used = 0.0;
        self.m().cpu_time_used = 0.0;
        self.m().manual_time_used = 0.0;
        self.m().complexity_n = 0;
        self.m().report_label = string::new();
        self.m().skip_message = string::new();
        self.m().skipped = Skipped::NotSkipped;
        self.counters.construct();
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().iterations = other.iterations;
        self.m().real_time_used = other.real_time_used;
        self.m().cpu_time_used = other.cpu_time_used;
        self.m().manual_time_used = other.manual_time_used;
        self.m().complexity_n = other.complexity_n;
        self.report_label.assign_move(other.report_label.p());
        self.skip_message.assign_move(other.skip_message.p());
        self.m().skipped = other.skipped;
        self.counters.assign_move::<()>(other.counters.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().iterations = other.iterations;
        self.m().real_time_used = other.real_time_used;
        self.m().cpu_time_used = other.cpu_time_used;
        self.m().manual_time_used = other.manual_time_used;
        self.m().complexity_n = other.complexity_n;
        self.report_label.assign_str_str_2(other.report_label.p());
        self.skip_message.assign_str_str_2(other.skip_message.p());
        self.m().skipped = other.skipped;
        self.counters.assign::<unique_ptr_2<TreeNodeCounter, __tree_node_destructor<allocator<TreeNodeCounter>>>>(
            other.counters.p(),
        );
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.counters.destroy();
        self.skip_message.destroy();
        self.report_label.destroy();
    }
}
