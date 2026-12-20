// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/unified-heap-marking-visitor.cc, src/heap/cppgc-js/unified-heap-marking-visitor.h
// What libv8.so has in another form than src/heap/cppgc_js/unified_heap_marking_visitor.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnifiedHeapMarkingVisitorBaseVtable {
    pub destroy: unsafe extern "C" fn(*mut UnifiedHeapMarkingVisitorBase),
    pub delete: unsafe extern "C" fn(*mut UnifiedHeapMarkingVisitorBase),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const UnifiedHeapMarkingVisitorBase) -> bool,
    pub visit: unsafe extern "C" fn(*mut UnifiedHeapMarkingVisitorBase, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut UnifiedHeapMarkingVisitorBase, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut UnifiedHeapMarkingVisitorBase, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut UnifiedHeapMarkingVisitorBase, *const TracedReferenceBase),
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_destroy(p0: *mut UnifiedHeapMarkingVisitorBase) {
    UnifiedHeapMarkingVisitorBase::destroy(p0)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_delete(p0: *mut UnifiedHeapMarkingVisitorBase) {
    UnifiedHeapMarkingVisitorBase::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_register_weak_callback(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::register_weak_callback(p0, p1, p2)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_is_concurrent(
    p0: *const UnifiedHeapMarkingVisitorBase,
) -> bool {
    Visitor::is_concurrent(p0 as *const Visitor)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
) {
    UnifiedHeapMarkingVisitorBase::visit_void(p0, p1, p2)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_weak(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::visit_weak(p0, p1, p2, p3, p4)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_ephemeron(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: TraceDescriptor,
) {
    UnifiedHeapMarkingVisitorBase::visit_ephemeron(p0, p1, p2, p3)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_weak_container(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: TraceDescriptor,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::visit_weak_container(p0, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_handle_movable_reference(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *mut *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::handle_movable_reference(p0, p1)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_multiple_uncompressed_member(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    UnifiedHeapMarkingVisitorBase::visit_multiple_uncompressed_member(p0, p1, p2, p3)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_multiple_compressed_member(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    UnifiedHeapMarkingVisitorBase::visit_multiple_compressed_member(p0, p1, p2, p3)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_2(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const TracedReferenceBase,
) {
    UnifiedHeapMarkingVisitorBase::visit(p0, p1)
}

pub static UNIFIED_HEAP_MARKING_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<UnifiedHeapMarkingVisitorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: UnifiedHeapMarkingVisitorBaseVtable {
            destroy: unified_heap_marking_visitor_base_vtable_destroy,
            delete: unified_heap_marking_visitor_base_vtable_delete,
            register_weak_callback: unified_heap_marking_visitor_base_vtable_register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent:
                unified_heap_marking_visitor_base_vtable_defer_trace_to_mutator_thread_if_concurrent,
            is_concurrent: unified_heap_marking_visitor_base_vtable_is_concurrent,
            visit: unified_heap_marking_visitor_base_vtable_visit,
            visit_weak: unified_heap_marking_visitor_base_vtable_visit_weak,
            visit_ephemeron: unified_heap_marking_visitor_base_vtable_visit_ephemeron,
            visit_weak_container: unified_heap_marking_visitor_base_vtable_visit_weak_container,
            handle_movable_reference: unified_heap_marking_visitor_base_vtable_handle_movable_reference,
            visit_multiple_uncompressed_member:
                unified_heap_marking_visitor_base_vtable_visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: unified_heap_marking_visitor_base_vtable_visit_multiple_compressed_member,
            visit_2: unified_heap_marking_visitor_base_vtable_visit_2,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorUnifiedHeapMarkingVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut MutatorUnifiedHeapMarkingVisitor),
    pub delete: unsafe extern "C" fn(*mut MutatorUnifiedHeapMarkingVisitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const MutatorUnifiedHeapMarkingVisitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut MutatorUnifiedHeapMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        *const rt::c_void,
        TraceDescriptor,
    ),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut MutatorUnifiedHeapMarkingVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut MutatorUnifiedHeapMarkingVisitor, *const TracedReferenceBase),
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_destroy(p0: *mut MutatorUnifiedHeapMarkingVisitor) {
    MutatorUnifiedHeapMarkingVisitor::destroy(p0)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_delete(p0: *mut MutatorUnifiedHeapMarkingVisitor) {
    MutatorUnifiedHeapMarkingVisitor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_register_weak_callback(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::register_weak_callback(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_is_concurrent(
    p0: *const MutatorUnifiedHeapMarkingVisitor,
) -> bool {
    Visitor::is_concurrent(p0 as *const Visitor)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
) {
    UnifiedHeapMarkingVisitorBase::visit_void(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_weak(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::visit_weak(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3, p4)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_ephemeron(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: TraceDescriptor,
) {
    UnifiedHeapMarkingVisitorBase::visit_ephemeron(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_weak_container(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: TraceDescriptor,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::visit_weak_container(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_handle_movable_reference(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *mut *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::handle_movable_reference(p0 as *mut UnifiedHeapMarkingVisitorBase, p1)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    UnifiedHeapMarkingVisitorBase::visit_multiple_uncompressed_member(
        p0 as *mut UnifiedHeapMarkingVisitorBase,
        p1,
        p2,
        p3,
    )
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    UnifiedHeapMarkingVisitorBase::visit_multiple_compressed_member(
        p0 as *mut UnifiedHeapMarkingVisitorBase,
        p1,
        p2,
        p3,
    )
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_2(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const TracedReferenceBase,
) {
    UnifiedHeapMarkingVisitorBase::visit(p0 as *mut UnifiedHeapMarkingVisitorBase, p1)
}

pub static MUTATOR_UNIFIED_HEAP_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<MutatorUnifiedHeapMarkingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MutatorUnifiedHeapMarkingVisitorVtable {
        destroy: mutator_unified_heap_marking_visitor_vtable_destroy,
        delete: mutator_unified_heap_marking_visitor_vtable_delete,
        register_weak_callback: mutator_unified_heap_marking_visitor_vtable_register_weak_callback,
        defer_trace_to_mutator_thread_if_concurrent:
            mutator_unified_heap_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
        is_concurrent: mutator_unified_heap_marking_visitor_vtable_is_concurrent,
        visit: mutator_unified_heap_marking_visitor_vtable_visit,
        visit_weak: mutator_unified_heap_marking_visitor_vtable_visit_weak,
        visit_ephemeron: mutator_unified_heap_marking_visitor_vtable_visit_ephemeron,
        visit_weak_container: mutator_unified_heap_marking_visitor_vtable_visit_weak_container,
        handle_movable_reference: mutator_unified_heap_marking_visitor_vtable_handle_movable_reference,
        visit_multiple_uncompressed_member:
            mutator_unified_heap_marking_visitor_vtable_visit_multiple_uncompressed_member,
        visit_multiple_compressed_member: mutator_unified_heap_marking_visitor_vtable_visit_multiple_compressed_member,
        visit_2: mutator_unified_heap_marking_visitor_vtable_visit_2,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentUnifiedHeapMarkingVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut ConcurrentUnifiedHeapMarkingVisitor),
    pub delete: unsafe extern "C" fn(*mut ConcurrentUnifiedHeapMarkingVisitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const ConcurrentUnifiedHeapMarkingVisitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        *const rt::c_void,
        TraceDescriptor,
    ),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference:
        unsafe extern "C" fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const TracedReferenceBase),
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_destroy(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
) {
    ConcurrentUnifiedHeapMarkingVisitor::destroy(p0)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_delete(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
) {
    ConcurrentUnifiedHeapMarkingVisitor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_register_weak_callback(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::register_weak_callback(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    ConcurrentUnifiedHeapMarkingVisitor::defer_trace_to_mutator_thread_if_concurrent(p0, p1, p2, p3)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_is_concurrent(
    p0: *const ConcurrentUnifiedHeapMarkingVisitor,
) -> bool {
    ConcurrentUnifiedHeapMarkingVisitor::is_concurrent(p0)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
) {
    UnifiedHeapMarkingVisitorBase::visit_void(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_weak(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::visit_weak(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3, p4)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_ephemeron(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: TraceDescriptor,
) {
    UnifiedHeapMarkingVisitorBase::visit_ephemeron(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_weak_container(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: TraceDescriptor,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::visit_weak_container(p0 as *mut UnifiedHeapMarkingVisitorBase, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_handle_movable_reference(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *mut *const rt::c_void,
) {
    UnifiedHeapMarkingVisitorBase::handle_movable_reference(p0 as *mut UnifiedHeapMarkingVisitorBase, p1)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    UnifiedHeapMarkingVisitorBase::visit_multiple_uncompressed_member(
        p0 as *mut UnifiedHeapMarkingVisitorBase,
        p1,
        p2,
        p3,
    )
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    UnifiedHeapMarkingVisitorBase::visit_multiple_compressed_member(
        p0 as *mut UnifiedHeapMarkingVisitorBase,
        p1,
        p2,
        p3,
    )
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_2(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const TracedReferenceBase,
) {
    UnifiedHeapMarkingVisitorBase::visit(p0 as *mut UnifiedHeapMarkingVisitorBase, p1)
}

pub static CONCURRENT_UNIFIED_HEAP_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConcurrentUnifiedHeapMarkingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ConcurrentUnifiedHeapMarkingVisitorVtable {
        destroy: concurrent_unified_heap_marking_visitor_vtable_destroy,
        delete: concurrent_unified_heap_marking_visitor_vtable_delete,
        register_weak_callback: concurrent_unified_heap_marking_visitor_vtable_register_weak_callback,
        defer_trace_to_mutator_thread_if_concurrent:
            concurrent_unified_heap_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
        is_concurrent: concurrent_unified_heap_marking_visitor_vtable_is_concurrent,
        visit: concurrent_unified_heap_marking_visitor_vtable_visit,
        visit_weak: concurrent_unified_heap_marking_visitor_vtable_visit_weak,
        visit_ephemeron: concurrent_unified_heap_marking_visitor_vtable_visit_ephemeron,
        visit_weak_container: concurrent_unified_heap_marking_visitor_vtable_visit_weak_container,
        handle_movable_reference: concurrent_unified_heap_marking_visitor_vtable_handle_movable_reference,
        visit_multiple_uncompressed_member:
            concurrent_unified_heap_marking_visitor_vtable_visit_multiple_uncompressed_member,
        visit_multiple_compressed_member:
            concurrent_unified_heap_marking_visitor_vtable_visit_multiple_compressed_member,
        visit_2: concurrent_unified_heap_marking_visitor_vtable_visit_2,
    },
},));

impl UnifiedHeapMarkingVisitorBase {
    pub unsafe fn visit_multiple_uncompressed_member(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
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

    pub unsafe fn visit_multiple_compressed_member(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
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

    pub unsafe fn visit_weak(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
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

    pub unsafe fn visit_weak_container(
        this: *mut Self,
        self_: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
        BasicMarkingState::process_weak_container((*this).marking_state, self_, weak_desc, callback, data);
    }

    pub unsafe fn register_weak_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        BasicMarkingState::register_weak_custom_callback((*this).marking_state, callback, object);
    }
}

impl ConcurrentUnifiedHeapMarkingVisitor {
    pub unsafe fn defer_trace_to_mutator_thread_if_concurrent(
        this: *mut Self,
        parameter: *const rt::c_void,
        callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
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
