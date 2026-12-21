// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/visitor.cc, src/heap/cppgc-internal/visitor.h

use crate::include::cppgc::internal::caged_heap::CagedHeapBase;
use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::{RootVisitor, Visitor, VisitorKey};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, TraceTraitImpl};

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

rt::derives!(VisitorBase, base: Visitor);

impl VisitorBase {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_raw_for_testing<T: Copy>(visitor: Ptr<Visitor>, t: Ptr<T>)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        visitor.trace_impl(t);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Visitor::new(VisitorFactory::create_key()) };
        this.vptr = Ptr::new(rt::table!(VISITOR_BASE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Visitor::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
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
    pub handle_movable_reference: unsafe fn(*mut VisitorBase, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member:
        unsafe fn(*mut VisitorBase, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub visit_multiple_compressed_member:
        unsafe fn(*mut VisitorBase, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
}

#[cfg(not(feature = "libv8.so"))]
pub static VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<VisitorBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        register_weak_callback: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Visitor).register_weak_callback(p1, Ptr::new(p2))
        },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
        },
        is_concurrent: |p0| unsafe { Ptr::new(p0 as *mut Visitor).is_concurrent() },
        visit: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Visitor).visit(Ptr::new(p1), p2) },
        visit_weak: |p0, p1, p2, p3, p4| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4))
        },
        visit_ephemeron: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3)
        },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
        },
        handle_movable_reference: |p0, p1| unsafe {
            Ptr::new(p0 as *mut Visitor).handle_movable_reference(Ptr::new(p1))
        },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut Visitor).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorBase {
    pub base: RootVisitor,
}

rt::derives!(RootVisitorBase, base: RootVisitor);

impl RootVisitorBase {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(VisitorFactory::create_key()) };
        this.vptr = Ptr::new(rt::table!(ROOT_VISITOR_BASE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { RootVisitor::destroy(self); }
}

#[cfg(not(feature = "libv8.so"))]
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

#[cfg(not(feature = "libv8.so"))]
pub static ROOT_VISITOR_BASE_VTABLE: rt::Const<(rt::VTable<RootVisitorBaseVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RootVisitorBaseVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root: |p0, p1, p2, p3| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_root(Ptr::new(p1), p2, rt::same_bytes(p3))
        },
        visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
            Ptr::new(p0 as *mut RootVisitor).visit_weak_root(Ptr::new(p1), p2, p3, Ptr::new(p4), rt::same_bytes(p5))
        },
    },
},));

/// Regular visitor that additionally allows for conservative tracing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitor {
    pub vptr: Ptr<rt::Table>,
    pub heap: Ptr<HeapBase>,
    pub page_backend: Ptr<PageBackend>,
    pub visitor: Ptr<Visitor>,
}

impl ConservativeTracingVisitor {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline(always)]
    pub unsafe fn dyn_trace_conservatively_if_needed(&self, p1: Ptr<rt::c_void>) {
        ((*self.p().cast::<Ptr<ConservativeTracingVisitorVtable>>()).trace_conservatively_if_needed)(
            self.p().raw(),
            p1.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_fully_constructed_conservatively(&self, p1: Ptr<HeapObjectHeader>) {
        ((*self.p().cast::<Ptr<ConservativeTracingVisitorVtable>>()).visit_fully_constructed_conservatively)(
            self.p().raw(),
            p1.raw(),
        )
    }

    #[inline(always)]
    pub unsafe fn dyn_visit_in_construction_conservatively(
        &self,
        p1: Ptr<HeapObjectHeader>,
        p2: Option<unsafe fn(*mut Self, *const HeapObjectHeader)>,
    ) {
        ((*self.p().cast::<Ptr<ConservativeTracingVisitorVtable>>()).visit_in_construction_conservatively)(
            self.p().raw(),
            p1.raw(),
            p2,
        )
    }

    #[inline]
    pub unsafe fn visit_in_construction_conservatively(
        &self,
        p1: Ptr<HeapObjectHeader>,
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
        type_info: ptr::null(),
        slots: ConservativeTracingVisitorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            trace_conservatively_if_needed: |p0, p1| unsafe { (*p0).trace_conservatively_if_needed(Ptr::new(p1)) },
            visit_fully_constructed_conservatively: |p0, p1| unsafe {
                (*p0).visit_fully_constructed_conservatively(Ptr::new(p1))
            },
            visit_in_construction_conservatively: |p0, p1, p2| unsafe {
                (*p0).visit_in_construction_conservatively(Ptr::new(p1), p2)
            },
        },
    },));

impl ConservativeTracingVisitor {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>, page_backend: Ptr<PageBackend>, visitor: Ptr<Visitor>) {
        self.m().vptr = Ptr::new(rt::table!(CONSERVATIVE_TRACING_VISITOR_VTABLE));
        self.m().heap = heap;
        self.m().page_backend = page_backend;
        self.m().visitor = visitor;
    }

    /// Conservative scanning of objects is not compatible with ASAN as we may scan
    /// over objects reading poisoned memory. One such example was added to libc++
    /// (June 2024) in the form of container annotations for short std::string.
    #[cfg_attr(sanitizer, sanitize(address = "off"))]
    pub unsafe fn trace_conservatively(&self, header: Ptr<HeapObjectHeader>) {
        let object_view = rt::room!(ObjectView<{ AccessMode::NonAtomic as u8 }>);
        object_view.construct(header);
        let word = object_view.start().cast::<usize>();
        let mut i: usize = 0;
        while i < object_view.size() / size_of::<usize>() {
            'next: {
                let maybe_full_ptr = *word.add(i);
                // |object| may be uninitialized by design or just contain padding bytes.
                // Copy into a local variable that is not poisoned for conservative marking.
                // Copy into a temporary variable to maintain the original MSAN state.
                // Neither first OS page, nor first cage page contain Oilpan objects.
                if maybe_full_ptr <= SentinelPointer::SENTINEL_VALUE as usize {
                    break 'next;
                }
                CompressedPointer::visit_possible_pointers(
                    Ptr::new(maybe_full_ptr as *mut rt::c_void),
                    move |raw_pointer: Ptr<rt::c_void>| {
                        self.dyn_trace_conservatively_if_needed(raw_pointer);
                    },
                );
                // We must also trace full pointers here as the conservative tracing visitor
                // may be overridden to find pointers to other areas conservatively as well.
                // E.g., v8::TracedReference points into a different memory region and is
                // scanned conservatively when the GCed object is in construction. See
                // `UnifiedHeapConservativeMarkingVisitor::trace_conservatively_if_needed()`.
                self.dyn_trace_conservatively_if_needed(Ptr::new(maybe_full_ptr as *mut rt::c_void));
            }
            i += 1;
        }
    }

    pub unsafe fn try_trace_pointer_conservatively(&self, address: Ptr<u8>) {
        // TODO(chromium:1056170): Add support for SIMD in stack scanning.
        if !CagedHeapBase::is_within_cage(address.cast()) {
            return;
        }
        let page = self.page_backend.lookup(address).cast::<BasePage>();
        if page.is_null() {
            return;
        }
        rt::dcheck!(self.heap == page.heap());
        let header = page.try_object_header_from_inner_address(address.cast());
        if header.is_null() {
            return;
        }
        self.trace_conservatively_if_needed_heap_object_header(header);
    }

    pub unsafe fn trace_conservatively_if_needed(&self, address: Ptr<rt::c_void>) {
        // Neither first OS page, nor first cage page contain Oilpan objects.
        if address.cast() <= Ptr::new(SentinelPointer::SENTINEL_VALUE as usize as *mut u8) {
            return;
        }
        CompressedPointer::visit_possible_pointers(address, move |raw_pointer: Ptr<rt::c_void>| {
            self.try_trace_pointer_conservatively(raw_pointer.cast());
        });
    }

    pub unsafe fn trace_conservatively_if_needed_heap_object_header(&self, header: Ptr<HeapObjectHeader>) {
        if !header.is_in_construction::<{ AccessMode::NonAtomic as u8 }>() {
            self.dyn_visit_fully_constructed_conservatively(header);
        } else {
            self.dyn_visit_in_construction_conservatively(
                header,
                Some(|v: *mut Self, header: *const HeapObjectHeader| {
                    let v = Ptr::new(v);
                    let header = Ptr::new(header);
                    v.trace_conservatively(header);
                }),
            );
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn visit_fully_constructed_conservatively(&self, header: Ptr<HeapObjectHeader>) {
        self.visitor.dyn_visit(
            header.object_start().cast(),
            TraceDescriptor {
                base_object_payload: header.object_start().cast(),
                callback: GlobalGCInfoTable::gc_info_from_index(
                    header.get_gc_info_index::<{ AccessMode::NonAtomic as u8 }>(),
                )
                .trace,
            },
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/visitor.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
