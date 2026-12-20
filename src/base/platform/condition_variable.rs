// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/condition-variable.cc, src/base/platform/condition-variable.h

use crate::imports::{signal, signal_all};
use crate::lib::absl::synchronization::mutex::CondVar;
use crate::lib::absl::time::time::nanoseconds;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::platform::time::TimeDelta;

// -----------------------------------------------------------------------------
// ConditionVariable
//
// This class is a synchronization primitive that can be used to block a thread,
// or multiple threads at the same time, until:
// - a notification is received from another thread,
// - a timeout expires, or
// - a spurious wakeup occurs
// Any thread that intends to wait on a ConditionVariable has to acquire a lock
// on a Mutex first. The |wait()| and |wait_for()| operations atomically release
// the mutex and suspend the execution of the calling thread. When the condition
// variable is notified, the thread is awakened, and the mutex is reacquired.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionVariable {
    pub native_handle: CondVar,
}

impl rt::Destroy for ConditionVariable {
    #[inline(always)]
    unsafe fn destroy(this: *mut ConditionVariable) { ConditionVariable::destroy(this) }
}

impl ConditionVariable {
    pub unsafe fn construct(this: *mut Self) { (*this).native_handle = CondVar::new(); }

    pub unsafe fn destroy(this: *mut Self) {}

    /// If any threads are waiting on this condition variable, calling
    /// |notify_one()| unblocks one of the waiting threads.
    pub unsafe fn notify_one(this: *mut Self) { signal(&raw mut (*this).native_handle); }

    /// Unblocks all threads currently waiting for this condition variable.
    pub unsafe fn notify_all(this: *mut Self) { signal_all(&raw mut (*this).native_handle); }

    /// |wait()| causes the calling thread to block until the condition variable is
    /// notified or a spurious wakeup occurs. Atomically releases the mutex, blocks
    /// the current executing thread, and adds it to the list of threads waiting on
    /// this condition variable. The thread will be unblocked when |notify_all()| or
    /// |notify_one()| is executed. It may also be unblocked spuriously. When
    /// unblocked, regardless of the reason, the lock on the mutex is reacquired
    /// and |wait()| exits.
    pub unsafe fn wait(this: *mut Self, mutex: *mut Mutex) {
        CondVar::wait(&raw mut (*this).native_handle, &raw mut (*mutex).native_handle);
    }

    /// Atomically releases the mutex, blocks the current executing thread, and
    /// adds it to the list of threads waiting on this condition variable. The
    /// thread will be unblocked when |notify_all()| or |notify_one()| is executed,
    /// or when the relative timeout |rel_time| expires. It may also be unblocked
    /// spuriously. When unblocked, regardless of the reason, the lock on the mutex
    /// is reacquired and |wait_for()| exits. Returns true if the condition variable
    /// was notified prior to the timeout.
    pub unsafe fn wait_for(this: *mut Self, mutex: *mut Mutex, rel_time: *const TimeDelta) -> bool {
        let time = TimeDelta::in_nanoseconds(rel_time) as usize;
        let duration = nanoseconds(time);
        let timed_out =
            CondVar::wait_with_timeout(&raw mut (*this).native_handle, &raw mut (*mutex).native_handle, duration);
        !timed_out
    }
}
