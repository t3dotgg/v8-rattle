// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h

use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::IsHeapObjectAlive;
use crate::opaque::WeakMemberTag;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{GCed, KeyWithCallback, Mixin};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use rt::{Place as _, Ptr, Text as _};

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
///  void custom_weak_callback_method(const LivenessBroker& broker) {
///    if (!broker.IsHeapObjectAlive(bar))
///      bar = nullptr;
///  }
///
///  void Trace(cppgc::Visitor* visitor) const {
///    visitor->RegisterWeakCallbackMethod<
///        GCedWithCustomWeakCallback,
///        &GCedWithCustomWeakCallback::custom_weak_callback_method>(this);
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
    pub unsafe fn is_heap_object_alive<T: Copy>(&self, object: Ptr<T>) -> bool
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_ptr::<T>()
            || self
                .is_heap_object_alive_impl(TraceTraitBase::<T>::get_trace_descriptor(object.cast()).base_object_payload)
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_2<T: Copy>(&self, object: Ptr<T>) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_ptr::<T>()
            || self.is_heap_object_alive_impl(
                TraceTraitBase::<T>::get_trace_descriptor_2(object.cast()).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_basic_member<T: Copy>(
        &self,
        weak_member: Ptr<BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) -> bool
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        self.is_heap_object_alive(weak_member.get())
    }
}

#[cfg(feature = "unittests")]
rt::forward!(LivenessBroker as IsHeapObjectAlive<GCed>: is_heap_object_alive(&self, weak_member: Ptr<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>) -> bool = Self::is_heap_object_alive_basic_member::<GCed>);
#[cfg(feature = "unittests")]
rt::forward!(LivenessBroker as IsHeapObjectAlive<concurrent_marking_unittest::GCed>: is_heap_object_alive(&self, weak_member: Ptr<BasicMember<concurrent_marking_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>) -> bool = Self::is_heap_object_alive_basic_member::<concurrent_marking_unittest::GCed>);
#[cfg(feature = "unittests")]
rt::forward!(LivenessBroker as IsHeapObjectAlive<KeyWithCallback>: is_heap_object_alive(&self, weak_member: Ptr<BasicMember<KeyWithCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>>) -> bool = Self::is_heap_object_alive_basic_member::<KeyWithCallback>);
#[cfg(feature = "unittests")]
rt::forward!(LivenessBroker as IsHeapObjectAlive<SimpleObject>: is_heap_object_alive(&self, weak_member: Ptr<BasicMember<SimpleObject, WeakMemberTag, DijkstraWriteBarrierPolicy>>) -> bool = Self::is_heap_object_alive_basic_member::<SimpleObject>);
#[cfg(feature = "unittests")]
rt::forward!(LivenessBroker as IsHeapObjectAlive<EphemeronKey>: is_heap_object_alive(&self, weak_member: Ptr<BasicMember<EphemeronKey, WeakMemberTag, DijkstraWriteBarrierPolicy>>) -> bool = Self::is_heap_object_alive_basic_member::<EphemeronKey>);
#[cfg(feature = "unittests")]
rt::forward!(LivenessBroker as IsHeapObjectAlive<Mixin>: is_heap_object_alive(&self, weak_member: Ptr<BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>>) -> bool = Self::is_heap_object_alive_basic_member_mixin);
