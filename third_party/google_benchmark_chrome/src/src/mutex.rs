// From third_party/google_benchmark_chrome/src/src/mutex.h

use crate::imports::{dispose_35, notify_all};
use crate::lib::condition_variable::condition_variable;
use crate::lib::mutex::mutex;
use crate::test_::common::copies::lib::mutex::unique_lock;
use crate::third_party::google_benchmark_chrome::src::src::log::get_null_log_instance;
use rt::{Place as _, Ptr, Text as _};

/// NOTE: Wrappers for std::mutex and std::unique_lock are provided so that
/// we can annotate them with thread safety attributes and use the
/// -Wthread-safety warning with clang. The standard library types cannot be
/// used directly because they do not provide the required annotations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Mutex {
    pub mut_: mutex,
}

impl Mutex {
    #[inline]
    pub unsafe fn new() -> Self { Self { mut_: mutex::new() } }

    #[inline]
    pub unsafe fn native_handle(&self) -> Ptr<mutex> { self.mut_.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLock {
    pub ml: unique_lock,
}

impl MutexLock {
    #[inline]
    pub unsafe fn new(m: Ptr<Mutex>) -> Self { Self { ml: unique_lock::new(m.native_handle()) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.ml.destroy(); }

    #[inline]
    pub unsafe fn native_handle(&self) -> Ptr<unique_lock> { self.ml.p() }
}

impl rt::Destroy for MutexLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexLock) { MutexLock::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Barrier {
    pub lock: Mutex,
    pub phase_condition: condition_variable,
    pub running_threads: i32,
    /// State for barrier management
    pub phase_number: i32,
    /// Number of threads that have entered this barrier
    pub entered: i32,
}

impl Barrier {
    #[inline]
    pub unsafe fn destroy(&self) { dispose_35(self.phase_condition.p().raw()); }

    #[inline]
    pub unsafe fn new(num_threads: i32) -> Self {
        Self {
            lock: Mutex::new(),
            phase_condition: condition_variable::new(),
            running_threads: num_threads,
            phase_number: 0,
            entered: 0,
        }
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn wait(&self) -> bool {
        rt::scoped!(MutexLock, ml = MutexLock::new(self.lock.p()));
        let last_thread = self.create_barrier(ml.p());
        if last_thread {
            notify_all(self.phase_condition.p().raw());
        }
        last_thread
    }

    #[inline]
    pub unsafe fn remove_thread(&self) {
        let _ml = rt::scoped(MutexLock::new(self.lock.p()));
        self.m().running_threads = self.running_threads.wrapping_sub(1);
        if self.entered != 0 {
            notify_all(self.phase_condition.p().raw());
        }
    }

    /// Enter the barrier and wait until all other threads have also
    /// entered the barrier.  Returns iff this is the last thread to
    /// enter the barrier.
    #[inline]
    pub unsafe fn create_barrier(&self, ml: Ptr<MutexLock>) -> bool {
        get_null_log_instance();
        self.m().entered = self.entered.wrapping_add(1);
        if self.entered < self.running_threads {
            // Wait for all threads to enter
            let phase_number_cp = self.phase_number;
            let cb = move || -> bool {
                // A thread has aborted in error
                self.phase_number > phase_number_cp || self.entered == self.running_threads
            };
            self.phase_condition.wait(ml.native_handle(), cb);
            if self.phase_number > phase_number_cp {
                return false;
            }
            // else (running_threads == entered) and we are the last thread.
        }
        // Last thread has reached the barrier
        self.m().phase_number = self.phase_number.wrapping_add(1);
        self.m().entered = 0;
        true
    }
}
