// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-state-inl.h, src/heap/cppgc-js/unified-heap-marking-state.cc, src/heap/cppgc-js/unified-heap-marking-state.h

use crate::include::v8_traced_handle::TracedReferenceBase;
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
use rt::{Place as _, Ptr, Text as _};

/// `UnifiedHeapMarkingState` is used to handle `TracedReferenceBase` and
/// friends. It is used when `CppHeap` is attached but also detached. In detached
/// mode, the expectation is that no non-null `TracedReferenceBase` is found.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingState {
    pub heap: Ptr<Heap>,
    pub marking_state: Ptr<MarkingState>,
    pub local_marking_worklist: Ptr<MarkingWorklistsLocal>,
    pub mark_mode: MarkMode,
}

impl UnifiedHeapMarkingState {
    #[inline]
    pub unsafe fn heap(&self) -> Ptr<Heap> { self.heap }
}

// Include the non-inl header before the rest of the headers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReferenceExtractor {
    pub _empty: u8,
}

impl BasicTracedReferenceExtractor {
    #[inline]
    pub unsafe fn get_object_slot_for_marking(ref_: Ptr<TracedReferenceBase>) -> Ptr<usize> {
        ref_.get_slot_thread_safe()
    }
}

impl UnifiedHeapMarkingState {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn mark_and_push(&self, reference: Ptr<TracedReferenceBase>) {
        // The following code will crash with null pointer derefs when finding a
        // non-empty `TracedReferenceBase` when `CppHeap` is in detached mode.
        let traced_handle_location = BasicTracedReferenceExtractor::get_object_slot_for_marking(reference);
        // We cannot assume that the reference is non-null as we may get here by
        // tracing an ephemeron which doesn't have early bailouts, see
        // `cppgc::Visitor::trace_ephemeron()` for non-Member values.
        if traced_handle_location.is_null() {
            return;
        }
        let object = TracedHandles::mark(traced_handle_location, self.mark_mode);
        if !is_heap_object(object) {
            // The embedder is not aware of whether numbers are materialized as heap
            // objects are just passed around as Smis.
            return;
        }
        let heap_object = cast::<HeapObject, Object, _, TaggedHeapObject>(object);
        let worklist_target = MarkingHelper::should_mark_object(self.heap, heap_object);
        if worklist_target.to_bool() {
            MarkingHelper::try_mark_and_push(
                self.heap,
                self.local_marking_worklist,
                self.marking_state,
                *worklist_target.value(),
                heap_object,
            );
        }
    }

    pub unsafe fn construct(
        &self,
        heap: Ptr<Heap>,
        local_marking_worklist: Ptr<MarkingWorklistsLocal>,
        collection_type: CollectionType,
    ) {
        self.m().heap = heap;
        self.m().marking_state = if !self.heap.is_null() { self.heap.marking_state() } else { Ptr::null() };
        self.m().local_marking_worklist = local_marking_worklist;
        self.m().mark_mode =
            if matches!(collection_type, CollectionType::Minor) { MarkMode::OnlyYoung } else { MarkMode::All };
        rt::dcheck!(self.heap.is_null() || !self.marking_state.is_null());
    }

    pub unsafe fn update(&self, local_marking_worklist: Ptr<MarkingWorklistsLocal>) {
        self.m().local_marking_worklist = local_marking_worklist;
        rt::dcheck!(!self.heap.is_null());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_js/unified_heap_marking_state.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
