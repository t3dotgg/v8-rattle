// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cppgc.h

use crate::include::cppgc::heap::{HeapMarkingType, HeapSweepingType, StackStartMarker};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::platform::AllocationSampler;
use crate::include::cppgc::visitor::{Trace, Visitor, VisitorKey};
use crate::include::v8_traced_handle::{TracedReference, TracedReferenceBase};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::vector::VectorCustomSpaceBase;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::custom_space::CustomSpaceIndex;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::trace_trait::TraceDescriptor;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapCreateParams {
    pub custom_spaces: VectorCustomSpaceBase,
    /// Specifies which kind of marking are supported by the heap. The type may be
    /// further reduced via runtime flags when attaching the heap to an Isolate.
    pub marking_support: HeapMarkingType,
    /// Specifies which kind of sweeping is supported by the heap. The type may be
    /// further reduced via runtime flags when attaching the heap to an Isolate.
    pub sweeping_support: HeapSweepingType,
    /// Optional marker representing the stack start of the thread creating the
    /// heap.
    /// TODO(540324230): Remove once embedders migrate to StackStartScope.
    pub stack_start_marker: optional_3<StackStartMarker>,
    /// Optional allocation sampler.
    pub allocation_sampler: Ptr<AllocationSampler>,
}

impl CppHeapCreateParams {
    #[inline]
    pub unsafe fn destroy(&self) { self.custom_spaces.destroy_2(); }

    #[inline]
    pub unsafe fn new(custom_spaces: Ptr<VectorCustomSpaceBase>) -> Self {
        Self {
            custom_spaces: VectorCustomSpaceBase::new_move(custom_spaces),
            marking_support: HeapMarkingType::IncrementalAndConcurrent,
            sweeping_support: HeapSweepingType::IncrementalAndConcurrent,
            stack_start_marker: optional_3::from_nullopt_t(NULLOPT),
            allocation_sampler: Ptr::null(),
        }
    }
}

impl rt::Destroy for CppHeapCreateParams {
    #[inline(always)]
    unsafe fn destroy(this: *mut CppHeapCreateParams) { CppHeapCreateParams::destroy(&*this) }
}

/// A heap for allocating managed C++ objects.
///
/// Similar to v8::Isolate, the heap may only be accessed from one thread at a
/// time. The heap may be used from different threads using the
/// v8::Locker/v8::Unlocker APIs which is different from generic Oilpan.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeap {
    pub vptr: Ptr<rt::Table>,
}

impl CppHeap {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CppHeapVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(CPP_HEAP_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapVtable {
    pub destroy: unsafe fn(*mut CppHeap),
    pub delete: unsafe fn(*mut CppHeap),
}

#[cfg(not(feature = "libv8.so"))]
pub static CPP_HEAP_VTABLE: rt::Const<(rt::VTable<CppHeapVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CppHeapVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSVisitor {
    pub base: Visitor,
}

rt::derives!(JSVisitor, base: Visitor);

impl JSVisitor {
    #[inline]
    pub unsafe fn new(key: VisitorKey) -> Self {
        let mut this = Self { base: Visitor::new(key) };
        this.vptr = Ptr::new(rt::table!(JS_VISITOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { Visitor::destroy(self); }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace(&self, ref_: Ptr<TracedReferenceBase>) {
        if ref_.is_empty_thread_safe() {
            return;
        }
        self.dyn_visit(ref_);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit(&self, ref_: Ptr<TracedReferenceBase>) {
        ((*self.p().cast::<Ptr<JSVisitorVtable>>()).visit_2)(self.p().raw(), ref_.raw())
    }

    #[inline]
    pub unsafe fn visit(&self, ref_: Ptr<TracedReferenceBase>) {}
}

#[cfg(not(feature = "libv8.so"))]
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
    pub handle_movable_reference: unsafe fn(*mut JSVisitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member:
        unsafe fn(*mut JSVisitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub visit_multiple_compressed_member:
        unsafe fn(*mut JSVisitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub visit_2: unsafe fn(*mut JSVisitor, *const TracedReferenceBase),
}

#[cfg(not(feature = "libv8.so"))]
pub static JS_VISITOR_VTABLE: rt::Const<(rt::VTable<JSVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSVisitorVtable {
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
        visit_2: |p0, p1| unsafe { (*p0).visit(Ptr::new(p1)) },
    },
},));

/// Provided as input to `CppHeap::collect_custom_space_statistics_at_last_gc()`.
///
/// Its method is invoked with the results of the statistic collection.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceStatisticsReceiver {
    pub vptr: Ptr<rt::Table>,
}

impl CustomSpaceStatisticsReceiver {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(CUSTOM_SPACE_STATISTICS_RECEIVER_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) {
        ((*self.p().cast::<Ptr<CustomSpaceStatisticsReceiverVtable>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Reports the size of a space at the last GC. It is called for each space
    /// that was requested in `collect_custom_space_statistics_at_last_gc()`.
    ///
    /// \param space_index The index of the space.
    /// \param bytes The total size of live objects in the space at the last GC.
    ///   It is zero if there was no GC yet.
    #[inline(always)]
    pub unsafe fn allocated_bytes(&self, space_index: CustomSpaceIndex, bytes: usize) {
        ((*self.p().cast::<Ptr<CustomSpaceStatisticsReceiverVtable>>()).allocated_bytes)(
            self.p().raw(),
            rt::same_bytes(space_index),
            bytes,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CustomSpaceStatisticsReceiverVtable {
    pub destroy: unsafe fn(*mut CustomSpaceStatisticsReceiver),
    pub delete: unsafe fn(*mut CustomSpaceStatisticsReceiver),
    pub allocated_bytes: unsafe fn(*mut CustomSpaceStatisticsReceiver, usize, usize),
}

#[cfg(not(feature = "libv8.so"))]
pub static CUSTOM_SPACE_STATISTICS_RECEIVER_VTABLE: rt::Const<(rt::VTable<CustomSpaceStatisticsReceiverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CustomSpaceStatisticsReceiverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocated_bytes: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TraceTraitTracedReference<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl<T: Copy> TraceTraitTracedReference<TracedReference<T>> {
    #[inline]
    pub unsafe fn trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        visitor.cast::<JSVisitor>().trace(self_.cast::<TracedReference<T>>().base.base.p());
    }
}

impl<T: Copy> Trace for TraceTraitTracedReference<TracedReference<T>> {
    #[inline(always)]
    unsafe fn trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        TraceTraitTracedReference::<TracedReference<T>>::trace(visitor, self_)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_cppgc.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
