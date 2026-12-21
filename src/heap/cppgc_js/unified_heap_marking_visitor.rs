// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-visitor.cc, src/heap/cppgc-js/unified-heap-marking-visitor.h

use std::ptr;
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
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_config::CollectionType;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marking_state::{BasicMarkingState, ConcurrentMarkingState, MutatorMarkingState};
use crate::src::heap::cppgc_internal::marking_worklists::ConcurrentMarkingBailoutItem;
use crate::src::heap::cppgc_internal::visitor::VisitorFactory;
use crate::src::heap::cppgc_js::unified_heap_marking_state::UnifiedHeapMarkingState;
use crate::src::heap::heap::Heap;
use crate::src::heap::marking_worklist::{MarkingWorklists, MarkingWorklistsLocal};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingVisitorBase {
    pub base: JSVisitor,
    pub marking_state: Ptr<BasicMarkingState>,
    pub unified_heap_marking_state: Ptr<UnifiedHeapMarkingState>,
}

rt::derives!(UnifiedHeapMarkingVisitorBase, base: JSVisitor);

impl UnifiedHeapMarkingVisitorBase {
    #[inline]
    pub unsafe fn destroy(&self) { JSVisitor::destroy(self); }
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
    pub handle_movable_reference: unsafe fn(*mut UnifiedHeapMarkingVisitorBase, *mut Ptr<rt::c_void>),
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
        type_info: ptr::null(),
        slots: UnifiedHeapMarkingVisitorBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe { (*p0).register_weak_callback(p1, Ptr::new(p2)) },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
            visit: |p0, p1, p2| unsafe { (*p0).visit_void(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe { (*p0).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4)) },
            visit_ephemeron: |p0, p1, p2, p3| unsafe { (*p0).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3) },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe { (*p0).handle_movable_reference(Ptr::new(p1)) },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                (*p0).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                (*p0).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
            visit_2: |p0, p1| unsafe { (*p0).visit(Ptr::new(p1)) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorUnifiedHeapMarkingVisitor {
    pub base: UnifiedHeapMarkingVisitorBase,
}

rt::derives!(MutatorUnifiedHeapMarkingVisitor, base: UnifiedHeapMarkingVisitorBase);

impl MutatorUnifiedHeapMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { UnifiedHeapMarkingVisitorBase::destroy(self); }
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
    pub handle_movable_reference: unsafe fn(*mut MutatorUnifiedHeapMarkingVisitor, *mut Ptr<rt::c_void>),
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
    type_info: ptr::null(),
    slots: MutatorUnifiedHeapMarkingVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        register_weak_callback: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).register_weak_callback(p1, Ptr::new(p2))
        },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
        },
        is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
        visit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_void(Ptr::new(p1), p2) },
        visit_weak: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
        },
        visit_ephemeron: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
        },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_weak_container(
                Ptr::new(p1),
                p2,
                p3,
                p4,
                Ptr::new(p5),
            )
        },
        handle_movable_reference: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).handle_movable_reference(Ptr::new(p1))
        },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
        },
        visit_2: |p0, p1| unsafe { Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit(Ptr::new(p1)) },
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

rt::derives!(ConcurrentUnifiedHeapMarkingVisitor, base: UnifiedHeapMarkingVisitorBase);

impl ConcurrentUnifiedHeapMarkingVisitor {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<ConcurrentUnifiedHeapMarkingVisitorVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn is_concurrent(&self) -> bool { true }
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
    pub handle_movable_reference: unsafe fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *mut Ptr<rt::c_void>),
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
    type_info: ptr::null(),
    slots: ConcurrentUnifiedHeapMarkingVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        register_weak_callback: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).register_weak_callback(p1, Ptr::new(p2))
        },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            (*p0).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
        },
        is_concurrent: |p0| unsafe { (*p0).is_concurrent() },
        visit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_void(Ptr::new(p1), p2) },
        visit_weak: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
        },
        visit_ephemeron: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
        },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_weak_container(
                Ptr::new(p1),
                p2,
                p3,
                p4,
                Ptr::new(p5),
            )
        },
        handle_movable_reference: |p0, p1| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).handle_movable_reference(Ptr::new(p1))
        },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
        },
        visit_2: |p0, p1| unsafe { Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit(Ptr::new(p1)) },
    },
},));

pub unsafe fn get_v8_marking_worklists(
    heap: Ptr<Heap>,
    collection_type: CollectionType,
) -> unique_ptr<MarkingWorklistsLocal, default_delete<MarkingWorklistsLocal>> {
    if heap.is_null() {
        return unique_ptr::new();
    }
    let worklist: Ptr<MarkingWorklists> = if matches!(collection_type, CollectionType::Major) {
        heap.mark_compact_collector().marking_worklists()
    } else {
        heap.minor_mark_sweep_collector().marking_worklists()
    };
    make_unique_with_args_marking_worklists_local(worklist)
}

impl UnifiedHeapMarkingVisitorBase {
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        marking_state: Ptr<BasicMarkingState>,
        unified_heap_marking_state: Ptr<UnifiedHeapMarkingState>,
    ) {
        *self.p().cast::<JSVisitor>().m() = JSVisitor::new(VisitorFactory::create_key());
        self.m().vptr = Ptr::new(rt::table!(UNIFIED_HEAP_MARKING_VISITOR_BASE_VTABLE));
        self.m().marking_state = marking_state;
        self.m().unified_heap_marking_state = unified_heap_marking_state;
    }

    /// C++ handling.
    pub unsafe fn visit_void(&self, object: Ptr<rt::c_void>, desc: TraceDescriptor) {
        self.marking_state.mark_and_push_void(object, desc);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_multiple_uncompressed_member(
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        let mut it = start.cast::<i8>();
        let end = it.add(len.wrapping_mul(SIZE_OF_UNCOMPRESSED_MEMBER));
        while it < end {
            'next: {
                let current = it.cast::<RawPointer>();
                let object = current.load_atomic();
                if object.is_null() {
                    break 'next;
                }
                self.marking_state.mark_and_push_void(object, rt::known(get_trace_descriptor)(object.raw()));
            }
            it = it.add(SIZE_OF_UNCOMPRESSED_MEMBER);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_multiple_compressed_member(
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        let mut it = start.cast::<i8>();
        let end = it.add(len.wrapping_mul(SIZEOF_COMPRESSED_MEMBER));
        while it < end {
            'next: {
                let current = it.cast::<CompressedPointer>();
                let object = current.load_atomic();
                if object.is_null() {
                    break 'next;
                }
                self.marking_state.mark_and_push_void(object, rt::known(get_trace_descriptor)(object.raw()));
            }
            it = it.add(SIZEOF_COMPRESSED_MEMBER);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_weak(
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: Ptr<rt::c_void>,
    ) {
        self.marking_state.register_weak_reference_if_needed(object, desc, weak_callback, weak_member);
    }

    pub unsafe fn visit_ephemeron(&self, key: Ptr<rt::c_void>, value: Ptr<rt::c_void>, value_desc: TraceDescriptor) {
        self.marking_state.process_ephemeron(key, value, value_desc, self.base.base.p());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_weak_container(
        &self,
        self_: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.marking_state.process_weak_container(self_, weak_desc, callback, data);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn register_weak_callback(
        &self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        object: Ptr<rt::c_void>,
    ) {
        self.marking_state.register_weak_custom_callback(callback, object);
    }

    pub unsafe fn handle_movable_reference(&self, slot: Ptr<Ptr<rt::c_void>>) {
        self.marking_state.register_movable_reference(slot);
    }

    /// JS handling.
    pub unsafe fn visit(&self, ref_: Ptr<TracedReferenceBase>) { self.unified_heap_marking_state.mark_and_push(ref_); }
}

impl MutatorUnifiedHeapMarkingVisitor {
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        marking_state: Ptr<MutatorMarkingState>,
        unified_heap_marking_state: Ptr<UnifiedHeapMarkingState>,
    ) {
        UnifiedHeapMarkingVisitorBase::construct(self, heap, marking_state.cast(), unified_heap_marking_state);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MUTATOR_UNIFIED_HEAP_MARKING_VISITOR_VTABLE));
    }
}

impl ConcurrentUnifiedHeapMarkingVisitor {
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        v8_heap: Ptr<Heap>,
        marking_state: Ptr<ConcurrentMarkingState>,
        collection_type: CollectionType,
    ) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_UNIFIED_HEAP_MARKING_VISITOR_VTABLE));
        UnifiedHeapMarkingVisitorBase::construct(
            self,
            heap,
            marking_state.cast(),
            self.concurrent_unified_heap_marking_state.p(),
        );
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_UNIFIED_HEAP_MARKING_VISITOR_VTABLE));
        self.m().local_marking_worklist = get_v8_marking_worklists(v8_heap, collection_type);
        self.concurrent_unified_heap_marking_state.construct(
            v8_heap,
            self.local_marking_worklist.get(),
            collection_type,
        );
        self.m().current_isolate_scope = OptionalSetCurrentIsolateScope::new();
        // For testing there also exist configurations with stand-alone CppHeap's that
        // are not yet attached to an Isolate.
        if !v8_heap.is_null() {
            self.current_isolate_scope
                .emplace_with_arg_2::<Ptr<Isolate>, Ptr<Isolate>>(Ptr::to(&mut v8_heap.isolate()));
        }
    }

    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_UNIFIED_HEAP_MARKING_VISITOR_VTABLE));
        if self.local_marking_worklist.to_bool() {
            self.local_marking_worklist.publish();
        }
        self.current_isolate_scope.destroy();
        self.local_marking_worklist.destroy::<(), (), (), ()>();
        UnifiedHeapMarkingVisitorBase::destroy(self);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn defer_trace_to_mutator_thread_if_concurrent(
        &self,
        parameter: Ptr<rt::c_void>,
        callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        self.marking_state.concurrent_marking_bailout_worklist().push(ConcurrentMarkingBailoutItem {
            parameter,
            callback,
            bailedout_size: deferred_size,
        });
        self.marking_state
            .cast::<ConcurrentMarkingState>()
            .account_deferred_marked_bytes(BasePage::from_payload_mut(parameter), deferred_size);
        true
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_js/unified_heap_marking_visitor.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
