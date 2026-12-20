// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-state.cc

use crate::include::cppgc::common::embedder_stack_state;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::heap_state::HeapState;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::marker::MarkerBase;
use crate::src::heap::cppgc_internal::sweeper::Sweeper;

impl HeapState {
    /// *
    /// Returns whether the garbage collector is marking. This API is experimental
    /// and is expected to be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the garbage collector is currently marking, and false
    ///  otherwise.
    pub unsafe fn IsMarking(heap_handle: *const HeapHandle) -> bool {
        let marker = HeapBase::marker(HeapBase::internal_From_HeapHandle_ref_09794(heap_handle)) as *const MarkerBase;
        !marker.is_null() && MarkerBase::IsMarking(marker)
    }

    /// Returns whether the garbage collector is sweeping. This API is experimental
    /// and is expected to be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the garbage collector is currently sweeping, and false
    ///  otherwise.
    pub unsafe fn IsSweeping(heap_handle: *const HeapHandle) -> bool {
        Sweeper::IsSweepingInProgress(HeapBase::sweeper_const(HeapBase::internal_From_HeapHandle_ref_09794(
            heap_handle,
        )))
    }

    /// Returns whether the garbage collector is currently sweeping on the thread
    /// owning this heap. This API allows the caller to determine whether it has
    /// been called from a destructor of a managed object. This API is experimental
    /// and may be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the garbage collector is currently sweeping on this
    ///  thread, and false otherwise.
    pub unsafe fn IsSweepingOnOwningThread(heap_handle: *const HeapHandle) -> bool {
        Sweeper::IsSweepingOnMutatorThread(HeapBase::sweeper_const(HeapBase::internal_From_HeapHandle_ref_09794(
            heap_handle,
        )))
    }

    /// *
    /// Returns whether the garbage collector is in the atomic pause, i.e., the
    /// mutator is stopped from running. This API is experimental and is expected
    /// to be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the garbage collector is currently in the atomic pause,
    ///  and false otherwise.
    pub unsafe fn IsInAtomicPause(heap_handle: *const HeapHandle) -> bool {
        HeapBase::in_atomic_pause(HeapBase::internal_From_HeapHandle_ref_09794(heap_handle))
    }

    /// *
    /// Returns whether the last garbage collection was finalized conservatively
    /// (i.e., with a non-empty stack). This API is experimental and is expected to
    /// be removed in future.
    ///
    /// \param heap_handle The corresponding heap.
    /// \returns true if the last garbage collection was finalized conservatively,
    /// and false otherwise.
    pub unsafe fn PreviousGCWasConservative(heap_handle: *const HeapHandle) -> bool {
        HeapBase::stack_state_of_prev_gc(HeapBase::internal_From_HeapHandle_ref_09794(heap_handle))
            == embedder_stack_state::kMayContainHeapPointers
    }
}
