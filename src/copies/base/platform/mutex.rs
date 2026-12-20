// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.h

use crate::lib::optional::OptionalMutexGuard;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AdoptLock {
    pub _empty: u8,
}

impl MutexGuard {
    #[inline]
    pub unsafe fn from_mutex(mutex: *mut Mutex) -> Self {
        let this = Self { mutex };
        // `mutex` is guaranteed to be non-null here.
        Mutex::lock(this.mutex);
        this
    }

    #[inline]
    pub unsafe fn try_lock(ret: *mut OptionalMutexGuard, mutex: *mut Mutex) {
        if !Mutex::try_lock(mutex) {
            *ret = OptionalMutexGuard::new();
            return;
        }
        *ret = {
            OptionalMutexGuard::from_v_mutex_guard(&mut rt::scoped(Self::new_mutex(mutex, AdoptLock { _empty: 0 })).0)
        };
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let this = Self { mutex: (*other).mutex };
        (*other).mutex = std::ptr::null_mut::<Mutex>();
        this
    }

    #[inline]
    pub unsafe fn new_mutex(mutex: *mut Mutex, p2: AdoptLock) -> Self { Self { mutex } }
}
