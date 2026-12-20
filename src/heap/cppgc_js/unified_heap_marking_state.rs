// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-state-inl.h, src/heap/cppgc-js/unified-heap-marking-state.cc, src/heap/cppgc-js/unified-heap-marking-state.h

use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::TracedReferenceBase;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::handles::traced_handles::{TracedHandles, TracedHandles_MarkMode, traced_handles_mark_mode};
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, collection_type};
use crate::src::heap::heap::Heap;
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklists_Local;
use crate::src::objects::casting::Cast_HeapObject_Object_Tagged;
use crate::src::objects::object_predicates::IsHeapObject;

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReferenceExtractor {
    pub _empty: u8,
}

impl BasicTracedReferenceExtractor {
    #[inline]
    pub unsafe fn GetObjectSlotForMarking(ref_: *const TracedReferenceBase) -> *mut usize {
        TracedReferenceBase::GetSlotThreadSafe(ref_) as *mut usize
    }
}

impl UnifiedHeapMarkingState {
    #[inline(always)]
    pub unsafe fn MarkAndPush(this: *mut Self, reference: *const TracedReferenceBase) {
        // The following code will crash with null pointer derefs when finding a
        // non-empty `TracedReferenceBase` when `CppHeap` is in detached mode.
        let traced_handle_location = BasicTracedReferenceExtractor::GetObjectSlotForMarking(reference);
        // We cannot assume that the reference is non-null as we may get here by
        // tracing an ephemeron which doesn't have early bailouts, see
        // `cppgc::Visitor::TraceEphemeron()` for non-Member values.
        if traced_handle_location.is_null() {
            return;
        }
        let object = TracedHandles::Mark(traced_handle_location, (*this).mark_mode_);
        if !IsHeapObject(object) {
            // The embedder is not aware of whether numbers are materialized as heap
            // objects are just passed around as Smis.
            return;
        }
        let heap_object = Cast_HeapObject_Object_Tagged(object, SourceLocation::CurrentIfDebug());
        let worklist_target = MarkingHelper::ShouldMarkObject((*this).heap_, heap_object);
        if worklist_target.__Cr_to_bool_const_b2e93() {
            MarkingHelper::TryMarkAndPush_MarkingState(
                (*this).heap_,
                (*this).local_marking_worklist_,
                (*this).marking_state_,
                *__Cr_optional_15d95::<u8>::__Cr_value_const_f94f7(&raw const worklist_target),
                heap_object,
            );
        }
    }

    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut Heap,
        local_marking_worklist: *mut MarkingWorklists_Local,
        collection_type: CollectionType,
    ) {
        (*this).heap_ = heap;
        (*this).marking_state_ = if !(*this).heap_.is_null() {
            Heap::marking_state((*this).heap_)
        } else {
            std::ptr::null_mut::<MarkingState>()
        };
        (*this).local_marking_worklist_ = local_marking_worklist;
        (*this).mark_mode_ = if collection_type == collection_type::kMinor {
            traced_handles_mark_mode::kOnlyYoung
        } else {
            traced_handles_mark_mode::kAll
        };
    }

    pub unsafe fn Update(this: *mut Self, local_marking_worklist: *mut MarkingWorklists_Local) {
        (*this).local_marking_worklist_ = local_marking_worklist;
    }
}

/// `UnifiedHeapMarkingState` is used to handle `TracedReferenceBase` and
/// friends. It is used when `CppHeap` is attached but also detached. In detached
/// mode, the expectation is that no non-null `TracedReferenceBase` is found.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingState {
    pub heap_: *mut Heap,
    pub marking_state_: *mut MarkingState,
    pub local_marking_worklist_: *mut MarkingWorklists_Local,
    pub mark_mode_: TracedHandles_MarkMode,
}

impl UnifiedHeapMarkingState {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap_ }
}
