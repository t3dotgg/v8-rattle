// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h

use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::v8_microtask_queue::MicrotaskQueue;

/// *
/// The broker is passed to weak callbacks to allow (temporarily) querying
/// the liveness state of an object. References to non-live objects must be
/// cleared when `IsHeapObjectAlive()` returns false.
///
/// \code
/// class GCedWithCustomWeakCallback final
///  : public GarbageCollected<GCedWithCustomWeakCallback> {
/// public:
///  UntracedMember<Bar> bar;
///
///  void CustomWeakCallbackMethod(const LivenessBroker& broker) {
///    if (!broker.IsHeapObjectAlive(bar))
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
    pub unsafe fn IsHeapObjectAlive<T: Copy>(this: *const Self, object: *const T) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_Mixin_ptr::<T>()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase::<T>::internal_GetTraceDescriptor_void_ptr_7fd75(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_MicrotaskQueue_MicrotaskQueue_ptr_const_47_37d58(
        this: *const Self,
        object: *const MicrotaskQueue,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_MicrotaskQueue_ptr_const_25_b7ae3::<MicrotaskQueue>()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase::<MicrotaskQueue>::internal_GetTraceDescriptor_void_ptr_1d6c8(
                    object as *const rt::c_void,
                )
                .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_MicrotaskQueue_MicrotaskQueue_ptr_const_47_7788f(
        this: *const Self,
        object: *const crate::src::execution::microtask_queue::MicrotaskQueue,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null() || object == kSentinelPointer.internal_to_MicrotaskQueue_ptr_const_25_b7ae3::<crate::src::execution::microtask_queue::MicrotaskQueue>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::src::execution::microtask_queue::MicrotaskQueue>::internal_GetTraceDescriptor_void_ptr_04484(object as *const rt::c_void).base_object_payload)
    }
}
