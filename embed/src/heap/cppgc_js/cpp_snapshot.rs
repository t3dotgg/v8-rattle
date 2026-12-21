// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-js/cpp-snapshot.cc, src/heap/cppgc-js/cpp-snapshot.h
// What libv8.so has in another form than src/heap/cppgc_js/cpp_snapshot.rs, or alone.

use super::*;

impl GraphBuildingVisitor {
    #[inline]
    pub unsafe fn visit_weak(
        &self,
        p1: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        p4: Ptr<rt::c_void>,
    ) {
        self.graph_builder.add_weak_edge(
            self.parent_scope,
            HeapObjectHeader::from_object(desc.base_object_payload),
            self.edge_name.to_basic_string_view(),
        );
    }

    #[inline]
    pub unsafe fn visit_weak_container(
        &self,
        p1: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        p3: TraceDescriptor,
        p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        p5: Ptr<rt::c_void>,
    ) {
        let container_header = HeapObjectHeader::from_object(strong_desc.base_object_payload);
        // Add an edge from the object holding the weak container to the weak
        // container itself.
        self.graph_builder.add_edge(self.parent_scope, container_header, self.edge_name.to_basic_string_view());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut GraphBuildingVisitor),
    pub delete: unsafe extern "C" fn(*mut GraphBuildingVisitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut GraphBuildingVisitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const GraphBuildingVisitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut GraphBuildingVisitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut GraphBuildingVisitor, *const rt::c_void, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut GraphBuildingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut GraphBuildingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut GraphBuildingVisitor, *const TracedReferenceBase),
}

unsafe extern "C" fn graph_building_visitor_vtable_destroy(p0: *mut GraphBuildingVisitor) { (*p0).destroy() }

unsafe extern "C" fn graph_building_visitor_vtable_delete(p0: *mut GraphBuildingVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn graph_building_visitor_vtable_register_weak_callback(
    p0: *mut GraphBuildingVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn graph_building_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut GraphBuildingVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn graph_building_visitor_vtable_is_concurrent(p0: *const GraphBuildingVisitor) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn graph_building_visitor_vtable_visit(
    p0: *mut GraphBuildingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    (*p0).visit_void(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn graph_building_visitor_vtable_visit_weak(
    p0: *mut GraphBuildingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    (*p0).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn graph_building_visitor_vtable_visit_ephemeron(
    p0: *mut GraphBuildingVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    (*p0).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn graph_building_visitor_vtable_visit_weak_container(
    p0: *mut GraphBuildingVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    (*p0).visit_weak_container(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, Ptr::new(p5))
}

unsafe extern "C" fn graph_building_visitor_vtable_handle_movable_reference(
    p0: *mut GraphBuildingVisitor,
    p1: *mut Ptr<rt::c_void>,
) {
    Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn graph_building_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut GraphBuildingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn graph_building_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut GraphBuildingVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn graph_building_visitor_vtable_visit_2(
    p0: *mut GraphBuildingVisitor,
    p1: *const TracedReferenceBase,
) {
    (*p0).visit(Ptr::new(p1))
}

pub static GRAPH_BUILDING_VISITOR_VTABLE: rt::Const<(rt::VTable<GraphBuildingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GraphBuildingVisitorVtable {
            destroy: graph_building_visitor_vtable_destroy,
            delete: graph_building_visitor_vtable_delete,
            register_weak_callback: graph_building_visitor_vtable_register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent:
                graph_building_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
            is_concurrent: graph_building_visitor_vtable_is_concurrent,
            visit: graph_building_visitor_vtable_visit,
            visit_weak: graph_building_visitor_vtable_visit_weak,
            visit_ephemeron: graph_building_visitor_vtable_visit_ephemeron,
            visit_weak_container: graph_building_visitor_vtable_visit_weak_container,
            handle_movable_reference: graph_building_visitor_vtable_handle_movable_reference,
            visit_multiple_uncompressed_member: graph_building_visitor_vtable_visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: graph_building_visitor_vtable_visit_multiple_compressed_member,
            visit_2: graph_building_visitor_vtable_visit_2,
        },
    },));

impl PrePassVisitor {
    #[inline]
    pub unsafe fn visit_weak_container(
        &self,
        p1: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        p5: Ptr<rt::c_void>,
    ) {
        if strong_desc.base_object_payload.is_null() {
            return;
        }
        self.graph_builder
            .record_weak_container(HeapObjectHeader::from_object(strong_desc.base_object_payload), weak_desc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrePassVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut PrePassVisitor),
    pub delete: unsafe extern "C" fn(*mut PrePassVisitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut PrePassVisitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const PrePassVisitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut PrePassVisitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut PrePassVisitor, *const rt::c_void, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut PrePassVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut PrePassVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut PrePassVisitor, *const TracedReferenceBase),
}

unsafe extern "C" fn pre_pass_visitor_vtable_destroy(p0: *mut PrePassVisitor) { (*p0).destroy() }

unsafe extern "C" fn pre_pass_visitor_vtable_delete(p0: *mut PrePassVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn pre_pass_visitor_vtable_register_weak_callback(
    p0: *mut PrePassVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn pre_pass_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut PrePassVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn pre_pass_visitor_vtable_is_concurrent(p0: *const PrePassVisitor) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn pre_pass_visitor_vtable_visit(
    p0: *mut PrePassVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut Visitor).visit(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn pre_pass_visitor_vtable_visit_weak(
    p0: *mut PrePassVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn pre_pass_visitor_vtable_visit_ephemeron(
    p0: *mut PrePassVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn pre_pass_visitor_vtable_visit_weak_container(
    p0: *mut PrePassVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    (*p0).visit_weak_container(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, Ptr::new(p5))
}

unsafe extern "C" fn pre_pass_visitor_vtable_handle_movable_reference(
    p0: *mut PrePassVisitor,
    p1: *mut Ptr<rt::c_void>,
) {
    Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn pre_pass_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut PrePassVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn pre_pass_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut PrePassVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn pre_pass_visitor_vtable_visit_2(p0: *mut PrePassVisitor, p1: *const TracedReferenceBase) {
    (*p0).visit(Ptr::new(p1))
}

pub static PRE_PASS_VISITOR_VTABLE: rt::Const<(rt::VTable<PrePassVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: PrePassVisitorVtable {
        destroy: pre_pass_visitor_vtable_destroy,
        delete: pre_pass_visitor_vtable_delete,
        register_weak_callback: pre_pass_visitor_vtable_register_weak_callback,
        defer_trace_to_mutator_thread_if_concurrent:
            pre_pass_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
        is_concurrent: pre_pass_visitor_vtable_is_concurrent,
        visit: pre_pass_visitor_vtable_visit,
        visit_weak: pre_pass_visitor_vtable_visit_weak,
        visit_ephemeron: pre_pass_visitor_vtable_visit_ephemeron,
        visit_weak_container: pre_pass_visitor_vtable_visit_weak_container,
        handle_movable_reference: pre_pass_visitor_vtable_handle_movable_reference,
        visit_multiple_uncompressed_member: pre_pass_visitor_vtable_visit_multiple_uncompressed_member,
        visit_multiple_compressed_member: pre_pass_visitor_vtable_visit_multiple_compressed_member,
        visit_2: pre_pass_visitor_vtable_visit_2,
    },
},));

impl PrePassIterator {
    #[inline]
    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        if header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        self.visitor.set_current_header(header);
        header.trace_impl_non_atomic(self.visitor.base.base.p());
        self.visitor.set_current_header(Ptr::null());
        true
    }
}

impl LiveObjectsIterator {
    #[inline]
    pub unsafe fn visit_heap_object_header(&self, header: Ptr<HeapObjectHeader>) -> bool {
        if header.is_free::<{ AccessMode::NonAtomic as u8 }>() {
            return true;
        }
        if header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>() {
            // TODO(mlippautz): Handle in-construction objects.
            return true;
        }
        let entry = self.graph_builder.get_or_create_node(header);
        let parent_scope = ParentScope::new(entry, ParentScopeType::Regular);
        rt::scoped!(
            GraphBuildingVisitor,
            object_visitor = GraphBuildingVisitor::new(self.graph_builder, parent_scope.p())
        );
        let weak_desc = self.graph_builder.get_weak_container_trace_descriptor(header);
        if !weak_desc.is_null() && !self.graph_builder.is_reachable_from_stack(header) {
            // For WeakContainers we call the weak tracing method if available.
            // WeakContainer do not need to have a callback, see
            // process_weak_container() in cppgc/marking-state.h.
            if weak_desc.callback.is_some() {
                rt::known(weak_desc.callback)(object_visitor.base.base.p().raw(), weak_desc.base_object_payload.raw());
            }
        } else {
            // For all other cases we call the regular Trace() method on that object.
            // This is the default case.
            header.trace_impl_non_atomic(object_visitor.base.base.p());
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphBuildingRootVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut GraphBuildingRootVisitor),
    pub delete: unsafe extern "C" fn(*mut GraphBuildingRootVisitor),
    pub visit_root: unsafe extern "C" fn(*mut GraphBuildingRootVisitor, *const rt::c_void, rt::Words<u64, u64>, u64),
    pub visit_weak_root: unsafe extern "C" fn(
        *mut GraphBuildingRootVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        u64,
    ),
}

unsafe extern "C" fn graph_building_root_visitor_vtable_destroy(p0: *mut GraphBuildingRootVisitor) { (*p0).destroy() }

unsafe extern "C" fn graph_building_root_visitor_vtable_delete(p0: *mut GraphBuildingRootVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn graph_building_root_visitor_vtable_visit_root(
    p0: *mut GraphBuildingRootVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: u64,
) {
    (*p0).visit_root(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn graph_building_root_visitor_vtable_visit_weak_root(
    p0: *mut GraphBuildingRootVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
    p5: u64,
) {
    Ptr::new(p0 as *mut RootVisitor).visit_weak_root(
        Ptr::new(p1),
        rt::same_bytes(p2),
        p3,
        Ptr::new(p4),
        rt::same_bytes(p5),
    )
}

pub static GRAPH_BUILDING_ROOT_VISITOR_VTABLE: rt::Const<(rt::VTable<GraphBuildingRootVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GraphBuildingRootVisitorVtable {
            destroy: graph_building_root_visitor_vtable_destroy,
            delete: graph_building_root_visitor_vtable_delete,
            visit_root: graph_building_root_visitor_vtable_visit_root,
            visit_weak_root: graph_building_root_visitor_vtable_visit_weak_root,
        },
    },));

unsafe extern "C" fn graph_building_stack_visitor_vtable_destroy(p0: *mut Visitor) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(GraphBuildingStackVisitor, base_visitor))
        .cast::<GraphBuildingStackVisitor>()
        .destroy()
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_delete(p0: *mut Visitor) {
    Ptr::new(p0 as *mut u8)
        .sub(offset_of!(GraphBuildingStackVisitor, base_visitor))
        .cast::<GraphBuildingStackVisitor>()
        .destroy();
    rt::operator_delete(
        Ptr::new(p0 as *mut u8).sub(offset_of!(GraphBuildingStackVisitor, base_visitor)).cast::<rt::c_void>(),
    );
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_register_weak_callback(
    p0: *mut Visitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    (*p0).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    (*p0).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_is_concurrent(p0: *const Visitor) -> bool {
    (*p0).is_concurrent()
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_visit(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
) {
    (*p0).visit(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_visit_weak(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    (*p0).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_visit_ephemeron(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    (*p0).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_visit_weak_container(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    (*p0).visit_weak_container(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, Ptr::new(p5))
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_handle_movable_reference(
    p0: *mut Visitor,
    p1: *mut Ptr<rt::c_void>,
) {
    (*p0).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    (*p0).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn graph_building_stack_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    (*p0).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

pub static GRAPH_BUILDING_STACK_VISITOR_VTABLE: rt::Const<(
    rt::VTable<GraphBuildingStackVisitorVtable>,
    rt::VTable<StackVisitorVtable>,
    rt::VTable<VisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GraphBuildingStackVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            trace_conservatively_if_needed: |p0, p1| unsafe {
                Ptr::new(p0 as *mut ConservativeTracingVisitor).trace_conservatively_if_needed(Ptr::new(p1))
            },
            visit_fully_constructed_conservatively: |p0, p1| unsafe {
                (*p0).visit_fully_constructed_conservatively(Ptr::new(p1))
            },
            visit_in_construction_conservatively: |p0, p1, p2| unsafe {
                (*p0).visit_in_construction_conservatively(Ptr::new(p1), p2)
            },
            visit_pointer: |p0, p1| unsafe { (*p0).visit_pointer(Ptr::new(p1)) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GraphBuildingStackVisitor, base_stack_visitor) as isize),
        type_info: ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                    .cast::<GraphBuildingStackVisitor>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                    .cast::<GraphBuildingStackVisitor>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                        .cast::<rt::c_void>(),
                );
            },
            visit_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(GraphBuildingStackVisitor, base_stack_visitor))
                    .cast::<GraphBuildingStackVisitor>()
                    .visit_pointer(Ptr::new(p1))
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(GraphBuildingStackVisitor, base_visitor) as isize),
        type_info: ptr::null(),
        slots: VisitorVtable {
            destroy: graph_building_stack_visitor_vtable_destroy,
            delete: graph_building_stack_visitor_vtable_delete,
            register_weak_callback: graph_building_stack_visitor_vtable_register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent:
                graph_building_stack_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
            is_concurrent: graph_building_stack_visitor_vtable_is_concurrent,
            visit: graph_building_stack_visitor_vtable_visit,
            visit_weak: graph_building_stack_visitor_vtable_visit_weak,
            visit_ephemeron: graph_building_stack_visitor_vtable_visit_ephemeron,
            visit_weak_container: graph_building_stack_visitor_vtable_visit_weak_container,
            handle_movable_reference: graph_building_stack_visitor_vtable_handle_movable_reference,
            visit_multiple_uncompressed_member: graph_building_stack_visitor_vtable_visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: graph_building_stack_visitor_vtable_visit_multiple_compressed_member,
        },
    },
));
