// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/semaphore.cc, src/base/platform/semaphore.h

use crate::imports::{__errno_location, sem_destroy, sem_init, sem_post, sem_timedwait, sem_wait};
use crate::lib::x86_64_linux_gnu::bits::semaphore::sem_t;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::time::{Time, TimeDelta};

impl Semaphore {
    pub unsafe fn ctor(this: *mut Self, count: i32) {
        let result = sem_init(&raw mut (*this).native_handle_, 0, count as u32);
    }

    pub unsafe fn dtor(this: *mut Self) { let result = sem_destroy(&raw mut (*this).native_handle_); }

    pub unsafe fn Signal(this: *mut Self) {
        let result = sem_post(&raw mut (*this).native_handle_);
        // This check may fail with <libc-2.21, which we use on the try bots, if the
        // semaphore is destroyed while sem_post is still executed. A work around is
        // to extend the lifetime of the semaphore.
        if result != 0 {
            V8_Fatal(c"Error when signaling semaphore, errno: %d".as_ptr(), rt::va!(*__errno_location()));
        }
    }

    pub unsafe fn Wait(this: *mut Self) {
        loop {
            let result = sem_wait(&raw mut (*this).native_handle_);
            if result == 0 {
                return;
            }
        }
    }

    pub unsafe fn WaitFor(this: *mut Self, rel_time: *const TimeDelta) -> bool {
        // Compute the time for end of timeout.
        let time: Time = Time::NowFromSystemTime().base.op_add(*rel_time);
        let ts = Time::ToTimespec(&raw const time);
        // Wait for semaphore signalled or timeout.
        loop {
            let result = sem_timedwait(&raw mut (*this).native_handle_, &raw const ts);
            if result == 0 {
                return true;
            }
            if result == -1 && *__errno_location() == 110 {
                // Timed out while waiting for semaphore.
                return false;
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Semaphore {
    pub native_handle_: sem_t,
}

impl rt::Destroy for Semaphore {
    #[inline(always)]
    unsafe fn destroy(this: *mut Semaphore) { Semaphore::dtor(this) }
}
