// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-consistency.cc

use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;

impl DisallowGarbageCollectionScope {
    /// *
    /// \returns whether garbage collections are currently allowed.
    pub unsafe fn IsGarbageCollectionAllowed(heap_handle: *mut HeapHandle) -> bool {
        let heap_base = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        !HeapBase::IsGCForbidden(heap_base)
    }

    /// *
    /// Enters a disallow garbage collection scope. Must be paired with `Leave()`.
    /// Prefer a scope instance of `DisallowGarbageCollectionScope`.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn Enter(heap_handle: *mut HeapHandle) {
        let heap_base = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        HeapBase::EnterDisallowGCScope(heap_base);
    }

    /// *
    /// Leaves a disallow garbage collection scope. Must be paired with `Enter()`.
    /// Prefer a scope instance of `DisallowGarbageCollectionScope`.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn Leave(heap_handle: *mut HeapHandle) {
        let heap_base = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        HeapBase::LeaveDisallowGCScope(heap_base);
    }

    /// *
    /// Constructs a scoped object that automatically enters and leaves a disallow
    /// garbage collection scope based on its lifetime.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn ctor(this: *mut Self, heap_handle: *mut HeapHandle) {
        (*this).heap_handle_ = heap_handle;
        Self::Enter(heap_handle);
    }

    pub unsafe fn dtor(this: *mut Self) { Self::Leave((*this).heap_handle_); }
}

impl NoGarbageCollectionScope {
    /// *
    /// Enters a no garbage collection scope. Must be paired with `Leave()`. Prefer
    /// a scope instance of `NoGarbageCollectionScope`.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn Enter(heap_handle: *mut HeapHandle) {
        let heap_base = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        HeapBase::EnterNoGCScope(heap_base);
    }

    /// *
    /// Leaves a no garbage collection scope. Must be paired with `Enter()`. Prefer
    /// a scope instance of `NoGarbageCollectionScope`.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn Leave(heap_handle: *mut HeapHandle) {
        let heap_base = HeapBase::internal_From_HeapHandle_ref_39c7f(heap_handle);
        HeapBase::LeaveNoGCScope(heap_base);
    }

    /// *
    /// Constructs a scoped object that automatically enters and leaves a no
    /// garbage collection scope based on its lifetime.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn ctor(this: *mut Self, heap_handle: *mut HeapHandle) {
        (*this).heap_handle_ = heap_handle;
        Self::Enter(heap_handle);
    }

    pub unsafe fn dtor(this: *mut Self) { Self::Leave((*this).heap_handle_); }
}
