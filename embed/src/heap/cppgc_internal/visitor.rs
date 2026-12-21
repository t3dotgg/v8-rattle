// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/visitor.cc, src/heap/cppgc-internal/visitor.h
// What libv8.so has in another form than src/heap/cppgc_internal/visitor.rs, or alone.

use super::*;
use crate::include::cppgc::visitor::VisitorVtable;

impl VisitorBase {
    #[inline]
    pub unsafe fn trace_raw_for_testing<T: Copy>(visitor: Ptr<Visitor>, t: Ptr<T>)
    where
        Visitor: TraceImpl<T>,
    {
        <Visitor as TraceImpl<T>>::trace_impl(&visitor, t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorBaseVtable {
    pub destroy: unsafe extern "C" fn(*mut VisitorBase),
    pub delete: unsafe extern "C" fn(*mut VisitorBase),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut VisitorBase,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut VisitorBase,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const VisitorBase) -> bool,
    pub visit: unsafe extern "C" fn(*mut VisitorBase, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut VisitorBase,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut VisitorBase, *const rt::c_void, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut VisitorBase,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut VisitorBase, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut VisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut VisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
}

unsafe extern "C" fn visitor_base_vtable_destroy(p0: *mut VisitorBase) { (*p0).destroy() }

unsafe extern "C" fn visitor_base_vtable_delete(p0: *mut VisitorBase) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn visitor_base_vtable_register_weak_callback(
    p0: *mut VisitorBase,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn visitor_base_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut VisitorBase,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn visitor_base_vtable_is_concurrent(p0: *const VisitorBase) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn visitor_base_vtable_visit(p0: *mut VisitorBase, p1: *const rt::c_void, p2: rt::Words<u64, u64>) {
    Ptr::new(p0 as *mut Visitor).visit(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn visitor_base_vtable_visit_weak(
    p0: *mut VisitorBase,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn visitor_base_vtable_visit_ephemeron(
    p0: *mut VisitorBase,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn visitor_base_vtable_visit_weak_container(
    p0: *mut VisitorBase,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).visit_weak_container(
        Ptr::new(p1),
        rt::same_bytes(p2),
        rt::same_bytes(p3),
        p4,
        Ptr::new(p5),
    )
}

unsafe extern "C" fn visitor_base_vtable_handle_movable_reference(p0: *mut VisitorBase, p1: *mut Ptr<rt::c_void>) {
    Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn visitor_base_vtable_visit_multiple_uncompressed_member(
    p0: *mut VisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn visitor_base_vtable_visit_multiple_compressed_member(
    p0: *mut VisitorBase,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

pub static VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<VisitorBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorBaseVtable {
        destroy: visitor_base_vtable_destroy,
        delete: visitor_base_vtable_delete,
        register_weak_callback: visitor_base_vtable_register_weak_callback,
        defer_trace_to_mutator_thread_if_concurrent: visitor_base_vtable_defer_trace_to_mutator_thread_if_concurrent,
        is_concurrent: visitor_base_vtable_is_concurrent,
        visit: visitor_base_vtable_visit,
        visit_weak: visitor_base_vtable_visit_weak,
        visit_ephemeron: visitor_base_vtable_visit_ephemeron,
        visit_weak_container: visitor_base_vtable_visit_weak_container,
        handle_movable_reference: visitor_base_vtable_handle_movable_reference,
        visit_multiple_uncompressed_member: visitor_base_vtable_visit_multiple_uncompressed_member,
        visit_multiple_compressed_member: visitor_base_vtable_visit_multiple_compressed_member,
    },
},));

pub trait TraceImpl<T>: Sized {
    unsafe fn trace_impl(&self, t: Ptr<T>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorBaseVtable {
    pub destroy: unsafe extern "C" fn(*mut RootVisitorBase),
    pub delete: unsafe extern "C" fn(*mut RootVisitorBase),
    pub visit_root: unsafe extern "C" fn(*mut RootVisitorBase, *const rt::c_void, rt::Words<u64, u64>, u64),
    pub visit_weak_root: unsafe extern "C" fn(
        *mut RootVisitorBase,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        u64,
    ),
}

unsafe extern "C" fn root_visitor_base_vtable_destroy(p0: *mut RootVisitorBase) { (*p0).destroy() }

unsafe extern "C" fn root_visitor_base_vtable_delete(p0: *mut RootVisitorBase) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn root_visitor_base_vtable_visit_root(
    p0: *mut RootVisitorBase,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: u64,
) {
    Ptr::new(p0 as *mut RootVisitor).visit_root(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn root_visitor_base_vtable_visit_weak_root(
    p0: *mut RootVisitorBase,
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

pub static ROOT_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<RootVisitorBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RootVisitorBaseVtable {
        destroy: root_visitor_base_vtable_destroy,
        delete: root_visitor_base_vtable_delete,
        visit_root: root_visitor_base_vtable_visit_root,
        visit_weak_root: root_visitor_base_vtable_visit_weak_root,
    },
},));

impl ConservativeTracingVisitor {
    pub unsafe fn visit_fully_constructed_conservatively(&self, header: Ptr<HeapObjectHeader>) {
        ((*self.visitor.cast::<Ptr<VisitorVtable>>()).visit)(
            self.visitor.raw(),
            header.object_start().raw() as *const rt::c_void,
            rt::same_bytes(TraceDescriptor {
                base_object_payload: header.object_start().cast(),
                callback: GlobalGCInfoTable::gc_info_from_index(
                    header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(),
                )
                .trace,
            }),
        );
    }
}
