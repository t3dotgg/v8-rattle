// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.h

use crate::src::base::platform::mutex::{Mutex, MutexGuard, RecursiveMutex};
use crate::src::copies::lib::__optional::optional::optional_MutexGuard;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecursiveMutexGuard {
    pub mutex_: *mut RecursiveMutex,
}

impl rt::Destroy for RecursiveMutexGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut RecursiveMutexGuard) { RecursiveMutexGuard::dtor(this) }
}

impl RecursiveMutexGuard {
    #[inline]
    pub unsafe fn new(mutex: *mut RecursiveMutex) -> Self {
        let this = Self { mutex_: mutex };
        RecursiveMutex::Lock(this.mutex_);
        this
    }
}

impl MutexGuard {
    #[inline]
    pub unsafe fn new_Mutex_ref(mutex: *mut Mutex) -> Self {
        let this = Self { mutex_: mutex };
        // `mutex_` is guaranteed to be non-null here.
        Mutex::Lock(this.mutex_);
        this
    }

    #[inline]
    pub unsafe fn TryLock(ret: *mut optional_MutexGuard, mutex: *mut Mutex) {
        if !Mutex::TryLock(mutex) {
            *ret = optional_MutexGuard::new();
            return;
        }
        *ret = {
            optional_MutexGuard::new_MutexGuard_0(
                &mut rt::scoped(Self::new_AdoptLock(mutex, MutexGuard_AdoptLock { _empty: 0 })).0,
            )
        };
    }

    #[inline]
    pub unsafe fn new_MutexGuard_ref(other: *mut Self) -> Self {
        let this = Self { mutex_: (*other).mutex_ };
        (*other).mutex_ = std::ptr::null_mut::<Mutex>();
        this
    }
}

impl RecursiveMutexGuard {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).mutex_.is_null() {
            // mutex_ may have been moved away.
            RecursiveMutex::Unlock((*this).mutex_);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexGuard_AdoptLock {
    pub _empty: u8,
}

impl MutexGuard {
    #[inline]
    pub unsafe fn new_AdoptLock(mutex: *mut Mutex, p2: MutexGuard_AdoptLock) -> Self { Self { mutex_: mutex } }
}
