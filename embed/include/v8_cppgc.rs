// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cppgc.h
// What libv8.so has in another form than include/v8_cppgc.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapVtable {
    pub destroy: unsafe extern "C" fn(*mut CppHeap),
    pub delete: unsafe extern "C" fn(*mut CppHeap),
}

unsafe extern "C" fn cpp_heap_vtable_destroy(p0: *mut CppHeap) { (*p0).destroy() }

unsafe extern "C" fn cpp_heap_vtable_delete(p0: *mut CppHeap) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

pub static CPP_HEAP_VTABLE: rt::Const<(rt::VTable<CppHeapVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppHeapVtable { destroy: cpp_heap_vtable_destroy, delete: cpp_heap_vtable_delete },
},));

impl JSVisitor {
    #[inline]
    pub unsafe fn trace(&self, ref_: Ptr<TracedReferenceBase>) {
        if ref_.is_empty_thread_safe() {
            return;
        }
        ((*self.p().cast::<Ptr<JSVisitorVtable>>()).visit_2)(self.p().raw(), ref_.raw());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut JSVisitor),
    pub delete: unsafe extern "C" fn(*mut JSVisitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut JSVisitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut JSVisitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const JSVisitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut JSVisitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut JSVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe extern "C" fn(*mut JSVisitor, *const rt::c_void, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut JSVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut JSVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut JSVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut JSVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_2: unsafe extern "C" fn(*mut JSVisitor, *const TracedReferenceBase),
}

unsafe extern "C" fn js_visitor_vtable_destroy(p0: *mut JSVisitor) { (*p0).destroy() }

unsafe extern "C" fn js_visitor_vtable_delete(p0: *mut JSVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn js_visitor_vtable_register_weak_callback(
    p0: *mut JSVisitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn js_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut JSVisitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn js_visitor_vtable_is_concurrent(p0: *const JSVisitor) -> bool {
    Ptr::new(p0 as *mut Visitor).is_concurrent()
}

unsafe extern "C" fn js_visitor_vtable_visit(p0: *mut JSVisitor, p1: *const rt::c_void, p2: rt::Words<u64, u64>) {
    Ptr::new(p0 as *mut Visitor).visit(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn js_visitor_vtable_visit_weak(
    p0: *mut JSVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    Ptr::new(p0 as *mut Visitor).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn js_visitor_vtable_visit_ephemeron(
    p0: *mut JSVisitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn js_visitor_vtable_visit_weak_container(
    p0: *mut JSVisitor,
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

unsafe extern "C" fn js_visitor_vtable_handle_movable_reference(p0: *mut JSVisitor, p1: *mut Ptr<rt::c_void>) {
    Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn js_visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut JSVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn js_visitor_vtable_visit_multiple_compressed_member(
    p0: *mut JSVisitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn js_visitor_vtable_visit_2(p0: *mut JSVisitor, p1: *const TracedReferenceBase) {
    (*p0).visit(Ptr::new(p1))
}

pub static JS_VISITOR_VTABLE: rt::Const<(rt::VTable<JSVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSVisitorVtable {
        destroy: js_visitor_vtable_destroy,
        delete: js_visitor_vtable_delete,
        register_weak_callback: js_visitor_vtable_register_weak_callback,
        defer_trace_to_mutator_thread_if_concurrent: js_visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
        is_concurrent: js_visitor_vtable_is_concurrent,
        visit: js_visitor_vtable_visit,
        visit_weak: js_visitor_vtable_visit_weak,
        visit_ephemeron: js_visitor_vtable_visit_ephemeron,
        visit_weak_container: js_visitor_vtable_visit_weak_container,
        handle_movable_reference: js_visitor_vtable_handle_movable_reference,
        visit_multiple_uncompressed_member: js_visitor_vtable_visit_multiple_uncompressed_member,
        visit_multiple_compressed_member: js_visitor_vtable_visit_multiple_compressed_member,
        visit_2: js_visitor_vtable_visit_2,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceStatisticsReceiverVtable {
    pub destroy: unsafe extern "C" fn(*mut CustomSpaceStatisticsReceiver),
    pub delete: unsafe extern "C" fn(*mut CustomSpaceStatisticsReceiver),
    pub allocated_bytes: unsafe extern "C" fn(*mut CustomSpaceStatisticsReceiver, usize, usize),
}

unsafe extern "C" fn custom_space_statistics_receiver_vtable_destroy(p0: *mut CustomSpaceStatisticsReceiver) {
    (*p0).destroy()
}

unsafe extern "C" fn custom_space_statistics_receiver_vtable_delete(p0: *mut CustomSpaceStatisticsReceiver) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn custom_space_statistics_receiver_vtable_allocated_bytes(
    p0: *mut CustomSpaceStatisticsReceiver,
    p1: usize,
    p2: usize,
) {
    rt::pure_virtual()
}

pub static CUSTOM_SPACE_STATISTICS_RECEIVER_VTABLE: rt::Const<(rt::VTable<CustomSpaceStatisticsReceiverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CustomSpaceStatisticsReceiverVtable {
            destroy: custom_space_statistics_receiver_vtable_destroy,
            delete: custom_space_statistics_receiver_vtable_delete,
            allocated_bytes: custom_space_statistics_receiver_vtable_allocated_bytes,
        },
    },));
