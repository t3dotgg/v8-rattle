// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-visitor.cc, src/heap/cppgc-js/unified-heap-marking-visitor.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{SIZEOF_COMPRESSED_MEMBER, SIZE_OF_UNCOMPRESSED_MEMBER};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_cppgc::JSVisitor;
use crate::include::v8_traced_handle::TracedReferenceBase;
use crate::lib::memory::{default_delete, make_unique_with_args_marking_worklists_local, unique_ptr};
use crate::lib::optional::OptionalSetCurrentIsolateScope;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, ConcurrentMarkingState, MarkingStateBase, MutatorMarkingState,
};
use crate::src::heap::cppgc_internal::marking_worklists::ConcurrentMarkingBailoutItem;
use crate::src::heap::cppgc_internal::visitor::VisitorFactory;
use crate::src::heap::cppgc_js::unified_heap_marking_state::UnifiedHeapMarkingState;
use crate::src::heap::heap::Heap;
use crate::src::heap::mark_compact::MarkCompactCollector;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use crate::src::heap::minor_mark_sweep::MinorMarkSweepCollector;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingVisitorBase {
    pub base: JSVisitor,
    pub marking_state: *mut BasicMarkingState,
    pub unified_heap_marking_state: *mut UnifiedHeapMarkingState,
}

impl UnifiedHeapMarkingVisitorBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { JSVisitor::destroy(this as *mut JSVisitor); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingVisitorBaseVtable {
    pub destroy: unsafe fn(*mut UnifiedHeapMarkingVisitorBase),
    pub delete: unsafe fn(*mut UnifiedHeapMarkingVisitorBase),
    pub register_weak_callback: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const UnifiedHeapMarkingVisitorBase) -> bool,
    pub visit: unsafe fn(*mut UnifiedHeapMarkingVisitorBase, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe fn(*mut UnifiedHeapMarkingVisitorBase, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut UnifiedHeapMarkingVisitorBase, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe fn(*mut UnifiedHeapMarkingVisitorBase, *const TracedReferenceBase),
}

#[cfg(not(feature = "libv8.so"))]
pub static UNIFIED_HEAP_MARKING_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<UnifiedHeapMarkingVisitorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapMarkingVisitorBaseVtable {
            destroy: UnifiedHeapMarkingVisitorBase::destroy,
            delete: |p0| unsafe {
                UnifiedHeapMarkingVisitorBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: UnifiedHeapMarkingVisitorBase::register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
            visit: UnifiedHeapMarkingVisitorBase::visit_void,
            visit_weak: UnifiedHeapMarkingVisitorBase::visit_weak,
            visit_ephemeron: UnifiedHeapMarkingVisitorBase::visit_ephemeron,
            visit_weak_container: UnifiedHeapMarkingVisitorBase::visit_weak_container,
            handle_movable_reference: UnifiedHeapMarkingVisitorBase::handle_movable_reference,
            visit_multiple_uncompressed_member: UnifiedHeapMarkingVisitorBase::visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: UnifiedHeapMarkingVisitorBase::visit_multiple_compressed_member,
            visit_2: UnifiedHeapMarkingVisitorBase::visit,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorUnifiedHeapMarkingVisitor {
    pub base: UnifiedHeapMarkingVisitorBase,
}

impl MutatorUnifiedHeapMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnifiedHeapMarkingVisitorBase::destroy(this as *mut UnifiedHeapMarkingVisitorBase);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorUnifiedHeapMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor),
    pub delete: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor),
    pub register_weak_callback: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const MutatorUnifiedHeapMarkingVisitor) -> bool,
    pub visit: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor, *const TracedReferenceBase),
}

#[cfg(not(feature = "libv8.so"))]
pub static MUTATOR_UNIFIED_HEAP_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<MutatorUnifiedHeapMarkingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MutatorUnifiedHeapMarkingVisitorVtable {
        destroy: MutatorUnifiedHeapMarkingVisitor::destroy,
        delete: |p0| unsafe {
            MutatorUnifiedHeapMarkingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        register_weak_callback: |p0, p1, p2| unsafe {
            UnifiedHeapMarkingVisitorBase::register_weak_callback(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
        },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
        },
        is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
        visit: |p0, p1, p2| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_void(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
        },
        visit_weak: |p0, p1, p2, p3, p4| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_weak(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3, p4)
        },
        visit_ephemeron: |p0, p1, p2, p3| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_ephemeron(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3)
        },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_weak_container(
                p0 as *mut UnifiedHeapMarkingVisitorBase,
                p1,
                p2,
                p3,
                p4,
                p5,
            )
        },
        handle_movable_reference: |p0, p1| unsafe {
            UnifiedHeapMarkingVisitorBase::handle_movable_reference(p0 as *mut UnifiedHeapMarkingVisitorBase, p1)
        },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_multiple_uncompressed_member(
                p0 as *mut UnifiedHeapMarkingVisitorBase,
                p1,
                p2,
                p3,
            )
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_multiple_compressed_member(
                p0 as *mut UnifiedHeapMarkingVisitorBase,
                p1,
                p2,
                p3,
            )
        },
        visit_2: |p0, p1| unsafe { UnifiedHeapMarkingVisitorBase::visit(p0 as *mut UnifiedHeapMarkingVisitorBase, p1) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentUnifiedHeapMarkingVisitor {
    pub base: UnifiedHeapMarkingVisitorBase,
    /// Visitor owns the local worklist. All remaining items are published on
    /// destruction of the visitor. This is good enough as concurrent visitation
    /// ends before computing the rest of the transitive closure on the main
    /// thread. Dynamically allocated as it is only present when the heaps are
    /// attached.
    pub local_marking_worklist: unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>,
    pub concurrent_unified_heap_marking_state: UnifiedHeapMarkingState,
    pub current_isolate_scope: OptionalSetCurrentIsolateScope,
}

impl ConcurrentUnifiedHeapMarkingVisitor {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) {
        ((**(this as *const *const ConcurrentUnifiedHeapMarkingVisitorVtable)).delete)(this)
    }

    #[inline]
    pub unsafe fn is_concurrent(this: *const Self) -> bool { true }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentUnifiedHeapMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor),
    pub delete: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor),
    pub register_weak_callback: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const ConcurrentUnifiedHeapMarkingVisitor) -> bool,
    pub visit: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const TracedReferenceBase),
}

#[cfg(not(feature = "libv8.so"))]
pub static CONCURRENT_UNIFIED_HEAP_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConcurrentUnifiedHeapMarkingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentUnifiedHeapMarkingVisitorVtable {
        destroy: ConcurrentUnifiedHeapMarkingVisitor::destroy,
        delete: |p0| unsafe {
            ConcurrentUnifiedHeapMarkingVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        register_weak_callback: |p0, p1, p2| unsafe {
            UnifiedHeapMarkingVisitorBase::register_weak_callback(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
        },
        defer_trace_to_mutator_thread_if_concurrent:
            ConcurrentUnifiedHeapMarkingVisitor::defer_trace_to_mutator_thread_if_concurrent,
        is_concurrent: ConcurrentUnifiedHeapMarkingVisitor::is_concurrent,
        visit: |p0, p1, p2| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_void(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
        },
        visit_weak: |p0, p1, p2, p3, p4| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_weak(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3, p4)
        },
        visit_ephemeron: |p0, p1, p2, p3| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_ephemeron(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3)
        },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_weak_container(
                p0 as *mut UnifiedHeapMarkingVisitorBase,
                p1,
                p2,
                p3,
                p4,
                p5,
            )
        },
        handle_movable_reference: |p0, p1| unsafe {
            UnifiedHeapMarkingVisitorBase::handle_movable_reference(p0 as *mut UnifiedHeapMarkingVisitorBase, p1)
        },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_multiple_uncompressed_member(
                p0 as *mut UnifiedHeapMarkingVisitorBase,
                p1,
                p2,
                p3,
            )
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            UnifiedHeapMarkingVisitorBase::visit_multiple_compressed_member(
                p0 as *mut UnifiedHeapMarkingVisitorBase,
                p1,
                p2,
                p3,
            )
        },
        visit_2: |p0, p1| unsafe { UnifiedHeapMarkingVisitorBase::visit(p0 as *mut UnifiedHeapMarkingVisitorBase, p1) },
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ConcurrentUnifiedHeapMarkingVisitor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

pub unsafe fn get_v8_marking_worklists(
    heap: *mut Heap,
    collection_type: CollectionType,
) -> unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>> {
    if heap.is_null() {
        return unique_ptr::new();
    }
    let worklist: *mut MarkingWorklists = if matches!(collection_type, CollectionType::Major) {
        MarkCompactCollector::marking_worklists(Heap::mark_compact_collector(heap))
    } else {
        MinorMarkSweepCollector::marking_worklists(Heap::minor_mark_sweep_collector(heap))
    };
    make_unique_with_args_marking_worklists_local(worklist)
}

impl UnifiedHeapMarkingVisitorBase {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_state: *mut BasicMarkingState,
        unified_heap_marking_state: *mut UnifiedHeapMarkingState,
    ) {
        *(this as *mut JSVisitor) = JSVisitor::new(VisitorFactory::create_key());
        (*this).base.base.vptr = rt::table!(UNIFIED_HEAP_MARKING_VISITOR_BASE_VTABLE);
        (*this).marking_state = marking_state;
        (*this).unified_heap_marking_state = unified_heap_marking_state;
    }

    /// C++ handling.
    pub unsafe fn visit_void(this: *mut Self, object: *const rt::c_void, desc: TraceDescriptor) {
        MarkingStateBase::mark_and_push_void((*this).marking_state as *mut MarkingStateBase, object, desc);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_multiple_uncompressed_member(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        let mut it = start as *const i8;
        let end = it.add(len.wrapping_mul(SIZE_OF_UNCOMPRESSED_MEMBER));
        while it < end {
            'next: {
                let current = it as *const RawPointer;
                let object = RawPointer::load_atomic(current);
                if object.is_null() {
                    break 'next;
                }
                MarkingStateBase::mark_and_push_void(
                    (*this).marking_state as *mut MarkingStateBase,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(SIZE_OF_UNCOMPRESSED_MEMBER);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_multiple_compressed_member(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        let mut it = start as *const i8;
        let end = it.add(len.wrapping_mul(SIZEOF_COMPRESSED_MEMBER));
        while it < end {
            'next: {
                let current = it as *const CompressedPointer;
                let object = CompressedPointer::load_atomic(current);
                if object.is_null() {
                    break 'next;
                }
                MarkingStateBase::mark_and_push_void(
                    (*this).marking_state as *mut MarkingStateBase,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(SIZEOF_COMPRESSED_MEMBER);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_weak(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: *const rt::c_void,
    ) {
        BasicMarkingState::register_weak_reference_if_needed(
            (*this).marking_state,
            object,
            desc,
            weak_callback,
            weak_member,
        );
    }

    pub unsafe fn visit_ephemeron(
        this: *mut Self,
        key: *const rt::c_void,
        value: *const rt::c_void,
        value_desc: TraceDescriptor,
    ) {
        BasicMarkingState::process_ephemeron((*this).marking_state, key, value, value_desc, &raw mut (*this).base.base);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_weak_container(
        this: *mut Self,
        self_: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
        BasicMarkingState::process_weak_container((*this).marking_state, self_, weak_desc, callback, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn register_weak_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        BasicMarkingState::register_weak_custom_callback((*this).marking_state, callback, object);
    }

    pub unsafe fn handle_movable_reference(this: *mut Self, slot: *mut *const rt::c_void) {
        BasicMarkingState::register_movable_reference((*this).marking_state, slot);
    }

    /// JS handling.
    pub unsafe fn visit(this: *mut Self, ref_: *const TracedReferenceBase) {
        UnifiedHeapMarkingState::mark_and_push((*this).unified_heap_marking_state, ref_);
    }
}

impl MutatorUnifiedHeapMarkingVisitor {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_state: *mut MutatorMarkingState,
        unified_heap_marking_state: *mut UnifiedHeapMarkingState,
    ) {
        UnifiedHeapMarkingVisitorBase::construct(
            this as *mut UnifiedHeapMarkingVisitorBase,
            heap,
            marking_state as *mut BasicMarkingState,
            unified_heap_marking_state,
        );
        *(this as *mut *const rt::Table) = rt::table!(MUTATOR_UNIFIED_HEAP_MARKING_VISITOR_VTABLE);
    }
}

impl ConcurrentUnifiedHeapMarkingVisitor {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        v8_heap: *mut Heap,
        marking_state: *mut ConcurrentMarkingState,
        collection_type: CollectionType,
    ) {
        *(this as *mut *const rt::Table) = rt::table!(CONCURRENT_UNIFIED_HEAP_MARKING_VISITOR_VTABLE);
        UnifiedHeapMarkingVisitorBase::construct(
            this as *mut UnifiedHeapMarkingVisitorBase,
            heap,
            marking_state as *mut BasicMarkingState,
            &raw mut (*this).concurrent_unified_heap_marking_state,
        );
        *(this as *mut *const rt::Table) = rt::table!(CONCURRENT_UNIFIED_HEAP_MARKING_VISITOR_VTABLE);
        (*this).local_marking_worklist = get_v8_marking_worklists(v8_heap, collection_type);
        UnifiedHeapMarkingState::construct(
            &raw mut (*this).concurrent_unified_heap_marking_state,
            v8_heap,
            (*this).local_marking_worklist.get(),
            collection_type,
        );
        (*this).current_isolate_scope = OptionalSetCurrentIsolateScope::new();
        // For testing there also exist configurations with stand-alone CppHeap's that
        // are not yet attached to an Isolate.
        if !v8_heap.is_null() {
            OptionalSetCurrentIsolateScope::emplace::<Isolate>(
                &raw mut (*this).current_isolate_scope,
                &mut Heap::isolate(v8_heap),
            );
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) = rt::table!(CONCURRENT_UNIFIED_HEAP_MARKING_VISITOR_VTABLE);
        if (*this).local_marking_worklist.to_bool() {
            MarkingWorklistsLocal::publish((*this).local_marking_worklist.arrow());
        }
        OptionalSetCurrentIsolateScope::destroy(&raw mut (*this).current_isolate_scope);
        unique_ptr::<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>>::destroy_2::<()>(
            &raw mut (*this).local_marking_worklist,
        );
        UnifiedHeapMarkingVisitorBase::destroy(this as *mut UnifiedHeapMarkingVisitorBase);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn defer_trace_to_mutator_thread_if_concurrent(
        this: *mut Self,
        parameter: *const rt::c_void,
        callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        WorklistLocal::<ConcurrentMarkingBailoutItem, 64>::push(
            BasicMarkingState::concurrent_marking_bailout_worklist((*this).base.marking_state),
            ConcurrentMarkingBailoutItem { parameter, callback, bailedout_size: deferred_size },
        );
        ConcurrentMarkingState::account_deferred_marked_bytes(
            (*this).base.marking_state as *mut ConcurrentMarkingState,
            BasePage::from_payload_mut(parameter as *mut rt::c_void),
            deferred_size,
        );
        true
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_js/unified_heap_marking_visitor.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
