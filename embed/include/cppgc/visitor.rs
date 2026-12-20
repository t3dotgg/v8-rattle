// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h
// What libv8.so has in another form than include/cppgc/visitor.rs, or alone.

use super::*;
use crate::include::v8_microtask_queue;
use crate::include::cppgc::persistent;
use crate::include::cppgc::liveness_broker::IsHeapObjectAlive;
use crate::include::v8_inspector::ManagedChannel;
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{CommandLineAPIScopeData, V8Console};

impl<K: Copy, V: Copy> EphemeronPair<K, V> {
    #[inline]
    pub unsafe fn clear_key_and_value_if_key_is_dead(this: *mut Self, broker: *const LivenessBroker)
    where
        LivenessBroker: IsHeapObjectAlive<K>,
    {
        if !LivenessBroker::is_heap_object_alive_basic_member::<K>(broker, &raw const (*this).key) {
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

impl Visitor {
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn trace<T: Copy>(
        this: *mut Self,
        member: *const BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) where
        Self: TraceImpl<T>,
    {
        let value = <BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>>::get_atomic(member);
        <Self as TraceImpl<T>>::trace_impl(this, value);
    }

    /// Trace method for UncompressedMember.
    ///
    /// \param member UncompressedMember reference retaining an object.
    #[inline]
    pub unsafe fn trace_3<T: Copy>(
        this: *mut Self,
        member: *const BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>,
    ) where
        Self: TraceImplMovableSampledGCed<T>,
    {
        let value = BasicMember::<T, StrongMemberTag, DijkstraWriteBarrierPolicy, DisabledCheckingPolicy, RawPointer>::get_atomic(member);
        <Self as TraceImplMovableSampledGCed<T>>::trace_impl(this, value);
    }

    /// Trace method for EphemeronPair.
    ///
    /// \param ephemeron_pair EphemeronPair reference weakly retaining a key object
    /// and strongly retaining a value object in case the key object is alive.
    #[inline]
    pub unsafe fn trace_ephemeron_pair<K: Copy, V: Copy>(this: *mut Self, ephemeron_pair: *const EphemeronPair<K, V>)
    where
        Self: TraceEphemeron<K, V> + RegisterWeakCallbackMethod<K, V>,
    {
        <Self as TraceEphemeron<K, V>>::trace_ephemeron(
            this,
            &raw const (*ephemeron_pair).key,
            &raw const (*ephemeron_pair).value,
        );
        <Self as RegisterWeakCallbackMethod<K, V>>::register_weak_callback_method(this, ephemeron_pair);
    }

    /// Trace method that strongifies a WeakMember.
    ///
    /// \param weak_member WeakMember reference retaining an object.
    #[inline]
    pub unsafe fn trace_strongly<T: Copy>(
        this: *mut Self,
        weak_member: *const BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) where
        Self: TraceImpl<T>,
    {
        let value = <BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get_atomic(weak_member);
        <Self as TraceImpl<T>>::trace_impl(this, value);
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_g_ced<T: Copy, U: Copy>(
        info: *const LivenessBroker,
        self_: *const rt::c_void,
    ) where
        LivenessBroker: IsHeapObjectAlive<T>,
    {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::<T, U>::clear_key_and_value_if_key_is_dead(self_ as *mut EphemeronPair<T, U>, info);
    }

    /// Registers a weak callback that is invoked during garbage collection.
    ///
    /// \param callback to be invoked.
    /// \param data custom data that is passed to the callback.
    #[inline]
    pub unsafe fn register_weak_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
    }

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
        callback: Option<unsafe extern "C" fn(*mut Self, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        // By default tracing is not deferred.
        false
    }

    #[inline]
    pub unsafe fn visit_weak(
        this: *mut Self,
        self_: *const rt::c_void,
        p2: TraceDescriptor,
        p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: *const rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn visit_weak_container(
        this: *mut Self,
        self_: *const rt::c_void,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
    }

    #[inline]
    pub unsafe fn visit_multiple_uncompressed_member(
        this: *mut Self,
        start: *const rt::c_void,
        len: usize,
        get_trace_descriptor: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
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
        get_trace_descriptor: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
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

    #[inline]
    pub unsafe fn trace_impl_v8_console(this: *mut Self, t: *const V8Console) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<V8Console>::get_trace_descriptor(t as *const rt::c_void),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut Visitor),
    pub delete: unsafe extern "C" fn(*mut Visitor),
    pub register_weak_callback: unsafe extern "C" fn(
        *mut Visitor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub defer_trace_to_mutator_thread_if_concurrent: unsafe extern "C" fn(
        *mut Visitor,
        *const rt::c_void,
        Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
        usize,
    ) -> bool,
    pub is_concurrent: unsafe extern "C" fn(*const Visitor) -> bool,
    pub visit: unsafe extern "C" fn(*mut Visitor, *const rt::c_void, TraceDescriptor),
    pub visit_weak: unsafe extern "C" fn(
        *mut Visitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe extern "C" fn(*mut Visitor, *const rt::c_void, *const rt::c_void, TraceDescriptor),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut Visitor,
        *const rt::c_void,
        TraceDescriptor,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut Visitor, *mut *const rt::c_void),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut Visitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut Visitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
    ),
}

unsafe extern "C" fn visitor_vtable_destroy(p0: *mut Visitor) { Visitor::destroy(p0) }

unsafe extern "C" fn visitor_vtable_delete(p0: *mut Visitor) {
    Visitor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn visitor_vtable_register_weak_callback(
    p0: *mut Visitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    Visitor::register_weak_callback(p0, p1, p2)
}

unsafe extern "C" fn visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    Visitor::defer_trace_to_mutator_thread_if_concurrent(p0, p1, p2, p3)
}

unsafe extern "C" fn visitor_vtable_is_concurrent(p0: *const Visitor) -> bool { Visitor::is_concurrent(p0) }

unsafe extern "C" fn visitor_vtable_visit(p0: *mut Visitor, p1: *const rt::c_void, p2: TraceDescriptor) {
    Visitor::visit(p0, p1, p2)
}

unsafe extern "C" fn visitor_vtable_visit_weak(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    Visitor::visit_weak(p0, p1, p2, p3, p4)
}

unsafe extern "C" fn visitor_vtable_visit_ephemeron(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: TraceDescriptor,
) {
    Visitor::visit_ephemeron(p0, p1, p2, p3)
}

unsafe extern "C" fn visitor_vtable_visit_weak_container(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: TraceDescriptor,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    Visitor::visit_weak_container(p0, p1, p2, p3, p4, p5)
}

unsafe extern "C" fn visitor_vtable_handle_movable_reference(p0: *mut Visitor, p1: *mut *const rt::c_void) {
    Visitor::handle_movable_reference(p0, p1)
}

unsafe extern "C" fn visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    Visitor::visit_multiple_uncompressed_member(p0, p1, p2, p3)
}

unsafe extern "C" fn visitor_vtable_visit_multiple_compressed_member(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> TraceDescriptor>,
) {
    Visitor::visit_multiple_compressed_member(p0, p1, p2, p3)
}

pub static VISITOR_VTABLE: rt::Const<(rt::VTable<VisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: VisitorVtable {
        destroy: visitor_vtable_destroy,
        delete: visitor_vtable_delete,
        register_weak_callback: visitor_vtable_register_weak_callback,
        defer_trace_to_mutator_thread_if_concurrent: visitor_vtable_defer_trace_to_mutator_thread_if_concurrent,
        is_concurrent: visitor_vtable_is_concurrent,
        visit: visitor_vtable_visit,
        visit_weak: visitor_vtable_visit_weak,
        visit_ephemeron: visitor_vtable_visit_ephemeron,
        visit_weak_container: visitor_vtable_visit_weak_container,
        handle_movable_reference: visitor_vtable_handle_movable_reference,
        visit_multiple_uncompressed_member: visitor_vtable_visit_multiple_uncompressed_member,
        visit_multiple_compressed_member: visitor_vtable_visit_multiple_compressed_member,
    },
},));

pub trait TraceImpl<T>: Sized {
    unsafe fn trace_impl(this: *mut Visitor, t: *const T);
}

pub trait TraceImplMovableSampledGCed<T>: Sized {
    unsafe fn trace_impl(this: *mut Visitor, t: *const T);
}

pub trait TraceEphemeron<KeyType, ValueType>: Sized {
    unsafe fn trace_ephemeron(
        this: *mut Visitor,
        weak_member_key: *const BasicMember<KeyType, WeakMemberTag, DijkstraWriteBarrierPolicy>,
        member_value: *const BasicMember<ValueType, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    );
}

rt::forward!(Visitor as TraceImpl<V8Console>: trace_impl(this: *mut Self, t: *const V8Console) = Self::trace_impl_v8_console);

impl RootVisitor {
    #[inline]
    pub unsafe fn trace_console_delegate(
        this: *mut Self,
        p: *const BasicPersistent<ConsoleDelegate, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<ConsoleDelegate, StrongPersistentPolicy>, ConsoleDelegate>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<ConsoleDelegate>::get_trace_descriptor_void(object),
            rt::same_bytes(Self::extract_location::<ConsoleDelegate, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_microtask_queue_3(
        this: *mut Self,
        p: *const BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>, MicrotaskQueue>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<MicrotaskQueue>::get_trace_descriptor(object),
            rt::same_bytes(Self::extract_location::<MicrotaskQueue, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_v8_console(this: *mut Self, p: *const BasicPersistent<V8Console, StrongPersistentPolicy>) {
        let object = Self::extract::<BasicPersistent<V8Console, StrongPersistentPolicy>, V8Console>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<V8Console>::get_trace_descriptor(object),
            rt::same_bytes(Self::extract_location::<V8Console, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_command_line_api_scope_data(
        this: *mut Self,
        p: *const BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy>,
            CommandLineAPIScopeData,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<CommandLineAPIScopeData>::get_trace_descriptor(object),
            rt::same_bytes(Self::extract_location::<CommandLineAPIScopeData, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_managed_channel(
        this: *mut Self,
        p: *const BasicPersistent<ManagedChannel, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<ManagedChannel, StrongPersistentPolicy>, ManagedChannel>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<ManagedChannel>::get_trace_descriptor(object),
            rt::same_bytes(Self::extract_location::<ManagedChannel, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_microtask_queue(
        this: *mut Self,
        p: *const BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>,
            v8_microtask_queue::MicrotaskQueue,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<v8_microtask_queue::MicrotaskQueue>::get_trace_descriptor(object),
            Some(Self::handle_weak_c_microtask_queue),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_microtask_queue_2(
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
            Some(Self::handle_weak_c_microtask_queue_2),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<MicrotaskQueue, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn visit_weak_root(
        this: *mut Self,
        self_: *const rt::c_void,
        p2: TraceDescriptor,
        p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: *const rt::c_void,
        p5: SourceLocation,
    ) {
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent<PointerType: Copy, T: Copy>(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) where
        LivenessBroker: IsHeapObjectAlive<T>,
        PointerType: GetFromGc_2<T> + ClearFromGc,
    {
        let weak = object as *const PointerType;
        if !<LivenessBroker as IsHeapObjectAlive<T>>::is_heap_object_alive(
            info,
            <PointerType as GetFromGc_2<T>>::get_from_gc(weak),
        ) {
            <PointerType as ClearFromGc>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_3<PointerType: Copy, T: Copy>(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) where
        LivenessBroker: IsHeapObjectAlive<T>,
        PointerType: GetFromGc<T> + ClearFromGc,
    {
        let weak = object as *const PointerType;
        if !<LivenessBroker as IsHeapObjectAlive<T>>::is_heap_object_alive(
            info,
            <PointerType as GetFromGc<T>>::get_from_gc(weak),
        ) {
            <PointerType as ClearFromGc>::clear_from_gc(weak);
        }
    }

    pub unsafe extern "C" fn handle_weak_c_microtask_queue(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_g_ced_basic_persistent_3::<
            BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>,
            v8_microtask_queue::MicrotaskQueue,
        >(p0, p1)
    }

    pub unsafe extern "C" fn handle_weak_c_microtask_queue_2(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_g_ced_basic_persistent_3::<
            BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>,
            MicrotaskQueue,
        >(p0, p1)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut RootVisitor),
    pub delete: unsafe extern "C" fn(*mut RootVisitor),
    pub visit_root: unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void, TraceDescriptor, usize),
    pub visit_weak_root: unsafe extern "C" fn(
        *mut RootVisitor,
        *const rt::c_void,
        TraceDescriptor,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        usize,
    ),
}

unsafe extern "C" fn root_visitor_vtable_destroy(p0: *mut RootVisitor) { RootVisitor::destroy(p0) }

unsafe extern "C" fn root_visitor_vtable_delete(p0: *mut RootVisitor) {
    RootVisitor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn root_visitor_vtable_visit_root(
    p0: *mut RootVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: usize,
) {
    RootVisitor::visit_root(p0, p1, p2, rt::same_bytes(p3))
}

unsafe extern "C" fn root_visitor_vtable_visit_weak_root(
    p0: *mut RootVisitor,
    p1: *const rt::c_void,
    p2: TraceDescriptor,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
    p5: usize,
) {
    RootVisitor::visit_weak_root(p0, p1, p2, p3, p4, rt::same_bytes(p5))
}

pub static ROOT_VISITOR_VTABLE: rt::Const<(rt::VTable<RootVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RootVisitorVtable {
        destroy: root_visitor_vtable_destroy,
        delete: root_visitor_vtable_delete,
        visit_root: root_visitor_vtable_visit_root,
        visit_weak_root: root_visitor_vtable_visit_weak_root,
    },
},));

rt::forward!(RootVisitor as persistent::Trace<ConsoleDelegate, StrongPersistentPolicy>: trace(this: *mut Self, p: *const BasicPersistent<ConsoleDelegate, StrongPersistentPolicy>) = Self::trace_console_delegate);

rt::forward!(RootVisitor as persistent::Trace<MicrotaskQueue, StrongPersistentPolicy>: trace(this: *mut Self, p: *const BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>) = Self::trace_microtask_queue_3);

rt::forward!(RootVisitor as persistent::Trace<V8Console, StrongPersistentPolicy>: trace(this: *mut Self, p: *const BasicPersistent<V8Console, StrongPersistentPolicy>) = Self::trace_v8_console);

rt::forward!(RootVisitor as persistent::Trace<CommandLineAPIScopeData, StrongPersistentPolicy>: trace(this: *mut Self, p: *const BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy>) = Self::trace_command_line_api_scope_data);

rt::forward!(RootVisitor as persistent::Trace<ManagedChannel, StrongPersistentPolicy>: trace(this: *mut Self, p: *const BasicPersistent<ManagedChannel, StrongPersistentPolicy>) = Self::trace_managed_channel);

rt::forward!(RootVisitor as persistent::Trace<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>: trace(this: *mut Self, p: *const BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>) = Self::trace_microtask_queue);

rt::forward!(RootVisitor as persistent::Trace<MicrotaskQueue, WeakPersistentPolicy>: trace(this: *mut Self, p: *const BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>) = Self::trace_microtask_queue_2);

pub trait ClearFromGc: Sized {
    unsafe fn clear_from_gc(this: *const Self);
}
