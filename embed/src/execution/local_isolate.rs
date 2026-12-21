// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/local-isolate-inl.h, src/execution/local-isolate.cc, src/execution/local-isolate.h
// What libv8.so has in another form than src/execution/local_isolate.rs, or alone.

use super::*;
use crate::include::v8_platform::AllocatorVtable;

impl LocalBigIntPlatform {
    #[inline]
    pub unsafe fn allocate(&self, count: usize) -> Ptr<usize> {
        Ptr::new(((*self.allocator.cast::<Ptr<AllocatorVtable>>()).allocate_uninitialized_or_crash)(
            self.allocator.raw(),
            count.wrapping_mul(size_of::<usize>()),
        ) as *mut usize)
    }

    #[inline]
    pub unsafe fn free(&self, ptr: Ptr<usize>) {
        ((*self.allocator.cast::<Ptr<AllocatorVtable>>()).free)(self.allocator.raw(), ptr.raw() as *mut rt::c_void);
    }
}
