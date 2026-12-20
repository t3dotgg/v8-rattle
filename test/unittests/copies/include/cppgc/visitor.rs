// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent, BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMemberGCedMixin, BasicMemberGCedWeakMemberTag, BasicMemberGCedWeakMemberTag_2, BasicMemberGCedWeakMemberTag_3,
    BasicMemberGCedWeakMemberTag_7, BasicMemberGCedWeakMemberTag_8, BasicMemberGCedWithCompositeCompressedPointer,
    BasicMemberGCedWithCompositeRawPointer, BasicMemberGCedWithInConstructionCallbackWeakMemberTag,
    BasicMemberGCedWithMembers, BasicMemberGCedWithMembersConst, BasicMemberMixinStrongMemberTag_4,
    BasicMemberMixinWeakMemberTag, BasicMemberMixinWeakMemberTag_2,
    BasicMemberMixinWithInConstructionCallbackWeakMemberTag, BasicMemberSuperClass,
};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::{EphemeronPair, RootVisitor, RootVisitorVtable, Visitor, VisitorVtable};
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
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::InlinedObject;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{EphemeronKey, EphemeronValue};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable;

impl Visitor {
    /// *
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn trace_g_ced_with_members(this: *mut Self, member: *const BasicMemberGCedWithMembers) {
        let value = BasicMemberGCedWithMembers::get_atomic(member);
        Self::trace_impl_g_ced_with_members(this, value);
    }

    /// *
    /// Trace method for WeakMember.
    ///
    /// \param weak_member WeakMember reference weakly retaining an object.
    #[inline]
    pub unsafe fn trace_g_ced_with_members_const(this: *mut Self, weak_member: *const BasicMemberGCedWithMembersConst) {
        let value = BasicMemberGCedWithMembersConst::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_with_members),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced(this: *mut Self, weak_member: *const BasicMemberGCedWeakMemberTag) {
        let value = BasicMemberGCedWeakMemberTag::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_3(this: *mut Self, weak_member: *const BasicMemberGCedWeakMemberTag_2) {
        let value = BasicMemberGCedWeakMemberTag_2::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<marker_unittest::GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_3),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_2(this: *mut Self, weak_member: *const BasicMemberGCedWeakMemberTag_3) {
        let value = BasicMemberGCedWeakMemberTag_3::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<marking_verifier_unittest::GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_2),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_4(this: *mut Self, weak_member: *const BasicMemberGCedWeakMemberTag_7) {
        let value = BasicMemberGCedWeakMemberTag_7::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<visitor_unittest::GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_4),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_mixin(this: *mut Self, weak_member: *const BasicMemberGCedMixin) {
        let value = BasicMemberGCedMixin::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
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
        weak_member: *const BasicMemberGCedWithInConstructionCallbackWeakMemberTag,
    ) {
        let value = BasicMemberGCedWithInConstructionCallbackWeakMemberTag::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedWithInConstructionCallback>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_with_in_construction_callback),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members_2(this: *mut Self, weak_member: *const BasicMemberGCedWithMembersConst) {
        let value = BasicMemberGCedWithMembersConst::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_with_members_2),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_mixin(this: *mut Self, weak_member: *const BasicMemberMixinWeakMemberTag_2) {
        let value = BasicMemberMixinWeakMemberTag_2::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<Mixin>::get_trace_descriptor_void(value as *const rt::c_void),
            Some(Self::handle_weak_mixin),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_mixin_with_in_construction_callback(
        this: *mut Self,
        weak_member: *const BasicMemberMixinWithInConstructionCallbackWeakMemberTag,
    ) {
        let value = BasicMemberMixinWithInConstructionCallbackWeakMemberTag::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<MixinWithInConstructionCallback>::get_trace_descriptor_void(value as *const rt::c_void),
            Some(Self::handle_weak_mixin_with_in_construction_callback),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_super_class(this: *mut Self, weak_member: *const BasicMemberSuperClass) {
        let value = BasicMemberSuperClass::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<SuperClass>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_super_class),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_5(this: *mut Self, weak_member: *const BasicMemberGCedWeakMemberTag_8) {
        let value = BasicMemberGCedWeakMemberTag_8::get_atomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit_weak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<unified_heap_snapshot_unittest::GCed>::get_trace_descriptor(value as *const rt::c_void),
            Some(Self::handle_weak_g_ced_5),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn trace_multiple(this: *mut Self, start: *const BasicMemberGCedWithCompositeRawPointer, len: usize) {
        ((**(this as *const *const VisitorVtable)).visit_multiple_uncompressed_member)(
            this,
            start as *const rt::c_void,
            len,
            Some(TraceTraitBase::<GCedWithComposite>::get_trace_descriptor_g_ced_with_composite),
        );
    }

    #[inline]
    pub unsafe fn trace_multiple_2(
        this: *mut Self,
        start: *const BasicMemberGCedWithCompositeCompressedPointer,
        len: usize,
    ) {
        ((**(this as *const *const VisitorVtable)).visit_multiple_compressed_member)(
            this,
            start as *const rt::c_void,
            len,
            Some(TraceTraitBase::<GCedWithComposite>::get_trace_descriptor_g_ced_with_composite),
        );
    }

    /// *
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

    /// *
    /// Registers a weak callback method on the object of type T. See
    /// LivenessBroker for an usage example.
    ///
    /// \param object of type T specifying a weak callback method.
    #[inline]
    pub unsafe fn register_weak_callback_method_g_ced(
        this: *mut Self,
        object: *const EphemeronPair<ephemeron_pair_unittest::GCed, ephemeron_pair_unittest::GCed>,
    ) {
        ((**(this as *const *const VisitorVtable)).register_weak_callback)(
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
        ((**(this as *const *const VisitorVtable)).register_weak_callback)(
            this,
            Some(Self::weak_callback_method_delegate_key_with_callback),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn register_weak_callback_method_mixin(
        this: *mut Self,
        object: *const EphemeronPair<ephemeron_pair_unittest::Mixin, ephemeron_pair_unittest::Mixin>,
    ) {
        ((**(this as *const *const VisitorVtable)).register_weak_callback)(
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
        ((**(this as *const *const VisitorVtable)).register_weak_callback)(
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
        ((**(this as *const *const VisitorVtable)).register_weak_callback)(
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
        ((**(this as *const *const VisitorVtable)).register_weak_callback)(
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
        ((**(this as *const *const VisitorVtable)).register_weak_callback)(
            this,
            Some(Self::weak_callback_method_delegate_plain_2),
            object as *const rt::c_void,
        );
    }

    /// *
    /// Trace method for EphemeronPair.
    ///
    /// \param ephemeron_pair EphemeronPair reference weakly retaining a key object
    /// and strongly retaining a value object in case the key object is alive.
    #[inline]
    pub unsafe fn trace_ephemeron_pair_mixin(
        this: *mut Self,
        ephemeron_pair: *const EphemeronPair<ephemeron_pair_unittest::Mixin, ephemeron_pair_unittest::Mixin>,
    ) {
        Self::trace_ephemeron_mixin(this, &raw const (*ephemeron_pair).key, &raw const (*ephemeron_pair).value);
        Self::register_weak_callback_method_mixin(this, ephemeron_pair);
    }

    /// *
    /// Trace method for a single ephemeron. Used for tracing a raw ephemeron in
    /// which the `key` and `value` are kept separately.
    ///
    /// \param weak_member_key WeakMember reference weakly retaining a key object.
    /// \param member_value Member reference with ephemeron semantics.
    #[inline]
    pub unsafe fn trace_ephemeron_mixin(
        this: *mut Self,
        weak_member_key: *const BasicMemberMixinWeakMemberTag,
        member_value: *const BasicMemberMixinStrongMemberTag_4,
    ) {
        let key = BasicMemberMixinWeakMemberTag::get_atomic(weak_member_key);
        if key.is_null() {
            return;
        }
        // `value` must always be non-null.
        let value = BasicMemberMixinStrongMemberTag_4::get_atomic(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc =
            TraceTraitBase::<ephemeron_pair_unittest::Mixin>::get_trace_descriptor_void(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase::<ephemeron_pair_unittest::Mixin>::get_trace_descriptor_void(key as *const rt::c_void)
                .base_object_payload;
        ((**(this as *const *const VisitorVtable)).visit_ephemeron)(
            this,
            key_base_object_payload,
            value as *const rt::c_void,
            value_desc,
        );
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_g_ced(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::<ephemeron_pair_unittest::GCed, ephemeron_pair_unittest::GCed>::clear_key_and_value_if_key_is_dead(self_ as *mut EphemeronPair<ephemeron_pair_unittest::GCed, ephemeron_pair_unittest::GCed>, info);
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_key_with_callback(
        info: *const LivenessBroker,
        self_: *const rt::c_void,
    ) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::<KeyWithCallback, ephemeron_pair_unittest::GCed>::clear_key_and_value_if_key_is_dead(
            self_ as *mut EphemeronPair<KeyWithCallback, ephemeron_pair_unittest::GCed>,
            info,
        );
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_mixin(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::<ephemeron_pair_unittest::Mixin, ephemeron_pair_unittest::Mixin>::clear_key_and_value_if_key_is_dead(self_ as *mut EphemeronPair<ephemeron_pair_unittest::Mixin, ephemeron_pair_unittest::Mixin>, info);
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_simple_object(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::<SimpleObject, SimpleObject>::clear_key_and_value_if_key_is_dead(
            self_ as *mut EphemeronPair<SimpleObject, SimpleObject>,
            info,
        );
    }

    #[inline]
    pub unsafe fn weak_callback_method_delegate_ephemeron_key(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See handle_weak.
        EphemeronPair::<EphemeronKey, EphemeronValue>::clear_key_and_value_if_key_is_dead(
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
        let weak = object as *const BasicMemberGCedWithMembersConst;
        if !LivenessBroker::is_heap_object_alive_g_ced_with_members(
            info,
            BasicMemberGCedWithMembersConst::get_from_gc_g_ced_with_members(weak),
        ) {
            BasicMemberGCedWithMembersConst::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMemberGCedWeakMemberTag;
        if !LivenessBroker::is_heap_object_alive::<GCed>(info, BasicMemberGCedWeakMemberTag::get_from_gc(weak)) {
            BasicMemberGCedWeakMemberTag::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_3(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMemberGCedWeakMemberTag_2;
        if !LivenessBroker::is_heap_object_alive::<marker_unittest::GCed>(
            info,
            BasicMemberGCedWeakMemberTag_2::get_from_gc(weak),
        ) {
            BasicMemberGCedWeakMemberTag_2::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMemberGCedWeakMemberTag_3;
        if !LivenessBroker::is_heap_object_alive::<marking_verifier_unittest::GCed>(
            info,
            BasicMemberGCedWeakMemberTag_3::get_from_gc(weak),
        ) {
            BasicMemberGCedWeakMemberTag_3::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_4(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMemberGCedWeakMemberTag_7;
        if !LivenessBroker::is_heap_object_alive::<visitor_unittest::GCed>(
            info,
            BasicMemberGCedWeakMemberTag_7::get_from_gc(weak),
        ) {
            BasicMemberGCedWeakMemberTag_7::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_mixin(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMemberGCedMixin;
        if !LivenessBroker::is_heap_object_alive_g_ced_mixin(info, BasicMemberGCedMixin::get_from_gc(weak)) {
            BasicMemberGCedMixin::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_with_in_construction_callback(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicMemberGCedWithInConstructionCallbackWeakMemberTag;
        if !LivenessBroker::is_heap_object_alive_g_ced_with_in_construction_callback(
            info,
            BasicMemberGCedWithInConstructionCallbackWeakMemberTag::get_from_gc(weak),
        ) {
            BasicMemberGCedWithInConstructionCallbackWeakMemberTag::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_with_members_2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMemberGCedWithMembersConst;
        if !LivenessBroker::is_heap_object_alive_g_ced_with_members(
            info,
            BasicMemberGCedWithMembersConst::get_from_gc(weak),
        ) {
            BasicMemberGCedWithMembersConst::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_mixin(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMemberMixinWeakMemberTag_2;
        if !LivenessBroker::is_heap_object_alive_mixin::<Mixin>(
            info,
            BasicMemberMixinWeakMemberTag_2::get_from_gc(weak),
        ) {
            BasicMemberMixinWeakMemberTag_2::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_mixin_with_in_construction_callback(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicMemberMixinWithInConstructionCallbackWeakMemberTag;
        if !LivenessBroker::is_heap_object_alive_mixin_with_in_construction_callback(
            info,
            BasicMemberMixinWithInConstructionCallbackWeakMemberTag::get_from_gc(weak),
        ) {
            BasicMemberMixinWithInConstructionCallbackWeakMemberTag::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_super_class(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMemberSuperClass;
        if !LivenessBroker::is_heap_object_alive_super_class(info, BasicMemberSuperClass::get_from_gc(weak)) {
            BasicMemberSuperClass::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_5(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMemberGCedWeakMemberTag_8;
        if !LivenessBroker::is_heap_object_alive::<unified_heap_snapshot_unittest::GCed>(
            info,
            BasicMemberGCedWeakMemberTag_8::get_from_gc(weak),
        ) {
            BasicMemberGCedWeakMemberTag_8::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn trace_impl_g_ced_with_composite(this: *mut Self, t: *const GCedWithComposite) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const VisitorVtable)).visit)(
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
        ((**(this as *const *const VisitorVtable)).visit)(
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
        let object = Self::extract_2::<
            BasicCrossThreadPersistent<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>,
            persistent_family_unittest::GCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                persistent_family_unittest::GCed,
                StrongCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_cross_thread_persistent(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy>, Cloner>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_cross_thread_persistent(object),
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                Cloner,
                StrongCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_2(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicCrossThreadPersistent<persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>,
            persistent_family_unittest::GCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_g_ced(object),
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                persistent_family_unittest::GCed,
                StrongCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<persistent_family_unittest::GCed, StrongPersistentPolicy>,
    ) {
        let object = Self::extract_2::<
            BasicPersistent<persistent_family_unittest::GCed, StrongPersistentPolicy>,
            persistent_family_unittest::GCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            rt::same_bytes(Self::extract_location::<persistent_family_unittest::GCed, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<Cloner, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<Cloner, StrongPersistentPolicy>, Cloner>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_persistent(object),
            rt::same_bytes(Self::extract_location::<Cloner, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent_2(
        this: *mut Self,
        p: *const BasicPersistent<Cloner, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<Cloner, StrongPersistentPolicy>, Cloner>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_cross_thread_persistent(object),
            rt::same_bytes(Self::extract_location::<Cloner, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent_3(
        this: *mut Self,
        p: *const BasicPersistent<Cloner, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<Cloner, StrongPersistentPolicy>, Cloner>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_cross_thread_persistent(object),
            rt::same_bytes(Self::extract_location::<Cloner, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_2(
        this: *mut Self,
        p: *const BasicPersistent<persistent_family_unittest::GCed, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicPersistent<persistent_family_unittest::GCed, StrongPersistentPolicy>,
            persistent_family_unittest::GCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_g_ced(object),
            rt::same_bytes(Self::extract_location::<persistent_family_unittest::GCed, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members(
        this: *mut Self,
        p: *const BasicPersistent<GCedWithMembers, StrongPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<GCedWithMembers, StrongPersistentPolicy>, GCedWithMembers>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_root)(
            this,
            object,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members(object),
            rt::same_bytes(Self::extract_location::<GCedWithMembers, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_3(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract_2::<
            BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>,
            persistent_family_unittest::GCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_cross_thread_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                persistent_family_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_child_basic_cross_thread_persistent(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>, Child>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<Child>::get_trace_descriptor(object),
            Some(Self::handle_weak_child_basic_cross_thread_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                Child,
                WeakCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_cross_thread_persistent_2(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>, Cloner>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_cross_thread_persistent(object),
            Some(Self::handle_weak_cloner_basic_cross_thread_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                Cloner,
                WeakCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_derived_g_ced_basic_cross_thread_persistent(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let object =
            Self::extract::<BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>, DerivedGCed>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<DerivedGCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_derived_g_ced_basic_cross_thread_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                DerivedGCed,
                WeakCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_4(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>,
            persistent_family_unittest::GCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_g_ced(object),
            Some(Self::handle_weak_g_ced_basic_cross_thread_persistent_2),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                persistent_family_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_5(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>,
            cross_thread_persistent_unittest::GCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<cross_thread_persistent_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_cross_thread_persistent_3),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                cross_thread_persistent_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_cross_thread_persistent_6(
        this: *mut Self,
        p: *const BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy,
    ) {
        let object =
            Self::extract::<BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy, sweeper_unittest::GCed<1>>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<sweeper_unittest::GCed<1>>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_cross_thread_persistent_4),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                sweeper_unittest::GCed<1>,
                WeakCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_parent_basic_cross_thread_persistent(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>, Parent>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<Parent>::get_trace_descriptor(object),
            Some(Self::handle_weak_parent_basic_cross_thread_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location_basic_cross_thread_persistent::<
                Parent,
                WeakCrossThreadPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_3(
        this: *mut Self,
        p: *const BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract_2::<
            BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>,
            persistent_family_unittest::GCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<persistent_family_unittest::GCed, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_with_members_2(
        this: *mut Self,
        p: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>,
    ) {
        let object = Self::extract_2::<BasicPersistent<GCedWithMembers, WeakPersistentPolicy>, GCedWithMembers>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<GCedWithMembers>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_with_members),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<GCedWithMembers, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_child_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<Child, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<Child, WeakPersistentPolicy>, Child>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<Child>::get_trace_descriptor(object),
            Some(Self::handle_weak_child_basic_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<Child, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_cloner_basic_persistent_4(
        this: *mut Self,
        p: *const BasicPersistent<Cloner, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<Cloner, WeakPersistentPolicy>, Cloner>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_persistent(object),
            Some(Self::handle_weak_cloner_basic_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<Cloner, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_derived_g_ced_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<member_unittest::DerivedGCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicPersistent<member_unittest::DerivedGCed, WeakPersistentPolicy>,
            member_unittest::DerivedGCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<member_unittest::DerivedGCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_derived_g_ced_basic_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<member_unittest::DerivedGCed, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_derived_g_ced_basic_persistent_2(
        this: *mut Self,
        p: *const BasicPersistent<DerivedGCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<DerivedGCed, WeakPersistentPolicy>, DerivedGCed>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<DerivedGCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_derived_g_ced_basic_persistent_2),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<DerivedGCed, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_destruction_counter(
        this: *mut Self,
        p: *const BasicPersistent<DestructionCounter, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<DestructionCounter, WeakPersistentPolicy>, DestructionCounter>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<DestructionCounter>::get_trace_descriptor(object),
            Some(Self::handle_weak_destruction_counter),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<DestructionCounter, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_8(
        this: *mut Self,
        p: *const BasicPersistent<member_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object =
            Self::extract::<BasicPersistent<member_unittest::GCed, WeakPersistentPolicy>, member_unittest::GCed>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<member_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent_3),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<member_unittest::GCed, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_4(
        this: *mut Self,
        p: *const BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object =
            Self::extract::<BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy>, marker_unittest::GCed>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<marker_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent_4),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<marker_unittest::GCed, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_5(
        this: *mut Self,
        p: *const BasicPersistent<GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<GCed, WeakPersistentPolicy>, GCed>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent_5),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<GCed, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_6(
        this: *mut Self,
        p: *const BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>,
            persistent_family_unittest::GCed,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_g_ced(object),
            Some(Self::handle_weak_g_ced_basic_persistent_2),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<persistent_family_unittest::GCed, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_g_ced_basic_persistent_7(
        this: *mut Self,
        p: *const BasicPersistent<testing_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object =
            Self::extract::<BasicPersistent<testing_unittest::GCed, WeakPersistentPolicy>, testing_unittest::GCed>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<testing_unittest::GCed>::get_trace_descriptor(object),
            Some(Self::handle_weak_g_ced_basic_persistent_6),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<testing_unittest::GCed, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_mixin(this: *mut Self, p: *const BasicPersistent<Mixin, WeakPersistentPolicy>) {
        let object = Self::extract::<BasicPersistent<Mixin, WeakPersistentPolicy>, Mixin>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<Mixin>::get_trace_descriptor_void(object),
            Some(Self::handle_weak_mixin),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<Mixin, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_parent_basic_persistent(
        this: *mut Self,
        p: *const BasicPersistent<Parent, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<BasicPersistent<Parent, WeakPersistentPolicy>, Parent>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<Parent>::get_trace_descriptor(object),
            Some(Self::handle_weak_parent_basic_persistent),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<Parent, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_trace_counter(this: *mut Self, p: *const BasicPersistent<TraceCounter, WeakPersistentPolicy>) {
        let object = Self::extract::<BasicPersistent<TraceCounter, WeakPersistentPolicy>, TraceCounter>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<TraceCounter>::get_trace_descriptor(object),
            Some(Self::handle_weak_trace_counter),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<TraceCounter, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn trace_wrappable(this: *mut Self, p: *const BasicPersistent<Wrappable, WeakPersistentPolicy>) {
        let object = Self::extract::<BasicPersistent<Wrappable, WeakPersistentPolicy>, Wrappable>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<Wrappable>::get_trace_descriptor(object),
            Some(Self::handle_weak_wrappable),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<Wrappable, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object
            as *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced_2(info, BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>::get_from_gc_2(weak)) {
            BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_child_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_child(
            info,
            BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_cloner_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_cloner_2(
            info,
            BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_derived_g_ced_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_derived_g_ced::<DerivedGCed>(
            info,
            BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_cross_thread_persistent_2(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object
            as *const BasicCrossThreadPersistent<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced_2(info, BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>::get_from_gc(weak)) {
            BasicCrossThreadPersistent::<persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>::clear_from_gc(weak);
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
        if !LivenessBroker::is_heap_object_alive::<cross_thread_persistent_unittest::GCed>(info, BasicCrossThreadPersistent::<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>::get_from_gc(weak)) {
            BasicCrossThreadPersistent::<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_cross_thread_persistent_4(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy;
        if !LivenessBroker::is_heap_object_alive_g_ced(
            info,
            BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::get_from_gc(weak),
        ) {
            BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_parent_basic_cross_thread_persistent(
        info: *const LivenessBroker,
        object: *const rt::c_void,
    ) {
        let weak = object as *const BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_parent(
            info,
            BasicCrossThreadPersistent::<Parent, WeakCrossThreadPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicCrossThreadPersistent::<Parent, WeakCrossThreadPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced_2(
            info,
            BasicPersistent::<persistent_family_unittest::GCed, WeakPersistentPolicy>::get_from_gc_2(weak),
        ) {
            BasicPersistent::<persistent_family_unittest::GCed, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_with_members(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced_with_members(
            info,
            BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::get_from_gc_2(weak),
        ) {
            BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_child_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Child, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_child(
            info,
            BasicPersistent::<Child, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<Child, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_cloner_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Cloner, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_cloner(
            info,
            BasicPersistent::<Cloner, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<Cloner, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_derived_g_ced_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<member_unittest::DerivedGCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_derived_g_ced::<member_unittest::DerivedGCed>(
            info,
            BasicPersistent::<member_unittest::DerivedGCed, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<member_unittest::DerivedGCed, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_derived_g_ced_basic_persistent_2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<DerivedGCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_derived_g_ced::<DerivedGCed>(
            info,
            BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_destruction_counter(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<DestructionCounter, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_destruction_counter(
            info,
            BasicPersistent::<DestructionCounter, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<DestructionCounter, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_3(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<member_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive::<member_unittest::GCed>(
            info,
            BasicPersistent::<member_unittest::GCed, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<member_unittest::GCed, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_4(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive::<marker_unittest::GCed>(
            info,
            BasicPersistent::<marker_unittest::GCed, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<marker_unittest::GCed, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_5(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive::<GCed>(
            info,
            BasicPersistent::<GCed, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<GCed, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_g_ced_2(
            info,
            BasicPersistent::<persistent_family_unittest::GCed, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<persistent_family_unittest::GCed, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_g_ced_basic_persistent_6(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<testing_unittest::GCed, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive::<testing_unittest::GCed>(
            info,
            BasicPersistent::<testing_unittest::GCed, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<testing_unittest::GCed, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_mixin(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Mixin, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_mixin::<Mixin>(
            info,
            BasicPersistent::<Mixin, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<Mixin, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_parent_basic_persistent(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Parent, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_parent(
            info,
            BasicPersistent::<Parent, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<Parent, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_trace_counter(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<TraceCounter, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_trace_counter(
            info,
            BasicPersistent::<TraceCounter, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<TraceCounter, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }

    #[inline]
    pub unsafe fn handle_weak_wrappable(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Wrappable, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_wrappable(
            info,
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }
}
