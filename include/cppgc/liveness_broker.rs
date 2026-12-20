// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h

use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::opaque::WeakMemberTag;

/// The broker is passed to weak callbacks to allow (temporarily) querying
/// the liveness state of an object. References to non-live objects must be
/// cleared when `is_heap_object_alive()` returns false.
///
/// \code
/// class GCedWithCustomWeakCallback final
///  : public GarbageCollected<GCedWithCustomWeakCallback> {
/// public:
///  UntracedMember<Bar> bar;
///
///  void CustomWeakCallbackMethod(const LivenessBroker& broker) {
///    if (!broker.is_heap_object_alive(bar))
///      bar = nullptr;
///  }
///
///  void Trace(cppgc::Visitor* visitor) const {
///    visitor->RegisterWeakCallbackMethod<
///        GCedWithCustomWeakCallback,
///        &GCedWithCustomWeakCallback::CustomWeakCallbackMethod>(this);
///  }
/// };
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LivenessBroker {
    pub _empty: u8,
}

impl LivenessBroker {
    #[inline]
    pub unsafe fn is_heap_object_alive<T: Copy>(this: *const Self, object: *const T) -> bool
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_ptr_const::<T>()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<T>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_2<T: Copy>(this: *const Self, object: *const T) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_ptr_const::<T>()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<T>::get_trace_descriptor_void(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_basic_member<T: Copy>(
        this: *const Self,
        weak_member: *const BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) -> bool
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        Self::is_heap_object_alive(this, BasicMember::get(weak_member))
    }
}
