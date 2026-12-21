// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/testing.cc

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::cppgc::heap_handle::HeapHandle;
use crate::include::cppgc::testing::{OverrideEmbedderStackStateScope, StandaloneTestingHeap};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use rt::{Place as _, Ptr, Text as _};

impl OverrideEmbedderStackStateScope {
    /// Constructs a scoped object that automatically enters and leaves the scope.
    ///
    /// \param heap_handle The corresponding heap.
    pub unsafe fn construct(&self, heap_handle: Ptr<HeapHandle>, state: EmbedderStackState) {
        self.m().heap_handle = heap_handle;
        HeapBase::from_mut(self.heap_handle).set_override_stack_state(state);
    }

    pub unsafe fn destroy(&self) { HeapBase::from_mut(self.heap_handle).clear_overridden_stack_state(); }
}

impl StandaloneTestingHeap {
    pub unsafe fn construct(&self, heap_handle: Ptr<HeapHandle>) { self.m().heap_handle = heap_handle; }

    /// Start an incremental garbage collection.
    pub unsafe fn start_garbage_collection(&self) {
        HeapBase::from_mut(self.heap_handle).start_incremental_garbage_collection_for_testing();
    }

    /// Perform an incremental step. This will also schedule concurrent steps if
    /// needed.
    ///
    /// \param stack_state The state of the stack during the step.
    pub unsafe fn perform_marking_step(&self, stack_state: EmbedderStackState) -> bool {
        HeapBase::from_mut(self.heap_handle).marker().incremental_marking_step_for_testing(stack_state)
    }

    /// Finalize the current garbage collection cycle atomically.
    /// Assumes that garbage collection is in progress.
    ///
    /// \param stack_state The state of the stack for finalizing the garbage
    /// collection cycle.
    pub unsafe fn finalize_garbage_collection(&self, stack_state: EmbedderStackState) {
        HeapBase::from_mut(self.heap_handle).finalize_incremental_garbage_collection_for_testing(stack_state);
    }

    /// Toggle main thread marking on/off. Allows to stress concurrent marking
    /// (e.g. to better detect data races).
    ///
    /// \param should_mark Denotes whether the main thread should contribute to
    /// marking. Defaults to true.
    pub unsafe fn toggle_main_thread_marking(&self, should_mark: bool) {
        HeapBase::from_mut(self.heap_handle).marker().set_main_thread_marking_disabled_for_testing(!should_mark);
    }

    /// Force enable compaction for the next garbage collection cycle.
    pub unsafe fn force_compaction_for_next_garbage_collection(&self) {
        HeapBase::from_mut(self.heap_handle).compactor().enable_for_next_gc_for_testing();
    }
}

pub unsafe fn is_heap_object_old(object: Ptr<rt::c_void>) -> bool {
    HeapObjectHeader::from_object_mut(object).is_marked::<{ AccessMode::NonAtomic as u8 }>()
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/testing.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
