// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.h

use crate::lib::__optional::optional::optional_MutexGuard;
use crate::src::base::platform::mutex::{LockGuard, Mutex};

impl LockGuard<Mutex> {
    #[inline]
    pub unsafe fn TryLock_Mutex_ref(ret: *mut optional_MutexGuard, mutex: *mut Mutex) { Self::TryLock(ret, mutex); }
}
