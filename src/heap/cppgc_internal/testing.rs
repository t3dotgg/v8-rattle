// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/testing.cc

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::testing::{OverrideEmbedderStackStateScope, StandaloneTestingHeap};
use crate::src::heap::cppgc_internal::compactor::Compactor;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::{HeapBase, HeapBaseVtable};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marker::MarkerBase;

impl OverrideEmbedderStackStateScope {
    /// *
    /// Constructs a scoped object that automatically enters and leaves the scope.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn construct(this: *mut Self, heap_handle: *mut HeapHandle, state: EmbedderStackState) {
        (*this).heap_handle = heap_handle;
        let object = HeapBase::from((*this).heap_handle);
        ((**(object as *const *const HeapBaseVtable)).set_override_stack_state)(object, state as i32);
    }

    pub unsafe fn destroy(this: *mut Self) {
        let object = HeapBase::from((*this).heap_handle);
        ((**(object as *const *const HeapBaseVtable)).clear_overridden_stack_state)(object);
    }
}

impl StandaloneTestingHeap {
    pub unsafe fn construct(this: *mut Self, heap_handle: *mut HeapHandle) { (*this).heap_handle = heap_handle; }

    /// *
    /// Start an incremental garbage collection.
    pub unsafe fn start_garbage_collection(this: *mut Self) {
        let object = HeapBase::from((*this).heap_handle);
        ((**(object as *const *const HeapBaseVtable)).start_incremental_garbage_collection_for_testing)(object);
    }

    /// *
    /// Perform an incremental step. This will also schedule concurrent steps if
    /// needed.
    ///
    /// \param stack_state The state of the stack during the step.
    pub unsafe fn perform_marking_step(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        MarkerBase::incremental_marking_step_for_testing(
            HeapBase::marker(HeapBase::from((*this).heap_handle)),
            stack_state,
        )
    }

    /// *
    /// Finalize the current garbage collection cycle atomically.
    /// Assumes that garbage collection is in progress.
    ///
    /// \param stack_state The state of the stack for finalizing the garbage
    /// collection cycle.
    pub unsafe fn finalize_garbage_collection(this: *mut Self, stack_state: EmbedderStackState) {
        let object = HeapBase::from((*this).heap_handle);
        ((**(object as *const *const HeapBaseVtable)).finalize_incremental_garbage_collection_for_testing)(
            object,
            stack_state as i32,
        );
    }

    /// *
    /// Toggle main thread marking on/off. Allows to stress concurrent marking
    /// (e.g. to better detect data races).
    ///
    /// \param should_mark Denotes whether the main thread should contribute to
    /// marking. Defaults to true.
    pub unsafe fn toggle_main_thread_marking(this: *mut Self, should_mark: bool) {
        MarkerBase::set_main_thread_marking_disabled_for_testing(
            HeapBase::marker(HeapBase::from((*this).heap_handle)),
            !should_mark,
        );
    }

    /// *
    /// Force enable compaction for the next garbage collection cycle.
    pub unsafe fn force_compaction_for_next_garbage_collection(this: *mut Self) {
        Compactor::enable_for_next_gc_for_testing(HeapBase::compactor(HeapBase::from((*this).heap_handle)));
    }
}

pub unsafe fn is_heap_object_old(object: *mut rt::c_void) -> bool {
    HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(HeapObjectHeader::from_object(object))
}
