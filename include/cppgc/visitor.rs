// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::cross_thread_persistent::{GetFromGc, GetFromGc_2};
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy,
    WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::{IsHeapObjectAlive, LivenessBroker};
use crate::include::cppgc::member::{BasicMember, SIZEOF_COMPRESSED_MEMBER, SIZE_OF_UNCOMPRESSED_MEMBER};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::{
    GetTraceDescriptor, GetTraceDescriptor_2, Trace, TraceDescriptor, TraceTraitBase, TraceTraitImpl,
};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_source_location::SourceLocation;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::execution::microtask_queue;
#[cfg(feature = "unittests")]
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{GCed, KeyWithCallback};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::CustomWeakCallbackMethod;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    EphemeronKey, EphemeronValue, GetWeakTraceDescriptor,
};

/// *
/// An ephemeron pair is used to conditionally retain an object.
/// The `value` will be kept alive only if the `key` is alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPair<K, V> {
    pub key: BasicMember<K, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    pub value: BasicMember<V, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    pub _of: std::marker::PhantomData<(K, V)>,
}

impl<K: Copy, V: Copy> EphemeronPair<K, V> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, k: *mut K, v: *mut V) {
        <BasicMember<K, WeakMemberTag, DijkstraWriteBarrierPolicy>>::construct(&raw mut (*this).key, k);
        <BasicMember<V, StrongMemberTag, DijkstraWriteBarrierPolicy>>::construct(&raw mut (*this).value, v);
    }

    #[inline]
    pub unsafe fn clear_key_and_value_if_key_is_dead(this: *mut Self, broker: *const LivenessBroker)
    where
        LivenessBroker: IsHeapObjectAlive<K>,
    {
        if !<LivenessBroker as IsHeapObjectAlive<K>>::is_heap_object_alive(broker, &raw const (*this).key) {
            <BasicMember<K, WeakMemberTag, DijkstraWriteBarrierPolicy>>::assign_mutrtcvoid(
                &raw mut (*this).key,
                std::ptr::null_mut::<rt::c_void>(),
            );
            <BasicMember<V, StrongMemberTag, DijkstraWriteBarrierPolicy>>::assign_mutrtcvoid(
                &raw mut (*this).value,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }
}

/// *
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
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorKey {
    pub _empty: u8,
}

impl Visitor {
    #[inline]
    pub unsafe fn new(p1: VisitorKey) -> Self { Self { vptr: &raw const VISITOR_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// *
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn trace<T: Copy>(
        this: *mut Self,
        member: *const BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        let value = <BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_atomic(member);
        Self::trace_impl::<T>(this, value);
    }

    #[inline]
    pub unsafe fn trace_2<T: Copy>(
        this: *mut Self,
        member: *const BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = <BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_atomic(member);
        Self::trace_impl_2::<T>(this, value);
    }

    /// *
    /// Trace method for UncompressedMember.
    ///
    /// \param member UncompressedMember reference retaining an object.
    #[inline]
    pub unsafe fn trace_3<T: Copy>(
        this: *mut Self,
        member: *const BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>,
    ) where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        let value = BasicMember::<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>::get_atomic(member);
        Self::trace_impl::<T>(this, value);
    }

    /// *
    /// Trace method for inlined objects that are not allocated themselves but
    /// otherwise follow managed heap layout and have a Trace() method.
    ///
    /// \param object reference of the inlined object.
    #[inline]
    pub unsafe fn trace_object<T: Copy, U: Copy>(this: *mut Self, object: *const T)
    where
        U: Trace,
    {
        <U as Trace>::trace(this, object as *const rt::c_void);
    }

    /// *
    /// Trace method for EphemeronPair.
    ///
    /// \param ephemeron_pair EphemeronPair reference weakly retaining a key object
    /// and strongly retaining a value object in case the key object is alive.
    #[inline]
    pub unsafe fn trace_ephemeron_pair<K: Copy, V: Copy>(this: *mut Self, ephemeron_pair: *const EphemeronPair<K, V>)
    where
        Self: RegisterWeakCallbackMethod<K, V>,
        TraceTraitImpl<V>: GetTraceDescriptor,
        TraceTraitImpl<K>: GetTraceDescriptor,
    {
        Self::trace_ephemeron::<K, V>(this, &raw const (*ephemeron_pair).key, &raw const (*ephemeron_pair).value);
        <Self as RegisterWeakCallbackMethod<K, V>>::register_weak_callback_method(this, ephemeron_pair);
    }

    /// *
    /// Trace method for a single ephemeron. Used for tracing a raw ephemeron in
    /// which the `key` and `value` are kept separately.
    ///
    /// \param weak_member_key WeakMember reference weakly retaining a key object.
    /// \param member_value Member reference with ephemeron semantics.
    #[inline]
    pub unsafe fn trace_ephemeron<KeyType: Copy, ValueType: Copy>(
        this: *mut Self,
        weak_member_key: *const BasicMember<KeyType, WeakMemberTag, DijkstraWriteBarrierPolicy>,
        member_value: *const BasicMember<ValueType, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) where
        TraceTraitImpl<ValueType>: GetTraceDescriptor,
        TraceTraitImpl<KeyType>: GetTraceDescriptor,
    {
        let key = <BasicMember<KeyType, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get_atomic(weak_member_key);
        if key.is_null() {
            return;
        }
        // `value` must always be non-null.
        let value = <BasicMember<ValueType, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_atomic(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = TraceTraitBase::<ValueType>::get_trace_descriptor(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase::<KeyType>::get_trace_descriptor(key as *const rt::c_void).base_object_payload;
        ((**(this as *const *const VisitorVtable)).visit_ephemeron)(
            this,
            key_base_object_payload,
            value as *const rt::c_void,
            value_desc,
        );
    }

    /// *
    /// Trace method that strongifies a WeakMember.
    ///
    /// \param weak_member WeakMember reference retaining an object.
    #[inline]
    pub unsafe fn trace_strongly<T: Copy>(
        this: *mut Self,
        weak_member: *const BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        let value = <BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get_atomic(weak_member);
        Self::trace_impl::<T>(this, value);
    }

    /// *
    /// Trace method for retaining containers weakly. Note that weak containers
    /// should emit write barriers.
    ///
    /// \param object reference to the container.
    /// \param callback to be invoked.
    /// \param callback_data custom data that is passed to the callback.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn trace_weak_container<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        object: *const T,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        callback_data: *const rt::c_void,
    ) where
        U: GetTraceDescriptor_2,
        V: GetWeakTraceDescriptor,
    {
        if object.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak_container)(
            this,
            object as *const rt::c_void,
            <U as GetTraceDescriptor_2>::get_trace_descriptor(object as *const rt::c_void),
            <V as GetWeakTraceDescriptor>::get_weak_trace_descriptor(object as *const rt::c_void),
            callback,
            callback_data,
        );
    }

    /// *
    /// Registers a slot containing a reference to an object allocated on a
    /// compactable space. Such references maybe be arbitrarily moved by the GC.
    ///
    /// \param slot location of reference to object that might be moved by the GC.
    /// The slot must contain an uncompressed pointer.
    #[inline]
    pub unsafe fn register_movable_reference<T: Copy>(this: *mut Self, slot: *mut *const T) {
        ((**(this as *const *const VisitorVtable)).handle_movable_reference)(this, slot as *mut *const rt::c_void);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn weak_callback_method_delegate<T: Copy>(info: LivenessBroker, self_: *const rt::c_void)
    where
        T: CustomWeakCallbackMethod,
    {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        <T as CustomWeakCallbackMethod>::custom_weak_callback_method(self_ as *mut T, info);
    }

    #[inline]
    pub unsafe fn trace_impl<T: Copy>(this: *mut Self, t: *const T)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<T>::get_trace_descriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn trace_impl_2<T: Copy>(this: *mut Self, t: *const T) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<T>::get_trace_descriptor_void(t as *const rt::c_void),
        );
    }

    /// *
    /// Registers a weak callback that is invoked during garbage collection.
    ///
    /// \param callback to be invoked.
    /// \param data custom data that is passed to the callback.
    #[inline]
    pub unsafe fn register_weak_callback(
        this: *mut Self,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
    }

    /// *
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
        this: *mut Self,
        parameter: *const rt::c_void,
        callback: Option<unsafe fn(*mut Self, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        // By default tracing is not deferred.
        false
    }

    /// *
    /// Checks whether the visitor is running concurrently to the mutator or not.
    #[inline]
    pub unsafe fn is_concurrent(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn visit(this: *mut Self, self_: *const rt::c_void, p2: TraceDescriptor) {}

    #[inline]
    pub unsafe fn visit_weak(
        this: *mut Self,
        self_: *const rt::c_void,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: *const rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn visit_ephemeron(
        this: *mut Self,
        key: *const rt::c_void,
        value: *const rt::c_void,
        value_desc: TraceDescriptor,
    ) {
    }

    #[inline]
    pub unsafe fn visit_weak_container(
        this: *mut Self,
        self_: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn handle_movable_reference(this: *mut Self, p1: *mut *const rt::c_void) {}

    #[inline]
    pub unsafe fn visit_multiple_uncompressed_member(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        // Default implementation merely delegates to Visit().
        let mut it = start as *const i8;
        let end = it.add(len.wrapping_mul(SIZE_OF_UNCOMPRESSED_MEMBER));
        while it < end {
            'next: {
                let current = it as *const RawPointer;
                let object = RawPointer::load_atomic(current);
                if object.is_null() {
                    break 'next;
                }
                ((**(this as *const *const VisitorVtable)).visit)(
                    this,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(SIZE_OF_UNCOMPRESSED_MEMBER);
        }
    }

    #[inline]
    pub unsafe fn visit_multiple_compressed_member(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        // Default implementation merely delegates to Visit().
        let mut it = start as *const i8;
        let end = it.add(len.wrapping_mul(SIZEOF_COMPRESSED_MEMBER));
        while it < end {
            'next: {
                let current = it as *const CompressedPointer;
                let object = CompressedPointer::load_atomic(current);
                if object.is_null() {
                    break 'next;
                }
                ((**(this as *const *const VisitorVtable)).visit)(
                    this,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(SIZEOF_COMPRESSED_MEMBER);
        }
    }
}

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
    pub handle_movable_reference: unsafe fn(*mut Visitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member:
        unsafe fn(*mut Visitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub visit_multiple_compressed_member:
        unsafe fn(*mut Visitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
}

pub static VISITOR_VTABLE: rt::Const<(rt::VTable<VisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorVtable {
        destroy: Visitor::destroy,
        delete: |p0| unsafe {
            Visitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        register_weak_callback: Visitor::register_weak_callback,
        defer_trace_to_mutator_thread_if_concurrent: Visitor::defer_trace_to_mutator_thread_if_concurrent,
        is_concurrent: Visitor::is_concurrent,
        visit: Visitor::visit,
        visit_weak: Visitor::visit_weak,
        visit_ephemeron: Visitor::visit_ephemeron,
        visit_weak_container: Visitor::visit_weak_container,
        handle_movable_reference: Visitor::handle_movable_reference,
        visit_multiple_uncompressed_member: Visitor::visit_multiple_uncompressed_member,
        visit_multiple_compressed_member: Visitor::visit_multiple_compressed_member,
    },
},));

pub trait RegisterWeakCallbackMethod<T, U>: Sized {
    unsafe fn register_weak_callback_method(this: *mut Visitor, object: *const EphemeronPair<T, U>);
}

#[cfg(feature = "unittests")]
impl RegisterWeakCallbackMethod<GCed, GCed> for Visitor {
    #[inline(always)]
    unsafe fn register_weak_callback_method(this: *mut Self, object: *const EphemeronPair<GCed, GCed>) {
        Visitor::register_weak_callback_method_g_ced(this, object)
    }
}

#[cfg(feature = "unittests")]
impl RegisterWeakCallbackMethod<KeyWithCallback, GCed> for Visitor {
    #[inline(always)]
    unsafe fn register_weak_callback_method(this: *mut Self, object: *const EphemeronPair<KeyWithCallback, GCed>) {
        Visitor::register_weak_callback_method_key_with_callback(this, object)
    }
}

#[cfg(feature = "unittests")]
impl RegisterWeakCallbackMethod<SimpleObject, SimpleObject> for Visitor {
    #[inline(always)]
    unsafe fn register_weak_callback_method(this: *mut Self, object: *const EphemeronPair<SimpleObject, SimpleObject>) {
        Visitor::register_weak_callback_method_simple_object(this, object)
    }
}

#[cfg(feature = "unittests")]
impl RegisterWeakCallbackMethod<EphemeronKey, EphemeronValue> for Visitor {
    #[inline(always)]
    unsafe fn register_weak_callback_method(
        this: *mut Self,
        object: *const EphemeronPair<EphemeronKey, EphemeronValue>,
    ) {
        Visitor::register_weak_callback_method_ephemeron_key(this, object)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitor {
    pub vptr: *const rt::Table,
}

impl RootVisitor {
    #[inline]
    pub unsafe fn new(p1: VisitorKey) -> Self {
        Self { vptr: &raw const ROOT_VISITOR_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn trace_basic_cross_thread_persistent<T: Copy>(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<T, StrongCrossThreadPersistentPolicy>,
    ) where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        let object = Self::extract::<BasicCrossThreadPersistent<T, StrongCrossThreadPersistentPolicy>, T>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<T>::get_trace_descriptor(object),
            rt::same_bytes(
                Self::extract_location_basic_cross_thread_persistent::<T, StrongCrossThreadPersistentPolicy>(p),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace<T: Copy>(this: *mut Self, p: *const BasicPersistent<T, StrongPersistentPolicy>)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        let object = Self::extract::<BasicPersistent<T, StrongPersistentPolicy>, T>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<T>::get_trace_descriptor(object),
            rt::same_bytes(Self::extract_location::<T, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_basic_persistent<T: Copy>(
        this: *mut Self,
        p: *const BasicPersistent<T, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<T, StrongPersistentPolicy>, T>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<T>::get_trace_descriptor_void(object),
            rt::same_bytes(Self::extract_location::<T, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn extract_2<AnyPersistentType: Copy, T: Copy>(p: *const AnyPersistentType) -> *const rt::c_void
    where
        AnyPersistentType: GetFromGc_2<T>,
    {
        <AnyPersistentType as GetFromGc_2<T>>::get_from_gc(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn extract<AnyPersistentType: Copy, T: Copy>(p: *const AnyPersistentType) -> *const rt::c_void
    where
        AnyPersistentType: GetFromGc<T>,
    {
        <AnyPersistentType as GetFromGc<T>>::get_from_gc(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn extract_location<T: Copy, U: Copy>(p: *const BasicPersistent<T, U>) -> SourceLocation {
        (*p).base_location_policy.location()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn extract_location_basic_cross_thread_persistent<T: Copy, WeaknessPolicy: Copy>(
        p: *const BasicCrossThreadPersistent<T, WeaknessPolicy>,
    ) -> SourceLocation {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::location_from_gc(p)
    }

    #[inline]
    pub unsafe fn trace_microtask_queue(
        this: *mut Self,
        p: *const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>, MicrotaskQueue>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<MicrotaskQueue>::get_trace_descriptor(object),
            Some(Self::handle_weak_microtask_queue),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<MicrotaskQueue, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_microtask_queue_2(
        this: *mut Self,
        p: *const BasicPersistent<microtask_queue::MicrotaskQueue, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicPersistent<microtask_queue::MicrotaskQueue, WeakPersistentPolicy>,
            microtask_queue::MicrotaskQueue,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<microtask_queue::MicrotaskQueue>::get_trace_descriptor(object),
            Some(Self::handle_weak_microtask_queue_2),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<microtask_queue::MicrotaskQueue, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn visit_root(this: *mut Self, p1: *const rt::c_void, p2: TraceDescriptor, p3: SourceLocation) {}

    #[inline]
    pub unsafe fn visit_weak_root(
        this: *mut Self,
        self_: *const rt::c_void,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: *const rt::c_void,
        p5: SourceLocation,
    ) {
    }

    #[inline]
    pub unsafe fn handle_weak_microtask_queue(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_microtask_queue::<MicrotaskQueue>(
            info,
            BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_microtask_queue_2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<microtask_queue::MicrotaskQueue, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_microtask_queue::<microtask_queue::MicrotaskQueue>(
            info,
            BasicPersistent::<microtask_queue::MicrotaskQueue, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<microtask_queue::MicrotaskQueue, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }
}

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

pub static ROOT_VISITOR_VTABLE: rt::Const<(rt::VTable<RootVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootVisitorVtable {
        destroy: RootVisitor::destroy,
        delete: |p0| unsafe {
            RootVisitor::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        visit_root: |p0, p1, p2, p3| unsafe { RootVisitor::visit_root(p0, p1, p2, rt::same_bytes(p3)) },
        visit_weak_root: |p0, p1, p2, p3, p4, p5| unsafe {
            RootVisitor::visit_weak_root(p0, p1, p2, p3, p4, rt::same_bytes(p5))
        },
    },
},));
