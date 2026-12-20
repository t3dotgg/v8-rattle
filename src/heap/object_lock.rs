// Copyright 2023 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/object-lock-inl.h, src/heap/object-lock.h

use crate::src::base::platform::mutex::Mutex;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::objects::tagged::Tagged_HeapObject;

impl ObjectLock {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn Lock(isolate: *mut Isolate, heap_object: Tagged_HeapObject) {
        Mutex::Lock(MutablePage::object_mutex(MutablePage::FromHeapObject(isolate, heap_object)));
    }

    #[inline(always)]
    pub unsafe fn Unlock(isolate: *mut Isolate, heap_object: Tagged_HeapObject) {
        Mutex::Unlock(MutablePage::object_mutex(MutablePage::FromHeapObject(isolate, heap_object)));
    }
}

impl ObjectLockGuard {
    #[inline(always)]
    pub unsafe fn new(isolate: *mut Isolate, object: Tagged_HeapObject) -> Self {
        let this = Self { isolate_: isolate, raw_object_: object };
        ObjectLock::Lock(this.isolate_, object);
        this
    }

    #[inline(always)]
    pub unsafe fn dtor(this: *mut Self) { ObjectLock::Unlock((*this).isolate_, (*this).raw_object_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLock {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectLockGuard {
    pub isolate_: *mut Isolate,
    pub raw_object_: Tagged_HeapObject,
}

impl rt::Destroy for ObjectLockGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ObjectLockGuard) { ObjectLockGuard::dtor(this) }
}
