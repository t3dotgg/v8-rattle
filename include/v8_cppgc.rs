// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cppgc.h

use crate::include::cppgc::heap::{Heap_MarkingType, Heap_SweepingType, heap_marking_type, heap_sweeping_type};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::trace_trait::TraceDescriptor;
use crate::include::cppgc::visitor::{Visitor, Visitor_Key, Visitor_TYPE_INFO};
use crate::include::v8_traced_handle::{
    TracedReferenceBase, TracedReference_Object, TracedReference_ObjectTemplate, TracedReference_PrimitiveArray,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::src::copies::lib::__optional::optional::optional_StackStartMarker;
use crate::src::copies::lib::__vector::vector::vector_unique_ptr_CustomSpaceBase;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapCreateParams {
    pub custom_spaces: vector_unique_ptr_CustomSpaceBase,
    // *
    // Specifies which kind of marking are supported by the heap. The type may be
    // further reduced via runtime flags when attaching the heap to an Isolate.
    pub marking_support: Heap_MarkingType,
    // *
    // Specifies which kind of sweeping is supported by the heap. The type may be
    // further reduced via runtime flags when attaching the heap to an Isolate.
    pub sweeping_support: Heap_SweepingType,
    pub stack_start_marker: optional_StackStartMarker,
    // *
    // Optional allocation sampler.
    pub allocation_sampler: *mut AllocationSampler,
}

impl rt::Destroy for CppHeapCreateParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppHeapCreateParams) { CppHeapCreateParams::dtor(this) }
}

impl CppHeapCreateParams {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_unique_ptr_CustomSpaceBase::dtor(&raw mut (*this).custom_spaces); }

    #[inline]
    pub unsafe fn new(custom_spaces: *mut vector_unique_ptr_CustomSpaceBase) -> Self {
        Self {
            custom_spaces: vector_unique_ptr_CustomSpaceBase::new_vector_unique_ptr_CustomSpaceBase_ref(custom_spaces),
            marking_support: heap_marking_type::kIncrementalAndConcurrent,
            sweeping_support: heap_sweeping_type::kIncrementalAndConcurrent,
            stack_start_marker: optional_StackStartMarker::new(nullopt),
            allocation_sampler: std::ptr::null_mut::<AllocationSampler>(),
        }
    }
}

// *
// A heap for allocating managed C++ objects.
//
// Similar to v8::Isolate, the heap may only be accessed from one thread at a
// time. The heap may be used from different threads using the
// v8::Locker/v8::Unlocker APIs which is different from generic Oilpan.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap_vtable {
    pub destroy: unsafe fn(*mut CppHeap),
    pub delete: unsafe fn(*mut CppHeap),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap {
    pub vptr: *const rt::Table,
}

pub static CppHeap_VTABLE: rt::Const<(rt::VTable<CppHeap_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeap_vtable {
        destroy: CppHeap::dtor,
        delete: |p0| unsafe {
            CppHeap::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl CppHeap {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const CppHeap_VTABLE.0.0.slots as *const rt::Table } }
}

pub static JSVisitor_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(c"N2v89JSVisitorE", Visitor_TYPE_INFO.p()));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitor {
    pub base: Visitor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitor_vtable {
    pub destroy: unsafe fn(*mut JSVisitor),
    pub delete: unsafe fn(*mut JSVisitor),
    pub RegisterWeakCallback:
        unsafe fn(*mut JSVisitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub DeferTraceToMutatorThreadIfConcurrent:
        unsafe fn(*mut JSVisitor, *const rt::c_void, Option<unsafe fn(*mut Visitor, *const rt::c_void)>, usize) -> bool,
    pub IsConcurrent: unsafe fn(*const JSVisitor) -> bool,
    pub Visit: unsafe fn(*mut JSVisitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut JSVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut JSVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut JSVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut JSVisitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember:
        unsafe fn(*mut JSVisitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub VisitMultipleCompressedMember:
        unsafe fn(*mut JSVisitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub Visit_2: unsafe fn(*mut JSVisitor, *const TracedReferenceBase),
}

pub static JSVisitor_VTABLE: rt::Const<(rt::VTable<JSVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: JSVisitor_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: JSVisitor_vtable {
        destroy: JSVisitor::dtor,
        delete: |p0| unsafe {
            JSVisitor::dtor(p0);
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
        Visit_2: JSVisitor::Visit,
    },
},));

impl JSVisitor {
    #[inline]
    pub unsafe fn new(key: Visitor_Key) -> Self {
        let mut this = Self { base: Visitor::new(key) };
        this.base.vptr = &raw const JSVisitor_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Visitor::dtor(this as *mut Visitor); }

    #[inline]
    pub unsafe fn Trace(this: *mut Self, ref_: *const TracedReferenceBase) {
        if TracedReferenceBase::IsEmptyThreadSafe(ref_) {
            return;
        }
        ((**(this as *const *const JSVisitor_vtable)).Visit_2)(this, ref_);
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, ref_: *const TracedReferenceBase) {}
}

// *
// Provided as input to `CppHeap::CollectCustomSpaceStatisticsAtLastGC()`.
//
// Its method is invoked with the results of the statistic collection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceStatisticsReceiver_vtable {
    pub destroy: unsafe fn(*mut CustomSpaceStatisticsReceiver),
    pub delete: unsafe fn(*mut CustomSpaceStatisticsReceiver),
    pub AllocatedBytes: unsafe fn(*mut CustomSpaceStatisticsReceiver, usize, usize),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceStatisticsReceiver {
    pub vptr: *const rt::Table,
}

pub static CustomSpaceStatisticsReceiver_VTABLE: rt::Const<(rt::VTable<CustomSpaceStatisticsReceiver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpaceStatisticsReceiver_vtable {
            destroy: CustomSpaceStatisticsReceiver::dtor,
            delete: |p0| unsafe {
                CustomSpaceStatisticsReceiver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            AllocatedBytes: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl CustomSpaceStatisticsReceiver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const CustomSpaceStatisticsReceiver_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_TracedReference_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_TracedReference_ObjectTemplate {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait_TracedReference_PrimitiveArray {
    pub _empty: u8,
}

impl TraceTrait_TracedReference_Object {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        JSVisitor::Trace(visitor as *mut JSVisitor, &raw const (*(self_ as *const TracedReference_Object)).base.base);
    }
}

impl TraceTrait_TracedReference_ObjectTemplate {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        JSVisitor::Trace(
            visitor as *mut JSVisitor,
            &raw const (*(self_ as *const TracedReference_ObjectTemplate)).base.base,
        );
    }
}

impl TraceTrait_TracedReference_PrimitiveArray {
    #[inline]
    pub unsafe fn Trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        JSVisitor::Trace(
            visitor as *mut JSVisitor,
            &raw const (*(self_ as *const TracedReference_PrimitiveArray)).base.base,
        );
    }
}
