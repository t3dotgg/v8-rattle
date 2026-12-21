// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-visitor.cc, src/heap/cppgc-internal/marking-visitor.h
// What libv8.so has in another form than src/heap/cppgc_internal/marking_visitor.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBaseVtable {
    pub destroy: unsafe extern "C" fn(*mut MarkingVisitorBase),
    pub delete: unsafe extern "C" fn(*mut MarkingVisitorBase),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const MarkingVisitorBase) -> bool,
    pub visit: unsafe extern "C" fn(*mut MarkingVisitorBase, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut MarkingVisitorBase, *const rt::c_void, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut MarkingVisitorBase, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
}

unsafe extern "C" fn marking_visitor_base_vtable_destroy(p0: *mut MarkingVisitorBase) { (*p0).destroy() }

unsafe extern "C" fn marking_visitor_base_vtable_delete(p0: *mut MarkingVisitorBase) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn marking_visitor_base_vtable_register_weak_callback(
    p0: *mut MarkingVisitorBase,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    (*p0).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn marking_visitor_base_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn marking_visitor_base_vtable_is_concurrent(p0: *const MarkingVisitorBase) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn marking_visitor_base_vtable_visit(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    (*p0).visit(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_weak(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    (*p0).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_ephemeron(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    (*p0).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_weak_container(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    (*p0).visit_weak_container(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, Ptr::new(p5))
}

unsafe extern "C" fn marking_visitor_base_vtable_handle_movable_reference(
    p0: *mut MarkingVisitorBase,
    p1: *mut Ptr<rt::c_void>,
) {
    (*p0).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_multiple_uncompressed_member(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    (*p0).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_multiple_compressed_member(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    (*p0).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

pub static MARKING_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<MarkingVisitorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MarkingVisitorBaseVtable {
            destroy: marking_visitor_base_vtable_destroy,
            delete: marking_visitor_base_vtable_delete,
            register_weak_callback: marking_visitor_base_vtable_register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent:
                marking_visitor_base_vtable_defer_trace_to_mutator_thread_if_concurrent,
            is_concurrent: marking_visitor_base_vtable_is_concurrent,
            visit: marking_visitor_base_vtable_visit,
            visit_weak: marking_visitor_base_vtable_visit_weak,
            visit_ephemeron: marking_visitor_base_vtable_visit_ephemeron,
            visit_weak_container: marking_visitor_base_vtable_visit_weak_container,
            handle_movable_reference: marking_visitor_base_vtable_handle_movable_reference,
            visit_multiple_uncompressed_member: marking_visitor_base_vtable_visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: marking_visitor_base_vtable_visit_multiple_compressed_member,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut MutatorMarkingVisitor),
    pub delete: unsafe extern "C" fn(*mut MutatorMarkingVisitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const MutatorMarkingVisitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut MutatorMarkingVisitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut MutatorMarkingVisitor, *const rt::c_void, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut MutatorMarkingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
}

unsafe extern "C" fn mutator_marking_visitor_vtable_destroy(p0: *mut MutatorMarkingVisitor) { (*p0).destroy() }

unsafe extern "C" fn mutator_marking_visitor_vtable_delete(p0: *mut MutatorMarkingVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn mutator_marking_visitor_vtable_register_weak_callback(
    p0: *mut MutatorMarkingVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn mutator_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_is_concurrent(p0: *const MutatorMarkingVisitor) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_weak(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_ephemeron(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_weak_container(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak_container(
        Ptr::new(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        p4,
        Ptr::new(p5),
    )
}

unsafe extern "C" fn mutator_marking_visitor_vtable_handle_movable_reference(
    p0: *mut MutatorMarkingVisitor,
    p1: *mut Ptr<rt::c_void>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

pub static MUTATOR_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<MutatorMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MutatorMarkingVisitorVtable {
            destroy: mutator_marking_visitor_vtable_destroy,
            delete: mutator_marking_visitor_vtable_delete,
            register_weak_callback: mutator_marking_visitor_vtable_register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent:
                mutator_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
            is_concurrent: mutator_marking_visitor_vtable_is_concurrent,
            visit: mutator_marking_visitor_vtable_visit,
            visit_weak: mutator_marking_visitor_vtable_visit_weak,
            visit_ephemeron: mutator_marking_visitor_vtable_visit_ephemeron,
            visit_weak_container: mutator_marking_visitor_vtable_visit_weak_container,
            handle_movable_reference: mutator_marking_visitor_vtable_handle_movable_reference,
            visit_multiple_uncompressed_member: mutator_marking_visitor_vtable_visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: mutator_marking_visitor_vtable_visit_multiple_compressed_member,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut ConcurrentMarkingVisitor),
    pub delete: unsafe extern "C" fn(*mut ConcurrentMarkingVisitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const ConcurrentMarkingVisitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut ConcurrentMarkingVisitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut ConcurrentMarkingVisitor, *const rt::c_void, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut ConcurrentMarkingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_destroy(p0: *mut ConcurrentMarkingVisitor) { (*p0).destroy() }

unsafe extern "C" fn concurrent_marking_visitor_vtable_delete(p0: *mut ConcurrentMarkingVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_register_weak_callback(
    p0: *mut ConcurrentMarkingVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    (*p0).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_is_concurrent(p0: *const ConcurrentMarkingVisitor) -> bool {
    (*p0).is_concurrent()
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_weak(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_ephemeron(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_weak_container(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak_container(
        Ptr::new(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        p4,
        Ptr::new(p5),
    )
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_handle_movable_reference(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *mut Ptr<rt::c_void>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

pub static CONCURRENT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentMarkingVisitorVtable {
            destroy: concurrent_marking_visitor_vtable_destroy,
            delete: concurrent_marking_visitor_vtable_delete,
            register_weak_callback: concurrent_marking_visitor_vtable_register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent:
                concurrent_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
            is_concurrent: concurrent_marking_visitor_vtable_is_concurrent,
            visit: concurrent_marking_visitor_vtable_visit,
            visit_weak: concurrent_marking_visitor_vtable_visit_weak,
            visit_ephemeron: concurrent_marking_visitor_vtable_visit_ephemeron,
            visit_weak_container: concurrent_marking_visitor_vtable_visit_weak_container,
            handle_movable_reference: concurrent_marking_visitor_vtable_handle_movable_reference,
            visit_multiple_uncompressed_member: concurrent_marking_visitor_vtable_visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: concurrent_marking_visitor_vtable_visit_multiple_compressed_member,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut RootMarkingVisitor),
    pub delete: unsafe extern "C" fn(*mut RootMarkingVisitor),
    pub visit_root: unsafe extern "C" fn(*mut RootMarkingVisitor, *const rt::c_void, rt::Words<u64, u64>, u64),
    pub visit_weak_root: unsafe extern "C" fn(
        *mut RootMarkingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        u64,
    ),
}

unsafe extern "C" fn root_marking_visitor_vtable_destroy(p0: *mut RootMarkingVisitor) { (*p0).destroy() }

unsafe extern "C" fn root_marking_visitor_vtable_delete(p0: *mut RootMarkingVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn root_marking_visitor_vtable_visit_root(
    p0: *mut RootMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: u64,
) {
    (*p0).visit_root(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn root_marking_visitor_vtable_visit_weak_root(
    p0: *mut RootMarkingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
    p5: u64,
) {
    (*p0).visit_weak_root(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4), rt::same_bytes(p5))
}

pub static ROOT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<RootMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RootMarkingVisitorVtable {
            destroy: root_marking_visitor_vtable_destroy,
            delete: root_marking_visitor_vtable_delete,
            visit_root: root_marking_visitor_vtable_visit_root,
            visit_weak_root: root_marking_visitor_vtable_visit_weak_root,
        },
    },));

impl MarkingVisitorBase {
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
        object: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.marking_state.process_weak_container(object, weak_desc, callback, data);
    }

    pub unsafe fn register_weak_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        object: Ptr<rt::c_void>,
    ) {
        self.marking_state.register_weak_custom_callback(callback, object);
    }
}

impl RootMarkingVisitor {
    pub unsafe fn visit_weak_root(
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: Ptr<rt::c_void>,
        p5: SourceLocation,
    ) {
        self.mutator_marking_state.invoke_weak_roots_callback_if_needed(object, desc, weak_callback, weak_root);
    }
}

impl ConcurrentMarkingVisitor {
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
