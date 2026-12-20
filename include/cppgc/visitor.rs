// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, StrongPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMember, BasicMember_V8Console_93c9, kSizeOfUncompressedMember, kSizeofCompressedMember,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase};
use crate::include::v8_cppgc::TraceTrait;
use crate::include::v8_inspector::V8Inspector_ManagedChannel;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_traced_handle::TracedReference;
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{V8Console, V8Console_CommandLineAPIScope_Data};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;

/// *
/// An ephemeron pair is used to conditionally retain an object.
/// The `value` will be kept alive only if the `key` is alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPair<K, V> {
    pub key: BasicMember<K, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>,
    pub value: BasicMember<V, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>,
    pub _of: std::marker::PhantomData<(K, V)>,
}

impl<K: Copy, V: Copy> EphemeronPair<K, V> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, k: *mut K, v: *mut V) {
        BasicMember::<K, WeakMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_ctor_T_5f805(&raw mut (*this).key, k);
        BasicMember::<V, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, CompressedPointer>::internal_ctor_T_5f805(&raw mut (*this).value, v);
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
///    visitor->Trace(foo_);
///    visitor->Trace(weak_foo_);
///  }
/// private:
///  Member<Foo> foo_;
///  WeakMember<Foo> weak_foo_;
/// };
/// \endcode
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor_vtable {
    pub destroy: unsafe fn(*mut Visitor),
    pub delete: unsafe fn(*mut Visitor),
    pub RegisterWeakCallback:
        unsafe fn(*mut Visitor, Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>, *const rt::c_void),
    pub DeferTraceToMutatorThreadIfConcurrent:
        unsafe fn(*mut Visitor, *const rt::c_void, Option<unsafe fn(*mut Visitor, *const rt::c_void)>, usize) -> bool,
    pub IsConcurrent: unsafe fn(*const Visitor) -> bool,
    pub Visit: unsafe fn(*mut Visitor, *const rt::c_void, TraceDescriptor),
    pub VisitWeak: unsafe fn(
        *mut Visitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub VisitEphemeron: unsafe fn(*mut Visitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub VisitWeakContainer: unsafe fn(
        *mut Visitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub HandleMovableReference: unsafe fn(*mut Visitor, *mut *const rt::c_void),
    pub VisitMultipleUncompressedMember:
        unsafe fn(*mut Visitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
    pub VisitMultipleCompressedMember:
        unsafe fn(*mut Visitor, *const rt::c_void, usize, Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor {
    pub vptr: *const rt::Table,
}

pub static Visitor_VTABLE: rt::Const<(rt::VTable<Visitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Visitor_vtable {
        destroy: Visitor::dtor,
        delete: |p0| unsafe {
            Visitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        RegisterWeakCallback: Visitor::RegisterWeakCallback,
        DeferTraceToMutatorThreadIfConcurrent: Visitor::DeferTraceToMutatorThreadIfConcurrent,
        IsConcurrent: Visitor::IsConcurrent,
        Visit: Visitor::Visit,
        VisitWeak: Visitor::VisitWeak,
        VisitEphemeron: Visitor::VisitEphemeron,
        VisitWeakContainer: Visitor::VisitWeakContainer,
        HandleMovableReference: Visitor::HandleMovableReference,
        VisitMultipleUncompressedMember: Visitor::VisitMultipleUncompressedMember,
        VisitMultipleCompressedMember: Visitor::VisitMultipleCompressedMember,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Visitor_Key {
    pub _empty: u8,
}

impl Visitor {
    #[inline]
    pub unsafe fn new(p1: Visitor_Key) -> Self {
        Self { vptr: &raw const Visitor_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// *
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn Trace<T: Copy>(
        this: *mut Self,
        member: *const BasicMember<
            T,
            StrongMemberTag,
            DijkstraWriteBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) {
        let value = BasicMember::<
            T,
            StrongMemberTag,
            DijkstraWriteBarrierPolicy,
            DisabledCheckingPolicy,
            CompressedPointer,
        >::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl::<T>(this, value);
    }

    /// *
    /// Trace method for inlined objects that are not allocated themselves but
    /// otherwise follow managed heap layout and have a Trace() method.
    ///
    /// \param object reference of the inlined object.
    #[inline]
    pub unsafe fn Trace_172<T: Copy>(this: *mut Self, object: *const TracedReference<T>) {
        TraceTrait::<TracedReference<T>>::Trace(this, object as *const rt::c_void);
    }

    /// *
    /// Registers a slot containing a reference to an object allocated on a
    /// compactable space. Such references maybe be arbitrarily moved by the GC.
    ///
    /// \param slot location of reference to object that might be moved by the GC.
    /// The slot must contain an uncompressed pointer.
    #[inline]
    pub unsafe fn RegisterMovableReference<T: Copy>(this: *mut Self, slot: *mut *const T) {
        ((**(this as *const *const Visitor_vtable)).HandleMovableReference)(this, slot as *mut *const rt::c_void);
    }

    #[inline]
    pub unsafe fn TraceImpl<T: Copy>(this: *mut Self, t: *const T) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<T>::internal_GetTraceDescriptor_void_ptr_7fd75(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn Trace_V8Console(this: *mut Self, member: *const BasicMember_V8Console_93c9) {
        let value = BasicMember_V8Console_93c9::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_V8Console(this, value);
    }

    /// *
    /// Registers a weak callback that is invoked during garbage collection.
    ///
    /// \param callback to be invoked.
    /// \param data custom data that is passed to the callback.
    #[inline]
    pub unsafe fn RegisterWeakCallback(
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
    pub unsafe fn DeferTraceToMutatorThreadIfConcurrent(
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
    pub unsafe fn IsConcurrent(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, self_: *const rt::c_void, p2: TraceDescriptor) {}

    #[inline]
    pub unsafe fn VisitWeak(
        this: *mut Self,
        self_: *const rt::c_void,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: *const rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn VisitEphemeron(
        this: *mut Self,
        key: *const rt::c_void,
        value: *const rt::c_void,
        value_desc: TraceDescriptor,
    ) {
    }

    #[inline]
    pub unsafe fn VisitWeakContainer(
        this: *mut Self,
        self_: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn HandleMovableReference(this: *mut Self, p1: *mut *const rt::c_void) {}

    #[inline]
    pub unsafe fn VisitMultipleUncompressedMember(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        // Default implementation merely delegates to Visit().
        let mut it = start as *const i8;
        let end = it.add(len.wrapping_mul(kSizeOfUncompressedMember));
        while it < end {
            'next: {
                let current = it as *const RawPointer;
                let object = RawPointer::LoadAtomic(current);
                if object.is_null() {
                    break 'next;
                }
                ((**(this as *const *const Visitor_vtable)).Visit)(
                    this,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(kSizeOfUncompressedMember);
        }
    }

    #[inline]
    pub unsafe fn VisitMultipleCompressedMember(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe fn(*const rt::c_void) -> TraceDescriptor>,
    ) {
        // Default implementation merely delegates to Visit().
        let mut it = start as *const i8;
        let end = it.add(len.wrapping_mul(kSizeofCompressedMember));
        while it < end {
            'next: {
                let current = it as *const CompressedPointer;
                let object = CompressedPointer::LoadAtomic(current);
                if object.is_null() {
                    break 'next;
                }
                ((**(this as *const *const Visitor_vtable)).Visit)(
                    this,
                    object,
                    rt::known(get_trace_descriptor)(object),
                );
            }
            it = it.add(kSizeofCompressedMember);
        }
    }

    #[inline]
    pub unsafe fn TraceImpl_V8Console(this: *mut Self, t: *const V8Console) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<V8Console>::internal_GetTraceDescriptor_void_ptr_32249(t as *const rt::c_void),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitor_vtable {
    pub destroy: unsafe fn(*mut RootVisitor),
    pub delete: unsafe fn(*mut RootVisitor),
    pub VisitRoot: unsafe fn(*mut RootVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub VisitWeakRoot: unsafe fn(
        *mut RootVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitor {
    pub vptr: *const rt::Table,
}

pub static RootVisitor_VTABLE: rt::Const<(rt::VTable<RootVisitor_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootVisitor_vtable {
        destroy: RootVisitor::dtor,
        delete: |p0| unsafe {
            RootVisitor::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        VisitRoot: |p0, p1, p2, p3| unsafe { RootVisitor::VisitRoot(p0, p1, p2, rt::same_bytes(p3)) },
        VisitWeakRoot: |p0, p1, p2, p3, p4, p5| unsafe {
            RootVisitor::VisitWeakRoot(p0, p1, p2, p3, p4, rt::same_bytes(p5))
        },
    },
},));

impl RootVisitor {
    #[inline]
    pub unsafe fn new(p1: Visitor_Key) -> Self {
        Self { vptr: &raw const RootVisitor_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn Trace<T: Copy>(this: *mut Self, p: *const BasicPersistent<T, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<T, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<T>::internal_GetTraceDescriptor_void_ptr_7fd75(object),
            rt::same_bytes(Self::ExtractLocation::<T, StrongPersistentPolicy>(p)),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_Extract_T_515_d4099<T: Copy>(
        p: *const BasicCrossThreadPersistent<GCed, T>,
    ) -> *const rt::c_void {
        BasicCrossThreadPersistent::<GCed, T>::internal_GetFromGC_const_8b067(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn internal_Extract_T_515_a806f<T: Copy, U: Copy>(
        p: *const BasicCrossThreadPersistent<T, U>,
    ) -> *const rt::c_void {
        BasicCrossThreadPersistent::<T, U>::internal_GetFromGC_const_48e9f(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn internal_Extract_T_515_30285<T: Copy, U: Copy>(p: *const BasicPersistent<T, U>) -> *const rt::c_void {
        BasicPersistent::<T, U>::internal_GetFromGC_const_613c7(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn internal_Extract_T_515_8fd07<T: Copy, U: Copy>(p: *const BasicPersistent<T, U>) -> *const rt::c_void {
        BasicPersistent::<T, U>::internal_GetFromGC_const_366b7(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn ExtractLocation<T: Copy, U: Copy>(p: *const BasicPersistent<T, U>) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_532<T: Copy, WeaknessPolicy: Copy>(
        p: *const BasicCrossThreadPersistent<T, WeaknessPolicy>,
    ) -> SourceLocation {
        BasicCrossThreadPersistent::<T, WeaknessPolicy>::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn Trace_5f88(this: *mut Self, p: *const BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<MicrotaskQueue, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<MicrotaskQueue>::internal_GetTraceDescriptor_void_ptr_04484(object),
            rt::same_bytes(Self::ExtractLocation::<MicrotaskQueue, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_f2d3(this: *mut Self, p: *const BasicPersistent<V8Console, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<V8Console, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<V8Console>::internal_GetTraceDescriptor_void_ptr_32249(object),
            rt::same_bytes(Self::ExtractLocation::<V8Console, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_dcd7(
        this: *mut Self,
        p: *const BasicPersistent<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy>,
    ) {
        let object =
            Self::internal_Extract_T_515_30285::<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<V8Console_CommandLineAPIScope_Data>::internal_GetTraceDescriptor_void_ptr_ea32d(object),
            rt::same_bytes(Self::ExtractLocation::<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7ee9(
        this: *mut Self,
        p: *const BasicPersistent<V8Inspector_ManagedChannel, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<V8Inspector_ManagedChannel, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<V8Inspector_ManagedChannel>::internal_GetTraceDescriptor_void_ptr_d1279(object),
            rt::same_bytes(Self::ExtractLocation::<V8Inspector_ManagedChannel, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_313b(
        this: *mut Self,
        p: *const BasicPersistent<crate::include::v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::include::v8_microtask_queue::MicrotaskQueue,
            WeakPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::include::v8_microtask_queue::MicrotaskQueue>::internal_GetTraceDescriptor_void_ptr_1d6c8(object), Some(Self::HandleWeak_e5b4), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation::<crate::include::v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_4556(this: *mut Self, p: *const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<MicrotaskQueue, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<MicrotaskQueue>::internal_GetTraceDescriptor_void_ptr_04484(object),
            Some(Self::HandleWeak_0968),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<MicrotaskQueue, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn VisitRoot(this: *mut Self, p1: *const rt::c_void, p2: TraceDescriptor, p3: SourceLocation) {}

    #[inline]
    pub unsafe fn VisitWeakRoot(
        this: *mut Self,
        self_: *const rt::c_void,
        p2: TraceDescriptor,
        p3: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: *const rt::c_void,
        p5: SourceLocation,
    ) {
    }

    #[inline]
    pub unsafe fn HandleWeak_e5b4(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak =
            object as *const BasicPersistent<crate::include::v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_MicrotaskQueue_MicrotaskQueue_ptr_const_47_37d58(info, BasicPersistent::<crate::include::v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak)) {
            BasicPersistent::<crate::include::v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_0968(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_MicrotaskQueue_MicrotaskQueue_ptr_const_47_7788f(
            info,
            BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }
}
