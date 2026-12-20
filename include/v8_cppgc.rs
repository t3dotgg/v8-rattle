// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cppgc.h

use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType, StackStartMarker};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::trace_trait::{Trace, TraceDescriptor};
use crate::include::cppgc::visitor::{Visitor, VisitorKey};
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::vector::VectorCustomSpaceBase;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapCreateParams {
    pub custom_spaces: VectorCustomSpaceBase,
    /// *
    /// Specifies which kind of marking are supported by the heap. The type may be
    /// further reduced via runtime flags when attaching the heap to an Isolate.
    pub marking_support: HeapMarkingType,
    /// *
    /// Specifies which kind of sweeping is supported by the heap. The type may be
    /// further reduced via runtime flags when attaching the heap to an Isolate.
    pub sweeping_support: HeapSweepingType,
    /// *
    /// Optional marker representing the stack start of the thread creating the
    /// heap.
    /// TODO(540324230): Remove once embedders migrate to StackStartScope.
    pub stack_start_marker: optional<StackStartMarker>,
    /// *
    /// Optional allocation sampler.
    pub allocation_sampler: *mut AllocationSampler,
}

impl CppHeapCreateParams {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorCustomSpaceBase::destroy_2(&raw mut (*this).custom_spaces); }

    #[inline]
    pub unsafe fn new(custom_spaces: *mut VectorCustomSpaceBase) -> Self {
        Self {
            custom_spaces: VectorCustomSpaceBase::new_move(custom_spaces),
            marking_support: HeapMarkingType::IncrementalAndConcurrent,
            sweeping_support: HeapSweepingType::IncrementalAndConcurrent,
            stack_start_marker: optional::<StackStartMarker>::from_nullopt_t(NULLOPT),
            allocation_sampler: std::ptr::null_mut::<AllocationSampler>(),
        }
    }
}

impl rt::Destroy for CppHeapCreateParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppHeapCreateParams) { CppHeapCreateParams::destroy(this) }
}

/// *
/// A heap for allocating managed C++ objects.
///
/// Similar to v8::Isolate, the heap may only be accessed from one thread at a
/// time. The heap may be used from different threads using the
/// v8::Locker/v8::Unlocker APIs which is different from generic Oilpan.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap {
    pub vptr: *const rt::Table,
}

impl CppHeap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const CPP_HEAP_VTABLE.0.0.slots as *const rt::Table } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapVtable {
    pub destroy: unsafe fn(*mut CppHeap),
    pub delete: unsafe fn(*mut CppHeap),
}

pub static CPP_HEAP_VTABLE: rt::Const<(rt::VTable<CppHeapVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CppHeapVtable {
        destroy: CppHeap::destroy,
        delete: |p0| unsafe {
            CppHeap::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitor {
    pub base: Visitor,
}

impl JSVisitor {
    #[inline]
    pub unsafe fn new(key: VisitorKey) -> Self {
        let mut this = Self { base: Visitor::new(key) };
        this.base.vptr = &raw const JS_VISITOR_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Visitor::destroy(this as *mut Visitor); }

    #[inline]
    pub unsafe fn trace(this: *mut Self, ref_: *const TracedReferenceBase) {
        if TracedReferenceBase::is_empty_thread_safe(ref_) {
            return;
        }
        ((**(this as *const *const JSVisitorVtable)).visit_2)(this, ref_);
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, ref_: *const TracedReferenceBase) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitorVtable {
    pub destroy: unsafe fn(*mut JSVisitor),
    pub delete: unsafe fn(*mut JSVisitor),
    pub register_weak_callback:
        unsafe fn(*mut JSVisitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub defer_trace_to_mutator_thread_if_concurrent:
        unsafe fn(*mut JSVisitor, *const rt::c_void, Option<unsafe fn(*mut Visitor, *const rt::c_void)>, usize) -> bool,
    pub is_concurrent: unsafe fn(*const JSVisitor) -> bool,
    pub visit: unsafe fn(*mut JSVisitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut JSVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut JSVisitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut JSVisitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut JSVisitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member:
        unsafe fn(*mut JSVisitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub visit_multiple_compressed_member:
        unsafe fn(*mut JSVisitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub visit_2: unsafe fn(*mut JSVisitor, *const TracedReferenceBase),
}

pub static JS_VISITOR_VTABLE: rt::Const<(rt::VTable<JSVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSVisitorVtable {
        destroy: JSVisitor::destroy,
        delete: |p0| unsafe {
            JSVisitor::destroy(p0);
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
        visit_2: JSVisitor::visit,
    },
},));

/// *
/// Provided as input to `CppHeap::collect_custom_space_statistics_at_last_gc()`.
///
/// Its method is invoked with the results of the statistic collection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceStatisticsReceiver {
    pub vptr: *const rt::Table,
}

impl CustomSpaceStatisticsReceiver {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const CUSTOM_SPACE_STATISTICS_RECEIVER_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceStatisticsReceiverVtable {
    pub destroy: unsafe fn(*mut CustomSpaceStatisticsReceiver),
    pub delete: unsafe fn(*mut CustomSpaceStatisticsReceiver),
    pub allocated_bytes: unsafe fn(*mut CustomSpaceStatisticsReceiver, usize, usize),
}

pub static CUSTOM_SPACE_STATISTICS_RECEIVER_VTABLE: rt::Const<(rt::VTable<CustomSpaceStatisticsReceiverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CustomSpaceStatisticsReceiverVtable {
            destroy: CustomSpaceStatisticsReceiver::destroy,
            delete: |p0| unsafe {
                CustomSpaceStatisticsReceiver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocated_bytes: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> TraceTrait<TracedReference<T>> {
    #[inline]
    pub unsafe fn trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        JSVisitor::trace(visitor as *mut JSVisitor, &raw const (*(self_ as *const TracedReference<T>)).base.base);
    }
}

impl<T: Copy> Trace for TraceTrait<TracedReference<T>> {
    #[inline(always)]
    unsafe fn trace(visitor: *mut Visitor, self_: *const rt::c_void) {
        TraceTrait::<TracedReference<T>>::trace(visitor, self_)
    }
}
