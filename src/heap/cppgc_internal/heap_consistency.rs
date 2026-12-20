// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-consistency.cc

use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;

impl DisallowGarbageCollectionScope {
    // static
    pub unsafe fn IsGarbageCollectionAllowed(heap_handle: *mut HeapHandle) -> bool {
        let heap_base: *mut HeapBase = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        !HeapBase::IsGCForbidden(heap_base)
    }

    // static
    pub unsafe fn Enter(heap_handle: *mut HeapHandle) {
        let heap_base: *mut HeapBase = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        HeapBase::EnterDisallowGCScope(heap_base);
    }

    // static
    pub unsafe fn Leave(heap_handle: *mut HeapHandle) {
        let heap_base: *mut HeapBase = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        HeapBase::LeaveDisallowGCScope(heap_base);
    }

    pub unsafe fn ctor(this: *mut Self, heap_handle: *mut HeapHandle) {
        (*this).heap_handle_ = heap_handle;
        Self::Enter(heap_handle);
    }

    pub unsafe fn dtor(this: *mut Self) { Self::Leave((*this).heap_handle_); }
}

impl NoGarbageCollectionScope {
    // static
    pub unsafe fn Enter(heap_handle: *mut HeapHandle) {
        let heap_base: *mut HeapBase = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        HeapBase::EnterNoGCScope(heap_base);
    }

    // static
    pub unsafe fn Leave(heap_handle: *mut HeapHandle) {
        let heap_base: *mut HeapBase = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        HeapBase::LeaveNoGCScope(heap_base);
    }

    pub unsafe fn ctor(this: *mut Self, heap_handle: *mut HeapHandle) {
        (*this).heap_handle_ = heap_handle;
        Self::Enter(heap_handle);
    }

    pub unsafe fn dtor(this: *mut Self) { Self::Leave((*this).heap_handle_); }
}
