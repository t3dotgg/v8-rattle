// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.h

use crate::lib::optional::OptionalMutexGuard;
use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex, RecursiveMutexGuard};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdoptLock {
    pub _empty: u8,
}

impl RecursiveMutexGuard {
    #[inline]
    pub unsafe fn new(mutex: Ptr<RecursiveMutex>) -> Self {
        let this = Self { mutex };
        // DCHECK_NOT_NULL(mutex);
        this.mutex.lock();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.mutex.is_null() {
            // mutex may have been moved away.
            self.mutex.unlock();
        }
    }
}

impl MutexGuard {
    #[inline]
    pub unsafe fn from_mutex(mutex: Ptr<Mutex>) -> Self {
        let this = Self { mutex };
        // `mutex` is guaranteed to be non-null here.
        Mutex::lock(this.mutex.raw());
        this
    }

    #[inline]
    pub unsafe fn try_lock(ret: Ptr<OptionalMutexGuard>, mutex: Ptr<Mutex>) {
        // DCHECK_NOT_NULL(mutex);
        if !Mutex::try_lock(mutex.raw()) {
            *ret.m() = OptionalMutexGuard::new();
            return;
        }
        *ret.m() = {
            OptionalMutexGuard::from_value(Ptr::to(&mut rt::scoped(Self::new_mutex(mutex, AdoptLock { _empty: 0 })).0))
        };
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let this = Self { mutex: other.mutex };
        // DCHECK_NOT_NULL(mutex);
        other.m().mutex = Ptr::null();
        this
    }

    #[inline]
    // DCHECK_NOT_NULL(mutex);
    pub unsafe fn new_mutex(mutex: Ptr<Mutex>, p2: AdoptLock) -> Self { Self { mutex } }
}

// LockGuard
//
// This class is a mutex wrapper that provides a convenient RAII-style mechanism
// for owning a mutex for the duration of a scoped block.
// When a LockGuard object is created, it attempts to take ownership of the
// mutex it is given. When control leaves the scope in which the LockGuard
// object was created, the LockGuard is destructed and the mutex is released.
// The LockGuard class is non-copyable.

impl rt::Destroy for RecursiveMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursiveMutexGuard) { RecursiveMutexGuard::destroy(&*this) }
}
