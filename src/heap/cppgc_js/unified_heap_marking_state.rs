// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-state-inl.h, src/heap/cppgc-js/unified-heap-marking-state.cc, src/heap/cppgc-js/unified-heap-marking-state.h

use std::ptr;
use crate::include::v8_traced_handle::TracedReferenceBase;
use crate::lib::optional::optional;
use crate::src::handles::traced_handles::{MarkMode, TracedHandles};
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::heap::Heap;
use crate::src::heap::marking::MarkingHelper;
use crate::src::heap::marking_state::MarkingState;
use crate::src::heap::marking_worklist::MarkingWorklistsLocal;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::object_predicates::is_heap_object;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::TaggedHeapObject;

/// `UnifiedHeapMarkingState` is used to handle `TracedReferenceBase` and
/// friends. It is used when `CppHeap` is attached but also detached. In detached
/// mode, the expectation is that no non-null `TracedReferenceBase` is found.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingState {
    pub heap: *mut Heap,
    pub marking_state: *mut MarkingState,
    pub local_marking_worklist: *mut MarkingWorklistsLocal,
    pub mark_mode: MarkMode,
}

impl UnifiedHeapMarkingState {
    #[inline]
    pub unsafe fn heap(this: *const Self) -> *mut Heap { (*this).heap }
}

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReferenceExtractor {
    pub _empty: u8,
}

impl BasicTracedReferenceExtractor {
    #[inline]
    pub unsafe fn get_object_slot_for_marking(ref_: *const TracedReferenceBase) -> *mut usize {
        TracedReferenceBase::get_slot_thread_safe(ref_) as *mut usize
    }
}

impl UnifiedHeapMarkingState {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn mark_and_push(this: *mut Self, reference: *const TracedReferenceBase) {
        // The following code will crash with null pointer derefs when finding a
        // non-empty `TracedReferenceBase` when `CppHeap` is in detached mode.
        let traced_handle_location = BasicTracedReferenceExtractor::get_object_slot_for_marking(reference);
        // We cannot assume that the reference is non-null as we may get here by
        // tracing an ephemeron which doesn't have early bailouts, see
        // `cppgc::Visitor::trace_ephemeron()` for non-Member values.
        if traced_handle_location.is_null() {
            return;
        }
        let object = TracedHandles::mark(traced_handle_location, (*this).mark_mode);
        if !is_heap_object(object) {
            // The embedder is not aware of whether numbers are materialized as heap
            // objects are just passed around as Smis.
            return;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        let worklist_target = MarkingHelper::should_mark_object((*this).heap, heap_object);
        if worklist_target.to_bool() {
            MarkingHelper::try_mark_and_push(
                (*this).heap,
                (*this).local_marking_worklist,
                (*this).marking_state,
                *optional::value(&raw const worklist_target),
                heap_object,
            );
        }
    }

    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        local_marking_worklist: *mut MarkingWorklistsLocal,
        collection_type: CollectionType,
    ) {
        (*this).heap = heap;
        (*this).marking_state =
            if !(*this).heap.is_null() { Heap::marking_state((*this).heap) } else { ptr::null_mut() };
        (*this).local_marking_worklist = local_marking_worklist;
        (*this).mark_mode =
            if matches!(collection_type, CollectionType::Minor) { MarkMode::OnlyYoung } else { MarkMode::All };
        rt::dcheck!((*this).heap.is_null() || !(*this).marking_state.is_null());
    }

    pub unsafe fn update(this: *mut Self, local_marking_worklist: *mut MarkingWorklistsLocal) {
        (*this).local_marking_worklist = local_marking_worklist;
        rt::dcheck!(!(*this).heap.is_null());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_js/unified_heap_marking_state.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
