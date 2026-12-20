// From third_party/google_benchmark_chrome/src/src/mutex.h

use crate::imports::{destroy_36, notify_all};
use crate::lib::condition_variable::condition_variable;
use crate::lib::mutex::mutex;
use crate::test_::common::copies::lib::mutex::unique_lock;
use crate::third_party::google_benchmark_chrome::src::src::log::get_null_log_instance;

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
    pub unsafe fn native_handle(this: *mut Self) -> *mut mutex { &raw mut (*this).mut_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexLock {
    pub ml: unique_lock,
}

impl MutexLock {
    #[inline]
    pub unsafe fn new(m: *mut Mutex) -> Self { Self { ml: unique_lock::new(Mutex::native_handle(m)) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { unique_lock::destroy(&raw mut (*this).ml); }

    #[inline]
    pub unsafe fn native_handle(this: *mut Self) -> *mut unique_lock { &raw mut (*this).ml }
}

impl rt::Destroy for MutexLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexLock) { MutexLock::destroy(this) }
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
    pub unsafe fn destroy(this: *mut Self) { destroy_36(&raw mut (*this).phase_condition); }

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
    pub unsafe fn wait(this: *mut Self) -> bool {
        rt::scoped!(MutexLock, ml = MutexLock::new(&raw mut (*this).lock));
        let last_thread = Self::create_barrier(this, &raw mut ml);
        if last_thread {
            notify_all(&raw mut (*this).phase_condition);
        }
        last_thread
    }

    #[inline]
    pub unsafe fn remove_thread(this: *mut Self) {
        let _ml = rt::scoped(MutexLock::new(&raw mut (*this).lock));
        (*this).running_threads = (*this).running_threads.wrapping_sub(1);
        if (*this).entered != 0 {
            notify_all(&raw mut (*this).phase_condition);
        }
    }

    /// Enter the barrier and wait until all other threads have also
    /// entered the barrier.  Returns iff this is the last thread to
    /// enter the barrier.
    #[inline]
    pub unsafe fn create_barrier(this: *mut Self, ml: *mut MutexLock) -> bool {
        get_null_log_instance();
        (*this).entered = (*this).entered.wrapping_add(1);
        if (*this).entered < (*this).running_threads {
            // Wait for all threads to enter
            let phase_number_cp = (*this).phase_number;
            let cb = CreateBarrierClosure { this_: this, phase_number_cp };
            condition_variable::wait(&raw mut (*this).phase_condition, MutexLock::native_handle(ml), cb);
            if (*this).phase_number > phase_number_cp {
                return false;
            }
            // else (running_threads == entered) and we are the last thread.
        }
        // Last thread has reached the barrier
        (*this).phase_number = (*this).phase_number.wrapping_add(1);
        (*this).entered = 0;
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateBarrierClosure {
    pub this_: *mut Barrier,
    pub phase_number_cp: i32,
}

impl CreateBarrierClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        // A thread has aborted in error
        (*(*this).this_).phase_number > (*this).phase_number_cp
            || (*(*this).this_).entered == (*(*this).this_).running_threads
    }
}
