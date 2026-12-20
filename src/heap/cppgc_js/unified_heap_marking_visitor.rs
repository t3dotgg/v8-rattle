// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-visitor.cc, src/heap/cppgc-js/unified-heap-marking-visitor.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{kSizeOfUncompressedMember, kSizeofCompressedMember};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::JSVisitor;
use crate::include::v8_traced_handle::TracedReferenceBase;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Local_3566e, make_unique_MarkingWorklists_ptr_ref};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_SetCurrentIsolateScope_0};
use crate::src::execution::isolate::SetCurrentIsolateScope;
use crate::src::heap::base::worklist::Worklist_Local;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::{CollectionType, collection_type};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, ConcurrentMarkingState, MarkingStateBase, MutatorMarkingState,
};
use crate::src::heap::cppgc_internal::marking_worklists::MarkingWorklists_ConcurrentMarkingBailoutItem;
use crate::src::heap::cppgc_internal::visitor::VisitorFactory;
use crate::src::heap::cppgc_js::unified_heap_marking_state::UnifiedHeapMarkingState;
use crate::src::heap::heap::Heap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklists_Local};
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;

pub unsafe fn GetV8MarkingWorklists(heap: *mut Heap, collection_type: CollectionType) -> __Cr_unique_ptr_Local_3566e {
    if heap.is_null() {
        return __Cr_unique_ptr_Local_3566e::new_157();
    }
    let worklist: *mut MarkingWorklists = if collection_type == collection_type::kMajor {
        MarkCompactCollector::marking_worklists(Heap::mark_compact_collector(heap))
    } else {
        MinorMarkSweepCollector::marking_worklists(Heap::minor_mark_sweep_collector(heap))
    };
    make_unique_MarkingWorklists_ptr_ref(worklist)
}

impl UnifiedHeapMarkingVisitorBase {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_state: *mut BasicMarkingState,
        unified_heap_marking_state: *mut UnifiedHeapMarkingState,
    ) {
        *(this as *mut JSVisitor) = JSVisitor::new(VisitorFactory::CreateKey());
        (*this).base.base.vptr = &raw const UnifiedHeapMarkingVisitorBase_VTABLE.0.0.slots as *const rt::Table;
        (*this).marking_state_ = marking_state;
        (*this).unified_heap_marking_state_ = unified_heap_marking_state;
    }

    /// C++ handling.
    pub unsafe fn Visit_void_ptr(this: *mut Self, object: *const rt::c_void, desc: TraceDescriptor) {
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
        self_: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
        BasicMarkingState::ProcessWeakContainer((*this).marking_state_, self_, weak_desc, callback, data);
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

    /// JS handling.
    pub unsafe fn Visit(this: *mut Self, ref_: *const TracedReferenceBase) {
        UnifiedHeapMarkingState::MarkAndPush((*this).unified_heap_marking_state_, ref_);
    }
}

impl MutatorUnifiedHeapMarkingVisitor {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_state: *mut MutatorMarkingState,
        unified_heap_marking_state: *mut UnifiedHeapMarkingState,
    ) {
        UnifiedHeapMarkingVisitorBase::ctor(
            this as *mut UnifiedHeapMarkingVisitorBase,
            heap,
            marking_state as *mut BasicMarkingState,
            unified_heap_marking_state,
        );
        *(this as *mut *const rt::Table) =
            &raw const MutatorUnifiedHeapMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl ConcurrentUnifiedHeapMarkingVisitor {
    pub unsafe fn ctor(
        this: *mut Self,
        heap: *mut HeapBase,
        v8_heap: *mut Heap,
        marking_state: *mut ConcurrentMarkingState,
        collection_type: CollectionType,
    ) {
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentUnifiedHeapMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        UnifiedHeapMarkingVisitorBase::ctor(
            this as *mut UnifiedHeapMarkingVisitorBase,
            heap,
            marking_state as *mut BasicMarkingState,
            &raw mut (*this).concurrent_unified_heap_marking_state_,
        );
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentUnifiedHeapMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).local_marking_worklist_ = GetV8MarkingWorklists(v8_heap, collection_type);
        UnifiedHeapMarkingState::ctor(
            &raw mut (*this).concurrent_unified_heap_marking_state_,
            v8_heap,
            (*this).local_marking_worklist_.get(),
            collection_type,
        );
        (*this).current_isolate_scope_ = __Cr_optional_695cf::<
            SetCurrentIsolateScope,
            __optional_move_base_SetCurrentIsolateScope_0,
        >::__Cr_new_5e35f();
        // For testing there also exist configurations with stand-alone CppHeap's that
        // are not yet attached to an Isolate.
        if !v8_heap.is_null() {
            __Cr_optional_695cf::<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0>::__Cr_emplace_Isolate_ptr_0_Isolate_ptr_ref_467_3789a(&raw mut (*this).current_isolate_scope_, &mut Heap::isolate(v8_heap));
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const ConcurrentUnifiedHeapMarkingVisitor_VTABLE.0.0.slots as *const rt::Table;
        if (*this).local_marking_worklist_.to_bool() {
            MarkingWorklists_Local::Publish((*this).local_marking_worklist_.op_arrow());
        }
        __Cr_optional_695cf::<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0>::__Cr_dtor_7de75(
            &raw mut (*this).current_isolate_scope_,
        );
        __Cr_unique_ptr_Local_3566e::__Cr_dtor_12a3c(&raw mut (*this).local_marking_worklist_);
        UnifiedHeapMarkingVisitorBase::dtor(this as *mut UnifiedHeapMarkingVisitorBase);
    }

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
pub struct UnifiedHeapMarkingVisitorBase {
    pub base: JSVisitor,
    pub marking_state_: *mut BasicMarkingState,
    pub unified_heap_marking_state_: *mut UnifiedHeapMarkingState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingVisitorBase_vtable {
    pub destroy: unsafe fn(*mut UnifiedHeapMarkingVisitorBase),
    pub delete: unsafe fn(*mut UnifiedHeapMarkingVisitorBase),
    pub RegisterWeakCallback: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const UnifiedHeapMarkingVisitorBase) -> bool,
    pub Visit: unsafe fn(*mut UnifiedHeapMarkingVisitorBase, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron:
        unsafe fn(*mut UnifiedHeapMarkingVisitorBase, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut UnifiedHeapMarkingVisitorBase, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub Visit_2: unsafe fn(*mut UnifiedHeapMarkingVisitorBase, *const TracedReferenceBase),
}

pub static UnifiedHeapMarkingVisitorBase_VTABLE: rt::Const<(rt::VTable<UnifiedHeapMarkingVisitorBase_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapMarkingVisitorBase_vtable {
            destroy: UnifiedHeapMarkingVisitorBase::dtor,
            delete: |p0| unsafe {
                UnifiedHeapMarkingVisitorBase::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: UnifiedHeapMarkingVisitorBase::RegisterWeakCallback,
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: UnifiedHeapMarkingVisitorBase::Visit_void_ptr,
            VisitWeak: UnifiedHeapMarkingVisitorBase::VisitWeak,
            VisitEphemeron: UnifiedHeapMarkingVisitorBase::VisitEphemeron,
            VisitWeakContainer: UnifiedHeapMarkingVisitorBase::VisitWeakContainer,
            HandleMovableReference: UnifiedHeapMarkingVisitorBase::HandleMovableReference,
            VisitMultipleUncompressedMember: UnifiedHeapMarkingVisitorBase::VisitMultipleUncompressedMember,
            VisitMultipleCompressedMember: UnifiedHeapMarkingVisitorBase::VisitMultipleCompressedMember,
            Visit_2: UnifiedHeapMarkingVisitorBase::Visit,
        },
    },));

impl UnifiedHeapMarkingVisitorBase {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { JSVisitor::dtor(this as *mut JSVisitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorUnifiedHeapMarkingVisitor {
    pub base: UnifiedHeapMarkingVisitorBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorUnifiedHeapMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor),
    pub delete: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const MutatorUnifiedHeapMarkingVisitor) -> bool,
    pub Visit: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron:
        unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub Visit_2: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor, *const TracedReferenceBase),
}

pub static MutatorUnifiedHeapMarkingVisitor_VTABLE: rt::Const<(rt::VTable<MutatorUnifiedHeapMarkingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MutatorUnifiedHeapMarkingVisitor_vtable {
            destroy: MutatorUnifiedHeapMarkingVisitor::dtor,
            delete: |p0| unsafe {
                MutatorUnifiedHeapMarkingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            RegisterWeakCallback: |p0, p1, p2| unsafe {
                UnifiedHeapMarkingVisitorBase::RegisterWeakCallback(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
            },
            DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
                Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
            Visit: |p0, p1, p2| unsafe {
                UnifiedHeapMarkingVisitorBase::Visit_void_ptr(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
            },
            VisitWeak: |p0, p1, p2, p3, p4| unsafe {
                UnifiedHeapMarkingVisitorBase::VisitWeak(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3, p4)
            },
            VisitEphemeron: |p0, p1, p2, p3| unsafe {
                UnifiedHeapMarkingVisitorBase::VisitEphemeron(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3)
            },
            VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
                UnifiedHeapMarkingVisitorBase::VisitWeakContainer(
                    p0 as *mut UnifiedHeapMarkingVisitorBase,
                    p1,
                    p2,
                    p3,
                    p4,
                    p5,
                )
            },
            HandleMovableReference: |p0, p1| unsafe {
                UnifiedHeapMarkingVisitorBase::HandleMovableReference(p0 as *mut UnifiedHeapMarkingVisitorBase, p1)
            },
            VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
                UnifiedHeapMarkingVisitorBase::VisitMultipleUncompressedMember(
                    p0 as *mut UnifiedHeapMarkingVisitorBase,
                    p1,
                    p2,
                    p3,
                )
            },
            VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
                UnifiedHeapMarkingVisitorBase::VisitMultipleCompressedMember(
                    p0 as *mut UnifiedHeapMarkingVisitorBase,
                    p1,
                    p2,
                    p3,
                )
            },
            Visit_2: |p0, p1| unsafe {
                UnifiedHeapMarkingVisitorBase::Visit(p0 as *mut UnifiedHeapMarkingVisitorBase, p1)
            },
        },
    },));

impl MutatorUnifiedHeapMarkingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        UnifiedHeapMarkingVisitorBase::dtor(this as *mut UnifiedHeapMarkingVisitorBase);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentUnifiedHeapMarkingVisitor {
    pub base: UnifiedHeapMarkingVisitorBase,
    /// Visitor owns the local worklist. All remaining items are published on
    /// destruction of the visitor. This is good enough as concurrent visitation
    /// ends before computing the rest of the transitive closure on the main
    /// thread. Dynamically allocated as it is only present when the heaps are
    /// attached.
    pub local_marking_worklist_: __Cr_unique_ptr_Local_3566e,
    pub concurrent_unified_heap_marking_state_: UnifiedHeapMarkingState,
    pub current_isolate_scope_:
        __Cr_optional_695cf<SetCurrentIsolateScope, __optional_move_base_SetCurrentIsolateScope_0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentUnifiedHeapMarkingVisitor_vtable {
    pub destroy: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor),
    pub delete: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor),
    pub RegisterWeakCallback: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const ConcurrentUnifiedHeapMarkingVisitor) -> bool,
    pub Visit: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron:
        unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub VisitMultipleCompressedMember: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub Visit_2: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const TracedReferenceBase),
}

pub static ConcurrentUnifiedHeapMarkingVisitor_VTABLE: rt::Const<(
    rt::VTable<ConcurrentUnifiedHeapMarkingVisitor_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentUnifiedHeapMarkingVisitor_vtable {
        destroy: ConcurrentUnifiedHeapMarkingVisitor::dtor,
        delete: |p0| unsafe {
            ConcurrentUnifiedHeapMarkingVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RegisterWeakCallback: |p0, p1, p2| unsafe {
            UnifiedHeapMarkingVisitorBase::RegisterWeakCallback(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
        },
        DeferTraceToMutatorThreadIfConcurrent:
            ConcurrentUnifiedHeapMarkingVisitor::DeferTraceToMutatorThreadIfConcurrent,
        IsConcurrent: ConcurrentUnifiedHeapMarkingVisitor::IsConcurrent,
        Visit: |p0, p1, p2| unsafe {
            UnifiedHeapMarkingVisitorBase::Visit_void_ptr(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
        },
        VisitWeak: |p0, p1, p2, p3, p4| unsafe {
            UnifiedHeapMarkingVisitorBase::VisitWeak(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3, p4)
        },
        VisitEphemeron: |p0, p1, p2, p3| unsafe {
            UnifiedHeapMarkingVisitorBase::VisitEphemeron(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3)
        },
        VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
            UnifiedHeapMarkingVisitorBase::VisitWeakContainer(
                p0 as *mut UnifiedHeapMarkingVisitorBase,
                p1,
                p2,
                p3,
                p4,
                p5,
            )
        },
        HandleMovableReference: |p0, p1| unsafe {
            UnifiedHeapMarkingVisitorBase::HandleMovableReference(p0 as *mut UnifiedHeapMarkingVisitorBase, p1)
        },
        VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
            UnifiedHeapMarkingVisitorBase::VisitMultipleUncompressedMember(
                p0 as *mut UnifiedHeapMarkingVisitorBase,
                p1,
                p2,
                p3,
            )
        },
        VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
            UnifiedHeapMarkingVisitorBase::VisitMultipleCompressedMember(
                p0 as *mut UnifiedHeapMarkingVisitorBase,
                p1,
                p2,
                p3,
            )
        },
        Visit_2: |p0, p1| unsafe { UnifiedHeapMarkingVisitorBase::Visit(p0 as *mut UnifiedHeapMarkingVisitorBase, p1) },
    },
},));

impl ConcurrentUnifiedHeapMarkingVisitor {
    #[inline]
    pub unsafe fn IsConcurrent(this: *const Self) -> bool { true }
}
