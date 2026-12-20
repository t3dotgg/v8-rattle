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
#[cfg(feature = "unittests")]
use crate::include::cppgc::member::{
    BasicMemberEphemeronKey, BasicMemberGCedWeakMemberTag_5, BasicMemberGCedWeakMemberTag_6,
    BasicMemberKeyWithCallback, BasicMemberMixinWeakMemberTag, BasicMemberSimpleObjectWeakMemberTag,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{GCed, KeyWithCallback, Mixin};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;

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
    pub unsafe fn is_heap_object_alive_derived_g_ced<T: Copy>(this: *const Self, object: *const T) -> bool
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_derived_g_ced_ptr::<T>()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<T>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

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
            || object == SENTINEL_POINTER.to_g_ced_ptr_g_ced::<T>()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<T>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_mixin<T: Copy>(this: *const Self, object: *const T) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_mixin_ptr::<T>()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<T>::get_trace_descriptor_void(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_microtask_queue<T: Copy>(this: *const Self, object: *const T) -> bool
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_microtask_queue_ptr_microtask_queue::<T>()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<T>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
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
        Self::is_heap_object_alive::<T>(
            this,
            <BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(weak_member),
        )
    }
}

pub trait IsHeapObjectAlive<T>: Sized {
    unsafe fn is_heap_object_alive(
        this: *const LivenessBroker,
        weak_member: *const BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) -> bool;
}

#[cfg(feature = "unittests")]
impl IsHeapObjectAlive<GCed> for LivenessBroker {
    #[inline(always)]
    unsafe fn is_heap_object_alive(this: *const Self, weak_member: *const BasicMemberGCedWeakMemberTag_5) -> bool {
        LivenessBroker::is_heap_object_alive_basic_member::<GCed>(this, weak_member)
    }
}

#[cfg(feature = "unittests")]
impl IsHeapObjectAlive<concurrent_marking_unittest::GCed> for LivenessBroker {
    #[inline(always)]
    unsafe fn is_heap_object_alive(this: *const Self, weak_member: *const BasicMemberGCedWeakMemberTag_6) -> bool {
        LivenessBroker::is_heap_object_alive_basic_member::<concurrent_marking_unittest::GCed>(this, weak_member)
    }
}

#[cfg(feature = "unittests")]
impl IsHeapObjectAlive<KeyWithCallback> for LivenessBroker {
    #[inline(always)]
    unsafe fn is_heap_object_alive(this: *const Self, weak_member: *const BasicMemberKeyWithCallback) -> bool {
        LivenessBroker::is_heap_object_alive_basic_member_key_with_callback(this, weak_member)
    }
}

#[cfg(feature = "unittests")]
impl IsHeapObjectAlive<Mixin> for LivenessBroker {
    #[inline(always)]
    unsafe fn is_heap_object_alive(this: *const Self, weak_member: *const BasicMemberMixinWeakMemberTag) -> bool {
        LivenessBroker::is_heap_object_alive_basic_member_mixin(this, weak_member)
    }
}

#[cfg(feature = "unittests")]
impl IsHeapObjectAlive<SimpleObject> for LivenessBroker {
    #[inline(always)]
    unsafe fn is_heap_object_alive(
        this: *const Self,
        weak_member: *const BasicMemberSimpleObjectWeakMemberTag,
    ) -> bool {
        LivenessBroker::is_heap_object_alive_basic_member_simple_object(this, weak_member)
    }
}

#[cfg(feature = "unittests")]
impl IsHeapObjectAlive<EphemeronKey> for LivenessBroker {
    #[inline(always)]
    unsafe fn is_heap_object_alive(this: *const Self, weak_member: *const BasicMemberEphemeronKey) -> bool {
        LivenessBroker::is_heap_object_alive_basic_member_ephemeron_key(this, weak_member)
    }
}
