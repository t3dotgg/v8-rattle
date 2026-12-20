// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/visitor.cc, src/heap/cppgc-internal/visitor.h

use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, TraceDescriptor, TraceTraitImpl};
use crate::include::cppgc::visitor::{RootVisitor, Visitor, VisitorKey, VisitorVtable};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorFactory {
    pub _empty: u8,
}

impl VisitorFactory {
    #[inline]
    pub unsafe fn create_key() -> VisitorKey { rt::zeroed!(VisitorKey) }
}

/// Base visitor that is allowed to create a public cppgc::Visitor object and
/// use its internals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorBase {
    pub base: Visitor,
}

impl VisitorBase {
    #[inline]
    pub unsafe fn trace_raw_for_testing<T: Copy>(visitor: *mut Visitor, t: *const T)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        Visitor::trace_impl::<T>(visitor, t);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Visitor::new(VisitorFactory::create_key()) };
        this.base.vptr = &raw const VISITOR_BASE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Visitor::destroy(this as *mut Visitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorBaseVtable {
    pub destroy: unsafe fn(*mut VisitorBase),
    pub delete: unsafe fn(*mut VisitorBase),
    pub register_weak_callback:
        unsafe fn(*mut VisitorBase, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe fn(
        *mut VisitorBase,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe fn(*const VisitorBase) -> bool,
    pub visit: unsafe fn(*mut VisitorBase, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut VisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut VisitorBase, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut VisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut VisitorBase, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member:
        unsafe fn(*mut VisitorBase, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub visit_multiple_compressed_member:
        unsafe fn(*mut VisitorBase, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
}

pub static VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<VisitorBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorBaseVtable {
        destroy: VisitorBase::destroy,
        delete: |p0| unsafe {
            VisitorBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        register_weak_callback: |p0, p1, p2| unsafe { Visitor::register_weak_callback(p0 as *mut Visitor, p1, p2) },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Visitor::defer_trace_to_mutator_thread_if_concurrent(p0 as *mut Visitor, p1, p2, p3)
        },
        is_concurrent: |p0| unsafe { Visitor::is_concurrent(p0 as *const Visitor) },
        visit: |p0, p1, p2| unsafe { Visitor::visit(p0 as *mut Visitor, p1, p2) },
        visit_weak: |p0, p1, p2, p3, p4| unsafe { Visitor::visit_weak(p0 as *mut Visitor, p1, p2, p3, p4) },
        visit_ephemeron: |p0, p1, p2, p3| unsafe { Visitor::visit_ephemeron(p0 as *mut Visitor, p1, p2, p3) },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            Visitor::visit_weak_container(p0 as *mut Visitor, p1, p2, p3, p4, p5)
        },
        handle_movable_reference: |p0, p1| unsafe { Visitor::handle_movable_reference(p0 as *mut Visitor, p1) },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Visitor::visit_multiple_uncompressed_member(p0 as *mut Visitor, p1, p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Visitor::visit_multiple_compressed_member(p0 as *mut Visitor, p1, p2, p3)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorBase {
    pub base: RootVisitor,
}

impl RootVisitorBase {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(VisitorFactory::create_key()) };
        this.base.vptr = &raw const ROOT_VISITOR_BASE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RootVisitor::destroy(this as *mut RootVisitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorBaseVtable {
    pub destroy: unsafe fn(*mut RootVisitorBase),
    pub delete: unsafe fn(*mut RootVisitorBase),
    pub visit_root: unsafe fn(*mut RootVisitorBase, *const rt::c_void, TraceDescriptor, usize),
    pub visit_weak_root: unsafe fn(
        *mut RootVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

pub static ROOT_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<RootVisitorBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootVisitorBaseVtable {
        destroy: RootVisitorBase::destroy,
        delete: |p0| unsafe {
            RootVisitorBase::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root: |p0, p1, p2, p3| unsafe {
            RootVisitor::visit_root(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
        },
        visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
            RootVisitor::visit_weak_root(p0 as *mut RootVisitor, p1, p2, p3, p4, rt::same_bytes(p5))
        },
    },
},));

/// Regular visitor that additionally allows for conservative tracing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitor {
    pub vptr: *const rt::Table,
    pub heap: *mut HeapBase,
    pub page_backend: *mut PageBackend,
    pub visitor: *mut Visitor,
}

impl ConservativeTracingVisitor {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn visit_in_construction_conservatively(
        this: *mut Self,
        p1: *mut HeapObjectHeader,
        p2: Option<unsafe fn(*mut Self, *const HeapObjectHeader)>,
    ) {
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitorVtable {
    pub destroy: unsafe fn(*mut ConservativeTracingVisitor),
    pub delete: unsafe fn(*mut ConservativeTracingVisitor),
    pub trace_conservatively_if_needed: unsafe fn(*mut ConservativeTracingVisitor, *const rt::c_void),
    pub visit_fully_constructed_conservatively: unsafe fn(*mut ConservativeTracingVisitor, *mut HeapObjectHeader),
    pub visit_in_construction_conservatively: unsafe fn(
        *mut ConservativeTracingVisitor,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
}

pub static CONSERVATIVE_TRACING_VISITOR_VTABLE: rt::Const<(rt::VTable<ConservativeTracingVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConservativeTracingVisitorVtable {
            destroy: ConservativeTracingVisitor::destroy,
            delete: |p0| unsafe {
                ConservativeTracingVisitor::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            trace_conservatively_if_needed: ConservativeTracingVisitor::trace_conservatively_if_needed,
            visit_fully_constructed_conservatively: ConservativeTracingVisitor::visit_fully_constructed_conservatively,
            visit_in_construction_conservatively: ConservativeTracingVisitor::visit_in_construction_conservatively,
        },
    },));

impl ConservativeTracingVisitor {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut HeapBase,
        page_backend: *mut PageBackend,
        visitor: *mut Visitor,
    ) {
        (*this).vptr = &raw const CONSERVATIVE_TRACING_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap = heap;
        (*this).page_backend = page_backend;
        (*this).visitor = visitor;
    }

    pub unsafe fn trace_conservatively(this: *mut Self, header: *const HeapObjectHeader) {
        let mut object_view = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
        ObjectView::<{ AccessMode::NonAtomic as u8 }>::construct(&raw mut object_view, header);
        let word = ObjectView::<{ AccessMode::NonAtomic as u8 }>::start(&raw const object_view) as *mut usize;
        let mut i: usize = 0;
        while i < ObjectView::<{ AccessMode::NonAtomic as u8 }>::size(&raw const object_view) / size_of::<usize>() {
            'next: {
                let maybe_full_ptr = *word.add(i);
                // |object| may be uninitialized by design or just contain padding bytes.
                // Copy into a local variable that is not poisoned for conservative marking.
                // Copy into a temporary variable to maintain the original MSAN state.
                // Neither first OS page, nor first cage page contain Oilpan objects.
                if maybe_full_ptr <= SentinelPointer::SENTINEL_VALUE as usize {
                    break 'next;
                }
                CompressedPointer::visit_possible_pointers::<TraceConservativelyClosure>(
                    maybe_full_ptr as *mut rt::c_void,
                    TraceConservativelyClosure { this_: this },
                );
                // We must also trace full pointers here as the conservative tracing visitor
                // may be overridden to find pointers to other areas conservatively as well.
                // E.g., v8::TracedReference points into a different memory region and is
                // scanned conservatively when the GCed object is in construction. See
                // `UnifiedHeapConservativeMarkingVisitor::trace_conservatively_if_needed()`.
                ((**(this as *const *const ConservativeTracingVisitorVtable)).trace_conservatively_if_needed)(
                    this,
                    maybe_full_ptr as *mut rt::c_void,
                );
            }
            i += 1;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceConservativelyClosure {
    pub this_: *mut ConservativeTracingVisitor,
}

impl TraceConservativelyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_pointer: *const rt::c_void) {
        ((**((*this).this_ as *const *const ConservativeTracingVisitorVtable)).trace_conservatively_if_needed)(
            (*this).this_,
            raw_pointer,
        );
    }
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, raw_pointer: *const rt::c_void);
}

impl Call for TraceConservativelyClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, raw_pointer: *const rt::c_void) {
        TraceConservativelyClosure::call(this, raw_pointer)
    }
}

impl ConservativeTracingVisitor {
    pub unsafe fn try_trace_pointer_conservatively(this: *mut Self, address: *const u8) {
        // TODO(chromium:1056170): Add support for SIMD in stack scanning.
        if !CagedHeapBase::is_within_cage(address as *const rt::c_void) {
            return;
        }
        let page = PageBackend::lookup((*this).page_backend, address) as *const BasePage;
        if page.is_null() {
            return;
        }
        let header = BasePage::try_object_header_from_inner_address_2(page, address as *const rt::c_void)
            as *mut HeapObjectHeader;
        if header.is_null() {
            return;
        }
        Self::trace_conservatively_if_needed_heap_object_header(this, header);
    }

    pub unsafe fn trace_conservatively_if_needed(this: *mut Self, address: *const rt::c_void) {
        // Neither first OS page, nor first cage page contain Oilpan objects.
        if address as *const u8 <= SentinelPointer::SENTINEL_VALUE as usize as *const u8 {
            return;
        }
        CompressedPointer::visit_possible_pointers::<ConservativeTracingVisitorTraceConservativelyIfNeededClosure>(
            address,
            ConservativeTracingVisitorTraceConservativelyIfNeededClosure { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitorTraceConservativelyIfNeededClosure {
    pub this_: *mut ConservativeTracingVisitor,
}

impl ConservativeTracingVisitorTraceConservativelyIfNeededClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_pointer: *const rt::c_void) {
        ConservativeTracingVisitor::try_trace_pointer_conservatively((*this).this_, raw_pointer as *const u8);
    }
}

impl Call for ConservativeTracingVisitorTraceConservativelyIfNeededClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, raw_pointer: *const rt::c_void) {
        ConservativeTracingVisitorTraceConservativelyIfNeededClosure::call(this, raw_pointer)
    }
}

impl ConservativeTracingVisitor {
    pub unsafe fn trace_conservatively_if_needed_heap_object_header(this: *mut Self, header: *mut HeapObjectHeader) {
        if !HeapObjectHeader::is_in_construction::<{ AccessMode::NonAtomic as u8 }>(header) {
            ((**(this as *const *const ConservativeTracingVisitorVtable)).visit_fully_constructed_conservatively)(
                this, header,
            );
        } else {
            ((**(this as *const *const ConservativeTracingVisitorVtable)).visit_in_construction_conservatively)(
                this,
                header,
                ConservativeTracingVisitorTraceConservativelyIfNeededClosure_2::to_fn(
                    &ConservativeTracingVisitorTraceConservativelyIfNeededClosure_2 { _empty: 0 },
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitorTraceConservativelyIfNeededClosure_2 {
    pub _empty: u8,
}

impl ConservativeTracingVisitorTraceConservativelyIfNeededClosure_2 {
    #[inline]
    pub unsafe fn __invoke(v: *mut ConservativeTracingVisitor, header: *const HeapObjectHeader) {
        Self::call(std::ptr::null::<Self>(), v, header);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, v: *mut ConservativeTracingVisitor, header: *const HeapObjectHeader) {
        ConservativeTracingVisitor::trace_conservatively(v, header);
    }
}

impl ConservativeTracingVisitor {
    pub unsafe fn visit_fully_constructed_conservatively(this: *mut Self, header: *mut HeapObjectHeader) {
        ((**((*this).visitor as *const *const VisitorVtable)).visit)(
            (*this).visitor,
            HeapObjectHeader::object_start(header) as *const rt::c_void,
            TraceDescriptor {
                base_object_payload: HeapObjectHeader::object_start(header) as *const rt::c_void,
                callback: (*GlobalGCInfoTable::gc_info_from_index(HeapObjectHeader::get_gc_info_index::<
                    { AccessMode::NonAtomic as u8 },
                >(header)))
                .trace,
            },
        );
    }
}
