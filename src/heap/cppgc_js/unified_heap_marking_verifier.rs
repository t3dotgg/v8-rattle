// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-verifier.cc, src/heap/cppgc-js/unified-heap-marking-verifier.h

use crate::include::cppgc::internal::name_trait::heap_object_name_for_unnamed_object;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::JSVisitor;
use crate::include::v8_traced_handle::TracedReferenceBase;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_Visitor};
use crate::src::base::logging::V8_Fatal;
use crate::src::handles::traced_handles::TracedHandles;
use crate::src::heap::base::stack::StackVisitor_vtable;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::marking_verifier::{MarkingVerifierBase, VerificationState};
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, VisitorFactory};
use crate::src::heap::cppgc_js::unified_heap_marking_state::BasicTracedReferenceExtractor;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapVerificationVisitor {
    pub base: JSVisitor,
    pub state_: *mut UnifiedHeapVerificationState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapVerificationVisitor_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapVerificationVisitor),
    pub delete: unsafe fn(*mut UnifiedHeapVerificationVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const UnifiedHeapVerificationVisitor) -> bool,
    pub Visit: unsafe fn(*mut UnifiedHeapVerificationVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron:
        unsafe fn(*mut UnifiedHeapVerificationVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut UnifiedHeapVerificationVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut UnifiedHeapVerificationVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub Visit_2: unsafe fn(*mut UnifiedHeapVerificationVisitor, *const TracedReferenceBase),
}

pub static UnifiedHeapVerificationVisitor_VTABLE: rt::Const<(rt::VTable<UnifiedHeapVerificationVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapVerificationVisitor_vtable {
            destroy: UnifiedHeapVerificationVisitor::dtor,
            delete: |p0| unsafe {
                UnifiedHeapVerificationVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0 as *mut Visitor, p1, p2) },
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: UnifiedHeapVerificationVisitor::Visit_void_ptr,
            VisitWeak: UnifiedHeapVerificationVisitor::VisitWeak,
            VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0 as *mut Visitor, p1, p2, p3) },
            VisitWeakContainer: UnifiedHeapVerificationVisitor::VisitWeakContainer,
            HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
            },
            Visit_2: UnifiedHeapVerificationVisitor::Visit,
        },
    },));

impl UnifiedHeapVerificationVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSVisitor::dtor(this as *mut JSVisitor); }

    #[inline]
    pub unsafe fn new(state: *mut UnifiedHeapVerificationState) -> Self {
        let mut this = Self { base: JSVisitor::new(VisitorFactory::CreateKey()), state_: state };
        this.base.base.vptr = &raw const UnifiedHeapVerificationVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Visit_void_ptr(this: *mut Self, p1: *const rt::c_void, desc: TraceDescriptor) {
        VerificationState::VerifyMarked((*this).state_ as *const VerificationState, desc.base_object_payload);
    }

    #[inline]
    pub unsafe fn VisitWeak(
        this: *mut Self,
        p1: *const rt::c_void,
        desc: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p4: *const rt::c_void,
    ) {
        // Weak objects should have been cleared at this point. As a consequence,
        // all objects found through weak references have to point to live objects
        // at this point.
        VerificationState::VerifyMarked((*this).state_ as *const VerificationState, desc.base_object_payload);
    }

    #[inline]
    pub unsafe fn VisitWeakContainer(
        this: *mut Self,
        object: *const rt::c_void,
        p2: TraceDescriptor,
        weak_desc: TraceDescriptor,
        p4: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        p5: *const rt::c_void,
    ) {
        if object.is_null() {
            return;
        }
        // Contents of weak containers are found themselves through page iteration
        // and are treated strongly, similar to how they are treated strongly when
        // found through stack scanning. The verification here only makes sure that
        // the container itself is properly marked.
        VerificationState::VerifyMarked((*this).state_ as *const VerificationState, weak_desc.base_object_payload);
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, ref_: *const TracedReferenceBase) {
        UnifiedHeapVerificationState::VerifyMarkedTracedReference((*this).state_, ref_);
    }
}

impl UnifiedHeapVerificationState {
    pub unsafe fn VerifyMarkedTracedReference(this: *const Self, ref_: *const TracedReferenceBase) {
        // The following code will crash with null pointer derefs when finding a
        // non-empty `TracedReferenceBase` when `CppHeap` is in detached mode.
        let traced_handle_location = BasicTracedReferenceExtractor::GetObjectSlotForMarking(ref_);
        // We cannot assume that the reference is non-null as we may get here by
        // tracing an ephemeron which doesn't have early bailouts, see
        // `cppgc::Visitor::TraceEphemeron()` for non-Member values.
        if traced_handle_location.is_null() {
            return;
        }
        // Verification runs after unamrked nodes are freed. The node for this
        // TracedReference should still be marked as in use.
        if !TracedHandles::IsValidInUseNode(traced_handle_location) {
            V8_Fatal(c"MarkingVerifier: Encountered unmarked TracedReference.\n#\n# Hint:\n#   %s (%p)\n#     \\-> TracedReference (%p)".as_ptr(), rt::va!(if !(*this).base.parent_.is_null() { HeapObjectHeader::GetName_HeapObjectNameForUnnamedObject((*this).base.parent_, heap_object_name_for_unnamed_object::kUseClassNameIfSupported).value } else { c"Stack".as_ptr() }, if !(*this).base.parent_.is_null() { HeapObjectHeader::ObjectStart((*this).base.parent_) } else { std::ptr::null_mut::<u8>() }, ref_));
        }
    }
}

impl UnifiedHeapMarkingVerifier {
    pub unsafe fn ctor(this: *mut Self, heap_base: *mut HeapBase, collection_type: CollectionType) {
        (*this).base.base_ConservativeTracingVisitor.vptr =
            &raw const UnifiedHeapMarkingVerifier_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_StackVisitor.vptr =
            &raw const UnifiedHeapMarkingVerifier_VTABLE.0.1.slots as *const rt::Table;
        MarkingVerifierBase::ctor(
            this as *mut MarkingVerifierBase,
            heap_base,
            collection_type,
            &raw mut (*this).state_.base,
            unique_ptr_Visitor::new_be5c(
                &mut rt::scoped(make_unique_T_712::<UnifiedHeapVerificationVisitor>(
                    UnifiedHeapVerificationVisitor::new(&raw mut (*this).state_),
                ))
                .0,
            ),
        );
        (*this).base.base_ConservativeTracingVisitor.vptr =
            &raw const UnifiedHeapMarkingVerifier_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_StackVisitor.vptr =
            &raw const UnifiedHeapMarkingVerifier_VTABLE.0.1.slots as *const rt::Table;
        (*this).state_ = UnifiedHeapVerificationState::new();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapVerificationState {
    pub base: VerificationState,
}

impl UnifiedHeapVerificationState {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: VerificationState::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingVerifier {
    pub base: MarkingVerifierBase,
    pub state_: UnifiedHeapVerificationState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingVerifier_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapMarkingVerifier),
    pub delete: unsafe fn(*mut UnifiedHeapMarkingVerifier),
    pub TraceConservativelyIfNeeded: unsafe fn(*mut UnifiedHeapMarkingVerifier, *const rt::c_void),
    pub VisitFullyConstructedConservatively: unsafe fn(*mut UnifiedHeapMarkingVerifier, *mut HeapObjectHeader),
    pub VisitInConstructionConservatively: unsafe fn(
        *mut UnifiedHeapMarkingVerifier,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub VisitPointer: unsafe fn(*mut UnifiedHeapMarkingVerifier, *const rt::c_void),
}

pub static UnifiedHeapMarkingVerifier_VTABLE: rt::Const<(
    rt::VTable<UnifiedHeapMarkingVerifier_vtable>,
    rt::VTable<StackVisitor_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapMarkingVerifier_vtable {
            destroy: UnifiedHeapMarkingVerifier::dtor,
            delete: |p0| unsafe {
                UnifiedHeapMarkingVerifier::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TraceConservativelyIfNeeded: |p0, p1| unsafe {
                ConservativeTracingVisitor::TraceConservativelyIfNeeded(p0 as *mut ConservativeTracingVisitor, p1)
            },
            VisitFullyConstructedConservatively: |p0, p1| unsafe {
                ConservativeTracingVisitor::VisitFullyConstructedConservatively(
                    p0 as *mut ConservativeTracingVisitor,
                    p1,
                )
            },
            VisitInConstructionConservatively: |p0, p1, p2| unsafe {
                MarkingVerifierBase::VisitInConstructionConservatively(p0 as *mut MarkingVerifierBase, p1, p2)
            },
            VisitPointer: |p0, p1| unsafe { MarkingVerifierBase::VisitPointer(p0 as *mut MarkingVerifierBase, p1) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(UnifiedHeapMarkingVerifier, base.base_StackVisitor) as isize),
        type_info: std::ptr::null(),
        slots: StackVisitor_vtable {
            destroy: |p0| unsafe {
                UnifiedHeapMarkingVerifier::dtor(
                    (p0 as *mut u8).sub(offset_of!(UnifiedHeapMarkingVerifier, base.base_StackVisitor))
                        as *mut UnifiedHeapMarkingVerifier,
                )
            },
            delete: |p0| unsafe {
                UnifiedHeapMarkingVerifier::dtor(
                    (p0 as *mut u8).sub(offset_of!(UnifiedHeapMarkingVerifier, base.base_StackVisitor))
                        as *mut UnifiedHeapMarkingVerifier,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(UnifiedHeapMarkingVerifier, base.base_StackVisitor))
                        as *mut rt::c_void,
                );
            },
            VisitPointer: |p0, p1| unsafe {
                MarkingVerifierBase::VisitPointer(
                    (p0 as *mut u8).sub(offset_of!(MarkingVerifierBase, base_StackVisitor)) as *mut MarkingVerifierBase,
                    p1,
                )
            },
        },
    },
));

impl UnifiedHeapMarkingVerifier {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVerifierBase::dtor(this as *mut MarkingVerifierBase); }
}
