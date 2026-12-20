// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-verifier.cc, src/heap/cppgc-internal/marking-verifier.h
// What libv8.so has in another form than src/heap/cppgc_internal/marking_verifier.rs, or alone.

use super::*;

impl MarkingVerifierBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_conservative_tracing_visitor.vptr = rt::table!(MARKING_VERIFIER_BASE_VTABLE);
        (*this).base_stack_visitor.vptr = rt::table!(MARKING_VERIFIER_BASE_VTABLE, 1);
        FlatHashSetHeapObjectHeader::destroy(&raw mut (*this).in_construction_objects_stack);
        FlatHashSetHeapObjectHeader::destroy(&raw mut (*this).in_construction_objects_heap);
        unique_ptr::<Visitor, default_delete<Visitor>>::destroy_visitor(&raw mut (*this).visitor);
        StackVisitor::destroy(rt::base_after::<ConservativeTracingVisitor, _, _>(this));
        ConservativeTracingVisitor::destroy(this as *mut ConservativeTracingVisitor);
    }
}

impl MarkingVerifierBase {
    pub unsafe fn visit_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        // Verify only non-free marked objects.
        if !HeapObjectHeader::is_marked::<{ AccessMode::NonAtomic as u8 }>(header) {
            return true;
        }
        if matches!((*this).collection_type, CollectionType::Minor) {
            CagedHeap::instance();
            let age = AgeTable::get_age(
                &raw const (*CagedHeapLocalData::get()).age_table,
                CagedHeap::offset_from_address(HeapObjectHeader::object_start(header) as *const rt::c_void),
            );
            if matches!(age, AgeTableAge::Old) {
                // Do not verify old objects.
                return true;
            } else if matches!(age, AgeTableAge::Mixed) {
                // If the age is not known, the marked bytes may not be exact as possibly
                // old objects are verified as well.
                (*this).verifier_found_marked_bytes_are_exact = false;
            }
            // Verify young and unknown objects.
        }
        VerificationState::set_current_parent((*this).verification_state, header);
        if !HeapObjectHeader::is_in_construction::<{ AccessMode::NonAtomic as u8 }>(header) {
            HeapObjectHeader::trace_impl_non_atomic(header, (*this).visitor.get());
        } else {
            // Dispatches to conservative tracing implementation.
            ConservativeTracingVisitor::trace_conservatively_if_needed_heap_object_header(
                this as *mut ConservativeTracingVisitor,
                header,
            );
        }
        {
            let mut t = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
            ObjectView::<{ AccessMode::NonAtomic as u8 }>::construct(&raw mut t, header);
            let v = ObjectView::<{ AccessMode::NonAtomic as u8 }>::size(&raw mut t)
                .wrapping_add(size_of::<HeapObjectHeader>());
            (*this).verifier_found_marked_bytes = (*this).verifier_found_marked_bytes.wrapping_add(v);
        }
        VerificationState::set_current_parent((*this).verification_state, std::ptr::null::<HeapObjectHeader>());
        true
    }
}

impl VerificationVisitor {
    #[inline]
    pub unsafe fn visit_weak(
        this: *mut Self,
        p1: *const rt::c_void,
        desc: TraceDescriptor,
        p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        p4: *const rt::c_void,
    ) {
        // Weak objects should have been cleared at this point. As a consequence,
        // all objects found through weak references have to point to live objects
        // at this point.
        VerificationState::verify_marked((*this).state, desc.base_object_payload);
    }

    #[inline]
    pub unsafe fn visit_weak_container(
        this: *mut Self,
        object: *const rt::c_void,
        p2: TraceDescriptor,
        weak_desc: TraceDescriptor,
        p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        p5: *const rt::c_void,
    ) {
        if object.is_null() {
            return;
        }
        // Contents of weak containers are found themselves through page iteration
        // and are treated strongly, similar to how they are treated strongly when
        // found through stack scanning. The verification here only makes sure that
        // the container itself is properly marked.
        VerificationState::verify_marked((*this).state, weak_desc.base_object_payload);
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
    pub visit: unsafe extern "C" fn(*mut VerificationVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe extern "C" fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut VerificationVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut VerificationVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut VerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

unsafe extern "C" fn verification_visitor_vtable_destroy(p0: *mut VerificationVisitor) {
    VerificationVisitor::destroy(p0)
}

unsafe extern "C" fn verification_visitor_vtable_delete(p0: *mut VerificationVisitor) {
    VerificationVisitor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn verification_visitor_vtable_register_weak_callback(
    p0: *mut VerificationVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Visitor::register_weak_callback(p0 as *mut Visitor, p1, p2)
}

unsafe extern "C" fn verification_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
}

unsafe extern "C" fn verification_visitor_vtable_is_concurrent(p0: *const VerificationVisitor) -> bool {
    Visitor::is_concurrent(p0 as *const Visitor)
}

unsafe extern "C" fn verification_visitor_vtable_visit(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
) {
    VerificationVisitor::visit(p0, p1, p2)
}

unsafe extern "C" fn verification_visitor_vtable_visit_weak(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    VerificationVisitor::visit_weak(p0, p1, p2, p3, p4)
}

unsafe extern "C" fn verification_visitor_vtable_visit_ephemeron(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: TraceDescriptor,
) {
    Visitor::visit_ephemeron(p0 as *mut Visitor, p1, p2, p3)
}

unsafe extern "C" fn verification_visitor_vtable_visit_weak_container(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: TraceDescriptor,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    VerificationVisitor::visit_weak_container(p0, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn verification_visitor_vtable_handle_movable_reference(
    p0: *mut VerificationVisitor,
    p1: *mut *const rt::c_void,
) {
    Visitor::handle_movable_reference(p0 as *mut Visitor, p1)
}

unsafe extern "C" fn verification_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
}

unsafe extern "C" fn verification_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut VerificationVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
}

pub static VERIFICATION_VISITOR_VTABLE: rt::Const<(rt::VTable<VerificationVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
