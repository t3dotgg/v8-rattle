// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h
// What libv8.so has in another form than include/cppgc/visitor.rs, or alone.

use super::*;
use crate::include::v8_microtask_queue;
use crate::include::cppgc::persistent::{TraceMixin, Trace_2};
use crate::include::cppgc::trace_trait::GetTraceDescriptor;
use crate::include::v8_inspector::ManagedChannel;
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{CommandLineAPIScopeData, V8Console};

impl Visitor {
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn trace<T: Copy>(&self, member: Ptr<BasicMember<T, StrongMemberTag, DijkstraWriteBarrierPolicy>>)
    where
        Self: TraceImpl<T>,
    {
        let value = member.get_atomic();
        <Self as TraceImpl<T>>::trace_impl(self, value);
    }

    /// Trace method for EphemeronPair.
    ///
    /// \param ephemeron_pair EphemeronPair reference weakly retaining a key object
    /// and strongly retaining a value object in case the key object is alive.
    #[inline]
    pub unsafe fn trace_ephemeron_pair<K: Copy, V: Copy>(&self, ephemeron_pair: Ptr<EphemeronPair<K, V>>)
    where
        Self: TraceEphemeron<K, V> + RegisterWeakCallbackMethod<K, V>,
    {
        <Self as TraceEphemeron<K, V>>::trace_ephemeron(self, ephemeron_pair.key.p(), ephemeron_pair.value.p());
        <Self as RegisterWeakCallbackMethod<K, V>>::register_weak_callback_method(self, ephemeron_pair);
    }

    /// Trace method that strongifies a WeakMember.
    ///
    /// \param weak_member WeakMember reference retaining an object.
    #[inline]
    pub unsafe fn trace_strongly<T: Copy>(
        &self,
        weak_member: Ptr<BasicMember<T, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) where
        Self: TraceImpl<T>,
    {
        let value = weak_member.get_atomic();
        <Self as TraceImpl<T>>::trace_impl(self, value);
    }

    /// Registers a weak callback that is invoked during garbage collection.
    ///
    /// \param callback to be invoked.
    /// \param data custom data that is passed to the callback.
    #[inline]
    pub unsafe fn register_weak_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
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
        &self,
        parameter: Ptr<rt::c_void>,
        callback: Option<unsafe extern "C" fn(*mut Self, *const rt::c_void)>,
        deferred_size: usize,
    ) -> bool {
        // By default tracing is not deferred.
        false
    }

    #[inline]
    pub unsafe fn visit_weak(
        &self,
        self_: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        weak_member: Ptr<rt::c_void>,
    ) {
    }

    #[inline]
    pub unsafe fn visit_weak_container(
        &self,
        self_: Ptr<rt::c_void>,
        strong_desc: TraceDescriptor,
        weak_desc: TraceDescriptor,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
    }

    #[inline]
    pub unsafe fn visit_multiple_uncompressed_member(
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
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
                ((*self.p().cast::<Ptr<VisitorVtable>>()).visit)(
                    self.p().raw(),
                    object.raw(),
                    rt::known(get_trace_descriptor)(object.raw()),
                );
            }
            it = it.add(SIZE_OF_UNCOMPRESSED_MEMBER);
        }
    }

    #[inline]
    pub unsafe fn visit_multiple_compressed_member(
        &self,
        start: Ptr<rt::c_void>,
        len: usize,
        get_trace_descriptor: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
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
                ((*self.p().cast::<Ptr<VisitorVtable>>()).visit)(
                    self.p().raw(),
                    object.raw(),
                    rt::known(get_trace_descriptor)(object.raw()),
                );
            }
            it = it.add(SIZEOF_COMPRESSED_MEMBER);
        }
    }

    #[inline]
    pub unsafe fn trace_impl_v8_console(&self, t: Ptr<V8Console>) {
        if t.is_null() {
            return;
        }
        ((*self.p().cast::<Ptr<VisitorVtable>>()).visit)(
            self.p().raw(),
            t.raw() as *const rt::c_void,
            rt::same_bytes(TraceTraitBase::<V8Console>::get_trace_descriptor(t.cast())),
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
    pub visit: unsafe extern "C" fn(*mut Visitor, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak: unsafe extern "C" fn(
        *mut Visitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub visit_ephemeron: unsafe extern "C" fn(*mut Visitor, *const rt::c_void, *const rt::c_void, rt::Words<u64, u64>),
    pub visit_weak_container: unsafe extern "C" fn(
        *mut Visitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
    ),
    pub handle_movable_reference: unsafe extern "C" fn(*mut Visitor, *mut Ptr<rt::c_void>),
    pub visit_multiple_uncompressed_member: unsafe extern "C" fn(
        *mut Visitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
    pub visit_multiple_compressed_member: unsafe extern "C" fn(
        *mut Visitor,
        *const rt::c_void,
        usize,
        Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
    ),
}

unsafe extern "C" fn visitor_vtable_destroy(p0: *mut Visitor) { (*p0).destroy() }

unsafe extern "C" fn visitor_vtable_delete(p0: *mut Visitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn visitor_vtable_register_weak_callback(
    p0: *mut Visitor,
    p1: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p2: *const rt::c_void,
) {
    (*p0).register_weak_callback(p1, Ptr::new(p2))
}

unsafe extern "C" fn visitor_vtable_defer_trace_to_mutator_thread_if_concurrent(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    p3: usize,
) -> bool {
    (*p0).defer_trace_to_mutator_thread_if_concurrent(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn visitor_vtable_is_concurrent(p0: *const Visitor) -> bool { (*p0).is_concurrent() }

unsafe extern "C" fn visitor_vtable_visit(p0: *mut Visitor, p1: *const rt::c_void, p2: rt::Words<u64, u64>) {
    (*p0).visit(Ptr::new(p1), rt::same_bytes(p2))
}

unsafe extern "C" fn visitor_vtable_visit_weak(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
) {
    (*p0).visit_weak(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4))
}

unsafe extern "C" fn visitor_vtable_visit_ephemeron(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: *const rt::c_void,
    p3: rt::Words<u64, u64>,
) {
    (*p0).visit_ephemeron(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn visitor_vtable_visit_weak_container(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: rt::Words<u64, u64>,
    p4: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p5: *const rt::c_void,
) {
    (*p0).visit_weak_container(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3), p4, Ptr::new(p5))
}

unsafe extern "C" fn visitor_vtable_handle_movable_reference(p0: *mut Visitor, p1: *mut Ptr<rt::c_void>) {
    (*p0).handle_movable_reference(Ptr::new(p1))
}

unsafe extern "C" fn visitor_vtable_visit_multiple_uncompressed_member(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    (*p0).visit_multiple_uncompressed_member(Ptr::new(p1), p2, p3)
}

unsafe extern "C" fn visitor_vtable_visit_multiple_compressed_member(
    p0: *mut Visitor,
    p1: *const rt::c_void,
    p2: usize,
    p3: Option<unsafe extern "C" fn(*const rt::c_void) -> rt::Words<u64, u64>>,
) {
    (*p0).visit_multiple_compressed_member(Ptr::new(p1), p2, p3)
}

pub static VISITOR_VTABLE: rt::Const<(rt::VTable<VisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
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
    unsafe fn trace_impl(&self, t: Ptr<T>);
}

pub trait TraceImplMovableSampledGCed<T>: Sized {
    unsafe fn trace_impl(&self, t: Ptr<T>);
}

pub trait TraceEphemeron<KeyType, ValueType>: Sized {
    unsafe fn trace_ephemeron(
        &self,
        weak_member_key: Ptr<BasicMember<KeyType, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
        member_value: Ptr<BasicMember<ValueType, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    );
}

rt::forward!(Visitor as TraceImpl<V8Console>: trace_impl(&self, t: Ptr<V8Console>) = Self::trace_impl_v8_console);

impl RootVisitor {
    #[inline]
    pub unsafe fn trace_console_delegate(&self, p: Ptr<BasicPersistent<ConsoleDelegate, StrongPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_root)(
            self.p().raw(),
            object.raw(),
            rt::same_bytes(TraceTraitBase::<ConsoleDelegate>::get_trace_descriptor_2(object)),
            rt::same_bytes(Self::extract_location(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_microtask_queue_3(&self, p: Ptr<BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_root)(
            self.p().raw(),
            object.raw(),
            rt::same_bytes(TraceTraitBase::<MicrotaskQueue>::get_trace_descriptor(object)),
            rt::same_bytes(Self::extract_location(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_v8_console(&self, p: Ptr<BasicPersistent<V8Console, StrongPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_root)(
            self.p().raw(),
            object.raw(),
            rt::same_bytes(TraceTraitBase::<V8Console>::get_trace_descriptor(object)),
            rt::same_bytes(Self::extract_location(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_command_line_api_scope_data(
        &self,
        p: Ptr<BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_root)(
            self.p().raw(),
            object.raw(),
            rt::same_bytes(TraceTraitBase::<CommandLineAPIScopeData>::get_trace_descriptor(object)),
            rt::same_bytes(Self::extract_location(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_managed_channel(&self, p: Ptr<BasicPersistent<ManagedChannel, StrongPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_root)(
            self.p().raw(),
            object.raw(),
            rt::same_bytes(TraceTraitBase::<ManagedChannel>::get_trace_descriptor(object)),
            rt::same_bytes(Self::extract_location(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_microtask_queue(
        &self,
        p: Ptr<BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_weak_root)(
            self.p().raw(),
            object.raw(),
            rt::same_bytes(TraceTraitBase::<v8_microtask_queue::MicrotaskQueue>::get_trace_descriptor(object)),
            Some(Self::handle_weak_c_microtask_queue),
            p.raw() as *const rt::c_void,
            rt::same_bytes(Self::extract_location(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_microtask_queue_2(&self, p: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        ((*self.p().cast::<Ptr<RootVisitorVtable>>()).visit_weak_root)(
            self.p().raw(),
            object.raw(),
            rt::same_bytes(TraceTraitBase::<MicrotaskQueue>::get_trace_descriptor(object)),
            Some(Self::handle_weak_c_microtask_queue_2),
            p.raw() as *const rt::c_void,
            rt::same_bytes(Self::extract_location(p)),
        );
    }

    #[inline]
    pub unsafe fn visit_weak_root(
        &self,
        self_: Ptr<rt::c_void>,
        p2: TraceDescriptor,
        p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        weak_root: Ptr<rt::c_void>,
        p5: SourceLocation,
    ) {
    }

    #[inline]
    pub unsafe fn handle_weak_basic_cross_thread_persistent<T: Copy>(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        let weak = object.cast::<BasicCrossThreadPersistent<T, WeakCrossThreadPersistentPolicy>>();
        if !info.is_heap_object_alive(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    #[inline]
    pub unsafe fn handle_weak<T: Copy>(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        let weak = object.cast::<BasicPersistent<T, WeakPersistentPolicy>>();
        if !info.is_heap_object_alive(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    pub unsafe extern "C" fn handle_weak_c_microtask_queue(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<v8_microtask_queue::MicrotaskQueue>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe extern "C" fn handle_weak_c_microtask_queue_2(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<MicrotaskQueue>(Ptr::new(p0), Ptr::new(p1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RootVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut RootVisitor),
    pub delete: unsafe extern "C" fn(*mut RootVisitor),
    pub visit_root: unsafe extern "C" fn(*mut RootVisitor, *const rt::c_void, rt::Words<u64, u64>, u64),
    pub visit_weak_root: unsafe extern "C" fn(
        *mut RootVisitor,
        *const rt::c_void,
        rt::Words<u64, u64>,
        Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        *const rt::c_void,
        u64,
    ),
}

unsafe extern "C" fn root_visitor_vtable_destroy(p0: *mut RootVisitor) { (*p0).destroy() }

unsafe extern "C" fn root_visitor_vtable_delete(p0: *mut RootVisitor) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn root_visitor_vtable_visit_root(
    p0: *mut RootVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: u64,
) {
    (*p0).visit_root(Ptr::new(p1), rt::same_bytes(p2), rt::same_bytes(p3))
}

unsafe extern "C" fn root_visitor_vtable_visit_weak_root(
    p0: *mut RootVisitor,
    p1: *const rt::c_void,
    p2: rt::Words<u64, u64>,
    p3: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    p4: *const rt::c_void,
    p5: u64,
) {
    (*p0).visit_weak_root(Ptr::new(p1), rt::same_bytes(p2), p3, Ptr::new(p4), rt::same_bytes(p5))
}

pub static ROOT_VISITOR_VTABLE: rt::Const<(rt::VTable<RootVisitorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RootVisitorVtable {
        destroy: root_visitor_vtable_destroy,
        delete: root_visitor_vtable_delete,
        visit_root: root_visitor_vtable_visit_root,
        visit_weak_root: root_visitor_vtable_visit_weak_root,
    },
},));

rt::forward!(RootVisitor as TraceMixin<ConsoleDelegate>: trace(&self, p: Ptr<BasicPersistent<ConsoleDelegate, StrongPersistentPolicy>>) = Self::trace_console_delegate);

rt::forward!(RootVisitor as Trace_2<MicrotaskQueue>: trace(&self, p: Ptr<BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>>) = Self::trace_microtask_queue_3);

rt::forward!(RootVisitor as Trace_2<V8Console>: trace(&self, p: Ptr<BasicPersistent<V8Console, StrongPersistentPolicy>>) = Self::trace_v8_console);

rt::forward!(RootVisitor as Trace_2<CommandLineAPIScopeData>: trace(&self, p: Ptr<BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy>>) = Self::trace_command_line_api_scope_data);

rt::forward!(RootVisitor as Trace_2<ManagedChannel>: trace(&self, p: Ptr<BasicPersistent<ManagedChannel, StrongPersistentPolicy>>) = Self::trace_managed_channel);

rt::forward!(RootVisitor as persistent::Trace<v8_microtask_queue::MicrotaskQueue>: trace(&self, p: Ptr<BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>>) = Self::trace_microtask_queue);

rt::forward!(RootVisitor as persistent::Trace<MicrotaskQueue>: trace(&self, p: Ptr<BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>>) = Self::trace_microtask_queue_2);
