// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-visitor.cc, src/heap/cppgc-internal/marking-visitor.h

use std::ptr;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{SIZEOF_COMPRESSED_MEMBER, SIZE_OF_UNCOMPRESSED_MEMBER};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::string_view::string_view;
use crate::src::base::synchronization_point_support::synchronization_point_test_only;
use crate::src::heap::base::stack::{StackVisitor, StackVisitorVtable};
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marking_state::{BasicMarkingState, ConcurrentMarkingState, MutatorMarkingState};
use crate::src::heap::cppgc_internal::marking_worklists::ConcurrentMarkingBailoutItem;
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, RootVisitorBase, VisitorBase};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase {
    pub base: VisitorBase,
    pub marking_state: Ptr<BasicMarkingState>,
}

rt::derives!(MarkingVisitorBase, base: VisitorBase);

impl MarkingVisitorBase {
    #[inline]
    pub unsafe fn destroy(&self) { VisitorBase::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBaseVtable {
    pub destroy: unsafe fn(*mut MarkingVisitorBase),
    pub delete: unsafe fn(*mut MarkingVisitorBase),
    pub register_weak_callback: unsafe fn(
        *mut MarkingVisitorBase,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const MarkingVisitorBase) -> bool,
    pub visit: unsafe fn(*mut MarkingVisitorBase, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut MarkingVisitorBase, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut MarkingVisitorBase, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut MarkingVisitorBase,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

#[cfg(not(feature = "libv8.so"))]
pub static MARKING_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<MarkingVisitorBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MarkingVisitorBaseVtable {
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
            visit: |p0, p1, p2| unsafe { (*p0).visit(Ptr::new(p1), p2) },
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
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingVisitor {
    pub base: MarkingVisitorBase,
}

rt::derives!(MutatorMarkingVisitor, base: MarkingVisitorBase);

impl MutatorMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorBase::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut MutatorMarkingVisitor),
    pub delete: unsafe fn(*mut MutatorMarkingVisitor),
    pub register_weak_callback: unsafe fn(
        *mut MutatorMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const MutatorMarkingVisitor) -> bool,
    pub visit: unsafe fn(*mut MutatorMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut MutatorMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut MutatorMarkingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut MutatorMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

#[cfg(not(feature = "libv8.so"))]
pub static MUTATOR_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<MutatorMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MutatorMarkingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).register_weak_callback(p1, Ptr::new(p2))
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
            visit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut MarkingVisitorBase).visit(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
            },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).handle_movable_reference(Ptr::new(p1))
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitor {
    pub base: MarkingVisitorBase,
}

rt::derives!(ConcurrentMarkingVisitor, base: MarkingVisitorBase);

impl ConcurrentMarkingVisitor {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ConcurrentMarkingVisitorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { MarkingVisitorBase::destroy(self); }

    #[inline]
    pub unsafe fn is_concurrent(&self) -> bool { true }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut ConcurrentMarkingVisitor),
    pub delete: unsafe fn(*mut ConcurrentMarkingVisitor),
    pub register_weak_callback: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const ConcurrentMarkingVisitor) -> bool,
    pub visit: unsafe fn(*mut ConcurrentMarkingVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron:
        unsafe fn(*mut ConcurrentMarkingVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut ConcurrentMarkingVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe fn(
        *mut ConcurrentMarkingVisitor,
        *const rt::c_void,
        usize,
        Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

#[cfg(not(feature = "libv8.so"))]
pub static CONCURRENT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<ConcurrentMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConcurrentMarkingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).register_weak_callback(p1, Ptr::new(p2))
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                (*p0).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
            },
            is_concurrent: |p0| unsafe { (*p0).is_concurrent() },
            visit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut MarkingVisitorBase).visit(Ptr::new(p1), p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
            },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
            },
            handle_movable_reference: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).handle_movable_reference(Ptr::new(p1))
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                Ptr::new(p0 as *mut MarkingVisitorBase).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitor {
    pub base: RootVisitorBase,
    pub mutator_marking_state: Ptr<MutatorMarkingState>,
}

rt::derives!(RootMarkingVisitor, base: RootVisitorBase);

impl RootMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) { RootVisitorBase::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut RootMarkingVisitor),
    pub delete: unsafe fn(*mut RootMarkingVisitor),
    pub visit_root: unsafe fn(*mut RootMarkingVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub visit_weak_root: unsafe fn(
        *mut RootMarkingVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

#[cfg(not(feature = "libv8.so"))]
pub static ROOT_MARKING_VISITOR_VTABLE: rt::Const<(rt::VTable<RootMarkingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RootMarkingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            visit_root: |p0, p1, p2, p3| unsafe { (*p0).visit_root(Ptr::new(p1), p2, rt::same_bytes(p3)) },
            visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
                (*p0).visit_weak_root(Ptr::new(p1), p2, p3, Ptr::new(p4), rt::same_bytes(p5))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeMarkingVisitor {
    pub base_conservative_tracing_visitor: ConservativeTracingVisitor,
    pub base_stack_visitor: StackVisitor,
    pub marking_state: Ptr<MutatorMarkingState>,
}

rt::derives!(ConservativeMarkingVisitor, base_conservative_tracing_visitor: ConservativeTracingVisitor);

impl ConservativeMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_stack_visitor.destroy();
        ConservativeTracingVisitor::destroy(self);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeMarkingVisitorVtable {
    pub destroy: unsafe fn(*mut ConservativeMarkingVisitor),
    pub delete: unsafe fn(*mut ConservativeMarkingVisitor),
    pub trace_conservatively_if_needed: unsafe fn(*mut ConservativeMarkingVisitor, *const rt::c_void),
    pub visit_fully_constructed_conservatively: unsafe fn(*mut ConservativeMarkingVisitor, *mut HeapObjectHeader),
    pub visit_in_construction_conservatively: unsafe fn(
        *mut ConservativeMarkingVisitor,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
    pub visit_pointer: unsafe fn(*mut ConservativeMarkingVisitor, *const rt::c_void),
}

pub static CONSERVATIVE_MARKING_VISITOR_VTABLE: rt::Const<(
    rt::VTable<ConservativeMarkingVisitorVtable>,
    rt::VTable<StackVisitorVtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ConservativeMarkingVisitorVtable {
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
        offset_to_top: -(offset_of!(ConservativeMarkingVisitor, base_stack_visitor) as isize),
        type_info: ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor))
                    .cast::<ConservativeMarkingVisitor>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor))
                    .cast::<ConservativeMarkingVisitor>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor))
                        .cast::<rt::c_void>(),
                );
            },
            visit_pointer: |p0, p1| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor))
                    .cast::<ConservativeMarkingVisitor>()
                    .visit_pointer(Ptr::new(p1))
            },
        },
    },
));

impl MarkingVisitorBase {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, marking_state: Ptr<BasicMarkingState>) {
        *self.p().cast::<VisitorBase>().m() = VisitorBase::new();
        self.m().vptr = Ptr::new(rt::table!(MARKING_VISITOR_BASE_VTABLE));
        self.m().marking_state = marking_state;
    }

    pub unsafe fn visit(&self, object: Ptr<rt::c_void>, desc: TraceDescriptor) {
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
        object: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        self.marking_state.process_weak_container(object, weak_desc, callback, data);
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
}

impl ConservativeMarkingVisitor {
    pub unsafe fn construct(
        &self,
        heap: Ptr<HeapBase>,
        marking_state: Ptr<MutatorMarkingState>,
        visitor: Ptr<Visitor>,
    ) {
        ConservativeTracingVisitor::construct(self, heap, heap.page_backend_mut(), visitor);
        self.m().base_stack_visitor = StackVisitor::new();
        self.m().vptr = Ptr::new(rt::table!(CONSERVATIVE_MARKING_VISITOR_VTABLE));
        self.m().base_stack_visitor.vptr = Ptr::new(rt::table!(CONSERVATIVE_MARKING_VISITOR_VTABLE, 1));
        self.m().marking_state = marking_state;
    }

    pub unsafe fn visit_fully_constructed_conservatively(&self, header: Ptr<HeapObjectHeader>) {
        if !header.is_marked::<{ AccessMode::Atomic as u8 }>() {
            synchronization_point_test_only!(string_view::of(
                c"ConservativeMarkingVisitor::VisitFullyConstructedConservatively"
            ));
            ConservativeTracingVisitor::visit_fully_constructed_conservatively(self, header);
        }
        // `is_marked_weak_container` contains a lock which synchronizes with the
        // concurrent marker.
        if self.marking_state.is_marked_weak_container(header) {
            self.marking_state.re_trace_marked_weak_container(self.visitor, header);
        }
    }

    pub unsafe fn visit_in_construction_conservatively(
        &self,
        header: Ptr<HeapObjectHeader>,
        callback: Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ) {
        rt::dcheck!(!self.marking_state.is_marked_weak_container(header));
        // In construction objects found through conservative can be marked if they
        // hold a reference to themselves.
        if !self.marking_state.mark_no_push(header) {
            return;
        }
        self.marking_state.account_marked_bytes(header);
        // An in-construction object can add a reference to a young object that may
        // miss the write-barrier on an initializing store. Remember object in the
        // root-set to be retraced on the next GC.
        if self.heap.generational_gc_supported() {
            self.heap.remembered_set().add_in_construction_object_to_be_retraced(header);
        }
        rt::known(callback)(self.p().raw() as *mut ConservativeTracingVisitor, header.raw());
    }
}

impl MutatorMarkingVisitor {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, marking_state: Ptr<MutatorMarkingState>) {
        MarkingVisitorBase::construct(self, heap, marking_state.cast());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MUTATOR_MARKING_VISITOR_VTABLE));
    }
}

impl RootMarkingVisitor {
    pub unsafe fn construct(&self, marking_state: Ptr<MutatorMarkingState>) {
        *self.p().cast::<RootVisitorBase>().m() = RootVisitorBase::new();
        self.m().vptr = Ptr::new(rt::table!(ROOT_MARKING_VISITOR_VTABLE));
        self.m().mutator_marking_state = marking_state;
    }

    pub unsafe fn visit_root(&self, object: Ptr<rt::c_void>, desc: TraceDescriptor, p3: SourceLocation) {
        self.mutator_marking_state.mark_and_push_void(object, desc);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_weak_root(
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: Ptr<rt::c_void>,
        p5: SourceLocation,
    ) {
        self.mutator_marking_state.invoke_weak_roots_callback_if_needed(object, desc, weak_callback, weak_root);
    }
}

impl ConcurrentMarkingVisitor {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, marking_state: Ptr<ConcurrentMarkingState>) {
        MarkingVisitorBase::construct(self, heap, marking_state.cast());
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONCURRENT_MARKING_VISITOR_VTABLE));
    }
}

impl ConservativeMarkingVisitor {
    pub unsafe fn visit_pointer(&self, address: Ptr<rt::c_void>) { self.dyn_trace_conservatively_if_needed(address); }
}

#[cfg(not(feature = "libv8.so"))]
impl ConcurrentMarkingVisitor {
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
#[path = "../../../embed/src/heap/cppgc_internal/marking_visitor.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
