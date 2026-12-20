// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-state-inl.h, src/heap/cppgc-js/unified-heap-marking-state.cc, src/heap/cppgc-js/unified-heap-marking-state.h
// What libv8.so has in another form than src/heap/cppgc_js/unified_heap_marking_state.rs, or alone.

use super::*;

impl UnifiedHeapMarkingState {
    #[inline(always)]
    pub unsafe fn mark_and_push(this: *mut Self, reference: *const TracedReferenceBase) {
        // The following code will crash with null pointer derefs when finding a
        // non-empty `TracedReferenceBase` when `CppHeap` is in detached mode.
        let traced_handle_location = BasicTracedReferenceExtractor::get_object_slot_for_marking(reference);
        // We cannot assume that the reference is non-null as we may get here by
        // tracing an ephemeron which doesn't have early bailouts, see
        // `cppgc::Visitor::TraceEphemeron()` for non-Member values.
        if traced_handle_location.is_null() {
            return;
        }
        let object = TracedHandles::mark(traced_handle_location, (*this).mark_mode);
        if !is_heap_object(object) {
            // The embedder is not aware of whether numbers are materialized as heap
            // objects are just passed around as Smis.
            return;
        }
        let heap_object = cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(object);
        let worklist_target = MarkingHelper::should_mark_object((*this).heap, heap_object);
        if worklist_target.to_bool() {
            MarkingHelper::try_mark_and_push(
                (*this).heap,
                (*this).local_marking_worklist,
                (*this).marking_state,
                *optional::<WorklistTarget>::value(&raw const worklist_target),
                heap_object,
            );
        }
    }
}
