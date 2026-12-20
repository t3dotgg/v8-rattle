// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-visitor.cc, src/heap/cppgc-internal/marking-visitor.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{SIZEOF_COMPRESSED_MEMBER, SIZE_OF_UNCOMPRESSED_MEMBER};
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::ConstructWithIsolateGroup;
use crate::lib::string_view::string_view;
use crate::src::base::synchronization_point_support::synchronization_point_test_only;
use crate::src::heap::base::stack::{StackVisitor, StackVisitorVtable};
use crate::src::heap::base::worklist::WorklistLocal;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::marking_state::{
    BasicMarkingState, ConcurrentMarkingState, MarkingStateBase, MutatorMarkingState,
};
use crate::src::heap::cppgc_internal::marking_worklists::ConcurrentMarkingBailoutItem;
use crate::src::heap::cppgc_internal::remembered_set::OldToNewRememberedSet;
use crate::src::heap::cppgc_internal::visitor::{ConservativeTracingVisitor, RootVisitorBase, VisitorBase};
use rt::offset_of;
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MarkingVisitorBase {
    pub base: VisitorBase,
    pub marking_state: *mut BasicMarkingState,
}

impl MarkingVisitorBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VisitorBase::destroy(this as *mut VisitorBase); }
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
    pub handle_movable_reference: unsafe fn(*mut MarkingVisitorBase, *mut *const rt::c_void),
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
            destroy: MarkingVisitorBase::destroy,
            delete: |p0| unsafe {
                MarkingVisitorBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: MarkingVisitorBase::register_weak_callback,
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
            visit: MarkingVisitorBase::visit,
            visit_weak: MarkingVisitorBase::visit_weak,
            visit_ephemeron: MarkingVisitorBase::visit_ephemeron,
            visit_weak_container: MarkingVisitorBase::visit_weak_container,
            handle_movable_reference: MarkingVisitorBase::handle_movable_reference,
            visit_multiple_uncompressed_member: MarkingVisitorBase::visit_multiple_uncompressed_member,
            visit_multiple_compressed_member: MarkingVisitorBase::visit_multiple_compressed_member,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MutatorMarkingVisitor {
    pub base: MarkingVisitorBase,
}

impl MutatorMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorBase::destroy(this as *mut MarkingVisitorBase); }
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
    pub handle_movable_reference: unsafe fn(*mut MutatorMarkingVisitor, *mut *const rt::c_void),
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
            destroy: MutatorMarkingVisitor::destroy,
            delete: |p0| unsafe {
                MutatorMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                MarkingVisitorBase::register_weak_callback(p0 as *mut MarkingVisitorBase, p1, p2)
            },
            defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
                Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
            },
            is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
            visit: |p0, p1, p2| unsafe { MarkingVisitorBase::visit(p0 as *mut MarkingVisitorBase, p1, p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe {
                MarkingVisitorBase::visit_weak(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4)
            },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_ephemeron(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                MarkingVisitorBase::visit_weak_container(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4, p5)
            },
            handle_movable_reference: |p0, p1| unsafe {
                MarkingVisitorBase::handle_movable_reference(p0 as *mut MarkingVisitorBase, p1)
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_multiple_uncompressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_multiple_compressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingVisitor {
    pub base: MarkingVisitorBase,
}

impl ConcurrentMarkingVisitor {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ConcurrentMarkingVisitorVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MarkingVisitorBase::destroy(this as *mut MarkingVisitorBase); }

    #[inline]
    pub unsafe fn is_concurrent(this: *const Self) -> bool { true }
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
    pub handle_movable_reference: unsafe fn(*mut ConcurrentMarkingVisitor, *mut *const rt::c_void),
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
            destroy: ConcurrentMarkingVisitor::destroy,
            delete: |p0| unsafe {
                ConcurrentMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            register_weak_callback: |p0, p1, p2| unsafe {
                MarkingVisitorBase::register_weak_callback(p0 as *mut MarkingVisitorBase, p1, p2)
            },
            defer_trace_to_mutator_thread_if_concurrent:
                ConcurrentMarkingVisitor::defer_trace_to_mutator_thread_if_concurrent,
            is_concurrent: ConcurrentMarkingVisitor::is_concurrent,
            visit: |p0, p1, p2| unsafe { MarkingVisitorBase::visit(p0 as *mut MarkingVisitorBase, p1, p2) },
            visit_weak: |p0, p1, p2, p3, p4| unsafe {
                MarkingVisitorBase::visit_weak(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4)
            },
            visit_ephemeron: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_ephemeron(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
                MarkingVisitorBase::visit_weak_container(p0 as *mut MarkingVisitorBase, p1, p2, p3, p4, p5)
            },
            handle_movable_reference: |p0, p1| unsafe {
                MarkingVisitorBase::handle_movable_reference(p0 as *mut MarkingVisitorBase, p1)
            },
            visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_multiple_uncompressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
            visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
                MarkingVisitorBase::visit_multiple_compressed_member(p0 as *mut MarkingVisitorBase, p1, p2, p3)
            },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(ConcurrentMarkingVisitor as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootMarkingVisitor {
    pub base: RootVisitorBase,
    pub mutator_marking_state: *mut MutatorMarkingState,
}

impl RootMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitorBase::destroy(this as *mut RootVisitorBase); }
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
            destroy: RootMarkingVisitor::destroy,
            delete: |p0| unsafe {
                RootMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            visit_root: |p0, p1, p2, p3| unsafe { RootMarkingVisitor::visit_root(p0, p1, p2, rt::same_bytes(p3)) },
            visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
                RootMarkingVisitor::visit_weak_root(p0, p1, p2, p3, p4, rt::same_bytes(p5))
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeMarkingVisitor {
    pub base_conservative_tracing_visitor: ConservativeTracingVisitor,
    pub base_stack_visitor: StackVisitor,
    pub marking_state: *mut MutatorMarkingState,
}

impl ConservativeMarkingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        StackVisitor::destroy(&raw mut (*this).base_stack_visitor);
        ConservativeTracingVisitor::destroy(this as *mut ConservativeTracingVisitor);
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
            destroy: ConservativeMarkingVisitor::destroy,
            delete: |p0| unsafe {
                ConservativeMarkingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            trace_conservatively_if_needed: |p0, p1| unsafe {
                ConservativeTracingVisitor::trace_conservatively_if_needed(p0 as *mut ConservativeTracingVisitor, p1)
            },
            visit_fully_constructed_conservatively: ConservativeMarkingVisitor::visit_fully_constructed_conservatively,
            visit_in_construction_conservatively: ConservativeMarkingVisitor::visit_in_construction_conservatively,
            visit_pointer: ConservativeMarkingVisitor::visit_pointer,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ConservativeMarkingVisitor, base_stack_visitor) as isize),
        type_info: ptr::null(),
        slots: StackVisitorVtable {
            destroy: |p0| unsafe {
                ConservativeMarkingVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor))
                        as *mut ConservativeMarkingVisitor,
                )
            },
            delete: |p0| unsafe {
                ConservativeMarkingVisitor::destroy(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor))
                        as *mut ConservativeMarkingVisitor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor)) as *mut rt::c_void
                );
            },
            visit_pointer: |p0, p1| unsafe {
                ConservativeMarkingVisitor::visit_pointer(
                    (p0 as *mut u8).sub(offset_of!(ConservativeMarkingVisitor, base_stack_visitor))
                        as *mut ConservativeMarkingVisitor,
                    p1,
                )
            },
        },
    },
));

impl MarkingVisitorBase {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, marking_state: *mut BasicMarkingState) {
        *(this as *mut VisitorBase) = VisitorBase::new();
        (*this).base.base.vptr = rt::table!(MARKING_VISITOR_BASE_VTABLE);
        (*this).marking_state = marking_state;
    }

    pub unsafe fn visit(this: *mut Self, object: *const rt::c_void, desc: TraceDescriptor) {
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
        object: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
        BasicMarkingState::process_weak_container((*this).marking_state, object, weak_desc, callback, data);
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
}

impl ConservativeMarkingVisitor {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        marking_state: *mut MutatorMarkingState,
        visitor: *mut Visitor,
    ) {
        ConservativeTracingVisitor::construct(
            this as *mut ConservativeTracingVisitor,
            heap,
            HeapBase::page_backend_mut(heap),
            visitor,
        );
        (*this).base_stack_visitor = StackVisitor::new();
        (*this).base_conservative_tracing_visitor.vptr = rt::table!(CONSERVATIVE_MARKING_VISITOR_VTABLE);
        (*this).base_stack_visitor.vptr = rt::table!(CONSERVATIVE_MARKING_VISITOR_VTABLE, 1);
        (*this).marking_state = marking_state;
    }

    pub unsafe fn visit_fully_constructed_conservatively(this: *mut Self, header: *mut HeapObjectHeader) {
        if !HeapObjectHeader::is_marked::<{ AccessMode::Atomic as u8 }>(header) {
            synchronization_point_test_only!(string_view::of(
                c"ConservativeMarkingVisitor::VisitFullyConstructedConservatively"
            ));
            ConservativeTracingVisitor::visit_fully_constructed_conservatively(
                this as *mut ConservativeTracingVisitor,
                header,
            );
        }
        // `is_marked_weak_container` contains a lock which synchronizes with the
        // concurrent marker.
        if MutatorMarkingState::is_marked_weak_container((*this).marking_state, header) {
            MutatorMarkingState::re_trace_marked_weak_container(
                (*this).marking_state,
                (*this).base_conservative_tracing_visitor.visitor,
                header,
            );
        }
    }

    pub unsafe fn visit_in_construction_conservatively(
        this: *mut Self,
        header: *mut HeapObjectHeader,
        callback: Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ) {
        rt::dcheck!(!MutatorMarkingState::is_marked_weak_container((*this).marking_state, header));
        // In construction objects found through conservative can be marked if they
        // hold a reference to themselves.
        if !MutatorMarkingState::mark_no_push((*this).marking_state, header) {
            return;
        }
        BasicMarkingState::account_marked_bytes((*this).marking_state as *mut BasicMarkingState, header);
        // An in-construction object can add a reference to a young object that may
        // miss the write-barrier on an initializing store. Remember object in the
        // root-set to be retraced on the next GC.
        if HeapBase::generational_gc_supported((*this).base_conservative_tracing_visitor.heap) {
            OldToNewRememberedSet::add_in_construction_object_to_be_retraced(
                HeapBase::remembered_set((*this).base_conservative_tracing_visitor.heap),
                header,
            );
        }
        rt::known(callback)(this as *mut ConservativeTracingVisitor, header);
    }
}

impl MutatorMarkingVisitor {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, marking_state: *mut MutatorMarkingState) {
        MarkingVisitorBase::construct(this as *mut MarkingVisitorBase, heap, marking_state as *mut BasicMarkingState);
        *(this as *mut *const rt::Table) = rt::table!(MUTATOR_MARKING_VISITOR_VTABLE);
    }
}

impl RootMarkingVisitor {
    pub unsafe fn construct(this: *mut Self, marking_state: *mut MutatorMarkingState) {
        *(this as *mut RootVisitorBase) = RootVisitorBase::new();
        (*this).base.base.vptr = rt::table!(ROOT_MARKING_VISITOR_VTABLE);
        (*this).mutator_marking_state = marking_state;
    }

    pub unsafe fn visit_root(this: *mut Self, object: *const rt::c_void, desc: TraceDescriptor, p3: SourceLocation) {
        MarkingStateBase::mark_and_push_void((*this).mutator_marking_state as *mut MarkingStateBase, object, desc);
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_weak_root(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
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
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase, marking_state: *mut ConcurrentMarkingState) {
        MarkingVisitorBase::construct(this as *mut MarkingVisitorBase, heap, marking_state as *mut BasicMarkingState);
        *(this as *mut *const rt::Table) = rt::table!(CONCURRENT_MARKING_VISITOR_VTABLE);
    }
}

rt::forward!(ConcurrentMarkingVisitor as ConstructWithIsolateGroup<HeapBase, *mut ConcurrentMarkingState>: construct(this: *mut Self, heap: *mut HeapBase, marking_state: *mut ConcurrentMarkingState) = Self::construct);

impl ConservativeMarkingVisitor {
    pub unsafe fn visit_pointer(this: *mut Self, address: *const rt::c_void) {
        ConservativeTracingVisitor::dyn_trace_conservatively_if_needed(
            this as *mut ConservativeTracingVisitor,
            address,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ConcurrentMarkingVisitor {
    pub unsafe fn defer_trace_to_mutator_thread_if_concurrent(
        this: *mut Self,
        parameter: *const rt::c_void,
        callback: Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        WorklistLocal::push(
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
#[path = "../../../embed/src/heap/cppgc_internal/marking_visitor.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
