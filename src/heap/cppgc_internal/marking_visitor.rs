// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-visitor.cc, src/heap/cppgc-internal/marking-visitor.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{kSizeOfUncompressedMember, kSizeofCompressedMember};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::synchronization_point_support::SynchronizationPointSupport;
use crate::src::heap::base::stack::{StackVisitor, StackVisitor_vtable};
use crate::src::heap::base::worklist::Worklist_Local;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, ConcurrentMarkingState, MarkingStateBase, MutatorMarkingState,
};
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_ConcurrentMarkingBailoutItem;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
use crate::src::heap::cppgc_internal::visitor::{
    ConservativeTracingVisitor, ConservativeTracingVisitor_vtable, RootVisitorBase, VisitorBase,
};
use rt::offset_of;

impl MarkingVisitorBase {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, marking_state: *mut BasicMarkingState) {
        *(this as *mut VisitorBase) = VisitorBase::new();
        (*this).base.base.vptr = &raw const MarkingVisitorBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).marking_state_ = marking_state;
    }

    pub unsafe fn Visit(this: *mut Self, object: *const rt::c_void, desc: TraceDescriptor) {
        MarkingStateBase::MarkAndPush_void_ptr((*this).marking_state_ as *mut MarkingStateBase, object, desc);
    }

    pub unsafe fn VisitMultipleUncompressedMember(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        let mut it = start as *const i8;
        let end = it.add(len.wrapping_mul(kSizeOfUncompressedMember));
        while it < end {
            'next: {
                let current = it as *const RawPointer;
                let object = RawPointer::LoadAtomic(current);
                if object.is_null() {
                    break 'next;
                }
                MarkingStateBase::MarkAndPush_void_ptr(
                    (*this).marking_state_ as *mut MarkingStateBase,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(kSizeOfUncompressedMember);
        }
    }

    pub unsafe fn VisitMultipleCompressedMember(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        let mut it = start as *const i8;
        let end = it.add(len.wrapping_mul(kSizeofCompressedMember));
        while it < end {
            'next: {
                let current = it as *const CompressedPointer;
                let object = CompressedPointer::LoadAtomic(current);
                if object.is_null() {
                    break 'next;
                }
                MarkingStateBase::MarkAndPush_void_ptr(
                    (*this).marking_state_ as *mut MarkingStateBase,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(kSizeofCompressedMember);
        }
    }

    pub unsafe fn VisitWeak(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: *const rt::c_void,
    ) {
        BasicMarkingState::RegisterWeakReferenceIfNeeded(
            (*this).marking_state_,
            object,
            desc,
            weak_callback,
            weak_member,
        );
    }

    pub unsafe fn VisitEphemeron(
        this: *mut Self,
        key: *const rt::c_void,
        value: *const rt::c_void,
        value_desc: TraceDescriptor,
    ) {
        BasicMarkingState::ProcessEphemeron((*this).marking_state_, key, value, value_desc, &raw mut (*this).base.base);
    }

    pub unsafe fn VisitWeakContainer(
        this: *mut Self,
        object: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
        BasicMarkingState::ProcessWeakContainer((*this).marking_state_, object, weak_desc, callback, data);
    }

    pub unsafe fn RegisterWeakCallback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        BasicMarkingState::RegisterWeakCustomCallback((*this).marking_state_, callback, object);
    }

    pub unsafe fn HandleMovableReference(this: *mut Self, slot: *mut *const rt::c_void) {
        BasicMarkingState::RegisterMovableReference((*this).marking_state_, slot);
    }
}

impl ConservativeMarkingVisitor {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_state: *mut MutatorMarkingState,
        visitor: *mut Visitor,
    ) {
        ConservativeTracingVisitor::ctor(
            this as *mut ConservativeTracingVisitor,
            heap,
            HeapBase::page_backend(heap),
            visitor,
        );
        (*this).base_StackVisitor = StackVisitor::new();
        (*this).base_ConservativeTracingVisitor.vptr =
            &raw const ConservativeMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_StackVisitor.vptr = &raw const ConservativeMarkingVisitor_VTABLE.0.1.slots as *const rt::Table;
        (*this).marking_state_ = marking_state;
    }

    pub unsafe fn VisitFullyConstructedConservatively(this: *mut Self, header: *mut HeapObjectHeader) {
        if !HeapObjectHeader::IsMarked_1(header) {
            SynchronizationPointSupport::BlockIfRequested(
                SynchronizationPointSupport::Get(),
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ConservativeMarkingVisitor::VisitFullyConstructedConservatively".as_ptr(),
                    __size_: 63,
                    _of: std::marker::PhantomData,
                },
            );
            ConservativeTracingVisitor::VisitFullyConstructedConservatively(
                this as *mut ConservativeTracingVisitor,
                header,
            );
        }
        // `IsMarkedWeakContainer` contains a lock which synchronizes with the
        // concurrent marker.
        if MutatorMarkingState::IsMarkedWeakContainer((*this).marking_state_, header) {
            MutatorMarkingState::ReTraceMarkedWeakContainer(
                (*this).marking_state_,
                (*this).base_ConservativeTracingVisitor.visitor_,
                header,
            );
        }
    }

    pub unsafe fn VisitInConstructionConservatively(
        this: *mut Self,
        header: *mut HeapObjectHeader,
        callback: Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ) {
        // In construction objects found through conservative can be marked if they
        // hold a reference to themselves.
        if !MutatorMarkingState::MarkNoPush((*this).marking_state_, header) {
            return;
        }
        BasicMarkingState::AccountMarkedBytes((*this).marking_state_ as *mut BasicMarkingState, header);
        // An in-construction object can add a reference to a young object that may
        // miss the write-barrier on an initializing store. Remember object in the
        // root-set to be retraced on the next GC.
        if HeapBase::generational_gc_supported((*this).base_ConservativeTracingVisitor.heap_) {
            OldToNewRememberedSet::AddInConstructionObjectToBeRetraced(
                HeapBase::remembered_set((*this).base_ConservativeTracingVisitor.heap_),
                header,
            );
        }
        rt::known(callback)(this as *mut ConservativeTracingVisitor, header);
    }
}

impl MutatorMarkingVisitor {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, marking_state: *mut MutatorMarkingState) {
        MarkingVisitorBase::ctor(this as *mut MarkingVisitorBase, heap, marking_state as *mut BasicMarkingState);
        *(this as *mut *const rt::Table) = &raw const MutatorMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl RootMarkingVisitor {
    pub unsafe fn ctor(this: *mut Self, marking_state: *mut MutatorMarkingState) {
        *(this as *mut RootVisitorBase) = RootVisitorBase::new();
        (*this).base.base.vptr = &raw const RootMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).mutator_marking_state_ = marking_state;
    }

    pub unsafe fn VisitRoot(this: *mut Self, object: *const rt::c_void, desc: TraceDescriptor, p3: SourceLocation) {
        MarkingStateBase::MarkAndPush_void_ptr((*this).mutator_marking_state_ as *mut MarkingStateBase, object, desc);
    }

    pub unsafe fn VisitWeakRoot(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: *const rt::c_void,
        p5: SourceLocation,
    ) {
        MutatorMarkingState::InvokeWeakRootsCallbackIfNeeded(
            (*this).mutator_marking_state_,
            object,
            desc,
            weak_callback,
            weak_root,
        );
    }
}

impl ConcurrentMarkingVisitor {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, marking_state: *mut ConcurrentMarkingState) {
        MarkingVisitorBase::ctor(this as *mut MarkingVisitorBase, heap, marking_state as *mut BasicMarkingState);
        *(this as *mut *const rt::Table) = &raw const ConcurrentMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl ConservativeMarkingVisitor {
    pub unsafe fn VisitPointer(this: *mut Self, address: *const rt::c_void) {
        ((**(this as *const *const ConservativeTracingVisitor_vtable)).TraceConservativelyIfNeeded)(
            this as *mut ConservativeTracingVisitor,
            address,
        );
    }
}

impl ConcurrentMarkingVisitor {
    pub unsafe fn DeferTraceToMutatorThreadIfConcurrent(
        this: *mut Self,
        parameter: *const rt::c_void,
        callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        Worklist_Local::<MarkingWorklists_ConcurrentMarkingBailoutItem, 64>::Push(
            BasicMarkingState::concurrent_marking_bailout_worklist((*this).base.marking_state_),
            MarkingWorklists_ConcurrentMarkingBailoutItem { parameter, callback, bailedout_size: deferred_size },
        );
        ConcurrentMarkingState::AccountDeferredMarkedBytes(
            (*this).base.marking_state_ as *mut ConcurrentMarkingState,
            BasePage::internal_FromPayload_void_ptr_18f29(parameter as *mut rt::c_void),
            deferred_size,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase {
    pub base: VisitorBase,
    pub marking_state_: *mut BasicMarkingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase_vtable {
    pub destroy: unsafe fn(*mut MarkingVisitorBase),
    pub delete: unsafe fn(*mut MarkingVisitorBase),
    pub RegisterWeakCallback: unsafe fn(
        *mut MarkingVisitorBase,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const MarkingVisitorBase) -> bool,
    pub Visit: unsafe fn(*mut MarkingVisitorBase, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut MarkingVisitorBase, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut MarkingVisitorBase, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static MarkingVisitorBase_VTABLE: rt::Const<(rt::VTable<MarkingVisitorBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MarkingVisitorBase_vtable {
            destroy: MarkingVisitorBase::dtor,
            delete: |p0| unsafe {
                MarkingVisitorBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: MarkingVisitorBase::RegisterWeakCallback,
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: MarkingVisitorBase::Visit,
            VisitWeak: MarkingVisitorBase::VisitWeak,
            VisitEphemeron: MarkingVisitorBase::VisitEphemeron,
            VisitWeakContainer: MarkingVisitorBase::VisitWeakContainer,
            HandleMovableReference: MarkingVisitorBase::HandleMovableReference,
            VisitMultipleUncompressedMember: MarkingVisitorBase::VisitMultipleUncompressedMember,
            VisitMultipleCompressedMember: MarkingVisitorBase::VisitMultipleCompressedMember,
        },
    },));

impl MarkingVisitorBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { VisitorBase::dtor(this as *mut VisitorBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingVisitor {
    pub base: MarkingVisitorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut MutatorMarkingVisitor),
    pub delete: unsafe fn(*mut MutatorMarkingVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut MutatorMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const MutatorMarkingVisitor) -> bool,
    pub Visit: unsafe fn(*mut MutatorMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut MutatorMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut MutatorMarkingVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static MutatorMarkingVisitor_VTABLE: rt::Const<(rt::VTable<MutatorMarkingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MutatorMarkingVisitor_vtable {
            destroy: MutatorMarkingVisitor::dtor,
            delete: |p0| unsafe {
                MutatorMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe {
                MarkingVisitorBase::RegisterWeakCallback(p0 as *mut MarkingVisitorBase, p1, p2)
            },
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: |p0, p1, p2| unsafe { MarkingVisitorBase::Visit(p0 as *mut MarkingVisitorBase, p1, p2) },
            VisitWeak: |p0, p1, p2, p3, p4| unsafe {
                MarkingVisitorBase::VisitWeak(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4)
            },
            VisitEphemeron: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::VisitEphemeron(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
                MarkingVisitorBase::VisitWeakContainer(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4, p5)
            },
            HandleMovableReference: |p0, p1| unsafe {
                MarkingVisitorBase::HandleMovableReference(p0 as *mut MarkingVisitorBase, p1)
            },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::VisitMultipleUncompressedMember(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::VisitMultipleCompressedMember(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
        },
    },));

impl MutatorMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorBase::dtor(this as *mut MarkingVisitorBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitor {
    pub base: MarkingVisitorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingVisitor),
    pub delete: unsafe fn(*mut ConcurrentMarkingVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const ConcurrentMarkingVisitor) -> bool,
    pub Visit: unsafe fn(*mut ConcurrentMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut ConcurrentMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut ConcurrentMarkingVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

pub static ConcurrentMarkingVisitor_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConcurrentMarkingVisitor_vtable {
            destroy: ConcurrentMarkingVisitor::dtor,
            delete: |p0| unsafe {
                ConcurrentMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe {
                MarkingVisitorBase::RegisterWeakCallback(p0 as *mut MarkingVisitorBase, p1, p2)
            },
            DeferTraceToMutatorThreadIfConcurrent: ConcurrentMarkingVisitor::DeferTraceToMutatorThreadIfConcurrent,
            IsConcurrent: ConcurrentMarkingVisitor::IsConcurrent,
            Visit: |p0, p1, p2| unsafe { MarkingVisitorBase::Visit(p0 as *mut MarkingVisitorBase, p1, p2) },
            VisitWeak: |p0, p1, p2, p3, p4| unsafe {
                MarkingVisitorBase::VisitWeak(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4)
            },
            VisitEphemeron: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::VisitEphemeron(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
                MarkingVisitorBase::VisitWeakContainer(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4, p5)
            },
            HandleMovableReference: |p0, p1| unsafe {
                MarkingVisitorBase::HandleMovableReference(p0 as *mut MarkingVisitorBase, p1)
            },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::VisitMultipleUncompressedMember(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::VisitMultipleCompressedMember(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
        },
    },));

impl ConcurrentMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MarkingVisitorBase::dtor(this as *mut MarkingVisitorBase); }

    #[inline]
    pub unsafe fn IsConcurrent(this: *const Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitor {
    pub base: RootVisitorBase,
    pub mutator_marking_state_: *mut MutatorMarkingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut RootMarkingVisitor),
    pub delete: unsafe fn(*mut RootMarkingVisitor),
    pub VisitRoot: unsafe fn(*mut RootMarkingVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub VisitWeakRoot: unsafe fn(
        *mut RootMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

pub static RootMarkingVisitor_VTABLE: rt::Const<(rt::VTable<RootMarkingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootMarkingVisitor_vtable {
            destroy: RootMarkingVisitor::dtor,
            delete: |p0| unsafe {
                RootMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            VisitRoot: |p0, p1, p2, p3| unsafe { RootMarkingVisitor::VisitRoot(p0, p1, p2, rt::same_bytes(p3)) },
            VisitWeakRoot: |p0, p1, p2, p3, p4, p5| unsafe {
                RootMarkingVisitor::VisitWeakRoot(p0, p1, p2, p3, p4, rt::same_bytes(p5))
            },
        },
    },));

impl RootMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitorBase::dtor(this as *mut RootVisitorBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeMarkingVisitor {
    pub base_ConservativeTracingVisitor: ConservativeTracingVisitor,
    pub base_StackVisitor: StackVisitor,
    pub marking_state_: *mut MutatorMarkingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut ConservativeMarkingVisitor),
    pub delete: unsafe fn(*mut ConservativeMarkingVisitor),
    pub TraceConservativelyIfNeeded: unsafe fn(*mut ConservativeMarkingVisitor, *const rt::c_void),
    pub VisitFullyConstructedConservatively: unsafe fn(*mut ConservativeMarkingVisitor, *mut HeapObjectHeader),
    pub VisitInConstructionConservatively: unsafe fn(
        *mut ConservativeMarkingVisitor,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub VisitPointer: unsafe fn(*mut ConservativeMarkingVisitor, *const rt::c_void),
}

pub static ConservativeMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<ConservativeMarkingVisitor_vtable>,
    rt::VTable<StackVisitor_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConservativeMarkingVisitor_vtable {
            destroy: ConservativeMarkingVisitor::dtor,
            delete: |p0| unsafe {
                ConservativeMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TraceConservativelyIfNeeded: |p0, p1| unsafe {
                ConservativeTracingVisitor::TraceConservativelyIfNeeded(p0 as *mut ConservativeTracingVisitor, p1)
            },
            VisitFullyConstructedConservatively: ConservativeMarkingVisitor::VisitFullyConstructedConservatively,
            VisitInConstructionConservatively: ConservativeMarkingVisitor::VisitInConstructionConservatively,
            VisitPointer: ConservativeMarkingVisitor::VisitPointer,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ConservativeMarkingVisitor, base_StackVisitor) as isize),
        type_info: std::ptr::null(),
        slots: StackVisitor_vtable {
            destroy: |p0| unsafe {
                ConservativeMarkingVisitor::dtor(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_StackVisitor))
                        as *mut ConservativeMarkingVisitor,
                )
            },
            delete: |p0| unsafe {
                ConservativeMarkingVisitor::dtor(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_StackVisitor))
                        as *mut ConservativeMarkingVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_StackVisitor)) as *mut rt::c_void
                );
            },
            VisitPointer: |p0, p1| unsafe {
                ConservativeMarkingVisitor::VisitPointer(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_StackVisitor))
                        as *mut ConservativeMarkingVisitor,
                    p1,
                )
            },
        },
    },
));

impl ConservativeMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        StackVisitor::dtor(&raw mut (*this).base_StackVisitor);
        ConservativeTracingVisitor::dtor(this as *mut ConservativeTracingVisitor);
    }
}
