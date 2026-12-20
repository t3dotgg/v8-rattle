// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/semaphore.cc, src/base/platform/semaphore.h

use crate::imports::{__errno_location, sem_destroy, sem_init, sem_post, sem_timedwait, sem_wait};
use crate::lib::x86_64_linux_gnu::bits::semaphore::sem_t;
use crate::src::base::logging::fatal;
use crate::src::base::platform::time::{Time, TimeDelta};

// ----------------------------------------------------------------------------
// Semaphore
//
// A semaphore object is a synchronization object that maintains a count. The
// count is decremented each time a thread completes a wait for the semaphore
// object and incremented each time a thread signals the semaphore. When the
// count reaches zero,  threads waiting for the semaphore blocks until the
// count becomes non-zero.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Semaphore {
    pub native_handle: sem_t,
}

impl rt::Destroy for Semaphore {
    #[inline(always)]
    unsafe fn destroy(this: *mut Semaphore) { Semaphore::destroy(this) }
}

impl Semaphore {
    pub unsafe fn construct(this: *mut Self, count: i32) {
        rt::dcheck!(count >= 0);
        sem_init(&raw mut (*this).native_handle, 0, count as u32);
        // DCHECK_EQ(0, result);
    }

    pub unsafe fn destroy(this: *mut Self) {
        sem_destroy(&raw mut (*this).native_handle);
        // DCHECK_EQ(0, result);
    }

    /// Increments the semaphore counter.
    pub unsafe fn signal(this: *mut Self) {
        let result = sem_post(&raw mut (*this).native_handle);
        // This check may fail with <libc-2.21, which we use on the try bots, if the
        // semaphore is destroyed while sem_post is still executed. A work around is
        // to extend the lifetime of the semaphore.
        if result != 0 {
            fatal!(c"Error when signaling semaphore, errno: %d".as_ptr(), *__errno_location());
        }
    }

    /// Decrements the semaphore counter if it is positive, or blocks until it
    /// becomes positive and then decrements the counter.
    pub unsafe fn wait(this: *mut Self) {
        loop {
            let result = sem_wait(&raw mut (*this).native_handle);
            if result == 0 {
                // Semaphore was signalled.
                return;
            }
            // Signal caused spurious wakeup.
            rt::dcheck!(-1 == result);
            // DCHECK_EQ(EINTR, errno);
        }
    }

    /// Like wait() but returns after rel_time time has passed. If the timeout
    /// happens the return value is false and the counter is unchanged. Otherwise
    /// the semaphore counter is decremented and true is returned.
    pub unsafe fn wait_for(this: *mut Self, rel_time: *const TimeDelta) -> bool {
        // Compute the time for end of timeout.
        let time = Time::now_from_system_time().base.add(*rel_time);
        let ts = Time::to_timespec(&raw const time);
        // Wait for semaphore signalled or timeout.
        loop {
            let result = sem_timedwait(&raw mut (*this).native_handle, &raw const ts);
            if result == 0 {
                // Semaphore was signalled.
                return true;
            }
            if result == -1 && *__errno_location() == 110 {
                // Timed out while waiting for semaphore.
                return false;
            }
            // Signal caused spurious wakeup.
            rt::dcheck!(-1 == result);
            // DCHECK_EQ(EINTR, errno);
        }
    }
}
