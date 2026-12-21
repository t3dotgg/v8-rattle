// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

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
    member_unittest, minor_gc_unittest, persistent_family_unittest, sweeper_unittest, testing_unittest,
    visitor_unittest,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::KeyWithCallback;
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCed, GCedWithInConstructionCallback, Mixin, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, Parent, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    Composite, CompositeWithVtable, GCedMixin, GCedWithComposite, GCedWithCustomWeakCallback,
};
use crate::test_::unittests::heap::cppgc::workloads_unittest::SuperClass;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{EphemeronKey, EphemeronValue};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable;
use rt::{Place as _, Ptr, Text as _};

impl Visitor {
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn trace_g_ced_with_members(
        &self,
        member: Ptr<BasicMember<GCedWithMembers, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = member.get_atomic();
        self.trace_impl_g_ced_with_members(value);
    }

    /// Trace method for WeakMember.
    ///
    /// \param weak_member WeakMember reference weakly retaining an object.
    #[inline]
    pub unsafe fn trace_g_ced_with_members_const(
        &self,
        weak_member: Ptr<BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor(value.cast()),
            Some(Self::handle_weak_plain_g_ced_with_members),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced(&self, weak_member: Ptr<BasicMember<GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<GCed>::get_trace_descriptor(value.cast()),
            Some(Self::handle_weak_plain_g_ced_4),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_3(
        &self,
        weak_member: Ptr<BasicMember<marker_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<marker_unittest::GCed>::get_trace_descriptor(value.cast()),
            Some(Self::handle_weak_plain_g_ced_2),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_2(
        &self,
        weak_member: Ptr<BasicMember<marking_verifier_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<marking_verifier_unittest::GCed>::get_trace_descriptor(value.cast()),
            Some(Self::handle_weak_plain_g_ced_3),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_4(
        &self,
        weak_member: Ptr<BasicMember<visitor_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<visitor_unittest::GCed>::get_trace_descriptor(value.cast()),
            Some(Self::handle_weak_plain_g_ced),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_mixin(
        &self,
        weak_member: Ptr<BasicMember<GCedMixin, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<GCedMixin>::get_trace_descriptor_2(value.cast()),
            Some(Self::handle_weak_plain_g_ced_mixin),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_in_construction_callback(
        &self,
        weak_member: Ptr<BasicMember<GCedWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<GCedWithInConstructionCallback>::get_trace_descriptor(value.cast()),
            Some(Self::handle_weak_plain_g_ced_with_in_construction_callback),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members_2(
        &self,
        weak_member: Ptr<BasicMember<GCedWithMembers, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_void(value.cast()),
            Some(Self::handle_weak_plain_g_ced_with_members_2),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_mixin(&self, weak_member: Ptr<BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>>) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<Mixin>::get_trace_descriptor_2(value.cast()),
            Some(Self::handle_weak_plain_mixin),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_mixin_with_in_construction_callback(
        &self,
        weak_member: Ptr<BasicMember<MixinWithInConstructionCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<MixinWithInConstructionCallback>::get_trace_descriptor_2(value.cast()),
            Some(Self::handle_weak_plain_mixin_with_in_construction_callback),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_super_class(
        &self,
        weak_member: Ptr<BasicMember<SuperClass, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<SuperClass>::get_trace_descriptor(value.cast()),
            Some(Self::handle_weak_plain_super_class),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_5(
        &self,
        weak_member: Ptr<BasicMember<unified_heap_snapshot_unittest::GCed, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
        let value = weak_member.get_atomic();
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        self.dyn_visit_weak(
            value.cast(),
            TraceTraitBase::<unified_heap_snapshot_unittest::GCed>::get_trace_descriptor(value.cast()),
            Some(Self::handle_weak_plain_g_ced_5),
            weak_member.cast(),
        );
    }

    #[inline]
    pub unsafe fn trace_multiple(&self, start: Ptr<BasicMemberGCedWithComposite>, len: usize) {
        self.dyn_visit_multiple_uncompressed_member(
            start.cast(),
            len,
            Some(TraceTraitBase::<GCedWithComposite>::get_trace_descriptor_plain),
        );
    }

    #[inline]
    pub unsafe fn trace_multiple_2(
        &self,
        start: Ptr<BasicMember<GCedWithComposite, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
        len: usize,
    ) {
        self.dyn_visit_multiple_compressed_member(
            start.cast(),
            len,
            Some(TraceTraitBase::<GCedWithComposite>::get_trace_descriptor_plain),
        );
    }

    #[inline]
    pub unsafe fn trace_multiple_ptr_composite(&self, start: Ptr<Composite>, len: usize) {
        for i in 0..len {
            let object = start.add(i);
            TraceTraitBase::<Composite>::trace_composite(self.p(), object.cast());
        }
    }

    #[inline]
    pub unsafe fn trace_multiple_ptr_composite_with_vtable(&self, start: Ptr<CompositeWithVtable>, len: usize) {
        for i in 0..len {
            let object = start.add(i);
            // The object's vtable may be uninitialized in which case the object is
            // not traced.
            if *object.cast::<usize>() == 0 {
                continue;
            }
            TraceTraitBase::<CompositeWithVtable>::trace_composite_with_vtable(self.p(), object.cast());
        }
    }

    /// Registers a weak callback method on the object of type T. See
    /// LivenessBroker for an usage example.
    ///
    /// \param object of type T specifying a weak callback method.
    #[inline]
    pub unsafe fn register_weak_callback_method_g_ced(
        &self,
        object: Ptr<EphemeronPair<ephemeron_pair_unittest::GCed, ephemeron_pair_unittest::GCed>>,
    ) {
        self.dyn_register_weak_callback(Some(Self::weak_callback_method_delegate_plain_g_ced), object.cast());
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_key_with_callback(
        &self,
        object: Ptr<EphemeronPair<KeyWithCallback, ephemeron_pair_unittest::GCed>>,
    ) {
        self.dyn_register_weak_callback(
            Some(Self::weak_callback_method_delegate_plain_key_with_callback),
            object.cast(),
        );
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_mixin(
        &self,
        object: Ptr<EphemeronPair<ephemeron_pair_unittest::Mixin, ephemeron_pair_unittest::Mixin>>,
    ) {
        self.dyn_register_weak_callback(Some(Self::weak_callback_method_delegate_plain_mixin), object.cast());
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_simple_object(
        &self,
        object: Ptr<EphemeronPair<SimpleObject, SimpleObject>>,
    ) {
        self.dyn_register_weak_callback(Some(Self::weak_callback_method_delegate_plain_simple_object), object.cast());
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_ephemeron_key(
        &self,
        object: Ptr<EphemeronPair<EphemeronKey, EphemeronValue>>,
    ) {
        self.dyn_register_weak_callback(Some(Self::weak_callback_method_delegate_plain_ephemeron_key), object.cast());
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_g_ced_with_custom_weak_callback(
        &self,
        object: Ptr<GCedWithCustomWeakCallback>,
    ) {
        self.dyn_register_weak_callback(
            Some(Self::weak_callback_method_delegate_plain_g_ced_with_custom_weak_callback),
            object.cast(),
        );
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_g_ced_with_custom_weak_callback_2(
        &self,
        object: Ptr<minor_gc_unittest::GCedWithCustomWeakCallback>,
    ) {
        self.dyn_register_weak_callback(
            Some(Self::weak_callback_method_delegate_plain_g_ced_with_custom_weak_callback_2),
            object.cast(),
        );
    }

    /// Trace method for EphemeronPair.
    ///
    /// \param ephemeron_pair EphemeronPair reference weakly retaining a key object
    /// and strongly retaining a value object in case the key object is alive.
    #[inline]
    pub unsafe fn trace_ephemeron_pair_mixin(
        &self,
        ephemeron_pair: Ptr<EphemeronPair<ephemeron_pair_unittest::Mixin, ephemeron_pair_unittest::Mixin>>,
    ) {
        self.trace_ephemeron_mixin(ephemeron_pair.key.p(), ephemeron_pair.value.p());
        self.register_weak_callback_method_mixin(ephemeron_pair);
    }

    /// Trace method for a single ephemeron. Used for tracing a raw ephemeron in
    /// which the `key` and `value` are kept separately.
    ///
    /// \param weak_member_key WeakMember reference weakly retaining a key object.
    /// \param member_value Member reference with ephemeron semantics.
    #[inline]
    pub unsafe fn trace_ephemeron_mixin(
        &self,
        weak_member_key: Ptr<BasicMember<ephemeron_pair_unittest::Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
        member_value: Ptr<BasicMember<ephemeron_pair_unittest::Mixin, StrongMemberTag, DijkstraWriteBarrierPolicy>>,
    ) {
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
        let value_desc = TraceTraitBase::<ephemeron_pair_unittest::Mixin>::get_trace_descriptor_2(value.cast());
        let key_base_object_payload =
            TraceTraitBase::<ephemeron_pair_unittest::Mixin>::get_trace_descriptor_2(key.cast()).base_object_payload;
        self.dyn_visit_ephemeron(key_base_object_payload, value.cast(), value_desc);
    }

    pub unsafe fn weak_callback_method_delegate_plain_g_ced(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::weak_callback_method_delegate::<ephemeron_pair_unittest::GCed, ephemeron_pair_unittest::GCed>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn weak_callback_method_delegate_plain_key_with_callback(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::weak_callback_method_delegate::<KeyWithCallback, ephemeron_pair_unittest::GCed>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn weak_callback_method_delegate_plain_mixin(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::weak_callback_method_delegate::<ephemeron_pair_unittest::Mixin, ephemeron_pair_unittest::Mixin>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn weak_callback_method_delegate_plain_simple_object(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::weak_callback_method_delegate::<SimpleObject, SimpleObject>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn weak_callback_method_delegate_plain_ephemeron_key(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::weak_callback_method_delegate::<EphemeronKey, EphemeronValue>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_g_ced_with_custom_weak_callback_2(
        info: LivenessBroker,
        self_: Ptr<rt::c_void>,
    ) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        self_.cast::<GCedWithCustomWeakCallback>().custom_weak_callback_method(info);
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_g_ced_with_custom_weak_callback(
        info: LivenessBroker,
        self_: Ptr<rt::c_void>,
    ) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        self_.cast::<minor_gc_unittest::GCedWithCustomWeakCallback>().custom_weak_callback_method(info);
    }

    pub unsafe fn weak_callback_method_delegate_plain_g_ced_with_custom_weak_callback_2(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::weak_callback_method_delegate_g_ced_with_custom_weak_callback(*p0, Ptr::new(p1))
    }

    pub unsafe fn weak_callback_method_delegate_plain_g_ced_with_custom_weak_callback(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::weak_callback_method_delegate_g_ced_with_custom_weak_callback_2(*p0, Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_with_members(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_g_ced_with_members(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_4(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<GCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_3(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<marking_verifier_unittest::GCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_2(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<marker_unittest::GCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<visitor_unittest::GCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_mixin(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_basic_member::<GCedMixin>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_with_in_construction_callback(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak::<GCedWithInConstructionCallback>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_with_members_2(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_g_ced_with_members(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_mixin(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_basic_member::<Mixin>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_mixin_with_in_construction_callback(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak_basic_member::<MixinWithInConstructionCallback>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_super_class(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<SuperClass>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_5(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<unified_heap_snapshot_unittest::GCed>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_impl_g_ced_with_members(&self, t: Ptr<GCedWithMembers>) {
        if t.is_null() {
            return;
        }
        self.dyn_visit(t.cast(), TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_void(t.cast()));
    }
}

impl RootVisitor {
    #[inline]
    pub unsafe fn trace_cloner_basic_cross_thread_persistent(
        &self,
        p: Ptr<BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cross_thread_persistent(object),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent(
        &self,
        p: Ptr<BasicCrossThreadPersistent<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_void(object),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent(&self, p: Ptr<BasicPersistent<Cloner, StrongPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_weak_persistent(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent_2(&self, p: Ptr<BasicPersistent<Cloner, StrongPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cross_thread_persistent(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent_3(&self, p: Ptr<BasicPersistent<Cloner, StrongPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_weak_cross_thread_persistent(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent(
        &self,
        p: Ptr<BasicPersistent<persistent_family_unittest::GCed, StrongPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_void(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members(&self, p: Ptr<BasicPersistent<GCedWithMembers, StrongPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_root(
            object,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_void(object),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_2(
        &self,
        p: Ptr<BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_g_ced_basic_cross_thread_persistent),
            p.cast(),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_child_basic_cross_thread_persistent(
        &self,
        p: Ptr<BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<Child>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_child_basic_cross_thread_persistent),
            p.cast(),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_cross_thread_persistent_2(
        &self,
        p: Ptr<BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_weak_cross_thread_persistent(object),
            Some(Self::handle_weak_plain_cloner_basic_cross_thread_persistent),
            p.cast(),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_derived_g_ced_basic_cross_thread_persistent(
        &self,
        p: Ptr<BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<DerivedGCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_derived_g_ced_basic_cross_thread_persistent),
            p.cast(),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_3(
        &self,
        p: Ptr<BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_void(object),
            Some(Self::handle_weak_plain_g_ced_basic_cross_thread_persistent_2),
            p.cast(),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_4(
        &self,
        p: Ptr<BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<cross_thread_persistent_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_g_ced_basic_cross_thread_persistent_3),
            p.cast(),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_5(
        &self,
        p: Ptr<BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<sweeper_unittest::GCed<1>>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_g_ced_basic_cross_thread_persistent_4),
            p.cast(),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_parent_basic_cross_thread_persistent(
        &self,
        p: Ptr<BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>>,
    ) {
        let object = Self::extract_basic_cross_thread_persistent_const(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<Parent>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_parent_basic_cross_thread_persistent),
            p.cast(),
            Self::extract_location_basic_cross_thread_persistent(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_2(
        &self,
        p: Ptr<BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_g_ced_basic_persistent),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members_2(&self, p: Ptr<BasicPersistent<GCedWithMembers, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_g_ced_with_members),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_child_basic_persistent(&self, p: Ptr<BasicPersistent<Child, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<Child>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_child_basic_persistent),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent_4(&self, p: Ptr<BasicPersistent<Cloner, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_weak_persistent(object),
            Some(Self::handle_weak_plain_cloner_basic_persistent),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_derived_g_ced_basic_persistent(
        &self,
        p: Ptr<BasicPersistent<member_unittest::DerivedGCed, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<member_unittest::DerivedGCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_derived_g_ced_basic_persistent),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_derived_g_ced_basic_persistent_2(
        &self,
        p: Ptr<BasicPersistent<DerivedGCed, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<DerivedGCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_derived_g_ced_basic_persistent_2),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_destruction_counter(&self, p: Ptr<BasicPersistent<DestructionCounter, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<DestructionCounter>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_destruction_counter),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_7(
        &self,
        p: Ptr<BasicPersistent<member_unittest::GCed, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<member_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_g_ced_basic_persistent_2),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_3(
        &self,
        p: Ptr<BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<marker_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_g_ced_basic_persistent_4),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_4(&self, p: Ptr<BasicPersistent<GCed, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_g_ced_basic_persistent_5),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_5(
        &self,
        p: Ptr<BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_void(object),
            Some(Self::handle_weak_plain_g_ced_basic_persistent_3),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_6(
        &self,
        p: Ptr<BasicPersistent<testing_unittest::GCed, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<testing_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_g_ced_basic_persistent_6),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_mixin(&self, p: Ptr<BasicPersistent<Mixin, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<Mixin>::get_trace_descriptor_2(object),
            Some(Self::handle_weak_plain_mixin),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_parent_basic_persistent(&self, p: Ptr<BasicPersistent<Parent, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<Parent>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_parent_basic_persistent),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_trace_counter(&self, p: Ptr<BasicPersistent<TraceCounter, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<TraceCounter>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_trace_counter),
            p.cast(),
            Self::extract_location(p),
        );
    }

    #[inline]
    pub unsafe fn trace_wrappable(&self, p: Ptr<BasicPersistent<Wrappable, WeakPersistentPolicy>>) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<Wrappable>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_wrappable),
            p.cast(),
            Self::extract_location(p),
        );
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_cross_thread_persistent(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak_g_ced_basic_cross_thread_persistent(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_child_basic_cross_thread_persistent(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak_basic_cross_thread_persistent::<Child>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn handle_weak_cloner_basic_cross_thread_persistent(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) {
        let weak = object.cast::<BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>>();
        if !info.is_heap_object_alive_cloner_2(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    pub unsafe fn handle_weak_plain_cloner_basic_cross_thread_persistent(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak_cloner_basic_cross_thread_persistent(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_derived_g_ced_basic_cross_thread_persistent(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak_basic_cross_thread_persistent::<DerivedGCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_cross_thread_persistent_2(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak_g_ced_basic_cross_thread_persistent(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_cross_thread_persistent_3(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak_basic_cross_thread_persistent::<cross_thread_persistent_unittest::GCed>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_cross_thread_persistent_4(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak_basic_cross_thread_persistent::<sweeper_unittest::GCed<1>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_parent_basic_cross_thread_persistent(
        p0: *const LivenessBroker,
        p1: *const rt::c_void,
    ) {
        Self::handle_weak_basic_cross_thread_persistent::<Parent>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_persistent(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_g_ced_basic_persistent(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_with_members(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) {
        let weak = object.cast::<BasicPersistent<GCedWithMembers, WeakPersistentPolicy>>();
        if !info.is_heap_object_alive_g_ced_with_members(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    pub unsafe fn handle_weak_plain_g_ced_with_members(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_g_ced_with_members(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_child_basic_persistent(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<Child>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn handle_weak_cloner_basic_persistent(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) {
        let weak = object.cast::<BasicPersistent<Cloner, WeakPersistentPolicy>>();
        if !info.is_heap_object_alive_cloner(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    pub unsafe fn handle_weak_plain_cloner_basic_persistent(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_cloner_basic_persistent(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_derived_g_ced_basic_persistent(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<member_unittest::DerivedGCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_derived_g_ced_basic_persistent_2(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<DerivedGCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_destruction_counter(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<DestructionCounter>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_persistent_3(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_g_ced_basic_persistent(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_persistent_2(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<member_unittest::GCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_persistent_4(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<marker_unittest::GCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_persistent_5(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<GCed>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_g_ced_basic_persistent_6(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<testing_unittest::GCed>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn handle_weak_mixin(info: Ptr<LivenessBroker>, object: Ptr<rt::c_void>) {
        let weak = object.cast::<BasicPersistent<Mixin, WeakPersistentPolicy>>();
        if !info.is_heap_object_alive_2(weak.get_from_gc()) {
            weak.clear_from_gc();
        }
    }

    pub unsafe fn handle_weak_plain_mixin(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak_mixin(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_parent_basic_persistent(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<Parent>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_trace_counter(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<TraceCounter>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn handle_weak_plain_wrappable(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<Wrappable>(Ptr::new(p0), Ptr::new(p1))
    }
}
