// From third_party/google_benchmark_chrome/src/src/mutex.h

use crate::imports::{__Cr_dtor_28e51, notify_all};
use crate::lib::__condition_variable::condition_variable::condition_variable;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__mutex::unique_lock::unique_lock_mutex;
use crate::third_party::google_benchmark_chrome::src::src::log::GetNullLogInstance;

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
    pub ml_: unique_lock_mutex,
}

impl rt::Destroy for MutexLock {
    #[inline(always)]
    unsafe fn destroy(this: *mut MutexLock) { MutexLock::dtor(this) }
}

impl MutexLock {
    #[inline]
    pub unsafe fn new(m: *mut Mutex) -> Self { Self { ml_: unique_lock_mutex::new(Mutex::native_handle(m)) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_lock_mutex::dtor(&raw mut (*this).ml_); }

    #[inline]
    pub unsafe fn native_handle(this: *mut Self) -> *mut unique_lock_mutex { &raw mut (*this).ml_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Barrier {
    pub lock_: Mutex,
    pub phase_condition_: condition_variable,
    pub running_threads_: i32,
    /// State for barrier management
    pub phase_number_: i32,
    /// Number of threads that have entered this barrier
    pub entered_: i32,
}

impl Barrier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_dtor_28e51(&raw mut (*this).phase_condition_); }

    #[inline]
    pub unsafe fn new(num_threads: i32) -> Self {
        Self {
            lock_: Mutex::new(),
            phase_condition_: condition_variable::new(),
            running_threads_: num_threads,
            phase_number_: 0,
            entered_: 0,
        }
    }

    /// Called by each thread
    #[inline]
    pub unsafe fn wait(this: *mut Self) -> bool {
        let mut ml = MutexLock::new(&raw mut (*this).lock_);
        let _ml = rt::guard(&raw mut ml);
        let last_thread = Self::createBarrier(this, &raw mut ml);
        if last_thread {
            notify_all(&raw mut (*this).phase_condition_);
        }
        last_thread
    }

    #[inline]
    pub unsafe fn removeThread(this: *mut Self) {
        let _ml = rt::scoped(MutexLock::new(&raw mut (*this).lock_));
        (*this).running_threads_ = (*this).running_threads_.wrapping_sub(1);
        if (*this).entered_ != 0 {
            notify_all(&raw mut (*this).phase_condition_);
        }
    }

    /// Enter the barrier and wait until all other threads have also
    /// entered the barrier.  Returns iff this is the last thread to
    /// enter the barrier.
    #[inline]
    pub unsafe fn createBarrier(this: *mut Self, ml: *mut MutexLock) -> bool {
        GetNullLogInstance();
        (*this).entered_ = (*this).entered_.wrapping_add(1);
        if (*this).entered_ < (*this).running_threads_ {
            // Wait for all threads to enter
            let phase_number_cp = (*this).phase_number_;
            let cb = Barrier_createBarrier_Lambda { this_: this, phase_number_cp };
            condition_variable::wait_Lambda(&raw mut (*this).phase_condition_, MutexLock::native_handle(ml), cb);
            if (*this).phase_number_ > phase_number_cp {
                return false;
            }
            // else (running_threads_ == entered_) and we are the last thread.
        }
        // Last thread has reached the barrier
        (*this).phase_number_ = (*this).phase_number_.wrapping_add(1);
        (*this).entered_ = 0;
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Barrier_createBarrier_Lambda {
    pub this_: *mut Barrier,
    pub phase_number_cp: i32,
}

impl Barrier_createBarrier_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> bool {
        // A thread has aborted in error
        (*(*this).this_).phase_number_ > (*this).phase_number_cp
            || (*(*this).this_).entered_ == (*(*this).this_).running_threads_
    }
}
