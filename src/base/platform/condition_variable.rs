// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/condition-variable.cc, src/base/platform/condition-variable.h

use crate::imports::{Signal, SignalAll};
use crate::lib::third_party::abseil_cpp::absl::synchronization::mutex::CondVar;
use crate::lib::third_party::abseil_cpp::absl::time::time::Nanoseconds_usize_0;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeDelta;

impl ConditionVariable {
    pub unsafe fn ctor(this: *mut Self) { (*this).native_handle_ = CondVar::new(); }

    pub unsafe fn dtor(this: *mut Self) {}

    /// If any threads are waiting on this condition variable, calling
    /// |NotifyOne()| unblocks one of the waiting threads.
    pub unsafe fn NotifyOne(this: *mut Self) { Signal(&raw mut (*this).native_handle_); }

    /// Unblocks all threads currently waiting for this condition variable.
    pub unsafe fn NotifyAll(this: *mut Self) { SignalAll(&raw mut (*this).native_handle_); }

    /// |Wait()| causes the calling thread to block until the condition variable is
    /// notified or a spurious wakeup occurs. Atomically releases the mutex, blocks
    /// the current executing thread, and adds it to the list of threads waiting on
    /// this condition variable. The thread will be unblocked when |NotifyAll()| or
    /// |NotifyOne()| is executed. It may also be unblocked spuriously. When
    /// unblocked, regardless of the reason, the lock on the mutex is reacquired
    /// and |Wait()| exits.
    pub unsafe fn Wait(this: *mut Self, mutex: *mut Mutex) {
        CondVar::Wait(&raw mut (*this).native_handle_, &raw mut (*mutex).native_handle_);
    }

    /// Atomically releases the mutex, blocks the current executing thread, and
    /// adds it to the list of threads waiting on this condition variable. The
    /// thread will be unblocked when |NotifyAll()| or |NotifyOne()| is executed,
    /// or when the relative timeout |rel_time| expires. It may also be unblocked
    /// spuriously. When unblocked, regardless of the reason, the lock on the mutex
    /// is reacquired and |WaitFor()| exits. Returns true if the condition variable
    /// was notified prior to the timeout.
    pub unsafe fn WaitFor(this: *mut Self, mutex: *mut Mutex, rel_time: *const TimeDelta) -> bool {
        let time = TimeDelta::InNanoseconds(rel_time) as usize;
        let duration = Nanoseconds_usize_0(time);
        let timed_out =
            CondVar::WaitWithTimeout(&raw mut (*this).native_handle_, &raw mut (*mutex).native_handle_, duration);
        !timed_out
    }
}

// -----------------------------------------------------------------------------
// ConditionVariable
//
// This class is a synchronization primitive that can be used to block a thread,
// or multiple threads at the same time, until:
// - a notification is received from another thread,
// - a timeout expires, or
// - a spurious wakeup occurs
// Any thread that intends to wait on a ConditionVariable has to acquire a lock
// on a Mutex first. The |Wait()| and |WaitFor()| operations atomically release
// the mutex and suspend the execution of the calling thread. When the condition
// variable is notified, the thread is awakened, and the mutex is reacquired.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable {
    pub native_handle_: CondVar,
}

impl rt::Destroy for ConditionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionVariable) { ConditionVariable::dtor(this) }
}
