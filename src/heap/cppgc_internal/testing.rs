// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/testing.cc

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::testing::{OverrideEmbedderStackStateScope, StandaloneTestingHeap};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, HeapBase_vtable};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::MarkerBase;

impl OverrideEmbedderStackStateScope {
    /// *
    /// Constructs a scoped object that automatically enters and leaves the scope.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn ctor(this: *mut Self, heap_handle: *mut HeapHandle, state: EmbedderStackState) {
        (*this).heap_handle_ = heap_handle;
        let this_1 = HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_);
        ((**(this_1 as *const *const HeapBase_vtable)).set_override_stack_state)(this_1, state);
    }

    pub unsafe fn dtor(this: *mut Self) {
        let this_1 = HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_);
        ((**(this_1 as *const *const HeapBase_vtable)).clear_overridden_stack_state)(this_1);
    }
}

impl StandaloneTestingHeap {
    pub unsafe fn ctor(this: *mut Self, heap_handle: *mut HeapHandle) { (*this).heap_handle_ = heap_handle; }

    /// *
    /// Start an incremental garbage collection.
    pub unsafe fn StartGarbageCollection(this: *mut Self) {
        let this_1 = HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_);
        ((**(this_1 as *const *const HeapBase_vtable)).StartIncrementalGarbageCollectionForTesting)(this_1);
    }

    /// *
    /// Perform an incremental step. This will also schedule concurrent steps if
    /// needed.
    ///
    /// \param stack_state The state of the stack during the step.
    pub unsafe fn PerformMarkingStep(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        MarkerBase::IncrementalMarkingStepForTesting(
            HeapBase::marker(HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_)),
            stack_state,
        )
    }

    /// *
    /// Finalize the current garbage collection cycle atomically.
    /// Assumes that garbage collection is in progress.
    ///
    /// \param stack_state The state of the stack for finalizing the garbage
    /// collection cycle.
    pub unsafe fn FinalizeGarbageCollection(this: *mut Self, stack_state: EmbedderStackState) {
        let this_1 = HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_);
        ((**(this_1 as *const *const HeapBase_vtable)).FinalizeIncrementalGarbageCollectionForTesting)(
            this_1,
            stack_state,
        );
    }

    /// *
    /// Toggle main thread marking on/off. Allows to stress concurrent marking
    /// (e.g. to better detect data races).
    ///
    /// \param should_mark Denotes whether the main thread should contribute to
    /// marking. Defaults to true.
    pub unsafe fn ToggleMainThreadMarking(this: *mut Self, should_mark: bool) {
        MarkerBase::SetMainThreadMarkingDisabledForTesting(
            HeapBase::marker(HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_)),
            !should_mark,
        );
    }

    /// *
    /// Force enable compaction for the next garbage collection cycle.
    pub unsafe fn ForceCompactionForNextGarbageCollection(this: *mut Self) {
        Compactor::EnableForNextGCForTesting(HeapBase::compactor(HeapBase::internal_From_HeapHandle_ref_39c7f(
            (*this).heap_handle_,
        )));
    }
}

pub unsafe fn IsHeapObjectOld(object: *mut rt::c_void) -> bool {
    HeapObjectHeader::IsMarked_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object))
}
