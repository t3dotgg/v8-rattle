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
use crate::include::cppgc::visitor::{RootVisitor, Visitor, Visitor_Key, Visitor_vtable};
use crate::src::heap::cppgc_internal::gc_info_table::GlobalGCInfoTable;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::object_view::ObjectView;
use crate::src::heap::cppgc_internal::page_memory::PageBackend;

impl ConservativeTracingVisitor {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase, page_backend: *mut PageBackend, visitor: *mut Visitor) {
        (*this).vptr = &raw const ConservativeTracingVisitor_VTABLE.0.0.slots as *const rt::Table;
        (*this).heap_ = heap;
        (*this).page_backend_ = page_backend;
        (*this).visitor_ = visitor;
    }

    pub unsafe fn TraceConservatively(this: *mut Self, header: *const HeapObjectHeader) {
        let mut object_view = rt::room!(ObjectView<0>);
        ObjectView::<0>::internal_ctor_HeapObjectHeader_ref_f0515(&raw mut object_view, header);
        let word = ObjectView::<0>::Start(&raw const object_view) as *mut usize;
        let mut i: usize = 0;
        while i < ObjectView::<0>::internal_Size_const_e5911(&raw const object_view) / size_of::<usize>() {
            'next: {
                let maybe_full_ptr = *word.add(i);
                // |object| may be uninitialized by design or just contain padding bytes.
                // Copy into a local variable that is not poisoned for conservative marking.
                // Copy into a temporary variable to maintain the original MSAN state.
                // Neither first OS page, nor first cage page contain Oilpan objects.
                if maybe_full_ptr <= SentinelPointer::kSentinelValue as usize {
                    break 'next;
                }
                CompressedPointer::internal_VisitPossiblePointers_Lambda_void_ptr_Lambda_200_70bd2(
                    maybe_full_ptr as *mut rt::c_void,
                    ConservativeTracingVisitor_TraceConservatively_Lambda { this_: this },
                );
                // We must also trace full pointers here as the conservative tracing visitor
                // may be overridden to find pointers to other areas conservatively as well.
                // E.g., v8::TracedReference points into a different memory region and is
                // scanned conservatively when the GCed object is in construction. See
                // `UnifiedHeapConservativeMarkingVisitor::TraceConservativelyIfNeeded()`.
                ((**(this as *const *const ConservativeTracingVisitor_vtable)).TraceConservativelyIfNeeded)(
                    this,
                    maybe_full_ptr as *mut rt::c_void,
                );
            }
            i = i.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitor_TraceConservatively_Lambda {
    pub this_: *mut ConservativeTracingVisitor,
}

impl ConservativeTracingVisitor_TraceConservatively_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_pointer: *const rt::c_void) {
        ((**((*this).this_ as *const *const ConservativeTracingVisitor_vtable)).TraceConservativelyIfNeeded)(
            (*this).this_,
            raw_pointer,
        );
    }
}

impl ConservativeTracingVisitor {
    pub unsafe fn TryTracePointerConservatively(this: *mut Self, address: *const u8) {
        // TODO(chromium:1056170): Add support for SIMD in stack scanning.
        if !CagedHeapBase::IsWithinCage(address as *const rt::c_void) {
            return;
        }
        let page = PageBackend::Lookup((*this).page_backend_, address) as *const BasePage;
        if page.is_null() {
            return;
        }
        let header =
            BasePage::internal_TryObjectHeaderFromInnerAddress_void_ptr_const_c1d61(page, address as *const rt::c_void)
                as *mut HeapObjectHeader;
        if header.is_null() {
            return;
        }
        Self::TraceConservativelyIfNeeded_HeapObjectHeader_ref(this, header);
    }

    pub unsafe fn TraceConservativelyIfNeeded(this: *mut Self, address: *const rt::c_void) {
        // Neither first OS page, nor first cage page contain Oilpan objects.
        if address as *const u8 <= SentinelPointer::kSentinelValue as usize as *const u8 {
            return;
        }
        CompressedPointer::internal_VisitPossiblePointers_Lambda_void_ptr_Lambda_200_67e69(
            address,
            ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_104 { this_: this },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_104 {
    pub this_: *mut ConservativeTracingVisitor,
}

impl ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_104 {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_pointer: *const rt::c_void) {
        ConservativeTracingVisitor::TryTracePointerConservatively((*this).this_, raw_pointer as *const u8);
    }
}

impl ConservativeTracingVisitor {
    pub unsafe fn TraceConservativelyIfNeeded_HeapObjectHeader_ref(this: *mut Self, header: *mut HeapObjectHeader) {
        if !HeapObjectHeader::IsInConstruction_0(header) {
            ((**(this as *const *const ConservativeTracingVisitor_vtable)).VisitFullyConstructedConservatively)(
                this, header,
            );
        } else {
            ((**(this as *const *const ConservativeTracingVisitor_vtable)).VisitInConstructionConservatively)(
                this,
                header,
                ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_117::to_fn(
                    &ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_117 { _empty: 0 },
                ),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_117 {
    pub _empty: u8,
}

impl ConservativeTracingVisitor_TraceConservativelyIfNeeded_Lambda_117 {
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
        ConservativeTracingVisitor::TraceConservatively(v, header);
    }
}

impl ConservativeTracingVisitor {
    pub unsafe fn VisitFullyConstructedConservatively(this: *mut Self, header: *mut HeapObjectHeader) {
        ((**((*this).visitor_ as *const *const Visitor_vtable)).Visit)(
            (*this).visitor_,
            HeapObjectHeader::ObjectStart(header) as *const rt::c_void,
            TraceDescriptor {
                base_object_payload: HeapObjectHeader::ObjectStart(header) as *const rt::c_void,
                callback: (*GlobalGCInfoTable::GCInfoFromIndex(HeapObjectHeader::GetGCInfoIndex_0(header))).trace,
            },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorFactory {
    pub _empty: u8,
}

impl VisitorFactory {
    #[inline]
    pub unsafe fn CreateKey() -> Visitor_Key { rt::zeroed!(Visitor_Key) }
}

/// Base visitor that is allowed to create a public cppgc::Visitor object and
/// use its internals.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorBase {
    pub base: Visitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorBase_vtable {
    pub destroy: unsafe fn(*mut VisitorBase),
    pub delete: unsafe fn(*mut VisitorBase),
    pub RegisterWeakCallback:
        unsafe fn(*mut VisitorBase, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub DeferTraceToMutatorThreadIfConcurrent: unsafe fn(
        *mut VisitorBase,
        *const rt::c_void,
        Option<unsafe fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub IsConcurrent: unsafe fn(*const VisitorBase) -> bool,
    pub Visit: unsafe fn(*mut VisitorBase, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut VisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut VisitorBase, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut VisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut VisitorBase, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember:
        unsafe fn(*mut VisitorBase, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub VisitMultipleCompressedMember:
        unsafe fn(*mut VisitorBase, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
}

pub static VisitorBase_VTABLE: rt::Const<(rt::VTable<VisitorBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorBase_vtable {
        destroy: VisitorBase::dtor,
        delete: |p0| unsafe {
            VisitorBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RegisterWeakCallback: |p0, p1, p2| unsafe { Visitor::RegisterWeakCallback(p0 as *mut Visitor, p1, p2) },
        DeferTraceToMutatorThreadIfConcurrent: |p0, p1, p2, p3| unsafe {
            Visitor::DeferTraceToMutatorThreadIfConcurrent(p0 as *mut Visitor, p1, p2, p3)
        },
        IsConcurrent: |p0| unsafe { Visitor::IsConcurrent(p0 as *const Visitor) },
        Visit: |p0, p1, p2| unsafe { Visitor::Visit(p0 as *mut Visitor, p1, p2) },
        VisitWeak: |p0, p1, p2, p3, p4| unsafe { Visitor::VisitWeak(p0 as *mut Visitor, p1, p2, p3, p4) },
        VisitEphemeron: |p0, p1, p2, p3| unsafe { Visitor::VisitEphemeron(p0 as *mut Visitor, p1, p2, p3) },
        VisitWeakContainer: |p0, p1, p2, p3, p4, p5| unsafe {
            Visitor::VisitWeakContainer(p0 as *mut Visitor, p1, p2, p3, p4, p5)
        },
        HandleMovableReference: |p0, p1| unsafe { Visitor::HandleMovableReference(p0 as *mut Visitor, p1) },
        VisitMultipleUncompressedMember: |p0, p1, p2, p3| unsafe {
            Visitor::VisitMultipleUncompressedMember(p0 as *mut Visitor, p1, p2, p3)
        },
        VisitMultipleCompressedMember: |p0, p1, p2, p3| unsafe {
            Visitor::VisitMultipleCompressedMember(p0 as *mut Visitor, p1, p2, p3)
        },
    },
},));

impl VisitorBase {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Visitor::new(VisitorFactory::CreateKey()) };
        this.base.vptr = &raw const VisitorBase_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Visitor::dtor(this as *mut Visitor); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorBase {
    pub base: RootVisitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorBase_vtable {
    pub destroy: unsafe fn(*mut RootVisitorBase),
    pub delete: unsafe fn(*mut RootVisitorBase),
    pub VisitRoot: unsafe fn(*mut RootVisitorBase, *const rt::c_void, TraceDescriptor, usize),
    pub VisitWeakRoot: unsafe fn(
        *mut RootVisitorBase,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

pub static RootVisitorBase_VTABLE: rt::Const<(rt::VTable<RootVisitorBase_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootVisitorBase_vtable {
        destroy: RootVisitorBase::dtor,
        delete: |p0| unsafe {
            RootVisitorBase::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRoot: |p0, p1, p2, p3| unsafe {
            RootVisitor::VisitRoot(p0 as *mut RootVisitor, p1, p2, rt::same_bytes(p3))
        },
        VisitWeakRoot: |p0, p1, p2, p3, p4, p5| unsafe {
            RootVisitor::VisitWeakRoot(p0 as *mut RootVisitor, p1, p2, p3, p4, rt::same_bytes(p5))
        },
    },
},));

impl RootVisitorBase {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: RootVisitor::new(VisitorFactory::CreateKey()) };
        this.base.vptr = &raw const RootVisitorBase_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RootVisitor::dtor(this as *mut RootVisitor); }
}

/// Regular visitor that additionally allows for conservative tracing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitor_vtable {
    pub destroy: unsafe fn(*mut ConservativeTracingVisitor),
    pub delete: unsafe fn(*mut ConservativeTracingVisitor),
    pub TraceConservativelyIfNeeded: unsafe fn(*mut ConservativeTracingVisitor, *const rt::c_void),
    pub VisitFullyConstructedConservatively: unsafe fn(*mut ConservativeTracingVisitor, *mut HeapObjectHeader),
    pub VisitInConstructionConservatively: unsafe fn(
        *mut ConservativeTracingVisitor,
        *mut HeapObjectHeader,
        Option<unsafe fn(*mut ConservativeTracingVisitor, *const HeapObjectHeader)>,
    ),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConservativeTracingVisitor {
    pub vptr: *const rt::Table,
    pub heap_: *mut HeapBase,
    pub page_backend_: *mut PageBackend,
    pub visitor_: *mut Visitor,
}

pub static ConservativeTracingVisitor_VTABLE: rt::Const<(rt::VTable<ConservativeTracingVisitor_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ConservativeTracingVisitor_vtable {
            destroy: ConservativeTracingVisitor::dtor,
            delete: |p0| unsafe {
                ConservativeTracingVisitor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            TraceConservativelyIfNeeded: ConservativeTracingVisitor::TraceConservativelyIfNeeded,
            VisitFullyConstructedConservatively: ConservativeTracingVisitor::VisitFullyConstructedConservatively,
            VisitInConstructionConservatively: ConservativeTracingVisitor::VisitInConstructionConservatively,
        },
    },));

impl ConservativeTracingVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn VisitInConstructionConservatively(
        this: *mut Self,
        p1: *mut HeapObjectHeader,
        p2: Option<unsafe fn(*mut Self, *const HeapObjectHeader)>,
    ) {
    }
}
