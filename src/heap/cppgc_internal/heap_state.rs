// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-state.cc

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::heap_state::HeapState;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;

impl HeapState {
    /// Returns whether the garbage collector is marking. This API is experimental
    /// and is expected to be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the garbage collector is currently marking, and false
    ///  otherwise.
    pub unsafe fn is_marking(heap_handle: *const HeapHandle) -> bool {
        let marker = HeapBase::marker(HeapBase::from(heap_handle)) as *const MarkerBase;
        !marker.is_null() && MarkerBase::is_marking(marker)
    }

    /// Returns whether the garbage collector is sweeping. This API is experimental
    /// and is expected to be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the garbage collector is currently sweeping, and false
    ///  otherwise.
    pub unsafe fn is_sweeping(heap_handle: *const HeapHandle) -> bool {
        Sweeper::is_sweeping_in_progress(HeapBase::sweeper(HeapBase::from(heap_handle)))
    }

    /// Returns whether the garbage collector is currently sweeping on the thread
    /// owning this heap. This API allows the caller to determine whether it has
    /// been called from a destructor of a managed object. This API is experimental
    /// and may be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the garbage collector is currently sweeping on this
    ///  thread, and false otherwise.
    pub unsafe fn is_sweeping_on_owning_thread(heap_handle: *const HeapHandle) -> bool {
        Sweeper::is_sweeping_on_mutator_thread(HeapBase::sweeper(HeapBase::from(heap_handle)))
    }

    /// Returns whether the garbage collector is in the atomic pause, i.e., the
    /// mutator is stopped from running. This API is experimental and is expected
    /// to be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the garbage collector is currently in the atomic pause,
    ///  and false otherwise.
    pub unsafe fn is_in_atomic_pause(heap_handle: *const HeapHandle) -> bool {
        HeapBase::in_atomic_pause(HeapBase::from(heap_handle))
    }

    /// Returns whether the last garbage collection was finalized conservatively
    /// (i.e., with a non-empty stack). This API is experimental and is expected to
    /// be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the last garbage collection was finalized conservatively,
    /// and false otherwise.
    pub unsafe fn previous_gc_was_conservative(heap_handle: *const HeapHandle) -> bool {
        matches!(
            HeapBase::stack_state_of_prev_gc(HeapBase::from(heap_handle)),
            EmbedderStackState::MayContainHeapPointers
        )
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/heap_state.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
