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
    pub visit: unsafe extern "C" fn(*mut MarkingVisitorBase, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut MarkingVisitorBase, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut MarkingVisitorBase, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

unsafe extern "C" fn marking_visitor_base_vtable_destroy(p0: *mut MarkingVisitorBase) {
    MarkingVisitorBase::destroy(p0)
}

unsafe extern "C" fn marking_visitor_base_vtable_delete(p0: *mut MarkingVisitorBase) {
    MarkingVisitorBase::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn marking_visitor_base_vtable_register_weak_callback(
    p0: *mut MarkingVisitorBase,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    MarkingVisitorBase::register_weak_callback(p0, p1, p2)
}

unsafe extern "C" fn marking_visitor_base_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
}

unsafe extern "C" fn marking_visitor_base_vtable_is_concurrent(p0: *const MarkingVisitorBase) -> bool {
    Visitor::is_concurrent(p0 as *const Visitor)
}

unsafe extern "C" fn marking_visitor_base_vtable_visit(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
) {
    MarkingVisitorBase::visit(p0, p1, p2)
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_weak(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    MarkingVisitorBase::visit_weak(p0, p1, p2, p3, p4)
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_ephemeron(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: TraceDescriptor,
) {
    MarkingVisitorBase::visit_ephemeron(p0, p1, p2, p3)
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_weak_container(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: TraceDescriptor,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    MarkingVisitorBase::visit_weak_container(p0, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn marking_visitor_base_vtable_handle_movable_reference(
    p0: *mut MarkingVisitorBase,
    p1: *mut *const rt::c_void,
) {
    MarkingVisitorBase::handle_movable_reference(p0, p1)
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_multiple_uncompressed_member(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    MarkingVisitorBase::visit_multiple_uncompressed_member(p0, p1, p2, p3)
}

unsafe extern "C" fn marking_visitor_base_vtable_visit_multiple_compressed_member(
    p0: *mut MarkingVisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    MarkingVisitorBase::visit_multiple_compressed_member(p0, p1, p2, p3)
}

pub static MARKING_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<MarkingVisitorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    pub visit: unsafe extern "C" fn(*mut MutatorMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut MutatorMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut MutatorMarkingVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

unsafe extern "C" fn mutator_marking_visitor_vtable_destroy(p0: *mut MutatorMarkingVisitor) {
    MutatorMarkingVisitor::destroy(p0)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_delete(p0: *mut MutatorMarkingVisitor) {
    MutatorMarkingVisitor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn mutator_marking_visitor_vtable_register_weak_callback(
    p0: *mut MutatorMarkingVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    MarkingVisitorBase::register_weak_callback(p0 as *mut MarkingVisitorBase, p1, p2)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_is_concurrent(p0: *const MutatorMarkingVisitor) -> bool {
    Visitor::is_concurrent(p0 as *const Visitor)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
) {
    MarkingVisitorBase::visit(p0 as *mut MarkingVisitorBase, p1, p2)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_weak(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    MarkingVisitorBase::visit_weak(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_ephemeron(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: TraceDescriptor,
) {
    MarkingVisitorBase::visit_ephemeron(p0 as *mut MarkingVisitorBase, p1, p2, p3)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_weak_container(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: TraceDescriptor,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    MarkingVisitorBase::visit_weak_container(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_handle_movable_reference(
    p0: *mut MutatorMarkingVisitor,
    p1: *mut *const rt::c_void,
) {
    MarkingVisitorBase::handle_movable_reference(p0 as *mut MarkingVisitorBase, p1)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    MarkingVisitorBase::visit_multiple_uncompressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
}

unsafe extern "C" fn mutator_marking_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut MutatorMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    MarkingVisitorBase::visit_multiple_compressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
}

pub static MUTATOR_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<MutatorMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    pub visit: unsafe extern "C" fn(*mut ConcurrentMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut ConcurrentMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut ConcurrentMarkingVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_destroy(p0: *mut ConcurrentMarkingVisitor) {
    ConcurrentMarkingVisitor::destroy(p0)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_delete(p0: *mut ConcurrentMarkingVisitor) {
    ConcurrentMarkingVisitor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_register_weak_callback(
    p0: *mut ConcurrentMarkingVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    MarkingVisitorBase::register_weak_callback(p0 as *mut MarkingVisitorBase, p1, p2)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    ConcurrentMarkingVisitor::defer_trace_to_mutator_thread_if_concurrent(p0, p1, p2, p3)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_is_concurrent(p0: *const ConcurrentMarkingVisitor) -> bool {
    ConcurrentMarkingVisitor::is_concurrent(p0)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
) {
    MarkingVisitorBase::visit(p0 as *mut MarkingVisitorBase, p1, p2)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_weak(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    MarkingVisitorBase::visit_weak(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_ephemeron(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: TraceDescriptor,
) {
    MarkingVisitorBase::visit_ephemeron(p0 as *mut MarkingVisitorBase, p1, p2, p3)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_weak_container(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: TraceDescriptor,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    MarkingVisitorBase::visit_weak_container(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_handle_movable_reference(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *mut *const rt::c_void,
) {
    MarkingVisitorBase::handle_movable_reference(p0 as *mut MarkingVisitorBase, p1)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    MarkingVisitorBase::visit_multiple_uncompressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
}

unsafe extern "C" fn concurrent_marking_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut ConcurrentMarkingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    MarkingVisitorBase::visit_multiple_compressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
}

pub static CONCURRENT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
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
    pub visit_root: unsafe extern "C" fn(*mut RootMarkingVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub visit_weak_root: unsafe extern "C" fn(
        *mut RootMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

unsafe extern "C" fn root_marking_visitor_vtable_destroy(p0: *mut RootMarkingVisitor) {
    RootMarkingVisitor::destroy(p0)
}

unsafe extern "C" fn root_marking_visitor_vtable_delete(p0: *mut RootMarkingVisitor) {
    RootMarkingVisitor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn root_marking_visitor_vtable_visit_root(
    p0: *mut RootMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: usize,
) {
    RootMarkingVisitor::visit_root(p0, p1, p2, rt::same_bytes(p3))
}

unsafe extern "C" fn root_marking_visitor_vtable_visit_weak_root(
    p0: *mut RootMarkingVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
    p5: usize,
) {
    RootMarkingVisitor::visit_weak_root(p0, p1, p2, p3, p4, rt::same_bytes(p5))
}

pub static ROOT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<RootMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RootMarkingVisitorVtable {
            destroy: root_marking_visitor_vtable_destroy,
            delete: root_marking_visitor_vtable_delete,
            visit_root: root_marking_visitor_vtable_visit_root,
            visit_weak_root: root_marking_visitor_vtable_visit_weak_root,
        },
    },));

impl MarkingVisitorBase {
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
        object: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
        BasicMarkingState::process_weak_container((*this).marking_state, object, weak_desc, callback, data);
    }

    pub unsafe fn register_weak_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        BasicMarkingState::register_weak_custom_callback((*this).marking_state, callback, object);
    }
}

impl RootMarkingVisitor {
    pub unsafe fn visit_weak_root(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: *const rt::c_void,
        p5: SourceLocation,
    ) {
        MutatorMarkingState::invoke_weak_roots_callback_if_needed(
            (*this).mutator_marking_state,
            object,
            desc,
            weak_callback,
            weak_root,
        );
    }
}

impl ConcurrentMarkingVisitor {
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
