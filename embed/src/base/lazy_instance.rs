// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h
// What libv8.so has in another form than src/base/lazy_instance.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocator;
use crate::src::base::once::call_once_void;

impl ThreadSafeInitOnceTrait {
    #[inline]
    pub unsafe fn init(
        once: *mut atomic<u8, AtomicBaseTrue<u8>>,
        function: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        storage: *mut rt::c_void,
    ) {
        call_once_void(once, function, storage);
    }
}

impl LazyMutex {
    pub unsafe extern "C" fn init_instance_c(p0: *mut rt::c_void) { Self::init_instance::<8>(p0) }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance_c),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }
}

pub trait ConstructWithPlatformAllocator<T>: Sized {
    unsafe fn construct(this: *mut Self, platform_allocator: *mut PageAllocator, desired_heap_size: T);
}
