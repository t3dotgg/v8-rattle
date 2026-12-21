// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-verifier.cc, src/heap/cppgc-js/unified-heap-marking-verifier.h
// What libv8.so has in another form than src/heap/cppgc_js/unified_heap_marking_verifier.rs, or alone.

use super::*;

impl UnifiedHeapVerificationVisitor {
    #[inline]
    pub unsafe fn visit_weak(
        &self,
        p1: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        p4: Ptr<rt::c_void>,
    ) {
        // Weak objects should have been cleared at this point. As a consequence,
        // all objects found through weak references have to point to live objects
        // at this point.
        self.state.verify_marked(desc.base_object_payload);
    }

    #[inline]
    pub unsafe fn visit_weak_container(
        &self,
        object: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        weak_desc: TraceDescriptor,
        p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        p5: Ptr<rt::c_void>,
    ) {
        if object.is_null() {
            return;
        }
        // Contents of weak containers are found themselves through page iteration
        // and are treated strongly, similar to how they are treated strongly when
        // found through stack scanning. The verification here only makes sure that
        // the container itself is properly marked.
        self.state.verify_marked(weak_desc.base_object_payload);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapVerificationVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut UnifiedHeapVerificationVisitor),
    pub delete: unsafe extern "C" fn(*mut UnifiedHeapVerificationVisitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut UnifiedHeapVerificationVisitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const UnifiedHeapVerificationVisitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut UnifiedHeapVerificationVisitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe extern "C" fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        *const rt::c_void,
        rt::Words<u64, u64>,
    ),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut UnifiedHeapVerificationVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut UnifiedHeapVerificationVisitor, *const TracedReferenceBase),
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_destroy(p0: *mut UnifiedHeapVerificationVisitor) {
    (*p0).destroy()
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_delete(p0: *mut UnifiedHeapVerificationVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_register_weak_callback(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_is_concurrent(
    p0: *const UnifiedHeapVerificationVisitor,
) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_visit(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    (*p0).visit_void(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_visit_weak(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    (*p0).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_visit_ephemeron(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_visit_weak_container(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    (*p0).visit_weak_container(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, Ptr::new(p5))
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_handle_movable_reference(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: *mut Ptr<rt::c_void>,
) {
    Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn unified_heap_verification_visitor_vtable_visit_2(
    p0: *mut UnifiedHeapVerificationVisitor,
    p1: *const TracedReferenceBase,
) {
    (*p0).visit(Ptr::new(p1))
}

pub static UNIFIED_HEAP_VERIFICATION_VISITOR_VTABLE: rt::Const<(rt::VTable<UnifiedHeapVerificationVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnifiedHeapVerificationVisitorVtable {
            destroy: unified_heap_verification_visitor_vtable_destroy,
            delete: unified_heap_verification_visitor_vtable_delete,
            register_weak_callback: unified_heap_verification_visitor_vtable_register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent:
                unified_heap_verification_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
            is_concurrent: unified_heap_verification_visitor_vtable_is_concurrent,
            visit: unified_heap_verification_visitor_vtable_visit,
            visit_weak: unified_heap_verification_visitor_vtable_visit_weak,
            visit_ephemeron: unified_heap_verification_visitor_vtable_visit_ephemeron,
            visit_weak_container: unified_heap_verification_visitor_vtable_visit_weak_container,
            handle_movable_reference: unified_heap_verification_visitor_vtable_handle_movable_reference,
            visit_multiple_uncompressed_member:
                unified_heap_verification_visitor_vtable_visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: unified_heap_verification_visitor_vtable_visit_multiple_compressed_member,
            visit_2: unified_heap_verification_visitor_vtable_visit_2,
        },
    },));

impl UnifiedHeapVerificationState {
    pub unsafe fn verify_marked_traced_reference(&self, ref_: Ptr<TracedReferenceBase>) {
        // The following code will crash with null pointer derefs when finding a
        // non-empty `TracedReferenceBase` when `CppHeap` is in detached mode.
        let traced_handle_location = BasicTracedReferenceExtractor::get_object_slot_for_marking(ref_);
        // We cannot assume that the reference is non-null as we may get here by
        // tracing an ephemeron which doesn't have early bailouts, see
        // `cppgc::Visitor::TraceEphemeron()` for non-Member values.
        if traced_handle_location.is_null() {
            return;
        }
        // Verification runs after unamrked nodes are freed. The node for this
        // TracedReference should still be marked as in use.
        if !TracedHandles::is_valid_in_use_node(traced_handle_location) {
            v8_fatal(c"MarkingVerifier: Encountered unmarked TracedReference.\n#\n# Hint:\n#   %s (%p)\n#     \\-> TracedReference (%p)".p(), rt::va!(if !self.parent.is_null() { self.parent.get_name_with_heap_object_name(HeapObjectNameForUnnamedObject::UseClassNameIfSupported).value } else { c"Stack".p() }, if !self.parent.is_null() { self.parent.object_start() } else { Ptr::<u8>::null() }, ref_));
        }
    }
}
