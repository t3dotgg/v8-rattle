// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-consistency.cc

use crate::include::cppgc::heap_consistency::{DisallowGarbageCollectionScope, NoGarbageCollectionScope};
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use rt::{Place as _, Ptr, Text as _};

impl DisallowGarbageCollectionScope {
    /// \returns whether garbage collections are currently allowed.
    pub unsafe fn is_garbage_collection_allowed(heap_handle: Ptr<HeapHandle>) -> bool {
        let heap_base = HeapBase::from_mut(heap_handle);
        !heap_base.is_gc_forbidden()
    }

    /// Enters a disallow garbage collection scope. Must be paired with `leave()`.
    /// Prefer a scope instance of `DisallowGarbageCollectionScope`.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn enter(heap_handle: Ptr<HeapHandle>) {
        let heap_base = HeapBase::from_mut(heap_handle);
        heap_base.enter_disallow_gc_scope();
    }

    /// Leaves a disallow garbage collection scope. Must be paired with `enter()`.
    /// Prefer a scope instance of `DisallowGarbageCollectionScope`.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn leave(heap_handle: Ptr<HeapHandle>) {
        let heap_base = HeapBase::from_mut(heap_handle);
        heap_base.leave_disallow_gc_scope();
    }

    /// Constructs a scoped object that automatically enters and leaves a disallow
    /// garbage collection scope based on its lifetime.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn construct(&self, heap_handle: Ptr<HeapHandle>) {
        self.m().heap_handle = heap_handle;
        Self::enter(heap_handle);
    }

    pub unsafe fn destroy(&self) { Self::leave(self.heap_handle); }
}

impl NoGarbageCollectionScope {
    /// Enters a no garbage collection scope. Must be paired with `leave()`. Prefer
    /// a scope instance of `NoGarbageCollectionScope`.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn enter(heap_handle: Ptr<HeapHandle>) {
        let heap_base = HeapBase::from_mut(heap_handle);
        heap_base.enter_no_gc_scope();
    }

    /// Leaves a no garbage collection scope. Must be paired with `enter()`. Prefer
    /// a scope instance of `NoGarbageCollectionScope`.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn leave(heap_handle: Ptr<HeapHandle>) {
        let heap_base = HeapBase::from_mut(heap_handle);
        heap_base.leave_no_gc_scope();
    }

    /// Constructs a scoped object that automatically enters and leaves a no
    /// garbage collection scope based on its lifetime.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn construct(&self, heap_handle: Ptr<HeapHandle>) {
        self.m().heap_handle = heap_handle;
        Self::enter(heap_handle);
    }

    pub unsafe fn destroy(&self) { Self::leave(self.heap_handle); }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/heap_consistency.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
