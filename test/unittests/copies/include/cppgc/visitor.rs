// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent, BasicCrossThreadPersistent_GCed_1_1c30, BasicCrossThreadPersistent_GCed_1_85ff,
};
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::internal::pointer_policies::{
    StrongCrossThreadPersistentPolicy, StrongPersistentPolicy, WeakCrossThreadPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMember_2195, BasicMember_22e9, BasicMember_24a8, BasicMember_3dfe, BasicMember_4353, BasicMember_501a,
    BasicMember_5294, BasicMember_9364, BasicMember_992f, BasicMember_BaseWithoutName_a71d,
    BasicMember_CompactableGCed_056e, BasicMember_CompactableGCed_9dbc, BasicMember_EphemeronKey_9bf4,
    BasicMember_EphemeronValue_a9bb, BasicMember_GCedMixin_b234, BasicMember_GCedWithCallback_146f,
    BasicMember_GCedWithCallback_1b63, BasicMember_GCedWithMembers_a876, BasicMember_GCed_04ec, BasicMember_GCed_06c3,
    BasicMember_GCed_3332, BasicMember_GCed_4522, BasicMember_GCed_53e2, BasicMember_GCed_5bc5, BasicMember_GCed_673e,
    BasicMember_GCed_78d7, BasicMember_GCed_96c5, BasicMember_GCed_adc7, BasicMember_GCed_ccab, BasicMember_GCed_ddf7,
    BasicMember_GCed_f324, BasicMember_KeyWithCallback_cbc6, BasicMember_Large_757b, BasicMember_LinkedNode_fd3e,
    BasicMember_Mixin_4200, BasicMember_Mixin_c8b2, BasicMember_Mixin_e394, BasicMember_PointsBack_77e0,
    BasicMember_SimpleGCedBase_9e4f, BasicMember_SimpleObject_8bcc, BasicMember_SimpleObject_aa68,
    BasicMember_Small_7548, BasicMember_SubData_7dce, BasicMember_SuperClass_223c, BasicMember_b5a8, BasicMember_cfe0,
    BasicMember_f489,
};
use crate::include::cppgc::persistent::{
    BasicPersistent, BasicPersistent_1e16, BasicPersistent_3387, BasicPersistent_3820, BasicPersistent_73b6,
    BasicPersistent_7b03, BasicPersistent_7c3f, BasicPersistent_9da4, BasicPersistent_GCedHolder_GCed_7fe2,
    BasicPersistent_GCedHolder_Mixin_1b77, BasicPersistent_GCed_131072_161b,
    BasicPersistent_GCed_1_StrongPersistentPolicy, BasicPersistent_GCed_240_StrongPersistentPolicy,
    BasicPersistent_GCed_256_StrongPersistentPolicy, BasicPersistent_GCed_8_StrongPersistentPolicy,
    BasicPersistent_Large_StrongPersistentPolicy, BasicPersistent_SimpleGCed_16_0d75,
    BasicPersistent_Small_StrongPersistentPolicy, BasicPersistent_aa38, BasicPersistent_b189, BasicPersistent_f07d,
};
use crate::include::cppgc::trace_trait::{
    TraceTraitBase, TraceTraitBase_CompactableHolder_1, TraceTraitBase_CompactableHolder_10,
    TraceTraitBase_CompactableHolder_3, TraceTraitBase_GCedWithInlinedArray_Large,
    TraceTraitBase_GCedWithInlinedArray_Small, TraceTraitBase_InlinedObject_Large, TraceTraitBase_InlinedObject_Small,
    internal_TraceTraitBase_Inner_a0f52, internal_TraceTraitBase_Inner_c3c83,
};
use crate::include::cppgc::visitor::{EphemeronPair, RootVisitor, RootVisitor_vtable, Visitor, Visitor_vtable};
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    LargeSampledObject, MovableSampledGCed, MovableSampledHolder,
};
use crate::test_::unittests::heap::cppgc::compactor_unittest::{CompactableGCed, CompactableHolder};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, NotConcurrentlyTraceable, TraceTrait_WeakTableBacking, WeakTable,
    WeakTableBacking, WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, GCed, KeyWithCallback, Mixin,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner, Foo, GCedWithFinalizer};
use crate::test_::unittests::heap::cppgc::marker_unittest::{
    GCedWithCallback, Holder, ObjectWithEphemeronPair, SimpleObject,
};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{
    GCedWithCallbackAndChild, Holder_GCedWithCallbackAndChild,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithInlinedArray, InConstructionWithYoungRef, InlinedObject, InlinedObject_Inner,
    NestedInConstructionWithYoungRef_0, SimpleGCed, SimpleGCedBase,
};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, Parent, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{GCedWithMixin, LinkedNode};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    Composite, CompositeWithVtable, GCedMixin, GCedWithComposite, GCedWithCompositeWithVtable,
    GCedWithCustomWeakCallback, GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable,
    GCedWithMultipleMember,
};
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{
    NonTraceableGCed, TraceTrait_NonTraceableGCed, TraceTrait_TraceableGCed, TraceableGCed,
};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainer, EphemeronContainerBacking, EphemeronKey, EphemeronValue,
    ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithWeakMember,
    TraceTrait_EphemeronContainerBacking, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{GCedWithHeapRef, Wrappable, WrappedData};

impl EphemeronPair<GCed, GCed> {
    #[inline]
    pub unsafe fn cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_0f30c(
        this: *mut Self,
        broker: *const LivenessBroker,
    ) {
        if !LivenessBroker::IsHeapObjectAlive_GCed_BasicMember_GCed_673e_ref(broker, &raw const (*this).key) {
            BasicMember_GCed_673e::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).key,
                std::ptr::null_mut::<rt::c_void>(),
            );
            BasicMember_GCed_78d7::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).value,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }
}

impl EphemeronPair<KeyWithCallback, GCed> {
    #[inline]
    pub unsafe fn cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_cbb86(
        this: *mut Self,
        broker: *const LivenessBroker,
    ) {
        if !LivenessBroker::IsHeapObjectAlive_KeyWithCallback_BasicMember_KeyWithCallback_cbc6_ref(
            broker,
            &raw const (*this).key,
        ) {
            BasicMember_KeyWithCallback_cbc6::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).key,
                std::ptr::null_mut::<rt::c_void>(),
            );
            BasicMember_GCed_78d7::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).value,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }
}

impl EphemeronPair<Mixin, Mixin> {
    #[inline]
    pub unsafe fn cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_c5421(
        this: *mut Self,
        broker: *const LivenessBroker,
    ) {
        if !LivenessBroker::IsHeapObjectAlive_Mixin(broker, &raw const (*this).key) {
            BasicMember_Mixin_e394::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).key,
                std::ptr::null_mut::<rt::c_void>(),
            );
            BasicMember_Mixin_c8b2::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).value,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }
}

impl EphemeronPair<SimpleObject, SimpleObject> {
    #[inline]
    pub unsafe fn cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_7fd2c(
        this: *mut Self,
        broker: *const LivenessBroker,
    ) {
        if !LivenessBroker::IsHeapObjectAlive_SimpleObject_BasicMember_SimpleObject_aa68_ref(
            broker,
            &raw const (*this).key,
        ) {
            BasicMember_SimpleObject_aa68::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).key,
                std::ptr::null_mut::<rt::c_void>(),
            );
            BasicMember_SimpleObject_8bcc::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).value,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }
}

impl EphemeronPair<EphemeronKey, EphemeronValue> {
    #[inline]
    pub unsafe fn cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_54ff0(
        this: *mut Self,
        broker: *const LivenessBroker,
    ) {
        if !LivenessBroker::IsHeapObjectAlive_EphemeronKey_BasicMember_EphemeronKey_9bf4_ref(
            broker,
            &raw const (*this).key,
        ) {
            BasicMember_EphemeronKey_9bf4::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).key,
                std::ptr::null_mut::<rt::c_void>(),
            );
            BasicMember_EphemeronValue_a9bb::internal_op_assign_mutrtcvoid_c920b(
                &raw mut (*this).value,
                std::ptr::null_mut::<rt::c_void>(),
            );
        }
    }
}

impl Visitor {
    /// *
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn Trace_ConcurrentlyTraceable(this: *mut Self, member: *const BasicMember_cfe0) {
        let value = BasicMember_cfe0::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_ConcurrentlyTraceable(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_96c5_ref(this: *mut Self, member: *const BasicMember_GCed_96c5) {
        let value = BasicMember_GCed_96c5::internal_GetAtomic_const_35b4d(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_cf5bc(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed(this: *mut Self, member: *const BasicMember_GCed_04ec) {
        let value = BasicMember_GCed_04ec::internal_GetAtomic_const_35b4d(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_40bcb(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_ddf7_ref(this: *mut Self, member: *const BasicMember_GCed_ddf7) {
        let value = BasicMember_GCed_ddf7::internal_GetAtomic_const_35b4d(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_f20f7(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_ccab_ref(this: *mut Self, member: *const BasicMember_GCed_ccab) {
        let value = BasicMember_GCed_ccab::internal_GetAtomic_const_35b4d(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_38a18(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_3332_ref(this: *mut Self, member: *const BasicMember_GCed_3332) {
        let value = BasicMember_GCed_3332::internal_GetAtomic_const_35b4d(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_970e2(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithCallback(this: *mut Self, member: *const BasicMember_GCedWithCallback_146f) {
        let value = BasicMember_GCedWithCallback_146f::internal_GetAtomic_const_35b4d(member);
        Self::cppgc_TraceImpl_GCedWithCallback_GCedWithCallback_ptr_443_611a1(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithCallback_BasicMember_GCedWithCallback_1b63_ref(
        this: *mut Self,
        member: *const BasicMember_GCedWithCallback_1b63,
    ) {
        let value = BasicMember_GCedWithCallback_1b63::internal_GetAtomic_const_35b4d(member);
        Self::cppgc_TraceImpl_GCedWithCallback_GCedWithCallback_ptr_443_c54d1(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithCallbackAndChild(this: *mut Self, member: *const BasicMember_9364) {
        let value = BasicMember_9364::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_GCedWithCallbackAndChild(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithFinalizer(this: *mut Self, member: *const BasicMember_2195) {
        let value = BasicMember_2195::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_GCedWithFinalizer(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithInConstructionCallback(this: *mut Self, member: *const BasicMember_4353) {
        let value = BasicMember_4353::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_GCedWithInConstructionCallback(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithMembers(this: *mut Self, member: *const BasicMember_GCedWithMembers_a876) {
        let value = BasicMember_GCedWithMembers_a876::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_GCedWithMembers(this, value);
    }

    #[inline]
    pub unsafe fn Trace_LinkedNode(this: *mut Self, member: *const BasicMember_LinkedNode_fd3e) {
        let value = BasicMember_LinkedNode_fd3e::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_LinkedNode(this, value);
    }

    #[inline]
    pub unsafe fn Trace_1b1b(this: *mut Self, member: *const BasicMember_5294) {
        let value = BasicMember_5294::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_56d9(this, value);
    }

    #[inline]
    pub unsafe fn Trace_NotConcurrentlyTraceable(this: *mut Self, member: *const BasicMember_992f) {
        let value = BasicMember_992f::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_NotConcurrentlyTraceable(this, value);
    }

    #[inline]
    pub unsafe fn Trace_PointsBack(this: *mut Self, member: *const BasicMember_PointsBack_77e0) {
        let value = BasicMember_PointsBack_77e0::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_PointsBack(this, value);
    }

    #[inline]
    pub unsafe fn Trace_Large(this: *mut Self, member: *const BasicMember_Large_757b) {
        let value = BasicMember_Large_757b::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_Large(this, value);
    }

    #[inline]
    pub unsafe fn Trace_Small(this: *mut Self, member: *const BasicMember_Small_7548) {
        let value = BasicMember_Small_7548::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_Small(this, value);
    }

    #[inline]
    pub unsafe fn Trace_SimpleGCedBase(this: *mut Self, member: *const BasicMember_SimpleGCedBase_9e4f) {
        let value = BasicMember_SimpleGCedBase_9e4f::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_SimpleGCedBase(this, value);
    }

    #[inline]
    pub unsafe fn Trace_SubData(this: *mut Self, member: *const BasicMember_SubData_7dce) {
        let value = BasicMember_SubData_7dce::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_SubData(this, value);
    }

    #[inline]
    pub unsafe fn Trace_BaseWithoutName(this: *mut Self, member: *const BasicMember_BaseWithoutName_a71d) {
        let value = BasicMember_BaseWithoutName_a71d::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_BaseWithoutName(this, value);
    }

    /// *
    /// Trace method for WeakMember.
    ///
    /// \param weak_member WeakMember reference weakly retaining an object.
    #[inline]
    pub unsafe fn Trace_const_GCedWithMembers(this: *mut Self, weak_member: *const BasicMember_24a8) {
        let value = BasicMember_24a8::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedWithMembers>::internal_GetTraceDescriptor_void_ptr_1355f(value as *const rt::c_void),
            Some(Self::HandleWeak_ee7c),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_5bc5_ref(this: *mut Self, weak_member: *const BasicMember_GCed_5bc5) {
        let value = BasicMember_GCed_5bc5::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(this, value as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ed278(value as *const rt::c_void), Some(Self::HandleWeak_6c94), weak_member as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_f324_ref(this: *mut Self, weak_member: *const BasicMember_GCed_f324) {
        let value = BasicMember_GCed_f324::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(this, value as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_c3254(value as *const rt::c_void), Some(Self::HandleWeak_93ca), weak_member as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_adc7_ref(this: *mut Self, weak_member: *const BasicMember_GCed_adc7) {
        let value = BasicMember_GCed_adc7::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(this, value as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_283f4(value as *const rt::c_void), Some(Self::HandleWeak_9f12), weak_member as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_53e2_ref(this: *mut Self, weak_member: *const BasicMember_GCed_53e2) {
        let value = BasicMember_GCed_53e2::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(this, value as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_b2bd3(value as *const rt::c_void), Some(Self::HandleWeak_f5e2), weak_member as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_GCedMixin(this: *mut Self, weak_member: *const BasicMember_GCedMixin_b234) {
        let value = BasicMember_GCedMixin_b234::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedMixin>::internal_GetTraceDescriptor_void_ptr_7fd75(value as *const rt::c_void),
            Some(Self::HandleWeak_e6a0),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCedWithInConstructionCallback_BasicMember_3dfe_ref(
        this: *mut Self,
        weak_member: *const BasicMember_3dfe,
    ) {
        let value = BasicMember_3dfe::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedWithInConstructionCallback>::internal_GetTraceDescriptor_void_ptr_27dea(
                value as *const rt::c_void,
            ),
            Some(Self::HandleWeak_2dec),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCedWithMembers_BasicMember_GCedWithMembers_3a38_ref(
        this: *mut Self,
        weak_member: *const BasicMember_24a8,
    ) {
        let value = BasicMember_24a8::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<GCedWithMembers>::internal_GetTraceDescriptor_void_ptr_20a10(value as *const rt::c_void),
            Some(Self::HandleWeak_10d1),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_Mixin(this: *mut Self, weak_member: *const BasicMember_Mixin_4200) {
        let value = BasicMember_Mixin_4200::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(this, value as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin>::internal_GetTraceDescriptor_void_ptr_7fd75(value as *const rt::c_void), Some(Self::HandleWeak_4b73), weak_member as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_MixinWithInConstructionCallback(this: *mut Self, weak_member: *const BasicMember_b5a8) {
        let value = BasicMember_b5a8::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<MixinWithInConstructionCallback>::internal_GetTraceDescriptor_void_ptr_7fd75(
                value as *const rt::c_void,
            ),
            Some(Self::HandleWeak_e35f),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_SuperClass(this: *mut Self, weak_member: *const BasicMember_SuperClass_223c) {
        let value = BasicMember_SuperClass_223c::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase::<SuperClass>::internal_GetTraceDescriptor_void_ptr_05178(value as *const rt::c_void),
            Some(Self::HandleWeak_15a5),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_4522_ref(this: *mut Self, weak_member: *const BasicMember_GCed_4522) {
        let value = BasicMember_GCed_4522::internal_GetAtomic_const_35b4d(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(this, value as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_cd638(value as *const rt::c_void), Some(Self::HandleWeak_61be), weak_member as *const rt::c_void);
    }

    /// *
    /// Trace method for UncompressedMember.
    ///
    /// \param member UncompressedMember reference retaining an object.
    #[inline]
    pub unsafe fn Trace_MovableSampledGCed(this: *mut Self, member: *const BasicMember_f489) {
        let value = BasicMember_f489::internal_GetAtomic_const_a08d1(member);
        Self::TraceImpl_MovableSampledGCed(this, value);
    }

    #[inline]
    pub unsafe fn Trace_CompactableGCed_BasicMember_CompactableGCed_9dbc_ref(
        this: *mut Self,
        member: *const BasicMember_CompactableGCed_9dbc,
    ) {
        let value = BasicMember_CompactableGCed_9dbc::internal_GetAtomic_const_a08d1(member);
        Self::cppgc_TraceImpl_CompactableGCed_CompactableGCed_ptr_443_dcd96(this, value);
    }

    #[inline]
    pub unsafe fn Trace_CompactableGCed(this: *mut Self, member: *const BasicMember_CompactableGCed_056e) {
        let value = BasicMember_CompactableGCed_056e::internal_GetAtomic_const_a08d1(member);
        Self::cppgc_TraceImpl_CompactableGCed_CompactableGCed_ptr_443_75310(this, value);
    }

    #[inline]
    pub unsafe fn TraceMultiple_GCedWithComposite(this: *mut Self, start: *const BasicMember_22e9, len: usize) {
        ((**(this as *const *const Visitor_vtable)).VisitMultipleUncompressedMember)(
            this,
            start as *const rt::c_void,
            len,
            Some(TraceTraitBase::<GCedWithComposite>::internal_GetTraceDescriptor_void_ptr_04713),
        );
    }

    #[inline]
    pub unsafe fn TraceMultiple_GCedWithComposite_BasicMember_501a_ptr(
        this: *mut Self,
        start: *const BasicMember_501a,
        len: usize,
    ) {
        ((**(this as *const *const Visitor_vtable)).VisitMultipleCompressedMember)(
            this,
            start as *const rt::c_void,
            len,
            Some(TraceTraitBase::<GCedWithComposite>::internal_GetTraceDescriptor_void_ptr_04713),
        );
    }

    /// *
    /// Trace method for inlined objects that are not allocated themselves but
    /// otherwise follow managed heap layout and have a Trace() method.
    ///
    /// \param object reference of the inlined object.
    #[inline]
    pub unsafe fn Trace_Composite(this: *mut Self, object: *const Composite) {
        TraceTraitBase::<Composite>::internal_Trace_Visitor_ptr_void_ptr_d5cef(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_CompositeWithVtable(this: *mut Self, object: *const CompositeWithVtable) {
        TraceTraitBase::<CompositeWithVtable>::internal_Trace_Visitor_ptr_void_ptr_241b3(
            this,
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn cppgc_Trace_Inner_Inner_ref_172_4e959(
        this: *mut Self,
        object: *const InlinedObject_Inner<SimpleGCed<131072>>,
    ) {
        internal_TraceTraitBase_Inner_c3c83::internal_Trace_Visitor_ptr_void_ptr_d22dd(
            this,
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_InlinedObject_Large(this: *mut Self, object: *const InlinedObject<SimpleGCed<131072>>) {
        TraceTraitBase_InlinedObject_Large::internal_Trace_Visitor_ptr_void_ptr_c5f70(
            this,
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn cppgc_Trace_Inner_Inner_ref_172_3880b(
        this: *mut Self,
        object: *const InlinedObject_Inner<SimpleGCed<64>>,
    ) {
        internal_TraceTraitBase_Inner_a0f52::internal_Trace_Visitor_ptr_void_ptr_c707c(
            this,
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_InlinedObject_Small(this: *mut Self, object: *const InlinedObject<SimpleGCed<64>>) {
        TraceTraitBase_InlinedObject_Small::internal_Trace_Visitor_ptr_void_ptr_c7a91(
            this,
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_InlinedObject(
        this: *mut Self,
        object: *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::InlinedObject,
    ) {
        TraceTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::InlinedObject>::internal_Trace_Visitor_ptr_void_ptr_83435(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_WeakTable(this: *mut Self, object: *const WeakTable) {
        TraceTraitBase::<WeakTable>::internal_Trace_Visitor_ptr_void_ptr_6cad3(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn TraceMultiple_Composite(this: *mut Self, start: *const Composite, len: usize) {
        for i in 0..len {
            let object = start.add(i);
            TraceTraitBase::<Composite>::internal_Trace_Visitor_ptr_void_ptr_d5cef(this, object as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn TraceMultiple_CompositeWithVtable(this: *mut Self, start: *const CompositeWithVtable, len: usize) {
        for i in 0..len {
            let object = start.add(i);
            // The object's vtable may be uninitialized in which case the object is
            // not traced.
            if *(object as *const usize) == 0 {
                continue;
            }
            TraceTraitBase::<CompositeWithVtable>::internal_Trace_Visitor_ptr_void_ptr_241b3(
                this,
                object as *const rt::c_void,
            );
        }
    }

    /// *
    /// Registers a weak callback method on the object of type T. See
    /// LivenessBroker for an usage example.
    ///
    /// \param object of type T specifying a weak callback method.
    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_2c3f(this: *mut Self, object: *const EphemeronPair<GCed, GCed>) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_2e80),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_019c(
        this: *mut Self,
        object: *const EphemeronPair<KeyWithCallback, GCed>,
    ) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_cf99),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_facf(this: *mut Self, object: *const EphemeronPair<Mixin, Mixin>) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_ec18),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_660c(
        this: *mut Self,
        object: *const EphemeronPair<SimpleObject, SimpleObject>,
    ) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_2bcd),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_c071(
        this: *mut Self,
        object: *const EphemeronPair<EphemeronKey, EphemeronValue>,
    ) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_3dba),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_b9ea(this: *mut Self, object: *const GCedWithCustomWeakCallback) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_726a_plain),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_c8d6(
        this: *mut Self,
        object: *const crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
    ) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_8363_plain),
            object as *const rt::c_void,
        );
    }

    /// *
    /// Trace method for EphemeronPair.
    ///
    /// \param ephemeron_pair EphemeronPair reference weakly retaining a key object
    /// and strongly retaining a value object in case the key object is alive.
    #[inline]
    pub unsafe fn Trace_GCed_GCed(this: *mut Self, ephemeron_pair: *const EphemeronPair<GCed, GCed>) {
        Self::TraceEphemeron_GCed_GCed(this, &raw const (*ephemeron_pair).key, &raw const (*ephemeron_pair).value);
        Self::RegisterWeakCallbackMethod_2c3f(this, ephemeron_pair);
    }

    #[inline]
    pub unsafe fn Trace_KeyWithCallback_GCed(
        this: *mut Self,
        ephemeron_pair: *const EphemeronPair<KeyWithCallback, GCed>,
    ) {
        Self::TraceEphemeron_KeyWithCallback_GCed(
            this,
            &raw const (*ephemeron_pair).key,
            &raw const (*ephemeron_pair).value,
        );
        Self::RegisterWeakCallbackMethod_019c(this, ephemeron_pair);
    }

    #[inline]
    pub unsafe fn Trace_Mixin_Mixin(this: *mut Self, ephemeron_pair: *const EphemeronPair<Mixin, Mixin>) {
        Self::TraceEphemeron_Mixin_Mixin(this, &raw const (*ephemeron_pair).key, &raw const (*ephemeron_pair).value);
        Self::RegisterWeakCallbackMethod_facf(this, ephemeron_pair);
    }

    #[inline]
    pub unsafe fn Trace_SimpleObject_SimpleObject(
        this: *mut Self,
        ephemeron_pair: *const EphemeronPair<SimpleObject, SimpleObject>,
    ) {
        Self::TraceEphemeron_SimpleObject_SimpleObject(
            this,
            &raw const (*ephemeron_pair).key,
            &raw const (*ephemeron_pair).value,
        );
        Self::RegisterWeakCallbackMethod_660c(this, ephemeron_pair);
    }

    #[inline]
    pub unsafe fn Trace_EphemeronKey_EphemeronValue(
        this: *mut Self,
        ephemeron_pair: *const EphemeronPair<EphemeronKey, EphemeronValue>,
    ) {
        Self::TraceEphemeron_EphemeronKey_EphemeronValue(
            this,
            &raw const (*ephemeron_pair).key,
            &raw const (*ephemeron_pair).value,
        );
        Self::RegisterWeakCallbackMethod_c071(this, ephemeron_pair);
    }

    /// *
    /// Trace method for a single ephemeron. Used for tracing a raw ephemeron in
    /// which the `key` and `value` are kept separately.
    ///
    /// \param weak_member_key WeakMember reference weakly retaining a key object.
    /// \param member_value Member reference with ephemeron semantics.
    #[inline]
    pub unsafe fn TraceEphemeron_GCed_GCed(
        this: *mut Self,
        weak_member_key: *const BasicMember_GCed_673e,
        member_value: *const BasicMember_GCed_78d7,
    ) {
        let key = BasicMember_GCed_673e::internal_GetAtomic_const_35b4d(weak_member_key);
        if key.is_null() {
            return;
        }
        // `value` must always be non-null.
        let value = BasicMember_GCed_78d7::internal_GetAtomic_const_35b4d(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = TraceTraitBase::<GCed>::internal_GetTraceDescriptor_void_ptr_f0fc8(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase::<GCed>::internal_GetTraceDescriptor_void_ptr_f0fc8(key as *const rt::c_void)
                .base_object_payload;
        ((**(this as *const *const Visitor_vtable)).VisitEphemeron)(
            this,
            key_base_object_payload,
            value as *const rt::c_void,
            value_desc,
        );
    }

    #[inline]
    pub unsafe fn TraceEphemeron_KeyWithCallback_GCed(
        this: *mut Self,
        weak_member_key: *const BasicMember_KeyWithCallback_cbc6,
        member_value: *const BasicMember_GCed_78d7,
    ) {
        let key = BasicMember_KeyWithCallback_cbc6::internal_GetAtomic_const_35b4d(weak_member_key);
        if key.is_null() {
            return;
        }
        // `value` must always be non-null.
        let value = BasicMember_GCed_78d7::internal_GetAtomic_const_35b4d(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = TraceTraitBase::<GCed>::internal_GetTraceDescriptor_void_ptr_f0fc8(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase::<KeyWithCallback>::internal_GetTraceDescriptor_void_ptr_c5c70(key as *const rt::c_void)
                .base_object_payload;
        ((**(this as *const *const Visitor_vtable)).VisitEphemeron)(
            this,
            key_base_object_payload,
            value as *const rt::c_void,
            value_desc,
        );
    }

    #[inline]
    pub unsafe fn TraceEphemeron_Mixin_Mixin(
        this: *mut Self,
        weak_member_key: *const BasicMember_Mixin_e394,
        member_value: *const BasicMember_Mixin_c8b2,
    ) {
        let key = BasicMember_Mixin_e394::internal_GetAtomic_const_35b4d(weak_member_key);
        if key.is_null() {
            return;
        }
        // `value` must always be non-null.
        let value = BasicMember_Mixin_c8b2::internal_GetAtomic_const_35b4d(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc =
            TraceTraitBase::<Mixin>::internal_GetTraceDescriptor_void_ptr_7fd75(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase::<Mixin>::internal_GetTraceDescriptor_void_ptr_7fd75(key as *const rt::c_void)
                .base_object_payload;
        ((**(this as *const *const Visitor_vtable)).VisitEphemeron)(
            this,
            key_base_object_payload,
            value as *const rt::c_void,
            value_desc,
        );
    }

    #[inline]
    pub unsafe fn TraceEphemeron_SimpleObject_SimpleObject(
        this: *mut Self,
        weak_member_key: *const BasicMember_SimpleObject_aa68,
        member_value: *const BasicMember_SimpleObject_8bcc,
    ) {
        let key = BasicMember_SimpleObject_aa68::internal_GetAtomic_const_35b4d(weak_member_key);
        if key.is_null() {
            return;
        }
        // `value` must always be non-null.
        let value = BasicMember_SimpleObject_8bcc::internal_GetAtomic_const_35b4d(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc =
            TraceTraitBase::<SimpleObject>::internal_GetTraceDescriptor_void_ptr_530f9(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase::<SimpleObject>::internal_GetTraceDescriptor_void_ptr_530f9(key as *const rt::c_void)
                .base_object_payload;
        ((**(this as *const *const Visitor_vtable)).VisitEphemeron)(
            this,
            key_base_object_payload,
            value as *const rt::c_void,
            value_desc,
        );
    }

    #[inline]
    pub unsafe fn TraceEphemeron_EphemeronKey_EphemeronValue(
        this: *mut Self,
        weak_member_key: *const BasicMember_EphemeronKey_9bf4,
        member_value: *const BasicMember_EphemeronValue_a9bb,
    ) {
        let key = BasicMember_EphemeronKey_9bf4::internal_GetAtomic_const_35b4d(weak_member_key);
        if key.is_null() {
            return;
        }
        // `value` must always be non-null.
        let value = BasicMember_EphemeronValue_a9bb::internal_GetAtomic_const_35b4d(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc =
            TraceTraitBase::<EphemeronValue>::internal_GetTraceDescriptor_void_ptr_d8ce1(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase::<EphemeronKey>::internal_GetTraceDescriptor_void_ptr_2508d(key as *const rt::c_void)
                .base_object_payload;
        ((**(this as *const *const Visitor_vtable)).VisitEphemeron)(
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
    pub unsafe fn TraceStrongly_GCed_BasicMember_GCed_5bc5_ref(
        this: *mut Self,
        weak_member: *const BasicMember_GCed_5bc5,
    ) {
        let value = BasicMember_GCed_5bc5::internal_GetAtomic_const_35b4d(weak_member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_cf5bc(this, value);
    }

    #[inline]
    pub unsafe fn TraceStrongly_GCed(this: *mut Self, weak_member: *const BasicMember_GCed_06c3) {
        let value = BasicMember_GCed_06c3::internal_GetAtomic_const_35b4d(weak_member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_40bcb(this, value);
    }

    #[inline]
    pub unsafe fn TraceStrongly_SimpleObject(this: *mut Self, weak_member: *const BasicMember_SimpleObject_aa68) {
        let value = BasicMember_SimpleObject_aa68::internal_GetAtomic_const_35b4d(weak_member);
        Self::TraceImpl_SimpleObject(this, value);
    }

    #[inline]
    pub unsafe fn TraceStrongly_EphemeronKey(this: *mut Self, weak_member: *const BasicMember_EphemeronKey_9bf4) {
        let value = BasicMember_EphemeronKey_9bf4::internal_GetAtomic_const_35b4d(weak_member);
        Self::TraceImpl_EphemeronKey(this, value);
    }

    /// *
    /// Trace method for retaining containers weakly. Note that weak containers
    /// should emit write barriers.
    ///
    /// \param object reference to the container.
    /// \param callback to be invoked.
    /// \param callback_data custom data that is passed to the callback.
    #[inline]
    pub unsafe fn TraceWeakContainer_NonTraceableGCed(
        this: *mut Self,
        object: *const NonTraceableGCed,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        callback_data: *const rt::c_void,
    ) {
        if object.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeakContainer)(
            this,
            object as *const rt::c_void,
            TraceTraitBase::<NonTraceableGCed>::internal_GetTraceDescriptor_void_ptr_1fdb7(object as *const rt::c_void),
            TraceTrait_NonTraceableGCed::GetWeakTraceDescriptor(object as *const rt::c_void),
            callback,
            callback_data,
        );
    }

    #[inline]
    pub unsafe fn TraceWeakContainer_TraceableGCed(
        this: *mut Self,
        object: *const TraceableGCed,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        callback_data: *const rt::c_void,
    ) {
        if object.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeakContainer)(
            this,
            object as *const rt::c_void,
            TraceTraitBase::<TraceableGCed>::internal_GetTraceDescriptor_void_ptr_99ff7(object as *const rt::c_void),
            TraceTrait_TraceableGCed::GetWeakTraceDescriptor(object as *const rt::c_void),
            callback,
            callback_data,
        );
    }

    #[inline]
    pub unsafe fn TraceWeakContainer_WeakTableBacking(
        this: *mut Self,
        object: *const WeakTableBacking,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        callback_data: *const rt::c_void,
    ) {
        if object.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeakContainer)(
            this,
            object as *const rt::c_void,
            TraceTraitBase::<WeakTableBacking>::internal_GetTraceDescriptor_void_ptr_a105d(object as *const rt::c_void),
            TraceTrait_WeakTableBacking::GetWeakTraceDescriptor(object as *const rt::c_void),
            callback,
            callback_data,
        );
    }

    #[inline]
    pub unsafe fn TraceWeakContainer_EphemeronContainerBacking(
        this: *mut Self,
        object: *const EphemeronContainerBacking,
        callback: Option<unsafe fn(*const LivenessBroker, *const rt::c_void)>,
        callback_data: *const rt::c_void,
    ) {
        if object.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeakContainer)(
            this,
            object as *const rt::c_void,
            TraceTrait_EphemeronContainerBacking::GetTraceDescriptor(object as *const rt::c_void),
            TraceTrait_EphemeronContainerBacking::GetWeakTraceDescriptor(object as *const rt::c_void),
            callback,
            callback_data,
        );
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_2e80(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair::<GCed, GCed>::cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_0f30c(
            self_ as *mut EphemeronPair<GCed, GCed>,
            info,
        );
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_cf99(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair::<KeyWithCallback, GCed>::cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_cbb86(
            self_ as *mut EphemeronPair<KeyWithCallback, GCed>,
            info,
        );
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_ec18(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair::<Mixin, Mixin>::cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_c5421(
            self_ as *mut EphemeronPair<Mixin, Mixin>,
            info,
        );
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_2bcd(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair::<SimpleObject, SimpleObject>::cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_7fd2c(
            self_ as *mut EphemeronPair<SimpleObject, SimpleObject>,
            info,
        );
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_3dba(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair::<EphemeronKey, EphemeronValue>::cppgc_ClearKeyAndValueIfKeyIsDead_LivenessBroker_ref_54ff0(
            self_ as *mut EphemeronPair<EphemeronKey, EphemeronValue>,
            info,
        );
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_8363(info: LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback::CustomWeakCallbackMethod(
            self_ as *mut crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
            info,
        );
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_726a(info: LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        GCedWithCustomWeakCallback::CustomWeakCallbackMethod(self_ as *mut GCedWithCustomWeakCallback, info);
    }

    pub unsafe fn WeakCallbackMethodDelegate_8363_plain(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::WeakCallbackMethodDelegate_8363(*p0, p1)
    }

    pub unsafe fn WeakCallbackMethodDelegate_726a_plain(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::WeakCallbackMethodDelegate_726a(*p0, p1)
    }

    #[inline]
    pub unsafe fn HandleWeak_ee7c(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_24a8;
        if !LivenessBroker::IsHeapObjectAlive_GCedWithMembers(
            info,
            BasicMember_24a8::internal_GetFromGC_const_0cdf0(weak),
        ) {
            BasicMember_24a8::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_6c94(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_5bc5;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_4849d(
            info,
            BasicMember_GCed_5bc5::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_GCed_5bc5::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_93ca(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_f324;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_e707d(
            info,
            BasicMember_GCed_f324::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_GCed_f324::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9f12(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_adc7;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_e04f7(
            info,
            BasicMember_GCed_adc7::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_GCed_adc7::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_f5e2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_53e2;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_3a8cb(
            info,
            BasicMember_GCed_53e2::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_GCed_53e2::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_e6a0(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCedMixin_b234;
        if !LivenessBroker::IsHeapObjectAlive_GCedMixin(
            info,
            BasicMember_GCedMixin_b234::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_GCedMixin_b234::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_2dec(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_3dfe;
        if !LivenessBroker::IsHeapObjectAlive_GCedWithInConstructionCallback(
            info,
            BasicMember_3dfe::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_3dfe::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_10d1(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_24a8;
        if !LivenessBroker::IsHeapObjectAlive_GCedWithMembers(
            info,
            BasicMember_24a8::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_24a8::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_4b73(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_Mixin_4200;
        if !LivenessBroker::IsHeapObjectAlive::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin>(
            info,
            BasicMember_Mixin_4200::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_Mixin_4200::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_e35f(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_b5a8;
        if !LivenessBroker::IsHeapObjectAlive_MixinWithInConstructionCallback(
            info,
            BasicMember_b5a8::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_b5a8::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_15a5(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_SuperClass_223c;
        if !LivenessBroker::IsHeapObjectAlive_SuperClass(
            info,
            BasicMember_SuperClass_223c::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_SuperClass_223c::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_61be(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_4522;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_b16a1(
            info,
            BasicMember_GCed_4522::internal_GetFromGC_const_8f821(weak),
        ) {
            BasicMember_GCed_4522::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn TraceImpl_MovableSampledGCed(this: *mut Self, t: *const MovableSampledGCed) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<MovableSampledGCed>::internal_GetTraceDescriptor_void_ptr_658ee(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_CompactableGCed_CompactableGCed_ptr_443_dcd96(
        this: *mut Self,
        t: *const CompactableGCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<CompactableGCed>::internal_GetTraceDescriptor_void_ptr_f0649(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_ConcurrentlyTraceable(this: *mut Self, t: *const ConcurrentlyTraceable) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<ConcurrentlyTraceable>::internal_GetTraceDescriptor_void_ptr_5b6ed(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_86e31(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::visitor_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(this, t as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_b2bd3(t as *const rt::c_void));
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_38a18(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(this, t as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_59a73(t as *const rt::c_void));
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_f20f7(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(this, t as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_c3254(t as *const rt::c_void));
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_970e2(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(this, t as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_283f4(t as *const rt::c_void));
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_40bcb(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(this, t as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_e00e2(t as *const rt::c_void));
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_cf5bc(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(this, t as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ed278(t as *const rt::c_void));
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCedWithCallback_GCedWithCallback_ptr_443_611a1(
        this: *mut Self,
        t: *const GCedWithCallback,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithCallback>::internal_GetTraceDescriptor_void_ptr_f47f7(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCedWithCallback_GCedWithCallback_ptr_443_c54d1(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(this, t as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback>::internal_GetTraceDescriptor_void_ptr_c45a4(t as *const rt::c_void));
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedWithCallbackAndChild(this: *mut Self, t: *const GCedWithCallbackAndChild) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithCallbackAndChild>::internal_GetTraceDescriptor_void_ptr_b39d4(
                t as *const rt::c_void,
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedWithComposite(this: *mut Self, t: *const GCedWithComposite) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithComposite>::internal_GetTraceDescriptor_void_ptr_04713(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedWithCompositeWithVtable(this: *mut Self, t: *const GCedWithCompositeWithVtable) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithCompositeWithVtable>::internal_GetTraceDescriptor_void_ptr_4035a(
                t as *const rt::c_void,
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedWithFinalizer(this: *mut Self, t: *const GCedWithFinalizer) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithFinalizer>::internal_GetTraceDescriptor_void_ptr_c2230(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedWithInConstructionCallback(this: *mut Self, t: *const GCedWithInConstructionCallback) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithInConstructionCallback>::internal_GetTraceDescriptor_void_ptr_27dea(
                t as *const rt::c_void,
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedWithMembers(this: *mut Self, t: *const GCedWithMembers) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithMembers>::internal_GetTraceDescriptor_void_ptr_20a10(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedWithMultipleComposite(this: *mut Self, t: *const GCedWithMultipleComposite) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithMultipleComposite>::internal_GetTraceDescriptor_void_ptr_3962c(
                t as *const rt::c_void,
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_91cf(this: *mut Self, t: *const GCedWithMultipleCompositeUninitializedVtable) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithMultipleCompositeUninitializedVtable>::internal_GetTraceDescriptor_void_ptr_29202(
                t as *const rt::c_void,
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_3213(this: *mut Self, t: *const GCedWithMultipleMember<CompressedPointer>) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithMultipleMember<CompressedPointer>>::internal_GetTraceDescriptor_void_ptr_8767a(
                t as *const rt::c_void,
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_a36e(this: *mut Self, t: *const GCedWithMultipleMember<RawPointer>) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithMultipleMember<RawPointer>>::internal_GetTraceDescriptor_void_ptr_5c9b9(
                t as *const rt::c_void,
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_LinkedNode(this: *mut Self, t: *const LinkedNode) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<LinkedNode>::internal_GetTraceDescriptor_void_ptr_e91ea(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_56d9(this: *mut Self, t: *const NestedInConstructionWithYoungRef_0) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<NestedInConstructionWithYoungRef_0>::internal_GetTraceDescriptor_void_ptr_7bb56(
                t as *const rt::c_void,
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_NotConcurrentlyTraceable(this: *mut Self, t: *const NotConcurrentlyTraceable) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<NotConcurrentlyTraceable>::internal_GetTraceDescriptor_void_ptr_5fbc4(
                t as *const rt::c_void,
            ),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_PointsBack(this: *mut Self, t: *const PointsBack) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<PointsBack>::internal_GetTraceDescriptor_void_ptr_a2086(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_Large(this: *mut Self, t: *const SimpleGCed<131072>) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<SimpleGCed<131072>>::internal_GetTraceDescriptor_void_ptr_20f1c(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_Small(this: *mut Self, t: *const SimpleGCed<64>) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<SimpleGCed<64>>::internal_GetTraceDescriptor_void_ptr_f1ec2(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_SimpleGCedBase(this: *mut Self, t: *const SimpleGCedBase) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<SimpleGCedBase>::internal_GetTraceDescriptor_void_ptr_c546e(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_SimpleObject(this: *mut Self, t: *const SimpleObject) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<SimpleObject>::internal_GetTraceDescriptor_void_ptr_530f9(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_SubData(this: *mut Self, t: *const SubData) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<SubData>::internal_GetTraceDescriptor_void_ptr_07bb6(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_BaseWithoutName(this: *mut Self, t: *const BaseWithoutName) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<BaseWithoutName>::internal_GetTraceDescriptor_void_ptr_a9ec7(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_CompactableGCed_CompactableGCed_ptr_443_75310(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(this, t as *const rt::c_void, TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>::internal_GetTraceDescriptor_void_ptr_0829b(t as *const rt::c_void));
    }

    #[inline]
    pub unsafe fn TraceImpl_EphemeronKey(this: *mut Self, t: *const EphemeronKey) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<EphemeronKey>::internal_GetTraceDescriptor_void_ptr_2508d(t as *const rt::c_void),
        );
    }
}

impl RootVisitor {
    #[inline]
    pub unsafe fn Trace_a482(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_d4099::<StrongCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ef972(object), rt::same_bytes(Self::ExtractLocation_532::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_a42c(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<Child, StrongCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Child>::internal_GetTraceDescriptor_void_ptr_37230(object),
            rt::same_bytes(Self::ExtractLocation_532::<Child, StrongCrossThreadPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_26a1(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<Cloner, StrongCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Cloner>::internal_GetTraceDescriptor_void_ptr_40cfb(object),
            rt::same_bytes(Self::ExtractLocation_532::<Cloner, StrongCrossThreadPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_c955(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<DerivedGCed, StrongCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<DerivedGCed>::internal_GetTraceDescriptor_void_ptr_13cbc(object),
            rt::same_bytes(Self::ExtractLocation_532::<DerivedGCed, StrongCrossThreadPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_2a6b(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_d05fb(object), rt::same_bytes(Self::ExtractLocation_532::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed, StrongCrossThreadPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_8e30(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_a88d0(object), rt::same_bytes(Self::ExtractLocation_532::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, StrongCrossThreadPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_a4e4(this: *mut Self, p: *const BasicCrossThreadPersistent_GCed_1_85ff) {
        let object = Self::internal_Extract_T_515_a806f::<
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>,
            StrongCrossThreadPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::internal_GetTraceDescriptor_void_ptr_6dbf5(object), rt::same_bytes(Self::ExtractLocation_532::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>, StrongCrossThreadPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_1fa7(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<Parent, StrongCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Parent>::internal_GetTraceDescriptor_void_ptr_0af6c(object),
            rt::same_bytes(Self::ExtractLocation_532::<Parent, StrongCrossThreadPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_87cd(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            StrongCrossThreadPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_cd638(object), rt::same_bytes(Self::ExtractLocation_532::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed, StrongCrossThreadPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_c6e0(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_8fd07::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ef972(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_fc29(this: *mut Self, p: *const BasicPersistent<MovableSampledHolder, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<MovableSampledHolder, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<MovableSampledHolder>::internal_GetTraceDescriptor_void_ptr_5b66b(object),
            rt::same_bytes(Self::ExtractLocation::<MovableSampledHolder, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_95b0(this: *mut Self, p: *const BasicPersistent<Child, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Child, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Child>::internal_GetTraceDescriptor_void_ptr_37230(object),
            rt::same_bytes(Self::ExtractLocation::<Child, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_878b(this: *mut Self, p: *const BasicPersistent<Cloner, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Cloner, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Cloner>::internal_GetTraceDescriptor_void_ptr_ffa68(object),
            rt::same_bytes(Self::ExtractLocation::<Cloner, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_72d3(this: *mut Self, p: *const BasicPersistent<Cloner, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Cloner, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Cloner>::internal_GetTraceDescriptor_void_ptr_f810f(object),
            rt::same_bytes(Self::ExtractLocation::<Cloner, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9f1d(this: *mut Self, p: *const BasicPersistent<Cloner, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Cloner, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Cloner>::internal_GetTraceDescriptor_void_ptr_40cfb(object),
            rt::same_bytes(Self::ExtractLocation::<Cloner, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_73c1(this: *mut Self, p: *const BasicPersistent<Cloner, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Cloner, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Cloner>::internal_GetTraceDescriptor_void_ptr_4e23d(object),
            rt::same_bytes(Self::ExtractLocation::<Cloner, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_8a30(this: *mut Self, p: *const BasicPersistent_3820) {
        let object = Self::internal_Extract_T_515_30285::<CompactableHolder<10, 10>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_CompactableHolder_10::internal_GetTraceDescriptor_void_ptr_559f6(object),
            rt::same_bytes(Self::ExtractLocation::<CompactableHolder<10, 10>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_e7ae(this: *mut Self, p: *const BasicPersistent_7c3f) {
        let object = Self::internal_Extract_T_515_30285::<CompactableHolder<1, 1>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_CompactableHolder_1::internal_GetTraceDescriptor_void_ptr_506af(object),
            rt::same_bytes(Self::ExtractLocation::<CompactableHolder<1, 1>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7e96(this: *mut Self, p: *const BasicPersistent_73b6) {
        let object = Self::internal_Extract_T_515_30285::<CompactableHolder<3, 3>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_CompactableHolder_3::internal_GetTraceDescriptor_void_ptr_4ed33(object),
            rt::same_bytes(Self::ExtractLocation::<CompactableHolder<3, 3>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_3565(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed>::internal_GetTraceDescriptor_void_ptr_68426(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_8aae(this: *mut Self, p: *const BasicPersistent<DerivedGCed, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<DerivedGCed, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<DerivedGCed>::internal_GetTraceDescriptor_void_ptr_13cbc(object),
            rt::same_bytes(Self::ExtractLocation::<DerivedGCed, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1a0b(this: *mut Self, p: *const BasicPersistent<DestructionCounter, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<DestructionCounter, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<DestructionCounter>::internal_GetTraceDescriptor_void_ptr_bed44(object),
            rt::same_bytes(Self::ExtractLocation::<DestructionCounter, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_8a20(
        this: *mut Self,
        p: *const BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<DynamicallySizedObject, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<DynamicallySizedObject>::internal_GetTraceDescriptor_void_ptr_3745f(object),
            rt::same_bytes(Self::ExtractLocation::<DynamicallySizedObject, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_20b9(this: *mut Self, p: *const BasicPersistent<EphemeronHolder, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<EphemeronHolder, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<EphemeronHolder>::internal_GetTraceDescriptor_void_ptr_26982(object),
            rt::same_bytes(Self::ExtractLocation::<EphemeronHolder, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_4d0c(
        this: *mut Self,
        p: *const BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<EphemeronHolderForKeyWithCallback>::internal_GetTraceDescriptor_void_ptr_10efd(object),
            rt::same_bytes(Self::ExtractLocation::<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_78e0(
        this: *mut Self,
        p: *const BasicPersistent<EphemeronHolderWithMixins, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<EphemeronHolderWithMixins, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<EphemeronHolderWithMixins>::internal_GetTraceDescriptor_void_ptr_e2902(object),
            rt::same_bytes(Self::ExtractLocation::<EphemeronHolderWithMixins, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_4454(this: *mut Self, p: *const BasicPersistent<Foo, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Foo, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Foo>::internal_GetTraceDescriptor_void_ptr_f572f(object),
            rt::same_bytes(Self::ExtractLocation::<Foo, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_4a12(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_a88d0(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_64ec(
        this: *mut Self,
        p: *const BasicPersistent<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_c3254(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_3206(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ed278(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_9932(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_d05fb(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_89a9(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_283f4(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_44e3(
        this: *mut Self,
        p: *const BasicPersistent<crate::test_::unittests::heap::cppgc::member_unittest::GCed, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::member_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_fe1b8(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::member_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_94b6(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_cfb52(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_e241(this: *mut Self, p: *const BasicPersistent_GCed_131072_161b) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>>::internal_GetTraceDescriptor_void_ptr_db14b(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_fc4f(this: *mut Self, p: *const BasicPersistent_GCed_1_StrongPersistentPolicy) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>>::internal_GetTraceDescriptor_void_ptr_ee807(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_bc8f(this: *mut Self, p: *const BasicPersistent_GCed_240_StrongPersistentPolicy) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>>::internal_GetTraceDescriptor_void_ptr_70697(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_74d9(this: *mut Self, p: *const BasicPersistent_GCed_256_StrongPersistentPolicy) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>>::internal_GetTraceDescriptor_void_ptr_aa562(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_29a5(this: *mut Self, p: *const BasicPersistent_GCed_8_StrongPersistentPolicy) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>>::internal_GetTraceDescriptor_void_ptr_5b03a(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_19df(this: *mut Self, p: *const BasicPersistent_9da4) {
        let object = Self::internal_Extract_T_515_30285::<GCedHolder<ConcurrentlyTraceable>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedHolder<ConcurrentlyTraceable>>::internal_GetTraceDescriptor_void_ptr_dc391(object),
            rt::same_bytes(Self::ExtractLocation::<GCedHolder<ConcurrentlyTraceable>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0796(this: *mut Self, p: *const BasicPersistent_GCedHolder_GCed_7fe2) {
        let object = Self::internal_Extract_T_515_30285::<
            GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>>::internal_GetTraceDescriptor_void_ptr_e69ca(object), rt::same_bytes(Self::ExtractLocation::<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_a955(this: *mut Self, p: *const BasicPersistent_1e16) {
        let object = Self::internal_Extract_T_515_30285::<
            GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback>,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<
                GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback>,
            >::internal_GetTraceDescriptor_void_ptr_220aa(object),
            rt::same_bytes(Self::ExtractLocation::<
                GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback>,
                StrongPersistentPolicy,
            >(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_f44b(this: *mut Self, p: *const BasicPersistent_GCedHolder_Mixin_1b77) {
        let object = Self::internal_Extract_T_515_30285::<
            GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin>,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin>>::internal_GetTraceDescriptor_void_ptr_fe403(object), rt::same_bytes(Self::ExtractLocation::<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin>, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_e37e(this: *mut Self, p: *const BasicPersistent_7b03) {
        let object =
            Self::internal_Extract_T_515_30285::<GCedHolder<NotConcurrentlyTraceable>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedHolder<NotConcurrentlyTraceable>>::internal_GetTraceDescriptor_void_ptr_09652(object),
            rt::same_bytes(Self::ExtractLocation::<GCedHolder<NotConcurrentlyTraceable>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5d92(
        this: *mut Self,
        p: *const BasicPersistent<GCedWithConstWeakMember, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithConstWeakMember, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithConstWeakMember>::internal_GetTraceDescriptor_void_ptr_89984(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithConstWeakMember, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_fa48(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback>::internal_GetTraceDescriptor_void_ptr_ddf6c(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::minor_gc_unittest::GCedWithCustomWeakCallback, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_02bf(
        this: *mut Self,
        p: *const BasicPersistent<GCedWithInConstructionCallback, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithInConstructionCallback, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithInConstructionCallback>::internal_GetTraceDescriptor_void_ptr_27dea(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithInConstructionCallback, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_88c3(this: *mut Self, p: *const BasicPersistent_f07d) {
        let object =
            Self::internal_Extract_T_515_30285::<GCedWithInlinedArray<SimpleGCed<131072>>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithInlinedArray_Large::internal_GetTraceDescriptor_void_ptr_2c93c(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithInlinedArray<SimpleGCed<131072>>, StrongPersistentPolicy>(
                p,
            )),
        );
    }

    #[inline]
    pub unsafe fn Trace_de86(this: *mut Self, p: *const BasicPersistent_b189) {
        let object =
            Self::internal_Extract_T_515_30285::<GCedWithInlinedArray<SimpleGCed<64>>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithInlinedArray_Small::internal_GetTraceDescriptor_void_ptr_63b54(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithInlinedArray<SimpleGCed<64>>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7762(this: *mut Self, p: *const BasicPersistent<GCedWithMembers, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithMembers, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithMembers>::internal_GetTraceDescriptor_void_ptr_20a10(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithMembers, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_727c(this: *mut Self, p: *const BasicPersistent<GCedWithMixin, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithMixin, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithMixin>::internal_GetTraceDescriptor_void_ptr_35292(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithMixin, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0594(this: *mut Self, p: *const BasicPersistent<Holder, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Holder, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Holder>::internal_GetTraceDescriptor_void_ptr_2c1d5(object),
            rt::same_bytes(Self::ExtractLocation::<Holder, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9d94(
        this: *mut Self,
        p: *const BasicPersistent<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Holder_GCedWithCallbackAndChild>::internal_GetTraceDescriptor_void_ptr_778ad(object),
            rt::same_bytes(Self::ExtractLocation::<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_8900(this: *mut Self, p: *const BasicPersistent_3387) {
        let object = Self::internal_Extract_T_515_30285::<InConstructionWithYoungRef<1>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<InConstructionWithYoungRef<1>>::internal_GetTraceDescriptor_void_ptr_73b90(object),
            rt::same_bytes(Self::ExtractLocation::<InConstructionWithYoungRef<1>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7337(this: *mut Self, p: *const BasicPersistent_aa38) {
        let object = Self::internal_Extract_T_515_30285::<InConstructionWithYoungRef<0>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<InConstructionWithYoungRef<0>>::internal_GetTraceDescriptor_void_ptr_5a787(object),
            rt::same_bytes(Self::ExtractLocation::<InConstructionWithYoungRef<0>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_17e5(this: *mut Self, p: *const BasicPersistent<LargeSampledObject, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<LargeSampledObject, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<LargeSampledObject>::internal_GetTraceDescriptor_void_ptr_029c1(object),
            rt::same_bytes(Self::ExtractLocation::<LargeSampledObject, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_b89a(this: *mut Self, p: *const BasicPersistent<LinkedNode, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<LinkedNode, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<LinkedNode>::internal_GetTraceDescriptor_void_ptr_e91ea(object),
            rt::same_bytes(Self::ExtractLocation::<LinkedNode, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_76cb(
        this: *mut Self,
        p: *const BasicPersistent<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy>,
    ) {
        let object =
            Self::internal_Extract_T_515_30285::<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<NestedInConstructionWithYoungRef_0>::internal_GetTraceDescriptor_void_ptr_7bb56(object),
            rt::same_bytes(Self::ExtractLocation::<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_82f7(
        this: *mut Self,
        p: *const BasicPersistent<ObjectWithEphemeronPair, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<ObjectWithEphemeronPair, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<ObjectWithEphemeronPair>::internal_GetTraceDescriptor_void_ptr_d807b(object),
            rt::same_bytes(Self::ExtractLocation::<ObjectWithEphemeronPair, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0db7(this: *mut Self, p: *const BasicPersistent<Parent, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Parent, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Parent>::internal_GetTraceDescriptor_void_ptr_0af6c(object),
            rt::same_bytes(Self::ExtractLocation::<Parent, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7c56(this: *mut Self, p: *const BasicPersistent<PointsBack, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<PointsBack, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<PointsBack>::internal_GetTraceDescriptor_void_ptr_a2086(object),
            rt::same_bytes(Self::ExtractLocation::<PointsBack, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_32d3(this: *mut Self, p: *const BasicPersistent_Large_StrongPersistentPolicy) {
        let object = Self::internal_Extract_T_515_30285::<SimpleGCed<131072>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<SimpleGCed<131072>>::internal_GetTraceDescriptor_void_ptr_20f1c(object),
            rt::same_bytes(Self::ExtractLocation::<SimpleGCed<131072>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9335(this: *mut Self, p: *const BasicPersistent_SimpleGCed_16_0d75) {
        let object = Self::internal_Extract_T_515_30285::<SimpleGCed<16>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<SimpleGCed<16>>::internal_GetTraceDescriptor_void_ptr_639a4(object),
            rt::same_bytes(Self::ExtractLocation::<SimpleGCed<16>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5cfe(this: *mut Self, p: *const BasicPersistent_Small_StrongPersistentPolicy) {
        let object = Self::internal_Extract_T_515_30285::<SimpleGCed<64>, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<SimpleGCed<64>>::internal_GetTraceDescriptor_void_ptr_f1ec2(object),
            rt::same_bytes(Self::ExtractLocation::<SimpleGCed<64>, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5a39(this: *mut Self, p: *const BasicPersistent<SubClass, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<SubClass, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<SubClass>::internal_GetTraceDescriptor_void_ptr_5bc0e(object),
            rt::same_bytes(Self::ExtractLocation::<SubClass, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_2102(this: *mut Self, p: *const BasicPersistent<SuperClass, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<SuperClass, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<SuperClass>::internal_GetTraceDescriptor_void_ptr_05178(object),
            rt::same_bytes(Self::ExtractLocation::<SuperClass, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_3f4e(this: *mut Self, p: *const BasicPersistent<TraceCounter, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<TraceCounter, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<TraceCounter>::internal_GetTraceDescriptor_void_ptr_de4af(object),
            rt::same_bytes(Self::ExtractLocation::<TraceCounter, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0cca(this: *mut Self, p: *const BasicPersistent<WeakTableHolder, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<WeakTableHolder, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<WeakTableHolder>::internal_GetTraceDescriptor_void_ptr_a335f(object),
            rt::same_bytes(Self::ExtractLocation::<WeakTableHolder, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_c707(this: *mut Self, p: *const BasicPersistent<BaseWithoutName, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<BaseWithoutName, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<BaseWithoutName>::internal_GetTraceDescriptor_void_ptr_a9ec7(object),
            rt::same_bytes(Self::ExtractLocation::<BaseWithoutName, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_253e(
        this: *mut Self,
        p: *const BasicPersistent<ExternalDataWithJSRef, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<ExternalDataWithJSRef, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<ExternalDataWithJSRef>::internal_GetTraceDescriptor_void_ptr_19079(object),
            rt::same_bytes(Self::ExtractLocation::<ExternalDataWithJSRef, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_90bc(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_70732(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_abdb(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_cd638(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_7e7f(
        this: *mut Self,
        p: *const BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithCppHeapExternalJSRef>::internal_GetTraceDescriptor_void_ptr_fc5bf(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5a0e(this: *mut Self, p: *const BasicPersistent<GCedWithDynamicName, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithDynamicName, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithDynamicName>::internal_GetTraceDescriptor_void_ptr_2ed7f(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithDynamicName, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_404b(this: *mut Self, p: *const BasicPersistent<GCedWithHeapRef, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithHeapRef, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithHeapRef>::internal_GetTraceDescriptor_void_ptr_0049b(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithHeapRef, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_bd66(this: *mut Self, p: *const BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithJSRef, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithJSRef>::internal_GetTraceDescriptor_void_ptr_e6c29(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithJSRef, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_f27f(this: *mut Self, p: *const BasicPersistent<Wrappable, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Wrappable, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Wrappable>::internal_GetTraceDescriptor_void_ptr_46491(object),
            rt::same_bytes(Self::ExtractLocation::<Wrappable, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_aebb(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable>::internal_GetTraceDescriptor_void_ptr_610fd(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_2002(this: *mut Self, p: *const BasicPersistent<WrappedContext, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<WrappedContext, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<WrappedContext>::internal_GetTraceDescriptor_void_ptr_b7123(object),
            rt::same_bytes(Self::ExtractLocation::<WrappedContext, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5707(this: *mut Self, p: *const BasicPersistent<WrappedData, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<WrappedData, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<WrappedData>::internal_GetTraceDescriptor_void_ptr_1bb73(object),
            rt::same_bytes(Self::ExtractLocation::<WrappedData, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_d1b7(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed>::internal_GetTraceDescriptor_void_ptr_0829b(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_3140(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
            StrongPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder,
            StrongPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder>::internal_GetTraceDescriptor_void_ptr_103a1(object), rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder, StrongPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_6e7c(this: *mut Self, p: *const BasicPersistent<EphemeronContainer, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<EphemeronContainer, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<EphemeronContainer>::internal_GetTraceDescriptor_void_ptr_a36f0(object),
            rt::same_bytes(Self::ExtractLocation::<EphemeronContainer, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9aa1(this: *mut Self, p: *const BasicPersistent<EphemeronKey, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<EphemeronKey, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<EphemeronKey>::internal_GetTraceDescriptor_void_ptr_2508d(object),
            rt::same_bytes(Self::ExtractLocation::<EphemeronKey, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0a38(this: *mut Self, p: *const BasicPersistent<GCedWithWeakMember, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithWeakMember, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithWeakMember>::internal_GetTraceDescriptor_void_ptr_d226f(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithWeakMember, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1cd1(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            WeakCrossThreadPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_d4099::<WeakCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ef972(object), Some(Self::HandleWeak_5685), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation_532::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_6e8b(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<Child, WeakCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<Child>::internal_GetTraceDescriptor_void_ptr_37230(object),
            Some(Self::HandleWeak_9d8a),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_532::<Child, WeakCrossThreadPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7ed1(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<Cloner, WeakCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<Cloner>::internal_GetTraceDescriptor_void_ptr_4e23d(object),
            Some(Self::HandleWeak_526b),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_532::<Cloner, WeakCrossThreadPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_6d0f(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<DerivedGCed, WeakCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<DerivedGCed>::internal_GetTraceDescriptor_void_ptr_13cbc(object),
            Some(Self::HandleWeak_9b2e),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_532::<DerivedGCed, WeakCrossThreadPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0ad9(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            WeakCrossThreadPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            WeakCrossThreadPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_a88d0(object), Some(Self::HandleWeak_48dd), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation_532::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeakCrossThreadPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_69cb(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            WeakCrossThreadPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            WeakCrossThreadPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_d05fb(object), Some(Self::HandleWeak_83d1), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation_532::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_1595(this: *mut Self, p: *const BasicCrossThreadPersistent_GCed_1_1c30) {
        let object = Self::internal_Extract_T_515_a806f::<
            crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>,
            WeakCrossThreadPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>>::internal_GetTraceDescriptor_void_ptr_6dbf5(object), Some(Self::HandleWeak_6bbb), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation_532::<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_bab6(
        this: *mut Self,
        p: *const BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_a806f::<Parent, WeakCrossThreadPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<Parent>::internal_GetTraceDescriptor_void_ptr_0af6c(object),
            Some(Self::HandleWeak_8c5b),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_532::<Parent, WeakCrossThreadPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_49f2(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            WeakPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_8fd07::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            WeakPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ef972(object), Some(Self::HandleWeak_9177), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeakPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_95b2(this: *mut Self, p: *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_8fd07::<GCedWithMembers, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithMembers>::internal_GetTraceDescriptor_void_ptr_1355f(object),
            Some(Self::HandleWeak_8585),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<GCedWithMembers, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0be5(this: *mut Self, p: *const BasicPersistent<Child, WeakPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Child, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<Child>::internal_GetTraceDescriptor_void_ptr_37230(object),
            Some(Self::HandleWeak_8bf8),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<Child, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_d8e1(this: *mut Self, p: *const BasicPersistent<Cloner, WeakPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Cloner, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<Cloner>::internal_GetTraceDescriptor_void_ptr_f810f(object),
            Some(Self::HandleWeak_05f6),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<Cloner, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_6135(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed,
            WeakPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed,
            WeakPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed>::internal_GetTraceDescriptor_void_ptr_68426(object), Some(Self::HandleWeak_0746), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed, WeakPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_4775(this: *mut Self, p: *const BasicPersistent<DerivedGCed, WeakPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<DerivedGCed, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<DerivedGCed>::internal_GetTraceDescriptor_void_ptr_13cbc(object),
            Some(Self::HandleWeak_6a54),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<DerivedGCed, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_6a25(this: *mut Self, p: *const BasicPersistent<DestructionCounter, WeakPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<DestructionCounter, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<DestructionCounter>::internal_GetTraceDescriptor_void_ptr_bed44(object),
            Some(Self::HandleWeak_54c9),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<DestructionCounter, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1e5e(
        this: *mut Self,
        p: *const BasicPersistent<crate::test_::unittests::heap::cppgc::member_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::member_unittest::GCed,
            WeakPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_fe1b8(object), Some(Self::HandleWeak_af64), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::member_unittest::GCed, WeakPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_02b8(
        this: *mut Self,
        p: *const BasicPersistent<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
            WeakPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_c3254(object), Some(Self::HandleWeak_c8d3), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, WeakPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_2267(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
            WeakPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
            WeakPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ed278(object), Some(Self::HandleWeak_9b02), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, WeakPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_ddef(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            WeakPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            WeakPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_a88d0(object), Some(Self::HandleWeak_7217), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeakPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_ca77(
        this: *mut Self,
        p: *const BasicPersistent<crate::test_::unittests::heap::cppgc::testing_unittest::GCed, WeakPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::testing_unittest::GCed,
            WeakPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_0d9bd(object), Some(Self::HandleWeak_3765), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed, WeakPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_80fb(
        this: *mut Self,
        p: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin,
            WeakPersistentPolicy,
        >,
    ) {
        let object = Self::internal_Extract_T_515_30285::<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin,
            WeakPersistentPolicy,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(this, object, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin>::internal_GetTraceDescriptor_void_ptr_7fd75(object), Some(Self::HandleWeak_df6e), p as *const rt::c_void, rt::same_bytes(Self::ExtractLocation::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin, WeakPersistentPolicy>(p)));
    }

    #[inline]
    pub unsafe fn Trace_9799(this: *mut Self, p: *const BasicPersistent<Parent, WeakPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Parent, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<Parent>::internal_GetTraceDescriptor_void_ptr_0af6c(object),
            Some(Self::HandleWeak_d04a),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<Parent, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1a17(this: *mut Self, p: *const BasicPersistent<TraceCounter, WeakPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<TraceCounter, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<TraceCounter>::internal_GetTraceDescriptor_void_ptr_de4af(object),
            Some(Self::HandleWeak_7e6b),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<TraceCounter, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_ea3e(this: *mut Self, p: *const BasicPersistent<Wrappable, WeakPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Wrappable, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<Wrappable>::internal_GetTraceDescriptor_void_ptr_46491(object),
            Some(Self::HandleWeak_3423),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<Wrappable, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn HandleWeak_5685(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicCrossThreadPersistent<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ac7db(
            info,
            BasicCrossThreadPersistent::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >::internal_GetFromGC_const_8b067(weak),
        ) {
            BasicCrossThreadPersistent::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9d8a(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_Child(
            info,
            BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::internal_GetFromGC_const_48e9f(weak),
        ) {
            BasicCrossThreadPersistent::<Child, WeakCrossThreadPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_526b(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_Cloner_WeakCrossThreadPersistent(
            info,
            BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::internal_GetFromGC_const_48e9f(weak),
        ) {
            BasicCrossThreadPersistent::<Cloner, WeakCrossThreadPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9b2e(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_DerivedGCed_DerivedGCed_ptr_const_47_3ce23(
            info,
            BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::internal_GetFromGC_const_48e9f(
                weak,
            ),
        ) {
            BasicCrossThreadPersistent::<DerivedGCed, WeakCrossThreadPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_48dd(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicCrossThreadPersistent<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ac7db(
            info,
            BasicCrossThreadPersistent::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >::internal_GetFromGC_const_48e9f(weak),
        ) {
            BasicCrossThreadPersistent::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_83d1(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicCrossThreadPersistent<
                crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ccaf5(
            info,
            BasicCrossThreadPersistent::<
                crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >::internal_GetFromGC_const_48e9f(weak),
        ) {
            BasicCrossThreadPersistent::<
                crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
                WeakCrossThreadPersistentPolicy,
            >::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_6bbb(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent_GCed_1_1c30;
        if !LivenessBroker::IsHeapObjectAlive_GCed_1(
            info,
            BasicCrossThreadPersistent_GCed_1_1c30::internal_GetFromGC_const_48e9f(weak),
        ) {
            BasicCrossThreadPersistent_GCed_1_1c30::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_8c5b(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_Parent(
            info,
            BasicCrossThreadPersistent::<Parent, WeakCrossThreadPersistentPolicy>::internal_GetFromGC_const_48e9f(weak),
        ) {
            BasicCrossThreadPersistent::<Parent, WeakCrossThreadPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9177(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicPersistent<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ac7db(
            info,
            BasicPersistent::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakPersistentPolicy,
            >::internal_GetFromGC_const_366b7(weak),
        ) {
            BasicPersistent::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakPersistentPolicy,
            >::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_8585(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<GCedWithMembers, WeakPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_GCedWithMembers(
            info,
            BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::internal_GetFromGC_const_366b7(weak),
        ) {
            BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_8bf8(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Child, WeakPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_Child(
            info,
            BasicPersistent::<Child, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<Child, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_05f6(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Cloner, WeakPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_Cloner_WeakPersistent(
            info,
            BasicPersistent::<Cloner, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<Cloner, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_0746(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicPersistent<
                crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed,
                WeakPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_DerivedGCed_DerivedGCed_ptr_const_47_c8a0f(info, BasicPersistent::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak)) {
            BasicPersistent::<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_6a54(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<DerivedGCed, WeakPersistentPolicy>;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_DerivedGCed_DerivedGCed_ptr_const_47_3ce23(
            info,
            BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_54c9(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<DestructionCounter, WeakPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_DestructionCounter(
            info,
            BasicPersistent::<DestructionCounter, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<DestructionCounter, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_af64(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicPersistent<
                crate::test_::unittests::heap::cppgc::member_unittest::GCed,
                WeakPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_3d0f9(info, BasicPersistent::<crate::test_::unittests::heap::cppgc::member_unittest::GCed, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak)) {
            BasicPersistent::<crate::test_::unittests::heap::cppgc::member_unittest::GCed, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_c8d3(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicPersistent<
                crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
                WeakPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_e707d(info, BasicPersistent::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak)) {
            BasicPersistent::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9b02(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicPersistent<
                crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
                WeakPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_4849d(info, BasicPersistent::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak)) {
            BasicPersistent::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_7217(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicPersistent<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ac7db(
            info,
            BasicPersistent::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakPersistentPolicy,
            >::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<
                crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
                WeakPersistentPolicy,
            >::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_3765(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicPersistent<
                crate::test_::unittests::heap::cppgc::testing_unittest::GCed,
                WeakPersistentPolicy,
            >;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_d1552(info, BasicPersistent::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak)) {
            BasicPersistent::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_df6e(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object
            as *const BasicPersistent<
                crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin,
                WeakPersistentPolicy,
            >;
        if !LivenessBroker::IsHeapObjectAlive::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin>(
            info,
            BasicPersistent::<
                crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin,
                WeakPersistentPolicy,
            >::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<
                crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin,
                WeakPersistentPolicy,
            >::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_d04a(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Parent, WeakPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_Parent(
            info,
            BasicPersistent::<Parent, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<Parent, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_7e6b(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<TraceCounter, WeakPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_TraceCounter(
            info,
            BasicPersistent::<TraceCounter, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<TraceCounter, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_3423(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<Wrappable, WeakPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_Wrappable(
            info,
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<Wrappable, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }
}
