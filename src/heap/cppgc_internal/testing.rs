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

    pub unsafe fn StartGarbageCollection(this: *mut Self) {
        let this_1 = HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_);
        ((**(this_1 as *const *const HeapBase_vtable)).StartIncrementalGarbageCollectionForTesting)(this_1);
    }

    pub unsafe fn PerformMarkingStep(this: *mut Self, stack_state: EmbedderStackState) -> bool {
        MarkerBase::IncrementalMarkingStepForTesting(
            HeapBase::marker(HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_)),
            stack_state,
        )
    }

    pub unsafe fn FinalizeGarbageCollection(this: *mut Self, stack_state: EmbedderStackState) {
        let this_1 = HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_);
        ((**(this_1 as *const *const HeapBase_vtable)).FinalizeIncrementalGarbageCollectionForTesting)(
            this_1,
            stack_state,
        );
    }

    pub unsafe fn ToggleMainThreadMarking(this: *mut Self, should_mark: bool) {
        MarkerBase::SetMainThreadMarkingDisabledForTesting(
            HeapBase::marker(HeapBase::internal_From_HeapHandle_ref_39c7f((*this).heap_handle_)),
            !should_mark,
        );
    }

    pub unsafe fn ForceCompactionForNextGarbageCollection(this: *mut Self) {
        Compactor::EnableForNextGCForTesting(HeapBase::compactor(HeapBase::internal_From_HeapHandle_ref_39c7f(
            (*this).heap_handle_,
        )));
    }
}

pub unsafe fn IsHeapObjectOld(object: *mut rt::c_void) -> bool {
    HeapObjectHeader::IsMarked_0(HeapObjectHeader::internal_FromObject_void_ptr_e86a1(object))
}
