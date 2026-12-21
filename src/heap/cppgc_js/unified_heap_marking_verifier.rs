// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-verifier.cc, src/heap/cppgc-js/unified-heap-marking-verifier.h

use std::ptr;
use crate::include::cppgc::internal::name_trait::HeapObjectNameForUnnamedObject;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::JSVisitor;
use crate::include::v8_traced_handle::TracedReferenceBase;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::src::base::logging::v8_fatal;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::base::stack::StackVisitorVtable;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_verifier::{MarkingVerifierBase, VerificationState};
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, VisitorFactory};
use crate::src::heap::cppgc_js::unified_heap_marking_state::BasicTracedReferenceExtractor;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapVerificationState {
    pub base: VerificationState,
}

rt::derives!(UnifiedHeapVerificationState, base: VerificationState);

impl UnifiedHeapVerificationState {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: VerificationState::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingVerifier {
    pub base: MarkingVerifierBase,
    pub state: UnifiedHeapVerificationState,
}

rt::derives!(UnifiedHeapMarkingVerifier, base: MarkingVerifierBase);

impl UnifiedHeapMarkingVerifier {
    #[inline]
    pub unsafe fn destroy(&self) { MarkingVerifierBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingVerifierVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapMarkingVerifier),
    pub delete: unsafe fn(*mut UnifiedHeapMarkingVerifier),
    pub trace_conservatively_if_needed: unsafe fn(*mut UnifiedHeapMarkingVerifier, *const rt::c_void),
    pub visit_fully_constructed_conservatively: unsafe fn(*mut UnifiedHeapMarkingVerifier, *mut HeapObjectHeader),
    pub visit_in_construction_conservatively: unsafe fn(
        *mut UnifiedHeapMarkingVerifier,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub visit_pointer: unsafe fn(*mut UnifiedHeapMarkingVerifier, *const rt::c_void),
}

pub static UNIFIED_HEAP_MARKING_VERIFIER_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapMarkingVerifierVtable>,
    rt::VTable<StackVisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnifiedHeapMarkingVerifierVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            trace_conservatively_if_needed: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeTracingVisitor).trace_conservatively_if_needed(Ptr::new(p1))
            },
            visit_fully_constructed_conservatively: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeTracingVisitor).visit_fully_constructed_conservatively(Ptr::new(p1))
            },
            visit_in_construction_conservatively: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVerifierBase).visit_in_construction_conservatively(Ptr::new(p1), p2)
            },
            visit_pointer: |p0, p1| unsafe { Ptr::new(p0 as *mut MarkingVerifierBase).visit_pointer(Ptr::new(p1)) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(UnifiedHeapMarkingVerifier, base.base_stack_visitor) as isize),
        type_info: ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(UnifiedHeapMarkingVerifier, base.base_stack_visitor))
                    .cast::<UnifiedHeapMarkingVerifier>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(UnifiedHeapMarkingVerifier, base.base_stack_visitor))
                    .cast::<UnifiedHeapMarkingVerifier>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(UnifiedHeapMarkingVerifier, base.base_stack_visitor))
                        .cast::<rt::c_void>(),
                );
            },
            visit_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(MarkingVerifierBase, base_stack_visitor))
                    .cast::<MarkingVerifierBase>()
                    .visit_pointer(Ptr::new(p1))
            },
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapVerificationVisitor {
    pub base: JSVisitor,
    pub state: Ptr<UnifiedHeapVerificationState>,
}

rt::derives!(UnifiedHeapVerificationVisitor, base: JSVisitor);

impl UnifiedHeapVerificationVisitor {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<UnifiedHeapVerificationVisitorVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { JSVisitor::destroy(self); }

    #[inline]
    pub unsafe fn new(state: Ptr<UnifiedHeapVerificationState>) -> Self {
        let mut this = Self { base: JSVisitor::new(VisitorFactory::create_key()), state };
        this.vptr = Ptr::new(rt::table!(UNIFIED_HEAP_VERIFICATION_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn visit_void(&self, p1: Ptr<rt::c_void>, desc: TraceDescriptor) {
        self.state.verify_marked(desc.base_object_payload);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak(
        &self,
        p1: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p4: Ptr<rt::c_void>,
    ) {
        // Weak objects should have been cleared at this point. As a consequence,
        // all objects found through weak references have to point to live objects
        // at this point.
        self.state.verify_marked(desc.base_object_payload);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak_container(
        &self,
        object: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        weak_desc: TraceDescriptor,
        p4: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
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

    #[inline]
    pub unsafe fn visit(&self, ref_: Ptr<TracedReferenceBase>) { self.state.verify_marked_traced_reference(ref_); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapVerificationVisitorVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapVerificationVisitor),
    pub delete: unsafe fn(*mut UnifiedHeapVerificationVisitor),
    pub register_weak_callback: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const UnifiedHeapVerificationVisitor) -> bool,
    pub visit: unsafe fn(*mut UnifiedHeapVerificationVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe fn(*mut UnifiedHeapVerificationVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut UnifiedHeapVerificationVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe fn(*mut UnifiedHeapVerificationVisitor, *const TracedReferenceBase),
}

#[cfg(not(feature = "libv8.so"))]
pub static UNIFIED_HEAP_VERIFICATION_VISITOR_VTABLE: rt::Const<(rt::VTable<UnifiedHeapVerificationVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: UnifiedHeapVerificationVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
            visit: |p0, p1, p2| unsafe { (*p0).visit_void(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe { (*p0).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4)) },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe {
                Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
            visit_2: |p0, p1| unsafe { (*p0).visit(Ptr::new(p1)) },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl UnifiedHeapVerificationState {
    pub unsafe fn verify_marked_traced_reference(&self, ref_: Ptr<TracedReferenceBase>) {
        // The following code will crash with null pointer derefs when finding a
        // non-empty `TracedReferenceBase` when `CppHeap` is in detached mode.
        let traced_handle_location = BasicTracedReferenceExtractor::get_object_slot_for_marking(ref_);
        // We cannot assume that the reference is non-null as we may get here by
        // tracing an ephemeron which doesn't have early bailouts, see
        // `cppgc::Visitor::trace_ephemeron()` for non-Member values.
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

impl UnifiedHeapMarkingVerifier {
    pub unsafe fn construct(&self, heap_base: Ptr<HeapBase>, collection_type: CollectionType) {
        self.m().vptr = Ptr::new(rt::table!(UNIFIED_HEAP_MARKING_VERIFIER_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(UNIFIED_HEAP_MARKING_VERIFIER_VTABLE, 1));
        MarkingVerifierBase::construct(
            self,
            heap_base,
            collection_type,
            self.state.base.p(),
            unique_ptr::<Visitor, default_delete<Visitor>>::from_unique_ptr_unified_heap_verification_visitor(Ptr::to(
                &mut rt::scoped(make_unique::<
                    _,
                    unique_ptr<UnifiedHeapVerificationVisitor, default_delete<UnifiedHeapVerificationVisitor>>,
                >(UnifiedHeapVerificationVisitor::new(self.state.p())))
                .0,
            )),
        );
        self.m().vptr = Ptr::new(rt::table!(UNIFIED_HEAP_MARKING_VERIFIER_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(UNIFIED_HEAP_MARKING_VERIFIER_VTABLE, 1));
        self.m().state = UnifiedHeapVerificationState::new();
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_js/unified_heap_marking_verifier.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
