// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cpp-heap-external.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_sandbox::CppHeapPointerTag;

/// A JavaScript value that wraps a `cppgc::GarbageCollected<T>` object allocated
/// on the managed C++ heap (CppHeap). This type of value is mainly used to
/// associate C++ data structures which aren't exposed to JavaScript with
/// JavaScript objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapExternal {
    pub _empty: u8,
}

impl CppHeapExternal {
    #[inline]
    pub unsafe fn make<T: Copy>(isolate: *mut Isolate, value: *mut T, tag: CppHeapPointerTag) -> Local<Self> {
        Self::new_impl(isolate, value as *mut rt::c_void, tag)
    }

    #[inline]
    pub unsafe fn value<T: Copy>(
        this: *const Self,
        isolate: *mut Isolate,
        tag_range: CppHeapPointerTagRange,
    ) -> *mut T {
        Self::value_impl(this, isolate, tag_range) as *mut T
    }
}
