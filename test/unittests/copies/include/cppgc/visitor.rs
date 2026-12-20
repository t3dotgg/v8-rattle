// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use std::ptr;
use crate::include::cppgc::cross_thread_persistent::BasicCrossThreadPersistent;
use crate::include::cppgc::internal::pointer_policies::{
    DijkstraWriteBarrierPolicy, StrongCrossThreadPersistentPolicy, StrongPersistentPolicy,
    WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{BasicMember, BasicMemberGCedWithComposite};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::{EphemeronPair, RootVisitor, Visitor};
use crate::opaque::{StrongMemberTag, WeakMemberTag};
use crate::test_::unittests::heap::cppgc::{
    cross_thread_persistent_unittest, ephemeron_pair_unittest, marker_unittest, marking_verifier_unittest,
    marking_visitor_unittest, member_unittest, minor_gc_unittest, persistent_family_unittest, sweeper_unittest,
    testing_unittest, visitor_unittest,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{KeyWithCallback, Mixin};
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCed, GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, Parent, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    Composite, CompositeWithVtable, GCedMixin, GCedWithComposite, GCedWithCustomWeakCallback,
};
use crate::test_::unittests::heap::cppgc::workloads_unittest::SuperClass;
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::InlinedObject;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{EphemeronKey, EphemeronValue};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable;

impl EphemeronPair<Mixin, Mixin> {
    #[inline]
    pub unsafe fn clear_key_and_value_if_key_is_dead_mixin(this: *mut Self, broker: *const LivenessBroker) {
        if !LivenessBroker::is_heap_object_alive_basic_member_mixin(broker, &raw const (*this).key) {
            BasicMember::assign_mutrtcvoid(&raw mut (*this).key, ptr::null_mut());
            BasicMember::assign_mutrtcvoid(&raw mut (*this).value, ptr::null_mut());
        }
    }
}

impl Visitor {
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn trace_g_ced_with_members(
        this: *mut Self,
        member: *const BasicMember<GCedWithMembers, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(member);
        Self::trace_impl_g_ced_with_members(this, value);
    }

    /// Trace method for WeakMember.
    ///
    /// \param weak_member WeakMember reference weakly retaining an object.
    #[inline]
    pub unsafe fn trace_g_ced_with_members_const(
        this: *mut Self,
        weak_member: *const BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_with_members),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced(
        this: *mut Self,
        weak_member: *const BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_3(
        this: *mut Self,
        weak_member: *const BasicMember<marker_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<marker_unittest::GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_3),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_2(
        this: *mut Self,
        weak_member: *const BasicMember<marking_verifier_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<marking_verifier_unittest::GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_2),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_4(
        this: *mut Self,
        weak_member: *const BasicMember<visitor_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<visitor_unittest::GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_4),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_mixin(
        this: *mut Self,
        weak_member: *const BasicMember<GCedMixin, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedMixin>::get_trace_descriptor_void(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_mixin),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_in_construction_callback(
        this: *mut Self,
        weak_member: *const BasicMember<GCedWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedWithInConstructionCallback>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_with_in_construction_callback),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members_2(
        this: *mut Self,
        weak_member: *const BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_with_members_2),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_mixin(
        this: *mut Self,
        weak_member: *const BasicMember<marking_visitor_unittest::Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<marking_visitor_unittest::Mixin>::get_trace_descriptor_void(value as *const rt::c_void),
            Some(Self::handle_weak_mixin),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_mixin_with_in_construction_callback(
        this: *mut Self,
        weak_member: *const BasicMember<MixinWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<MixinWithInConstructionCallback>::get_trace_descriptor_void(value as *const rt::c_void),
            Some(Self::handle_weak_mixin_with_in_construction_callback),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_super_class(
        this: *mut Self,
        weak_member: *const BasicMember<SuperClass, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<SuperClass>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_super_class),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_5(
        this: *mut Self,
        weak_member: *const BasicMember<
            unified_heap_snapshot_unittest::GCed,
            WeakMemberTag,
            DijkstraWriteBarrierPolicy,
        >,
    ) {
        let value = BasicMember::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        Self::dyn_visit_weak(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<unified_heap_snapshot_unittest::GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_5),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_multiple(this: *mut Self, start: *const BasicMemberGCedWithComposite, len: usize) {
        Self::dyn_visit_multiple_uncompressed_member(
            this,
            start as *const rt::c_void,
            len,
            Some(TraceTraitBase::<GCedWithComposite>::get_trace_descriptor_g_ced_with_composite),
        );
    }

    #[inline]
    pub unsafe fn trace_multiple_2(
        this: *mut Self,
        start: *const BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy>,
        len: usize,
    ) {
        Self::dyn_visit_multiple_compressed_member(
            this,
            start as *const rt::c_void,
            len,
            Some(TraceTraitBase::<GCedWithComposite>::get_trace_descriptor_g_ced_with_composite),
        );
    }

    /// Trace method for inlined objects that are not allocated themselves but
    /// otherwise follow managed heap layout and have a Trace() method.
    ///
    /// \param object reference of the inlined object.
    #[inline]
    pub unsafe fn trace_object_composite(this: *mut Self, object: *const Composite) {
        TraceTraitBase::<Composite>::trace_composite(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn trace_object_inlined_object(this: *mut Self, object: *const InlinedObject) {
        TraceTraitBase::<InlinedObject>::trace_inlined_object(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn trace_multiple_ptr_composite(this: *mut Self, start: *const Composite, len: usize) {
        for i in 0..len {
            let object = start.add(i);
            TraceTraitBase::<Composite>::trace_composite(this, object as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn trace_multiple_ptr_composite_with_vtable(
        this: *mut Self,
        start: *const CompositeWithVtable,
        len: usize,
    ) {
        for i in 0..len {
            let object = start.add(i);
            // The object's vtable may be uninitialized in which case the object is
            // not traced.
            if *(object as *const usize) == 0 {
                continue;
            }
            TraceTraitBase::<CompositeWithVtable>::trace(this, object as *const rt::c_void);
        }
    }

    /// Registers a weak callback method on the object of type T. See
    /// LivenessBroker for an usage example.
    ///
    /// \param object of type T specifying a weak callback method.
    #[inline]
    pub unsafe fn register_weak_callback_method_g_ced(
        this: *mut Self,
        object: *const EphemeronPair<ephemeron_pair_unittest::GCed, ephemeron_pair_unittest::GCed>,
    ) {
        Self::dyn_register_weak_callback(
            this,
            Some(Self::weak_callback_method_delegate_g_ced),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_key_with_callback(
        this: *mut Self,
        object: *const EphemeronPair<KeyWithCallback, ephemeron_pair_unittest::GCed>,
    ) {
        Self::dyn_register_weak_callback(
            this,
            Some(Self::weak_callback_method_delegate_key_with_callback),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_mixin(this: *mut Self, object: *const EphemeronPair<Mixin, Mixin>) {
        Self::dyn_register_weak_callback(
            this,
            Some(Self::weak_callback_method_delegate_mixin),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_simple_object(
        this: *mut Self,
        object: *const EphemeronPair<SimpleObject, SimpleObject>,
    ) {
        Self::dyn_register_weak_callback(
            this,
            Some(Self::weak_callback_method_delegate_simple_object),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_ephemeron_key(
        this: *mut Self,
        object: *const EphemeronPair<EphemeronKey, EphemeronValue>,
    ) {
        Self::dyn_register_weak_callback(
            this,
            Some(Self::weak_callback_method_delegate_ephemeron_key),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_g_ced_with_custom_weak_callback(
        this: *mut Self,
        object: *const GCedWithCustomWeakCallback,
    ) {
        Self::dyn_register_weak_callback(
            this,
            Some(Self::weak_callback_method_delegate_plain),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_g_ced_with_custom_weak_callback_2(
        this: *mut Self,
        object: *const minor_gc_unittest::GCedWithCustomWeakCallback,
    ) {
        Self::dyn_register_weak_callback(
            this,
            Some(Self::weak_callback_method_delegate_plain_2),
            object as *const rt::c_void,
        );
    }

    /// Trace method for EphemeronPair.
    ///
    /// \param ephemeron_pair EphemeronPair reference weakly retaining a key object
    /// and strongly retaining a value object in case the key object is alive.
    #[inline]
    pub unsafe fn trace_ephemeron_pair_mixin(this: *mut Self, ephemeron_pair: *const EphemeronPair<Mixin, Mixin>) {
        Self::trace_ephemeron_mixin(this, &raw const (*ephemeron_pair).key, &raw const (*ephemeron_pair).value);
        Self::register_weak_callback_method_mixin(this, ephemeron_pair);
    }

    /// Trace method for a single ephemeron. Used for tracing a raw ephemeron in
    /// which the `key` and `value` are kept separately.
    ///
    /// \param weak_member_key WeakMember reference weakly retaining a key object.
    /// \param member_value Member reference with ephemeron semantics.
    #[inline]
    pub unsafe fn trace_ephemeron_mixin(
        this: *mut Self,
        weak_member_key: *const BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>,
        member_value: *const BasicMember<Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>,
    ) {
        let key = BasicMember::get_atomic(weak_member_key);
        if key.is_null() {
            return;
        }
        // `value` must always be non-null.
        let value = BasicMember::get_atomic(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = TraceTraitBase::<Mixin>::get_trace_descriptor_void(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase::<Mixin>::get_trace_descriptor_void(key as *const rt::c_void).base_object_payload;
        Self::dyn_visit_ephemeron(this, key_base_object_payload, value as *const rt::c_void, value_desc);
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_g_ced(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::clear_key_and_value_if_key_is_dead(
            self_ as *mut EphemeronPair<ephemeron_pair_unittest::GCed, ephemeron_pair_unittest::GCed>,
            info,
        );
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_key_with_callback(
        info: *const LivenessBroker,
        self_: *const rt::c_void,
    ) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::clear_key_and_value_if_key_is_dead(
            self_ as *mut EphemeronPair<KeyWithCallback, ephemeron_pair_unittest::GCed>,
            info,
        );
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_mixin(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::<Mixin, Mixin>::clear_key_and_value_if_key_is_dead_mixin(
            self_ as *mut EphemeronPair<Mixin, Mixin>,
            info,
        );
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_simple_object(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::clear_key_and_value_if_key_is_dead(
            self_ as *mut EphemeronPair<SimpleObject, SimpleObject>,
            info,
        );
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_ephemeron_key(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::clear_key_and_value_if_key_is_dead(
            self_ as *mut EphemeronPair<EphemeronKey, EphemeronValue>,
            info,
        );
    }

    pub unsafe fn weak_callback_method_delegate_plain_2(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::weak_callback_method_delegate::<minor_gc_unittest::GCedWithCustomWeakCallback>(*p0, p1)
    }

    pub unsafe fn weak_callback_method_delegate_plain(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::weak_callback_method_delegate::<GCedWithCustomWeakCallback>(*p0, p1)
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_with_members(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced_with_members(
            info,
            <BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get_from_gc_g_ced_with_members(
                weak,
            ),
        ) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_3(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember<marker_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak =
            object as *const BasicMember<marking_verifier_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_4(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember<visitor_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_mixin(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember<GCedMixin, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive_2(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_with_in_construction_callback(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak =
            object as *const BasicMember<GCedWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_with_members_2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced_with_members(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_mixin(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak =
            object as *const BasicMember<marking_visitor_unittest::Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive_2(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_mixin_with_in_construction_callback(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak =
            object as *const BasicMember<MixinWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive_2(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_super_class(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember<SuperClass, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_5(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicMember<unified_heap_snapshot_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicMember::get_from_gc(weak)) {
            BasicMember::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn trace_impl_g_ced_with_composite(this: *mut Self, t: *const GCedWithComposite) {
        if t.is_null() {
            return;
        }
        Self::dyn_visit(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithComposite>::get_trace_descriptor_g_ced_with_composite(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn trace_impl_g_ced_with_members(this: *mut Self, t: *const GCedWithMembers) {
        if t.is_null() {
            return;
        }
        Self::dyn_visit(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members(t as *const rt::c_void),
        );
    }
}

impl RootVisitor {
    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract_2(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_root(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_cross_thread_persistent(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_root(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_cross_thread_persistent(object),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_2(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_root(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_g_ced(object),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<persistent_family_unittest::GCed, StrongPersistentPolicy>,
    ) {
        let object = Self::extract_2(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_root(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<Cloner, StrongPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_root(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_persistent(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent_2(
        this: *mut Self,
        p: *const BasicPersistent<Cloner, StrongPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_root(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_cross_thread_persistent(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent_3(
        this: *mut Self,
        p: *const BasicPersistent<Cloner, StrongPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_root(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_cross_thread_persistent(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_2(
        this: *mut Self,
        p: *const BasicPersistent<persistent_family_unittest::GCed, StrongPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_root(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_g_ced(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members(
        this: *mut Self,
        p: *const BasicPersistent<GCedWithMembers, StrongPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_root(
            this,
            object,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_3(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract_2(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_cross_thread_persistent),
            p as *const rt::c_void,
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_child_basic_cross_thread_persistent(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<Child>::get_trace_descriptor(object),
            Some(Self::handle_weak_child_basic_cross_thread_persistent),
            p as *const rt::c_void,
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_cross_thread_persistent_2(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_cross_thread_persistent(object),
            Some(Self::handle_weak_cloner_basic_cross_thread_persistent),
            p as *const rt::c_void,
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_derived_g_ced_basic_cross_thread_persistent(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<DerivedGCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_derived_g_ced_basic_cross_thread_persistent),
            p as *const rt::c_void,
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_4(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_g_ced(object),
            Some(Self::handle_weak_g_ced_basic_cross_thread_persistent_2),
            p as *const rt::c_void,
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_5(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<cross_thread_persistent_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_cross_thread_persistent_3),
            p as *const rt::c_void,
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_6(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<sweeper_unittest::GCed<1>>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_cross_thread_persistent_4),
            p as *const rt::c_void,
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_parent_basic_cross_thread_persistent(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<Parent>::get_trace_descriptor(object),
            Some(Self::handle_weak_parent_basic_cross_thread_persistent),
            p as *const rt::c_void,
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_3(
        this: *mut Self,
        p: *const BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract_2(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members_2(
        this: *mut Self,
        p: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>,
    ) {
        let object = Self::extract_2(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_with_members),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_child_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<Child, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<Child>::get_trace_descriptor(object),
            Some(Self::handle_weak_child_basic_persistent),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent_4(
        this: *mut Self,
        p: *const BasicPersistent<Cloner, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_persistent(object),
            Some(Self::handle_weak_cloner_basic_persistent),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_derived_g_ced_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<member_unittest::DerivedGCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<member_unittest::DerivedGCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_derived_g_ced_basic_persistent),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_derived_g_ced_basic_persistent_2(
        this: *mut Self,
        p: *const BasicPersistent<DerivedGCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<DerivedGCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_derived_g_ced_basic_persistent_2),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_destruction_counter(
        this: *mut Self,
        p: *const BasicPersistent<DestructionCounter, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<DestructionCounter>::get_trace_descriptor(object),
            Some(Self::handle_weak_destruction_counter),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_8(
        this: *mut Self,
        p: *const BasicPersistent<member_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<member_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent_3),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_4(
        this: *mut Self,
        p: *const BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<marker_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent_4),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_5(
        this: *mut Self,
        p: *const BasicPersistent<GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent_5),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_6(
        this: *mut Self,
        p: *const BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_g_ced(object),
            Some(Self::handle_weak_g_ced_basic_persistent_2),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_7(
        this: *mut Self,
        p: *const BasicPersistent<testing_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<testing_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent_6),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_mixin(
        this: *mut Self,
        p: *const BasicPersistent<marking_visitor_unittest::Mixin, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<marking_visitor_unittest::Mixin>::get_trace_descriptor_void(object),
            Some(Self::handle_weak_mixin),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_parent_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<Parent, WeakPersistentPolicy>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<Parent>::get_trace_descriptor(object),
            Some(Self::handle_weak_parent_basic_persistent),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_trace_counter(this: *mut Self, p: *const BasicPersistent<TraceCounter, WeakPersistentPolicy>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<TraceCounter>::get_trace_descriptor(object),
            Some(Self::handle_weak_trace_counter),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_wrappable(this: *mut Self, p: *const BasicPersistent<Wrappable, WeakPersistentPolicy>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        Self::dyn_visit_weak_root(
            this,
            object,
            TraceTraitBase::<Wrappable>::get_trace_descriptor(object),
            Some(Self::handle_weak_wrappable),
            p as *const rt::c_void,
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object
            as *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced(info, BasicCrossThreadPersistent::get_from_gc_2(weak)) {
            BasicCrossThreadPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_child_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicCrossThreadPersistent::get_from_gc(weak)) {
            BasicCrossThreadPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_cloner_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_cloner_2(info, BasicCrossThreadPersistent::get_from_gc(weak)) {
            BasicCrossThreadPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_derived_g_ced_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicCrossThreadPersistent::get_from_gc(weak)) {
            BasicCrossThreadPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_cross_thread_persistent_2(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object
            as *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced(info, BasicCrossThreadPersistent::get_from_gc(weak)) {
            BasicCrossThreadPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_cross_thread_persistent_3(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object
            as *const BasicCrossThreadPersistent<
                cross_thread_persistent_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >;
        if !LivenessBroker::is_heap_object_alive(info, BasicCrossThreadPersistent::get_from_gc(weak)) {
            BasicCrossThreadPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_cross_thread_persistent_4(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak =
            object as *const BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicCrossThreadPersistent::get_from_gc(weak)) {
            BasicCrossThreadPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_parent_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicCrossThreadPersistent::get_from_gc(weak)) {
            BasicCrossThreadPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced(info, BasicPersistent::get_from_gc_2(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_with_members(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced_with_members(info, BasicPersistent::get_from_gc_2(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_child_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Child, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_cloner_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Cloner, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_cloner(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_derived_g_ced_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<member_unittest::DerivedGCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_derived_g_ced_basic_persistent_2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<DerivedGCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_destruction_counter(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<DestructionCounter, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_3(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<member_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_4(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_5(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_6(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<testing_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_mixin(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<marking_visitor_unittest::Mixin, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_2(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_parent_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Parent, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_trace_counter(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<TraceCounter, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_wrappable(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Wrappable, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive(info, BasicPersistent::get_from_gc(weak)) {
            BasicPersistent::clear_from_gc(weak);
        }
    }
}
