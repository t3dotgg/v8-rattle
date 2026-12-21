// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-verifier.cc, src/heap/cppgc-internal/marking-verifier.h
// What libv8.so has in another form than src/heap/cppgc_internal/marking_verifier.rs, or alone.

use super::*;

impl MarkingVerifierBase {
    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        // Verify only non-free marked objects.
        if !header.is_marked::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        if matches!(self.collection_type, CollectionType::Minor) {
            CagedHeap::instance();
            let age = CagedHeapLocalData::get()
                .age_table
                .get_age(CagedHeap::offset_from_address(header.object_start().cast()));
            if matches!(age, AgeTableAge::Old) {
                // Do not verify old objects.
                return true;
            } else if matches!(age, AgeTableAge::Mixed) {
                // If the age is not known, the marked bytes may not be exact as possibly
                // old objects are verified as well.
                self.m().verifier_found_marked_bytes_are_exact = false;
            }
            // Verify young and unknown objects.
        }
        self.verification_state.set_current_parent(header);
        if !header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>() {
            header.trace_impl_non_atomic(self.visitor.get());
        } else {
            // Dispatches to conservative tracing implementation.
            self.trace_conservatively_if_needed_heap_object_header(header);
        }
        {
            let t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
            t.construct(header);
            let v = t.size().wrapping_add(size_of::<HeapObjectHeader>());
            self.m().verifier_found_marked_bytes = self.verifier_found_marked_bytes.wrapping_add(v);
        }
        self.verification_state.set_current_parent(Ptr::null());
        true
    }
}

impl VerificationVisitor {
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
pub struct VerificationVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut VerificationVisitor),
    pub delete: unsafe extern "C" fn(*mut VerificationVisitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut VerificationVisitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const VerificationVisitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut VerificationVisitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut VerificationVisitor, *const rt::c_void, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut VerificationVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
}

unsafe extern "C" fn verification_visitor_vtable_destroy(p0: *mut VerificationVisitor) { (*p0).destroy() }

unsafe extern "C" fn verification_visitor_vtable_delete(p0: *mut VerificationVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn verification_visitor_vtable_register_weak_callback(
    p0: *mut VerificationVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn verification_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn verification_visitor_vtable_is_concurrent(p0: *const VerificationVisitor) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn verification_visitor_vtable_visit(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    (*p0).visit(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn verification_visitor_vtable_visit_weak(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    (*p0).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn verification_visitor_vtable_visit_ephemeron(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn verification_visitor_vtable_visit_weak_container(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    (*p0).visit_weak_container(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, Ptr::new(p5))
}

unsafe extern "C" fn verification_visitor_vtable_handle_movable_reference(
    p0: *mut VerificationVisitor,
    p1: *mut Ptr<rt::c_void>,
) {
    Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn verification_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn verification_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

pub static VERIFICATION_VISITOR_VTABLE: rt::Const<(rt::VTable<VerificationVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: VerificationVisitorVtable {
            destroy: verification_visitor_vtable_destroy,
            delete: verification_visitor_vtable_delete,
            register_weak_callback: verification_visitor_vtable_register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent:
                verification_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
            is_concurrent: verification_visitor_vtable_is_concurrent,
            visit: verification_visitor_vtable_visit,
            visit_weak: verification_visitor_vtable_visit_weak,
            visit_ephemeron: verification_visitor_vtable_visit_ephemeron,
            visit_weak_container: verification_visitor_vtable_visit_weak_container,
            handle_movable_reference: verification_visitor_vtable_handle_movable_reference,
            visit_multiple_uncompressed_member: verification_visitor_vtable_visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: verification_visitor_vtable_visit_multiple_compressed_member,
        },
    },));
