// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cpp-heap-external.h

use crate::include::v8_internal::CppHeapPointerTagRange;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_sandbox::CppHeapPointerTag;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn make<T: Copy>(isolate: Ptr<Isolate>, value: Ptr<T>, tag: CppHeapPointerTag) -> Local<Self> {
        Self::new_impl(isolate, value.cast(), tag)
    }

    #[inline]
    pub unsafe fn value<T: Copy>(&self, isolate: Ptr<Isolate>, tag_range: CppHeapPointerTagRange) -> Ptr<T> {
        self.value_impl(isolate, tag_range).cast()
    }
}
