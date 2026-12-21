// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/object-lock-inl.h, src/heap/object-lock.h

use crate::src::base::platform::mutex::Mutex;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::tagged::TaggedHeapObject;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLock {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLockGuard {
    pub isolate: Ptr<Isolate>,
    pub raw_object: TaggedHeapObject,
}

impl rt::Destroy for ObjectLockGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectLockGuard) { ObjectLockGuard::destroy(&*this) }
}

impl ObjectLock {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn lock(isolate: Ptr<Isolate>, heap_object: TaggedHeapObject) {
        Mutex::lock(MutablePage::from_heap_object(isolate, heap_object).object_mutex().raw());
    }

    #[inline(always)]
    pub unsafe fn unlock(isolate: Ptr<Isolate>, heap_object: TaggedHeapObject) {
        Mutex::unlock(MutablePage::from_heap_object(isolate, heap_object).object_mutex().raw());
    }
}

impl ObjectLockGuard {
    #[inline(always)]
    pub unsafe fn new(isolate: Ptr<Isolate>, object: TaggedHeapObject) -> Self {
        let this = Self { isolate, raw_object: object };
        ObjectLock::lock(this.isolate, object);
        this
    }

    #[inline(always)]
    pub unsafe fn destroy(&self) { ObjectLock::unlock(self.isolate, self.raw_object); }
}
