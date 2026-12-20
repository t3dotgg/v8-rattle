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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLock {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLockGuard {
    pub isolate: *mut Isolate,
    pub raw_object: TaggedHeapObject,
}

impl rt::Destroy for ObjectLockGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectLockGuard) { ObjectLockGuard::destroy(this) }
}

impl ObjectLock {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn lock(isolate: *mut Isolate, heap_object: TaggedHeapObject) {
        Mutex::lock(MutablePage::object_mutex(MutablePage::from_heap_object(isolate, heap_object)));
    }

    #[inline(always)]
    pub unsafe fn unlock(isolate: *mut Isolate, heap_object: TaggedHeapObject) {
        Mutex::unlock(MutablePage::object_mutex(MutablePage::from_heap_object(isolate, heap_object)));
    }
}

impl ObjectLockGuard {
    #[inline(always)]
    pub unsafe fn new(isolate: *mut Isolate, object: TaggedHeapObject) -> Self {
        let this = Self { isolate, raw_object: object };
        ObjectLock::lock(this.isolate, object);
        this
    }

    #[inline(always)]
    pub unsafe fn destroy(this: *mut Self) { ObjectLock::unlock((*this).isolate, (*this).raw_object); }
}
