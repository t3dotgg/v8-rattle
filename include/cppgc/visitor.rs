// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::persistent;
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{BasicMember, SIZEOF_COMPRESSED_MEMBER, SIZE_OF_UNCOMPRESSED_MEMBER};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::v8_source_location::SourceLocation;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    cross_thread_persistent_unittest, marker_unittest, marking_visitor_unittest, member_unittest,
    persistent_family_unittest, sweeper_unittest, testing_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{GCed, KeyWithCallback};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, Parent, TraceCounter,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{EphemeronKey, EphemeronValue};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::{cross_thread_persistent, trace_trait};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::pointer_policies::{DisabledCheckingPolicy, StrongCrossThreadPersistentPolicy};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_microtask_queue::MicrotaskQueue;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::microtask_queue;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
#[cfg(feature = "libv8.so")]
use crate::src::heap::cppgc_internal::visitor;

/// An ephemeron pair is used to conditionally retain an object.
/// The `value` will be kept alive only if the `key` is alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPair<K, V> {
    pub key: BasicMember<K, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    pub value: BasicMember<V, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub _of: PhantomData<(K, V)>,
}

impl<K: Copy, V: Copy> EphemeronPair<K, V> {
    #[inline]
    pub unsafe fn construct(&self, k: Ptr<K>, v: Ptr<V>) {
        self.key.construct(k);
        self.value.construct(v);
    }

    #[inline]
    pub unsafe fn clear_key_and_value_if_key_is_dead(&self, broker: Ptr<LivenessBroker>)
    where
        LivenessBroker: IsHeapObjectAlive<K>,
    {
        if !<LivenessBroker as IsHeapObjectAlive<K>>::is_heap_object_alive(&broker, self.key.p()) {
            self.key.assign_ptrrtcvoid(Ptr::null());
            self.value.assign_ptrrtcvoid(Ptr::null());
        }
    }
}

pub trait IsHeapObjectAlive<T>: Sized {
    unsafe fn is_heap_object_alive(
        &self,
        weak_member: Ptr<BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) -> bool;
}

/// Visitor passed to trace methods. All managed pointers must have called the
/// Visitor's trace method on them.
///
/// \code
/// class Foo final : public GarbageCollected<Foo> {
/// public:
///  void Trace(Visitor* visitor) const {
///    visitor->Trace(foo);
///    visitor->Trace(weak_foo);
///  }
/// private:
///  Member<Foo> foo;
///  WeakMember<Foo> weak_foo;
/// };
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor {
    pub vptr: Ptr<rt::Table>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorKey {
    pub _empty: u8,
}

impl Visitor {
    #[inline]
    pub unsafe fn new(p1: VisitorKey) -> Self { Self { vptr: Ptr::new(rt::table!(VISITOR_VTABLE)) } }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<VisitorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn trace<T: Copy>(&self, member: Ptr<BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>>)
    where
        TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
    {
        let value = member.get_atomic();
        self.trace_impl(value);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_2<T: Copy>(&self, member: Ptr<BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>>) {
        let value = member.get_atomic();
        self.trace_impl_2(value);
    }

    /// Trace method for UncompressedMember.
    ///
    /// \param member UncompressedMember reference retaining an object.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn trace_3<T: Copy>(
        &self,
        member: Ptr<BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>>,
    ) where
        TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
    {
        let value = member.get_atomic();
        self.trace_impl(value);
    }

    /// Trace method for inlined objects that are not allocated themselves but
    /// otherwise follow managed heap layout and have a Trace() method.
    ///
    /// \param object reference of the inlined object.
    #[inline]
    pub unsafe fn trace_object<T: Copy, U: Copy>(&self, object: Ptr<T>)
    where
        U: Trace,
    {
        <U as Trace>::trace(self.p(), object.cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Trace method for EphemeronPair.
    ///
    /// \param ephemeron_pair EphemeronPair reference weakly retaining a key object
    /// and strongly retaining a value object in case the key object is alive.
    #[inline]
    pub unsafe fn trace_ephemeron_pair<K: Copy, V: Copy>(&self, ephemeron_pair: Ptr<EphemeronPair<K, V>>)
    where
        Self: RegisterWeakCallbackMethod<K, V>,
        TraceTraitImpl<V>: trace_trait::GetTraceDescriptor,
        TraceTraitImpl<K>: trace_trait::GetTraceDescriptor,
    {
        self.trace_ephemeron(ephemeron_pair.key.p(), ephemeron_pair.value.p());
        <Self as RegisterWeakCallbackMethod<K, V>>::register_weak_callback_method(self, ephemeron_pair);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Trace method for a single ephemeron. Used for tracing a raw ephemeron in
    /// which the `key` and `value` are kept separately.
    ///
    /// \param weak_member_key WeakMember reference weakly retaining a key object.
    /// \param member_value Member reference with ephemeron semantics.
    #[inline]
    pub unsafe fn trace_ephemeron<KeyType: Copy, ValueType: Copy>(
        &self,
        weak_member_key: Ptr<BasicMember<KeyType, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
        member_value: Ptr<BasicMember<ValueType, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    ) where
        TraceTraitImpl<ValueType>: trace_trait::GetTraceDescriptor,
        TraceTraitImpl<KeyType>: trace_trait::GetTraceDescriptor,
    {
        let key = weak_member_key.get_atomic();
        if key.is_null() {
            return;
        }
        // `value` must always be non-null.
        let value = member_value.get_atomic();
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = TraceTraitBase::<ValueType>::get_trace_descriptor(value.cast());
        let key_base_object_payload = TraceTraitBase::<KeyType>::get_trace_descriptor(key.cast()).base_object_payload;
        self.dyn_visit_ephemeron(key_base_object_payload, value.cast(), value_desc);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Trace method that strongifies a WeakMember.
    ///
    /// \param weak_member WeakMember reference retaining an object.
    #[inline]
    pub unsafe fn trace_strongly<T: Copy>(
        &self,
        weak_member: Ptr<BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) where
        TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
    {
        let value = weak_member.get_atomic();
        self.trace_impl(value);
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Trace method for retaining containers weakly. Note that weak containers
    /// should emit write barriers.
    ///
    /// \param object reference to the container.
    /// \param callback to be invoked.
    /// \param callback_data custom data that is passed to the callback.
    #[inline]
    pub unsafe fn trace_weak_container<T: Copy, U: Copy, V: Copy>(
        &self,
        object: Ptr<T>,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        callback_data: Ptr<rt::c_void>,
    ) where
        U: GetTraceDescriptor,
        V: GetWeakTraceDescriptor,
    {
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_container(
            object.cast(),
            <U as GetTraceDescriptor>::get_trace_descriptor(object.cast()),
            <V as GetWeakTraceDescriptor>::get_weak_trace_descriptor(object.cast()),
            callback,
            callback_data,
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Registers a slot containing a reference to an object allocated on a
    /// compactable space. Such references maybe be arbitrarily moved by the GC.
    ///
    /// \param slot location of reference to object that might be moved by the GC.
    /// The slot must contain an uncompressed pointer.
    #[inline]
    pub unsafe fn register_movable_reference<T: Copy>(&self, slot: Ptr<Ptr<T>>) {
        self.dyn_handle_movable_reference(slot.cast());
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate<T: Copy, U: Copy>(info: Ptr<LivenessBroker>, self_: Ptr<rt::c_void>)
    where
        LivenessBroker: IsHeapObjectAlive<T>,
    {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        self_.cast::<EphemeronPair<T, U>>().clear_key_and_value_if_key_is_dead(info);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn handle_weak_g_ced_with_members(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) {
        let weak = object.cast::<BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>>();
        if !info.is_heap_object_alive_g_ced_with_members(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn handle_weak<T: Copy>(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>)
    where
        TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
    {
        let weak = object.cast::<BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>();
        if !info.is_heap_object_alive(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn handle_weak_basic_member<T: Copy>(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) {
        let weak = object.cast::<BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>();
        if !info.is_heap_object_alive_2(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_impl<T: Copy>(&self, t: Ptr<T>)
    where
        TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
    {
        if t.is_null() {
            return;
        }
        self.dyn_visit(t.cast(), TraceTraitBase::<T>::get_trace_descriptor(t.cast()));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_impl_2<T: Copy>(&self, t: Ptr<T>) {
        if t.is_null() {
            return;
        }
        self.dyn_visit(t.cast(), TraceTraitBase::<T>::get_trace_descriptor_2(t.cast()));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_register_weak_callback(
        &self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        ((*self.p().cast::<Ptr<VisitorVtable>>()).register_weak_callback)(self.p().raw(), callback, data.raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Registers a weak callback that is invoked during garbage collection.
    ///
    /// \param callback to be invoked.
    /// \param data custom data that is passed to the callback.
    #[inline]
    pub unsafe fn register_weak_callback(
        &self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_defer_trace_to_mutator_thread_if_concurrent(
        &self,
        parameter: Ptr<rt::c_void>,
        callback: Option<unsafe fn(*mut Self, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        ((*self.p().cast::<Ptr<VisitorVtable>>()).defer_trace_to_mutator_thread_if_concurrent)(
            self.p().raw(),
            parameter.raw(),
            callback,
            deferred_size,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Defers tracing an object from a concurrent thread to the mutator thread.
    /// Should be called by Trace methods of types that are not safe to trace
    /// concurrently.
    ///
    /// \param parameter tells the trace callback which object was deferred.
    /// \param callback to be invoked for tracing on the mutator thread.
    /// \param deferred_size size of deferred object.
    ///
    /// \returns false if the object does not need to be deferred (i.e. currently
    /// traced on the mutator thread) and true otherwise (i.e. currently traced on
    /// a concurrent thread).
    #[inline]
    pub unsafe fn defer_trace_to_mutator_thread_if_concurrent(
        &self,
        parameter: Ptr<rt::c_void>,
        callback: Option<unsafe fn(*mut Self, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        // By default tracing is not deferred.
        false
    }

    /// Checks whether the visitor is running concurrently to the mutator or not.
    #[inline]
    pub unsafe fn is_concurrent(&self) -> bool { false }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit(&self, self_: Ptr<rt::c_void>, p2: TraceDescriptor) {
        ((*self.p().cast::<Ptr<VisitorVtable>>()).visit)(self.p().raw(), self_.raw(), p2)
    }

    #[inline]
    pub unsafe fn visit(&self, self_: Ptr<rt::c_void>, p2: TraceDescriptor) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit_weak(
        &self,
        self_: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: Ptr<rt::c_void>,
    ) {
        ((*self.p().cast::<Ptr<VisitorVtable>>()).visit_weak)(self.p().raw(), self_.raw(), p2, p3, weak_member.raw())
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak(
        &self,
        self_: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: Ptr<rt::c_void>,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit_ephemeron(
        &self,
        key: Ptr<rt::c_void>,
        value: Ptr<rt::c_void>,
        value_desc: TraceDescriptor,
    ) {
        ((*self.p().cast::<Ptr<VisitorVtable>>()).visit_ephemeron)(self.p().raw(), key.raw(), value.raw(), value_desc)
    }

    #[inline]
    pub unsafe fn visit_ephemeron(&self, key: Ptr<rt::c_void>, value: Ptr<rt::c_void>, value_desc: TraceDescriptor) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit_weak_container(
        &self,
        self_: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        ((*self.p().cast::<Ptr<VisitorVtable>>()).visit_weak_container)(
            self.p().raw(),
            self_.raw(),
            strong_desc,
            weak_desc,
            callback,
            data.raw(),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak_container(
        &self,
        self_: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_handle_movable_reference(&self, p1: Ptr<Ptr<rt::c_void>>) {
        ((*self.p().cast::<Ptr<VisitorVtable>>()).handle_movable_reference)(self.p().raw(), p1.raw())
    }

    #[inline]
    pub unsafe fn handle_movable_reference(&self, p1: Ptr<Ptr<rt::c_void>>) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit_multiple_uncompressed_member(
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        ((*self.p().cast::<Ptr<VisitorVtable>>()).visit_multiple_uncompressed_member)(
            self.p().raw(),
            start.raw(),
            len,
            get_trace_descriptor,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_multiple_uncompressed_member(
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        // Default implementation merely delegates to Visit().
        let mut it = start.cast::<i8>();
        let end = it.add(len.wrapping_mul(SIZE_OF_UNCOMPRESSED_MEMBER));
        while it < end {
            'next: {
                let current = it.cast::<RawPointer>();
                let object = current.load_atomic();
                if object.is_null() {
                    break 'next;
                }
                self.dyn_visit(object, rt::known(get_trace_descriptor)(object.raw()));
            }
            it = it.add(SIZE_OF_UNCOMPRESSED_MEMBER);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit_multiple_compressed_member(
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        ((*self.p().cast::<Ptr<VisitorVtable>>()).visit_multiple_compressed_member)(
            self.p().raw(),
            start.raw(),
            len,
            get_trace_descriptor,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_multiple_compressed_member(
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        // Default implementation merely delegates to Visit().
        let mut it = start.cast::<i8>();
        let end = it.add(len.wrapping_mul(SIZEOF_COMPRESSED_MEMBER));
        while it < end {
            'next: {
                let current = it.cast::<CompressedPointer>();
                let object = current.load_atomic();
                if object.is_null() {
                    break 'next;
                }
                self.dyn_visit(object, rt::known(get_trace_descriptor)(object.raw()));
            }
            it = it.add(SIZEOF_COMPRESSED_MEMBER);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorVtable {
    pub destroy: unsafe fn(*mut Visitor),
    pub delete: unsafe fn(*mut Visitor),
    pub register_weak_callback:
        unsafe fn(*mut Visitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub defer_trace_to_mutator_thread_if_concurrent:
        unsafe fn(*mut Visitor, *const rt::c_void, Option<unsafe fn(*mut Visitor, *const rt::c_void)>, usize) -> bool,
    pub is_concurrent: unsafe fn(*const Visitor) -> bool,
    pub visit: unsafe fn(*mut Visitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe fn(
        *mut Visitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe fn(*mut Visitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe fn(
        *mut Visitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe fn(*mut Visitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member:
        unsafe fn(*mut Visitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub visit_multiple_compressed_member:
        unsafe fn(*mut Visitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
}

#[cfg(not(feature = "libv8.so"))]
pub static VISITOR_VTABLE: rt::Const<(rt::VTable<VisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: VisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        register_weak_callback: |p0, p1, p2| unsafe { (*p0).register_weak_callback(p1, Ptr::new(p2)) },
        defer_trace_to_mutator_thread_if_concurrent: |p0, p1, p2, p3| unsafe {
            (*p0).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
        },
        is_concurrent: |p0| unsafe { (*p0).is_concurrent() },
        visit: |p0, p1, p2| unsafe { (*p0).visit(Ptr::new(p1), p2) },
        visit_weak: |p0, p1, p2, p3, p4| unsafe { (*p0).visit_weak(Ptr::new(p1), p2, p3, Ptr::new(p4)) },
        visit_ephemeron: |p0, p1, p2, p3| unsafe { (*p0).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), p3) },
        visit_weak_container: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).visit_weak_container(Ptr::new(p1), p2, p3, p4, Ptr::new(p5))
        },
        handle_movable_reference: |p0, p1| unsafe { (*p0).handle_movable_reference(Ptr::new(p1)) },
        visit_multiple_uncompressed_member: |p0, p1, p2, p3| unsafe {
            (*p0).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
        },
        visit_multiple_compressed_member: |p0, p1, p2, p3| unsafe {
            (*p0).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
        },
    },
},));

pub trait Trace: Sized {
    unsafe fn trace(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>);
}

#[cfg(feature = "unittests")]
rt::forward!(Visitor as RegisterWeakCallbackMethod<GCed, GCed>: register_weak_callback_method(&self, object: Ptr<EphemeronPair<GCed, GCed>>) = Self::register_weak_callback_method_g_ced);
#[cfg(feature = "unittests")]
rt::forward!(Visitor as RegisterWeakCallbackMethod<KeyWithCallback, GCed>: register_weak_callback_method(&self, object: Ptr<EphemeronPair<KeyWithCallback, GCed>>) = Self::register_weak_callback_method_key_with_callback);
#[cfg(feature = "unittests")]
rt::forward!(Visitor as RegisterWeakCallbackMethod<SimpleObject, SimpleObject>: register_weak_callback_method(&self, object: Ptr<EphemeronPair<SimpleObject, SimpleObject>>) = Self::register_weak_callback_method_simple_object);
#[cfg(feature = "unittests")]
rt::forward!(Visitor as RegisterWeakCallbackMethod<EphemeronKey, EphemeronValue>: register_weak_callback_method(&self, object: Ptr<EphemeronPair<EphemeronKey, EphemeronValue>>) = Self::register_weak_callback_method_ephemeron_key);

pub trait RegisterWeakCallbackMethod<T, U>: Sized {
    unsafe fn register_weak_callback_method(&self, object: Ptr<EphemeronPair<T, U>>);
}

#[cfg(not(feature = "libv8.so"))]
pub trait GetTraceDescriptor: Sized {
    unsafe fn get_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor;
}

#[cfg(not(feature = "libv8.so"))]
pub trait GetWeakTraceDescriptor: Sized {
    unsafe fn get_weak_trace_descriptor(self_: Ptr<rt::c_void>) -> TraceDescriptor;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitor {
    pub vptr: Ptr<rt::Table>,
}

impl RootVisitor {
    #[inline]
    pub unsafe fn new(p1: VisitorKey) -> Self { Self { vptr: Ptr::new(rt::table!(ROOT_VISITOR_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_basic_cross_thread_persistent<T: Copy>(
        &self,
        p: Ptr<BasicCrossThreadPersistent<T, StrongCrossThreadPersistentPolicy>>,
    ) where
        TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
    {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(
            object,
            TraceTraitBase::<T>::get_trace_descriptor(object),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace<T: Copy>(&self, p: Ptr<BasicPersistent<T, StrongPersistentPolicy>>)
    where
        TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
    {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(object, TraceTraitBase::<T>::get_trace_descriptor(object), Self::extract_location(p));
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_basic_persistent<T: Copy>(&self, p: Ptr<BasicPersistent<T, StrongPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(object, TraceTraitBase::<T>::get_trace_descriptor_2(object), Self::extract_location(p));
    }

    #[inline]
    pub unsafe fn extract_basic_cross_thread_persistent_const<T: Copy, U: Copy>(
        p: Ptr<BasicCrossThreadPersistent<T, U>>,
    ) -> Ptr<rt::c_void> {
        p.get_from_gc().cast()
    }

    #[inline]
    pub unsafe fn extract<T: Copy, U: Copy>(p: Ptr<BasicPersistent<T, U>>) -> Ptr<rt::c_void> { p.get_from_gc().cast() }

    #[inline]
    pub unsafe fn extract_location<T: Copy, U: Copy>(p: Ptr<BasicPersistent<T, U>>) -> SourceLocation {
        p.base_location_policy.location()
    }

    #[inline]
    pub unsafe fn extract_location_basic_cross_thread_persistent<T: Copy, WeaknessPolicy: Copy>(
        p: Ptr<BasicCrossThreadPersistent<T, WeaknessPolicy>>,
    ) -> SourceLocation {
        p.location_from_gc()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_cross_thread_persistent(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) {
        let weak = object
            .cast::<BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>>();
        if !info.is_heap_object_alive_g_ced(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn handle_weak_basic_cross_thread_persistent<T: Copy>(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>)
    where
        TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
    {
        let weak = object.cast::<BasicCrossThreadPersistent<T, WeakCrossThreadPersistentPolicy>>();
        if !info.is_heap_object_alive(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn handle_weak<T: Copy>(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>)
    where
        TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
    {
        let weak = object.cast::<BasicPersistent<T, WeakPersistentPolicy>>();
        if !info.is_heap_object_alive(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) {
        let weak = object.cast::<BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>>();
        if !info.is_heap_object_alive_g_ced(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_microtask_queue(&self, p: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<MicrotaskQueue>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_microtask_queue),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_microtask_queue_2(
        &self,
        p: Ptr<BasicPersistent<microtask_queue::MicrotaskQueue, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<microtask_queue::MicrotaskQueue>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_microtask_queue_2),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit_root(&self, p1: Ptr<rt::c_void>, p2: TraceDescriptor, p3: SourceLocation) {
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_root)(self.p().raw(), p1.raw(), p2, rt::same_bytes(p3))
    }

    #[inline]
    pub unsafe fn visit_root(&self, p1: Ptr<rt::c_void>, p2: TraceDescriptor, p3: SourceLocation) {}

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_visit_weak_root(
        &self,
        self_: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: Ptr<rt::c_void>,
        p5: SourceLocation,
    ) {
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_weak_root)(
            self.p().raw(),
            self_.raw(),
            p2,
            p3,
            weak_root.raw(),
            rt::same_bytes(p5),
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn visit_weak_root(
        &self,
        self_: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: Ptr<rt::c_void>,
        p5: SourceLocation,
    ) {
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn handle_weak_plain_microtask_queue(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<MicrotaskQueue>(Ptr::new(p0), Ptr::new(p1))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn handle_weak_plain_microtask_queue_2(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<microtask_queue::MicrotaskQueue>(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorVtable {
    pub destroy: unsafe fn(*mut RootVisitor),
    pub delete: unsafe fn(*mut RootVisitor),
    pub visit_root: unsafe fn(*mut RootVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub visit_weak_root: unsafe fn(
        *mut RootVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

#[cfg(not(feature = "libv8.so"))]
pub static ROOT_VISITOR_VTABLE: rt::Const<(rt::VTable<RootVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RootVisitorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        visit_root: |p0, p1, p2, p3| unsafe { (*p0).visit_root(Ptr::new(p1), p2, rt::same_bytes(p3)) },
        visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
            (*p0).visit_weak_root(Ptr::new(p1), p2, p3, Ptr::new(p4), rt::same_bytes(p5))
        },
    },
},));

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> cross_thread_persistent::Trace<T, StrongCrossThreadPersistentPolicy> for RootVisitor
where
    TraceTraitImpl<T>: trace_trait::GetTraceDescriptor,
{
    #[inline(always)]
    unsafe fn trace(&self, p: Ptr<BasicCrossThreadPersistent<T, StrongCrossThreadPersistentPolicy>>) {
        RootVisitor::trace_basic_cross_thread_persistent::<T>(self, p)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as cross_thread_persistent::Trace<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>: trace(&self, p: Ptr<BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>>) = Self::trace_g_ced_basic_cross_thread_persistent_2);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as cross_thread_persistent::Trace<Child, WeakCrossThreadPersistentPolicy>: trace(&self, p: Ptr<BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>>) = Self::trace_child_basic_cross_thread_persistent);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as cross_thread_persistent::Trace<Cloner, WeakCrossThreadPersistentPolicy>: trace(&self, p: Ptr<BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>>) = Self::trace_cloner_basic_cross_thread_persistent_2);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as cross_thread_persistent::Trace<DerivedGCed, WeakCrossThreadPersistentPolicy>: trace(&self, p: Ptr<BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>>) = Self::trace_derived_g_ced_basic_cross_thread_persistent);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as cross_thread_persistent::Trace<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>: trace(&self, p: Ptr<BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>>) = Self::trace_g_ced_basic_cross_thread_persistent_4);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as cross_thread_persistent::Trace<sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy>: trace(&self, p: Ptr<BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy>>) = Self::trace_g_ced_basic_cross_thread_persistent_5);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as cross_thread_persistent::Trace<Parent, WeakCrossThreadPersistentPolicy>: trace(&self, p: Ptr<BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>>) = Self::trace_parent_basic_cross_thread_persistent);
#[cfg(feature = "cctest")]
rt::forward!(RootVisitor as persistent::Trace<TestGarbagedCollectedData>: trace(&self, p: Ptr<BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy>>) = Self::trace_test_garbaged_collected_data);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<persistent_family_unittest::GCed>: trace(&self, p: Ptr<BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>>) = Self::trace_g_ced_basic_persistent_2);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<GCedWithMembers>: trace(&self, p: Ptr<BasicPersistent<GCedWithMembers, WeakPersistentPolicy>>) = Self::trace_g_ced_with_members_2);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<Child>: trace(&self, p: Ptr<BasicPersistent<Child, WeakPersistentPolicy>>) = Self::trace_child_basic_persistent);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<Cloner>: trace(&self, p: Ptr<BasicPersistent<Cloner, WeakPersistentPolicy>>) = Self::trace_cloner_basic_persistent_4);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<member_unittest::DerivedGCed>: trace(&self, p: Ptr<BasicPersistent<member_unittest::DerivedGCed, WeakPersistentPolicy>>) = Self::trace_derived_g_ced_basic_persistent);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<DerivedGCed>: trace(&self, p: Ptr<BasicPersistent<DerivedGCed, WeakPersistentPolicy>>) = Self::trace_derived_g_ced_basic_persistent_2);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<DestructionCounter>: trace(&self, p: Ptr<BasicPersistent<DestructionCounter, WeakPersistentPolicy>>) = Self::trace_destruction_counter);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<member_unittest::GCed>: trace(&self, p: Ptr<BasicPersistent<member_unittest::GCed, WeakPersistentPolicy>>) = Self::trace_g_ced_basic_persistent_7);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<marker_unittest::GCed>: trace(&self, p: Ptr<BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy>>) = Self::trace_g_ced_basic_persistent_3);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<marking_visitor_unittest::GCed>: trace(&self, p: Ptr<BasicPersistent<marking_visitor_unittest::GCed, WeakPersistentPolicy>>) = Self::trace_g_ced_basic_persistent_4);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<testing_unittest::GCed>: trace(&self, p: Ptr<BasicPersistent<testing_unittest::GCed, WeakPersistentPolicy>>) = Self::trace_g_ced_basic_persistent_6);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<Mixin>: trace(&self, p: Ptr<BasicPersistent<Mixin, WeakPersistentPolicy>>) = Self::trace_mixin);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<Parent>: trace(&self, p: Ptr<BasicPersistent<Parent, WeakPersistentPolicy>>) = Self::trace_parent_basic_persistent);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<TraceCounter>: trace(&self, p: Ptr<BasicPersistent<TraceCounter, WeakPersistentPolicy>>) = Self::trace_trace_counter);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(RootVisitor as persistent::Trace<MicrotaskQueue>: trace(&self, p: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) = Self::trace_microtask_queue);
#[cfg(feature = "unittests")]
rt::forward!(RootVisitor as persistent::Trace<Wrappable>: trace(&self, p: Ptr<BasicPersistent<Wrappable, WeakPersistentPolicy>>) = Self::trace_wrappable);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(RootVisitor as persistent::Trace<microtask_queue::MicrotaskQueue>: trace(&self, p: Ptr<BasicPersistent<microtask_queue::MicrotaskQueue, WeakPersistentPolicy>>) = Self::trace_microtask_queue_2);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/visitor.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
