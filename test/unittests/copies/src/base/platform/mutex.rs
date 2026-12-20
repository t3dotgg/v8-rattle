// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/platform/mutex.h

use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::copies::lib::__optional::optional::optional_MutexGuard;

impl MutexGuard {
    #[inline]
    pub unsafe fn TryLock_Mutex_ref(ret: *mut optional_MutexGuard, mutex: *mut Mutex) { Self::TryLock(ret, mutex); }
}
