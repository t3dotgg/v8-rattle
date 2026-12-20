// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.h

use crate::lib::__optional::optional::optional_MutexGuard;
use crate::src::base::platform::mutex::{LockGuard, Mutex, RecursiveMutex};

impl rt::Destroy for LockGuard<RecursiveMutex> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LockGuard<RecursiveMutex>) { LockGuard::<RecursiveMutex>::base_dtor_3efab(this) }
}

impl LockGuard<RecursiveMutex> {
    #[inline]
    pub unsafe fn new_RecursiveMutex_ptr(mutex: *mut RecursiveMutex) -> Self {
        let this = Self { mutex_: mutex };
        RecursiveMutex::Lock(this.mutex_);
        this
    }

    #[inline]
    pub unsafe fn base_dtor_3efab(this: *mut Self) {
        if !(*this).mutex_.is_null() {
            // mutex_ may have been moved away.
            RecursiveMutex::Unlock((*this).mutex_);
        }
    }
}

impl LockGuard<Mutex> {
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
            *ret = optional_MutexGuard::__Cr_new_5e35f();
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

    #[inline]
    pub unsafe fn new_AdoptLock(mutex: *mut Mutex, p2: MutexGuard_AdoptLock) -> Self { Self { mutex_: mutex } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutexGuard_AdoptLock {
    pub _empty: u8,
}
