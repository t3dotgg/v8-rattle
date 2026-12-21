// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h
// What libv8.so has in another form than src/base/lazy_instance.rs, or alone.

use super::*;
use crate::src::base::once::call_once_void;

impl ThreadSafeInitOnceTrait {
    #[inline]
    pub unsafe fn init(
        once: Ptr<atomic<u8, __atomic_base<u8>>>,
        function: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        storage: Ptr<rt::c_void>,
    ) {
        call_once_void(once, function, storage);
    }
}

impl LazyMutex {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<8>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_c), self.storage.p().cast());
    }
}
