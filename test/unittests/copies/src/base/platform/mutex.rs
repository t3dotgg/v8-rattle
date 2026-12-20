// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.h

use crate::lib::optional::OptionalMutexGuard;
use crate::src::base::platform::mutex::{LockGuard, Mutex};

impl LockGuard<Mutex> {
    #[inline]
    pub unsafe fn try_lock_ref(ret: *mut OptionalMutexGuard, mutex: *mut Mutex) { Self::try_lock(ret, mutex); }
}
