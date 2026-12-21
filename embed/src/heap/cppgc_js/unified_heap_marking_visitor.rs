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
    pub visit: unsafe extern "C" fn(*mut UnifiedHeapMarkingVisitorBase, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        *const rt::c_void,
        rt::Words<u64, u64>,
    ),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut UnifiedHeapMarkingVisitorBase, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut UnifiedHeapMarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut UnifiedHeapMarkingVisitorBase, *const TracedReferenceBase),
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_destroy(p0: *mut UnifiedHeapMarkingVisitorBase) {
    (*p0).destroy()
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_delete(p0: *mut UnifiedHeapMarkingVisitorBase) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_register_weak_callback(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    (*p0).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_is_concurrent(
    p0: *const UnifiedHeapMarkingVisitorBase,
) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    (*p0).visit_void(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_weak(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    (*p0).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_ephemeron(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    (*p0).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_weak_container(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    (*p0).visit_weak_container(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, Ptr::new(p5))
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_handle_movable_reference(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *mut Ptr<rt::c_void>,
) {
    (*p0).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_multiple_uncompressed_member(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    (*p0).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_multiple_compressed_member(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    (*p0).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn unified_heap_marking_visitor_base_vtable_visit_2(
    p0: *mut UnifiedHeapMarkingVisitorBase,
    p1: *const TracedReferenceBase,
) {
    (*p0).visit(Ptr::new(p1))
}

pub static UNIFIED_HEAP_MARKING_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<UnifiedHeapMarkingVisitorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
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
    pub visit: unsafe extern "C" fn(*mut MutatorUnifiedHeapMarkingVisitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        *const rt::c_void,
        rt::Words<u64, u64>,
    ),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut MutatorUnifiedHeapMarkingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut MutatorUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut MutatorUnifiedHeapMarkingVisitor, *const TracedReferenceBase),
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_destroy(p0: *mut MutatorUnifiedHeapMarkingVisitor) {
    (*p0).destroy()
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_delete(p0: *mut MutatorUnifiedHeapMarkingVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_register_weak_callback(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_is_concurrent(
    p0: *const MutatorUnifiedHeapMarkingVisitor,
) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_void(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_weak(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_ephemeron(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_weak_container(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_weak_container(
        Ptr::new(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        p4,
        Ptr::new(p5),
    )
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_handle_movable_reference(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *mut Ptr<rt::c_void>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn mutator_unified_heap_marking_visitor_vtable_visit_2(
    p0: *mut MutatorUnifiedHeapMarkingVisitor,
    p1: *const TracedReferenceBase,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit(Ptr::new(p1))
}

pub static MUTATOR_UNIFIED_HEAP_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<MutatorUnifiedHeapMarkingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
    pub visit: unsafe extern "C" fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        *const rt::c_void,
        rt::Words<u64, u64>,
    ),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut ConcurrentUnifiedHeapMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut ConcurrentUnifiedHeapMarkingVisitor, *const TracedReferenceBase),
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_destroy(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
) {
    (*p0).destroy()
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_delete(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_register_weak_callback(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    (*p0).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_is_concurrent(
    p0: *const ConcurrentUnifiedHeapMarkingVisitor,
) -> bool {
    (*p0).is_concurrent()
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_void(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_weak(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_ephemeron(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_weak_container(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_weak_container(
        Ptr::new(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        p4,
        Ptr::new(p5),
    )
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_handle_movable_reference(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *mut Ptr<rt::c_void>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn concurrent_unified_heap_marking_visitor_vtable_visit_2(
    p0: *mut ConcurrentUnifiedHeapMarkingVisitor,
    p1: *const TracedReferenceBase,
) {
    Ptr::new(p0 as *mut UnifiedHeapMarkingVisitorBase).visit(Ptr::new(p1))
}

pub static CONCURRENT_UNIFIED_HEAP_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConcurrentUnifiedHeapMarkingVisitorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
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
                self.marking_state
                    .mark_and_push_void(object, rt::same_bytes(rt::known(get_trace_descriptor)(object.raw())));
            }
            it = it.add(SIZE_OF_UNCOMPRESSED_MEMBER);
        }
    }

    pub unsafe fn visit_multiple_compressed_member(
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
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
                self.marking_state
                    .mark_and_push_void(object, rt::same_bytes(rt::known(get_trace_descriptor)(object.raw())));
            }
            it = it.add(SIZEOF_COMPRESSED_MEMBER);
        }
    }

    pub unsafe fn visit_weak(
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: Ptr<rt::c_void>,
    ) {
        self.marking_state.register_weak_reference_if_needed(object, desc, weak_callback, weak_member);
    }

    pub unsafe fn visit_weak_container(
        &self,
        self_: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.marking_state.process_weak_container(self_, weak_desc, callback, data);
    }

    pub unsafe fn register_weak_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        object: Ptr<rt::c_void>,
    ) {
        self.marking_state.register_weak_custom_callback(callback, object);
    }
}

impl ConcurrentUnifiedHeapMarkingVisitor {
    pub unsafe fn defer_trace_to_mutator_thread_if_concurrent(
        &self,
        parameter: Ptr<rt::c_void>,
        callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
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
