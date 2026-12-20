// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::visitor::{RootVisitor, RootVisitor_vtable, Visitor, Visitor_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::test_::unittests::copies::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent_3b10, BasicCrossThreadPersistent_Child_5888, BasicCrossThreadPersistent_Child_e950,
    BasicCrossThreadPersistent_DerivedGCed_74c2, BasicCrossThreadPersistent_DerivedGCed_7de3,
    BasicCrossThreadPersistent_GCed_1_1c30, BasicCrossThreadPersistent_GCed_1_85ff,
    BasicCrossThreadPersistent_GCed_69a7, BasicCrossThreadPersistent_GCed_74bc, BasicCrossThreadPersistent_GCed_7daa,
    BasicCrossThreadPersistent_GCed_9b4e, BasicCrossThreadPersistent_GCed_e4e9, BasicCrossThreadPersistent_Parent_05db,
    BasicCrossThreadPersistent_Parent_a029, BasicCrossThreadPersistent_cf97,
    BasicCrossThreadPersistent_const_GCed_1d10, BasicCrossThreadPersistent_const_GCed_4fa2,
};
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_2195, BasicMember_22e9, BasicMember_24a8, BasicMember_3dfe, BasicMember_4353, BasicMember_501a,
    BasicMember_5294, BasicMember_9364, BasicMember_992f, BasicMember_BaseWithoutName_a71d,
    BasicMember_CompactableGCed_056e, BasicMember_CompactableGCed_9dbc, BasicMember_EphemeronKey_9bf4,
    BasicMember_EphemeronValue_a9bb, BasicMember_GCedMixin_b234, BasicMember_GCedWithCallback_146f,
    BasicMember_GCedWithCallback_1b63, BasicMember_GCedWithMembers_3a38, BasicMember_GCedWithMembers_a876,
    BasicMember_GCed_04ec, BasicMember_GCed_06c3, BasicMember_GCed_3332, BasicMember_GCed_4522, BasicMember_GCed_53e2,
    BasicMember_GCed_5bc5, BasicMember_GCed_673e, BasicMember_GCed_78d7, BasicMember_GCed_96c5, BasicMember_GCed_adc7,
    BasicMember_GCed_ccab, BasicMember_GCed_ddf7, BasicMember_GCed_f324, BasicMember_KeyWithCallback_cbc6,
    BasicMember_Large_757b, BasicMember_LinkedNode_fd3e, BasicMember_Mixin_4200, BasicMember_Mixin_4b7b,
    BasicMember_Mixin_5322, BasicMember_Mixin_67a9, BasicMember_Mixin_c8b2, BasicMember_Mixin_e394,
    BasicMember_PointsBack_77e0, BasicMember_SimpleGCedBase_9e4f, BasicMember_SimpleObject_8bcc,
    BasicMember_SimpleObject_aa68, BasicMember_Small_7548, BasicMember_SubData_7dce, BasicMember_SuperClass_223c,
    BasicMember_b5a8, BasicMember_b783, BasicMember_cfe0, BasicMember_f489,
};
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_0f8f, BasicPersistent_1e16, BasicPersistent_2344, BasicPersistent_3387, BasicPersistent_35e6,
    BasicPersistent_3820, BasicPersistent_397c, BasicPersistent_39aa, BasicPersistent_3db1, BasicPersistent_446d,
    BasicPersistent_462b, BasicPersistent_4efd, BasicPersistent_60cd, BasicPersistent_6970, BasicPersistent_73b6,
    BasicPersistent_7b03, BasicPersistent_7c3f, BasicPersistent_7fe2, BasicPersistent_84ec, BasicPersistent_91fa,
    BasicPersistent_9d2d, BasicPersistent_9da4, BasicPersistent_9dcb, BasicPersistent_BaseWithoutName_a2f0,
    BasicPersistent_Child_StrongPersistentPolicy, BasicPersistent_Child_WeakPersistentPolicy,
    BasicPersistent_CompactableGCed_4370, BasicPersistent_DerivedGCed_4903, BasicPersistent_DerivedGCed_56c6,
    BasicPersistent_EphemeronHolder_4d65, BasicPersistent_EphemeronKey_9f7d,
    BasicPersistent_Foo_StrongPersistentPolicy, BasicPersistent_GCedHolder_GCed_7fe2,
    BasicPersistent_GCedHolder_Mixin_1b77, BasicPersistent_GCedWithHeapRef_721a, BasicPersistent_GCedWithJSRef_5612,
    BasicPersistent_GCedWithMembers_6f83, BasicPersistent_GCedWithMixin_729c, BasicPersistent_GCed_131072_161b,
    BasicPersistent_GCed_1_StrongPersistentPolicy, BasicPersistent_GCed_240_StrongPersistentPolicy,
    BasicPersistent_GCed_256_StrongPersistentPolicy, BasicPersistent_GCed_8_StrongPersistentPolicy,
    BasicPersistent_Holder_StrongPersistentPolicy, BasicPersistent_Large_StrongPersistentPolicy,
    BasicPersistent_LinkedNode_5302, BasicPersistent_Mixin_StrongPersistentPolicy,
    BasicPersistent_Mixin_WeakPersistentPolicy, BasicPersistent_Parent_StrongPersistentPolicy,
    BasicPersistent_Parent_WeakPersistentPolicy, BasicPersistent_PointsBack_6ce3, BasicPersistent_SimpleGCed_16_0d75,
    BasicPersistent_Small_StrongPersistentPolicy, BasicPersistent_SubClass_StrongPersistentPolicy,
    BasicPersistent_SuperClass_5a92, BasicPersistent_TraceCounter_4fe7, BasicPersistent_TraceCounter_c6bd,
    BasicPersistent_WeakTableHolder_6fd6, BasicPersistent_Wrappable_WeakPersistentPolicy,
    BasicPersistent_WrappedContext_97fb, BasicPersistent_WrappedData_b8a8, BasicPersistent_a45b, BasicPersistent_a65b,
    BasicPersistent_aa38, BasicPersistent_b189, BasicPersistent_b2ac, BasicPersistent_b494, BasicPersistent_bc18,
    BasicPersistent_const_GCed_989e, BasicPersistent_const_GCed_WeakPersistentPolicy, BasicPersistent_d534,
    BasicPersistent_e05b, BasicPersistent_e4eb, BasicPersistent_f07d, BasicPersistent_f589, BasicPersistent_fa03,
    internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_28026,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_68501,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3, internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8, internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878,
    internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da,
    internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a,
};
use crate::test_::unittests::copies::include::cppgc::trace_trait::{
    TraceTraitBase_2744, TraceTraitBase_6700, TraceTraitBase_979d, TraceTraitBase_BaseWithoutName,
    TraceTraitBase_Cloner_CrossThreadPersistent, TraceTraitBase_Cloner_Persistent,
    TraceTraitBase_Cloner_WeakCrossThreadPersistent, TraceTraitBase_Cloner_WeakPersistent,
    TraceTraitBase_CompactableHolder, TraceTraitBase_CompactableHolder_1, TraceTraitBase_CompactableHolder_10,
    TraceTraitBase_CompactableHolder_3, TraceTraitBase_Composite, TraceTraitBase_CompositeWithVtable,
    TraceTraitBase_ConcurrentlyTraceable, TraceTraitBase_DestructionCounter, TraceTraitBase_DynamicallySizedObject,
    TraceTraitBase_EphemeronContainer, TraceTraitBase_EphemeronHolder, TraceTraitBase_EphemeronHolderWithMixins,
    TraceTraitBase_EphemeronKey, TraceTraitBase_EphemeronValue, TraceTraitBase_ExternalDataWithJSRef,
    TraceTraitBase_Foo, TraceTraitBase_GCedHolder_ConcurrentlyTraceable, TraceTraitBase_GCedHolder_GCed,
    TraceTraitBase_GCedHolder_GCedWithCallback, TraceTraitBase_GCedHolder_Mixin, TraceTraitBase_GCedMixin,
    TraceTraitBase_GCedWithCallbackAndChild, TraceTraitBase_GCedWithComposite,
    TraceTraitBase_GCedWithCompositeWithVtable, TraceTraitBase_GCedWithConstWeakMember,
    TraceTraitBase_GCedWithCppHeapExternalJSRef, TraceTraitBase_GCedWithDynamicName, TraceTraitBase_GCedWithFinalizer,
    TraceTraitBase_GCedWithHeapRef, TraceTraitBase_GCedWithInConstructionCallback,
    TraceTraitBase_GCedWithInlinedArray_Large, TraceTraitBase_GCedWithInlinedArray_Small, TraceTraitBase_GCedWithJSRef,
    TraceTraitBase_GCedWithMembers, TraceTraitBase_GCedWithMultipleComposite, TraceTraitBase_GCedWithWeakMember,
    TraceTraitBase_GCed_240, TraceTraitBase_GCed_256, TraceTraitBase_Holder_GCedWithCallbackAndChild,
    TraceTraitBase_InConstructionWithYoungRef_0, TraceTraitBase_InConstructionWithYoungRef_1,
    TraceTraitBase_InlinedObject, TraceTraitBase_InlinedObject_Large, TraceTraitBase_InlinedObject_Small,
    TraceTraitBase_KeyWithCallback, TraceTraitBase_Large, TraceTraitBase_LargeSampledObject, TraceTraitBase_LinkedNode,
    TraceTraitBase_MixinWithInConstructionCallback, TraceTraitBase_MovableSampledGCed,
    TraceTraitBase_MovableSampledHolder, TraceTraitBase_NonTraceableGCed, TraceTraitBase_NotConcurrentlyTraceable,
    TraceTraitBase_ObjectWithEphemeronPair, TraceTraitBase_Parent, TraceTraitBase_PointsBack,
    TraceTraitBase_SimpleGCedBase, TraceTraitBase_SimpleGCed_16, TraceTraitBase_SimpleObject, TraceTraitBase_Small,
    TraceTraitBase_SubClass, TraceTraitBase_SubData, TraceTraitBase_SuperClass, TraceTraitBase_TraceCounter,
    TraceTraitBase_TraceableGCed, TraceTraitBase_WeakTable, TraceTraitBase_WeakTableBacking,
    TraceTraitBase_WeakTableHolder, TraceTraitBase_WrappedContext, TraceTraitBase_WrappedData, TraceTraitBase_afee,
    TraceTraitBase_const_GCed, TraceTraitBase_const_GCedWithMembers, TraceTraitBase_e5b6, TraceTraitBase_f3f3,
    internal_TraceTraitBase_Child_1a82d, internal_TraceTraitBase_CompactableGCed_10322,
    internal_TraceTraitBase_CompactableGCed_cafbe, internal_TraceTraitBase_DerivedGCed_999cf,
    internal_TraceTraitBase_DerivedGCed_ab124, internal_TraceTraitBase_GCedWithCallback_3f163,
    internal_TraceTraitBase_GCedWithCallback_f704c, internal_TraceTraitBase_GCedWithCustomWeakCallback_6ffd1,
    internal_TraceTraitBase_GCedWithMixin_bebf8, internal_TraceTraitBase_GCed_131072_034b5,
    internal_TraceTraitBase_GCed_1_c34aa, internal_TraceTraitBase_GCed_1_e7452, internal_TraceTraitBase_GCed_69dcd,
    internal_TraceTraitBase_GCed_702b3, internal_TraceTraitBase_GCed_7dc0e, internal_TraceTraitBase_GCed_86cb8,
    internal_TraceTraitBase_GCed_8_76064, internal_TraceTraitBase_GCed_8a879, internal_TraceTraitBase_GCed_944e3,
    internal_TraceTraitBase_GCed_9554e, internal_TraceTraitBase_GCed_99582, internal_TraceTraitBase_GCed_a780a,
    internal_TraceTraitBase_GCed_ad03b, internal_TraceTraitBase_GCed_c362d, internal_TraceTraitBase_GCed_d5067,
    internal_TraceTraitBase_GCed_ec9ce, internal_TraceTraitBase_GCed_ef84c, internal_TraceTraitBase_Holder_ffba5,
    internal_TraceTraitBase_Inner_a0f52, internal_TraceTraitBase_Inner_c3c83, internal_TraceTraitBase_Mixin_00262,
    internal_TraceTraitBase_Mixin_393b7, internal_TraceTraitBase_Mixin_6d475, internal_TraceTraitBase_Mixin_cca97,
    internal_TraceTraitBase_Wrappable_09aaf, internal_TraceTraitBase_Wrappable_d334f,
};
use crate::test_::unittests::copies::include::v8_cppgc::{
    TraceTrait_TracedReference_Context, TraceTrait_TracedReference_CppHeapExternal, TraceTrait_TracedReference_Private,
};
use crate::test_::unittests::copies::include::v8_traced_handle::{
    TracedReference_Context, TracedReference_CppHeapExternal, TracedReference_Private,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::MovableSampledGCed;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, NotConcurrentlyTraceable, TraceTrait_WeakTableBacking, WeakTable, WeakTableBacking,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{GCed, KeyWithCallback, Mixin};
use crate::test_::unittests::heap::cppgc::heap_unittest::GCedWithFinalizer;
use crate::test_::unittests::heap::cppgc::marker_unittest::{GCedWithCallback, SimpleObject};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallbackAndChild;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    InlinedObject_Large, InlinedObject_Large_Inner, InlinedObject_Small, InlinedObject_Small_Inner, Large,
    NestedInConstructionWithYoungRef_0, SimpleGCedBase, Small,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::LinkedNode;
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    Composite, CompositeWithVtable, GCedMixin, GCedWithComposite, GCedWithCompositeWithVtable,
    GCedWithCustomWeakCallback, GCedWithMultipleComposite, GCedWithMultipleCompositeUninitializedVtable,
    GCedWithMultipleMember_Member_GCedWithComposite, GCedWithMultipleMember_d124,
};
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{
    NonTraceableGCed, TraceTrait_NonTraceableGCed, TraceTrait_TraceableGCed, TraceableGCed,
};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubData};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::InlinedObject;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainerBacking, EphemeronKey, EphemeronValue, TraceTrait_EphemeronContainerBacking,
};

// *
// An ephemeron pair is used to conditionally retain an object.
// The `value` will be kept alive only if the `key` is alive.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPair_GCed_GCed {
    pub key: BasicMember_GCed_673e,
    pub value: BasicMember_GCed_78d7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPair_KeyWithCallback_GCed {
    pub key: BasicMember_KeyWithCallback_cbc6,
    pub value: BasicMember_GCed_78d7,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPair_Mixin_Mixin {
    pub key: BasicMember_Mixin_e394,
    pub value: BasicMember_Mixin_c8b2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPair_SimpleObject_SimpleObject {
    pub key: BasicMember_SimpleObject_aa68,
    pub value: BasicMember_SimpleObject_8bcc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronPair_EphemeronKey_EphemeronValue {
    pub key: BasicMember_EphemeronKey_9bf4,
    pub value: BasicMember_EphemeronValue_a9bb,
}

impl EphemeronPair_GCed_GCed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, k: *mut GCed, v: *mut GCed) {
        BasicMember_GCed_673e::ctor(&raw mut (*this).key, k);
        BasicMember_GCed_78d7::ctor(&raw mut (*this).value, v);
    }
}

impl EphemeronPair_KeyWithCallback_GCed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, k: *mut KeyWithCallback, v: *mut GCed) {
        BasicMember_KeyWithCallback_cbc6::ctor(&raw mut (*this).key, k);
        BasicMember_GCed_78d7::ctor(&raw mut (*this).value, v);
    }
}

impl EphemeronPair_Mixin_Mixin {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, k: *mut Mixin, v: *mut Mixin) {
        BasicMember_Mixin_e394::ctor(&raw mut (*this).key, k);
        BasicMember_Mixin_c8b2::ctor(&raw mut (*this).value, v);
    }
}

impl EphemeronPair_SimpleObject_SimpleObject {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, k: *mut SimpleObject, v: *mut SimpleObject) {
        BasicMember_SimpleObject_aa68::ctor(&raw mut (*this).key, k);
        BasicMember_SimpleObject_8bcc::ctor(&raw mut (*this).value, v);
    }
}

impl EphemeronPair_EphemeronKey_EphemeronValue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, k: *mut EphemeronKey, v: *mut EphemeronValue) {
        BasicMember_EphemeronKey_9bf4::ctor(&raw mut (*this).key, k);
        BasicMember_EphemeronValue_a9bb::ctor(&raw mut (*this).value, v);
    }
}

impl EphemeronPair_GCed_GCed {
    #[inline]
    pub unsafe fn ClearKeyAndValueIfKeyIsDead(this: *mut Self, broker: *const LivenessBroker) {
        if !LivenessBroker::IsHeapObjectAlive_GCed_BasicMember_GCed_673e_ref(broker, &raw const (*this).key) {
            BasicMember_GCed_673e::op_assign(&raw mut (*this).key, std::ptr::null_mut::<rt::c_void>());
            BasicMember_GCed_78d7::op_assign(&raw mut (*this).value, std::ptr::null_mut::<rt::c_void>());
        }
    }
}

impl EphemeronPair_KeyWithCallback_GCed {
    #[inline]
    pub unsafe fn ClearKeyAndValueIfKeyIsDead(this: *mut Self, broker: *const LivenessBroker) {
        if !LivenessBroker::IsHeapObjectAlive_KeyWithCallback_BasicMember_KeyWithCallback_cbc6_ref(
            broker,
            &raw const (*this).key,
        ) {
            BasicMember_KeyWithCallback_cbc6::op_assign(&raw mut (*this).key, std::ptr::null_mut::<rt::c_void>());
            BasicMember_GCed_78d7::op_assign(&raw mut (*this).value, std::ptr::null_mut::<rt::c_void>());
        }
    }
}

impl EphemeronPair_Mixin_Mixin {
    #[inline]
    pub unsafe fn ClearKeyAndValueIfKeyIsDead(this: *mut Self, broker: *const LivenessBroker) {
        if !LivenessBroker::IsHeapObjectAlive_Mixin_BasicMember_Mixin_e394_ref(broker, &raw const (*this).key) {
            BasicMember_Mixin_e394::op_assign(&raw mut (*this).key, std::ptr::null_mut::<rt::c_void>());
            BasicMember_Mixin_c8b2::op_assign(&raw mut (*this).value, std::ptr::null_mut::<rt::c_void>());
        }
    }
}

impl EphemeronPair_SimpleObject_SimpleObject {
    #[inline]
    pub unsafe fn ClearKeyAndValueIfKeyIsDead(this: *mut Self, broker: *const LivenessBroker) {
        if !LivenessBroker::IsHeapObjectAlive_SimpleObject_BasicMember_SimpleObject_aa68_ref(
            broker,
            &raw const (*this).key,
        ) {
            BasicMember_SimpleObject_aa68::op_assign(&raw mut (*this).key, std::ptr::null_mut::<rt::c_void>());
            BasicMember_SimpleObject_8bcc::op_assign(&raw mut (*this).value, std::ptr::null_mut::<rt::c_void>());
        }
    }
}

impl EphemeronPair_EphemeronKey_EphemeronValue {
    #[inline]
    pub unsafe fn ClearKeyAndValueIfKeyIsDead(this: *mut Self, broker: *const LivenessBroker) {
        if !LivenessBroker::IsHeapObjectAlive_EphemeronKey_BasicMember_EphemeronKey_9bf4_ref(
            broker,
            &raw const (*this).key,
        ) {
            BasicMember_EphemeronKey_9bf4::op_assign(&raw mut (*this).key, std::ptr::null_mut::<rt::c_void>());
            BasicMember_EphemeronValue_a9bb::op_assign(&raw mut (*this).value, std::ptr::null_mut::<rt::c_void>());
        }
    }
}

impl Visitor {
    // *
    // Trace method for Member.
    //
    // \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn Trace_ConcurrentlyTraceable(this: *mut Self, member: *const BasicMember_cfe0) {
        let value = BasicMember_cfe0::GetAtomic(member);
        Self::TraceImpl_ConcurrentlyTraceable(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_96c5_ref(this: *mut Self, member: *const BasicMember_GCed_96c5) {
        let value = BasicMember_GCed_96c5::GetAtomic(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_cf5bc(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed(this: *mut Self, member: *const BasicMember_GCed_04ec) {
        let value = BasicMember_GCed_04ec::GetAtomic(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_40bcb(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_ddf7_ref(this: *mut Self, member: *const BasicMember_GCed_ddf7) {
        let value = BasicMember_GCed_ddf7::GetAtomic(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_f20f7(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_ccab_ref(this: *mut Self, member: *const BasicMember_GCed_ccab) {
        let value = BasicMember_GCed_ccab::GetAtomic(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_38a18(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_3332_ref(this: *mut Self, member: *const BasicMember_GCed_3332) {
        let value = BasicMember_GCed_3332::GetAtomic(member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_970e2(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithCallback(this: *mut Self, member: *const BasicMember_GCedWithCallback_146f) {
        let value = BasicMember_GCedWithCallback_146f::GetAtomic(member);
        Self::cppgc_TraceImpl_GCedWithCallback_GCedWithCallback_ptr_443_611a1(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithCallback_BasicMember_GCedWithCallback_1b63_ref(
        this: *mut Self,
        member: *const BasicMember_GCedWithCallback_1b63,
    ) {
        let value = BasicMember_GCedWithCallback_1b63::GetAtomic(member);
        Self::cppgc_TraceImpl_GCedWithCallback_GCedWithCallback_ptr_443_c54d1(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithCallbackAndChild(this: *mut Self, member: *const BasicMember_9364) {
        let value = BasicMember_9364::GetAtomic(member);
        Self::TraceImpl_GCedWithCallbackAndChild(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithFinalizer(this: *mut Self, member: *const BasicMember_2195) {
        let value = BasicMember_2195::GetAtomic(member);
        Self::TraceImpl_GCedWithFinalizer(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithInConstructionCallback(this: *mut Self, member: *const BasicMember_4353) {
        let value = BasicMember_4353::GetAtomic(member);
        Self::TraceImpl_GCedWithInConstructionCallback(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithMembers(this: *mut Self, member: *const BasicMember_GCedWithMembers_a876) {
        let value = BasicMember_GCedWithMembers_a876::GetAtomic(member);
        Self::TraceImpl_GCedWithMembers(this, value);
    }

    #[inline]
    pub unsafe fn Trace_LinkedNode(this: *mut Self, member: *const BasicMember_LinkedNode_fd3e) {
        let value = BasicMember_LinkedNode_fd3e::GetAtomic(member);
        Self::TraceImpl_LinkedNode(this, value);
    }

    #[inline]
    pub unsafe fn Trace_Mixin_BasicMember_Mixin_5322_ref(this: *mut Self, member: *const BasicMember_Mixin_5322) {
        let value = BasicMember_Mixin_5322::GetAtomic(member);
        Self::cppgc_TraceImpl_Mixin_Mixin_ptr_443_4d71c(this, value);
    }

    #[inline]
    pub unsafe fn Trace_Mixin_BasicMember_Mixin_67a9_ref(this: *mut Self, member: *const BasicMember_Mixin_67a9) {
        let value = BasicMember_Mixin_67a9::GetAtomic(member);
        Self::cppgc_TraceImpl_Mixin_Mixin_ptr_443_bbc24(this, value);
    }

    #[inline]
    pub unsafe fn Trace_Mixin(this: *mut Self, member: *const BasicMember_Mixin_4b7b) {
        let value = BasicMember_Mixin_4b7b::GetAtomic(member);
        Self::cppgc_TraceImpl_Mixin_Mixin_ptr_443_42c08(this, value);
    }

    #[inline]
    pub unsafe fn Trace_MixinWithInConstructionCallback(this: *mut Self, member: *const BasicMember_b783) {
        let value = BasicMember_b783::GetAtomic(member);
        Self::TraceImpl_MixinWithInConstructionCallback(this, value);
    }

    #[inline]
    pub unsafe fn Trace_1b1b(this: *mut Self, member: *const BasicMember_5294) {
        let value = BasicMember_5294::GetAtomic(member);
        Self::TraceImpl_56d9(this, value);
    }

    #[inline]
    pub unsafe fn Trace_NotConcurrentlyTraceable(this: *mut Self, member: *const BasicMember_992f) {
        let value = BasicMember_992f::GetAtomic(member);
        Self::TraceImpl_NotConcurrentlyTraceable(this, value);
    }

    #[inline]
    pub unsafe fn Trace_PointsBack(this: *mut Self, member: *const BasicMember_PointsBack_77e0) {
        let value = BasicMember_PointsBack_77e0::GetAtomic(member);
        Self::TraceImpl_PointsBack(this, value);
    }

    #[inline]
    pub unsafe fn Trace_Large(this: *mut Self, member: *const BasicMember_Large_757b) {
        let value = BasicMember_Large_757b::GetAtomic(member);
        Self::TraceImpl_Large(this, value);
    }

    #[inline]
    pub unsafe fn Trace_Small(this: *mut Self, member: *const BasicMember_Small_7548) {
        let value = BasicMember_Small_7548::GetAtomic(member);
        Self::TraceImpl_Small(this, value);
    }

    #[inline]
    pub unsafe fn Trace_SimpleGCedBase(this: *mut Self, member: *const BasicMember_SimpleGCedBase_9e4f) {
        let value = BasicMember_SimpleGCedBase_9e4f::GetAtomic(member);
        Self::TraceImpl_SimpleGCedBase(this, value);
    }

    #[inline]
    pub unsafe fn Trace_SubData(this: *mut Self, member: *const BasicMember_SubData_7dce) {
        let value = BasicMember_SubData_7dce::GetAtomic(member);
        Self::TraceImpl_SubData(this, value);
    }

    #[inline]
    pub unsafe fn Trace_BaseWithoutName(this: *mut Self, member: *const BasicMember_BaseWithoutName_a71d) {
        let value = BasicMember_BaseWithoutName_a71d::GetAtomic(member);
        Self::TraceImpl_BaseWithoutName(this, value);
    }

    // *
    // Trace method for WeakMember.
    //
    // \param weak_member WeakMember reference weakly retaining an object.
    #[inline]
    pub unsafe fn Trace_const_GCedWithMembers(this: *mut Self, weak_member: *const BasicMember_24a8) {
        let value = BasicMember_24a8::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase_const_GCedWithMembers::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_ee7c),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_5bc5_ref(this: *mut Self, weak_member: *const BasicMember_GCed_5bc5) {
        let value = BasicMember_GCed_5bc5::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            internal_TraceTraitBase_GCed_c362d::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_6c94),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_f324_ref(this: *mut Self, weak_member: *const BasicMember_GCed_f324) {
        let value = BasicMember_GCed_f324::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            internal_TraceTraitBase_GCed_702b3::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_93ca),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_adc7_ref(this: *mut Self, weak_member: *const BasicMember_GCed_adc7) {
        let value = BasicMember_GCed_adc7::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            internal_TraceTraitBase_GCed_ad03b::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_9f12),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_53e2_ref(this: *mut Self, weak_member: *const BasicMember_GCed_53e2) {
        let value = BasicMember_GCed_53e2::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            internal_TraceTraitBase_GCed_a780a::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_f5e2),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCedMixin(this: *mut Self, weak_member: *const BasicMember_GCedMixin_b234) {
        let value = BasicMember_GCedMixin_b234::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase_GCedMixin::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_e6a0),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCedWithInConstructionCallback_BasicMember_3dfe_ref(
        this: *mut Self,
        weak_member: *const BasicMember_3dfe,
    ) {
        let value = BasicMember_3dfe::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase_GCedWithInConstructionCallback::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_2dec),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCedWithMembers_BasicMember_GCedWithMembers_3a38_ref(
        this: *mut Self,
        weak_member: *const BasicMember_GCedWithMembers_3a38,
    ) {
        let value = BasicMember_GCedWithMembers_3a38::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase_GCedWithMembers::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_10d1),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_Mixin_BasicMember_Mixin_4200_ref(this: *mut Self, weak_member: *const BasicMember_Mixin_4200) {
        let value = BasicMember_Mixin_4200::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            internal_TraceTraitBase_Mixin_393b7::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_4b73),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_MixinWithInConstructionCallback_BasicMember_b5a8_ref(
        this: *mut Self,
        weak_member: *const BasicMember_b5a8,
    ) {
        let value = BasicMember_b5a8::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase_MixinWithInConstructionCallback::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_e35f),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_SuperClass(this: *mut Self, weak_member: *const BasicMember_SuperClass_223c) {
        let value = BasicMember_SuperClass_223c::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            TraceTraitBase_SuperClass::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_15a5),
            weak_member as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Trace_GCed_BasicMember_GCed_4522_ref(this: *mut Self, weak_member: *const BasicMember_GCed_4522) {
        let value = BasicMember_GCed_4522::GetAtomic(weak_member);
        // Bailout assumes that WeakMember emits write barrier.
        if value.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).VisitWeak)(
            this,
            value as *const rt::c_void,
            internal_TraceTraitBase_GCed_ef84c::GetTraceDescriptor(value as *const rt::c_void),
            Some(Self::HandleWeak_61be),
            weak_member as *const rt::c_void,
        );
    }

    // *
    // Trace method for UncompressedMember.
    //
    // \param member UncompressedMember reference retaining an object.
    #[inline]
    pub unsafe fn Trace_MovableSampledGCed(this: *mut Self, member: *const BasicMember_f489) {
        let value = BasicMember_f489::GetAtomic(member);
        Self::TraceImpl_MovableSampledGCed(this, value);
    }

    #[inline]
    pub unsafe fn Trace_CompactableGCed_BasicMember_CompactableGCed_9dbc_ref(
        this: *mut Self,
        member: *const BasicMember_CompactableGCed_9dbc,
    ) {
        let value = BasicMember_CompactableGCed_9dbc::GetAtomic(member);
        Self::cppgc_TraceImpl_CompactableGCed_CompactableGCed_ptr_443_dcd96(this, value);
    }

    #[inline]
    pub unsafe fn Trace_CompactableGCed(this: *mut Self, member: *const BasicMember_CompactableGCed_056e) {
        let value = BasicMember_CompactableGCed_056e::GetAtomic(member);
        Self::cppgc_TraceImpl_CompactableGCed_CompactableGCed_ptr_443_75310(this, value);
    }

    #[inline]
    pub unsafe fn TraceMultiple_GCedWithComposite(this: *mut Self, start: *const BasicMember_22e9, len: usize) {
        ((**(this as *const *const Visitor_vtable)).VisitMultipleUncompressedMember)(
            this,
            start as *const rt::c_void,
            len,
            Some(TraceTraitBase_GCedWithComposite::GetTraceDescriptor),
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
            Some(TraceTraitBase_GCedWithComposite::GetTraceDescriptor),
        );
    }

    // *
    // Trace method for inlined objects that are not allocated themselves but
    // otherwise follow managed heap layout and have a Trace() method.
    //
    // \param object reference of the inlined object.
    #[inline]
    pub unsafe fn Trace_Composite(this: *mut Self, object: *const Composite) {
        TraceTraitBase_Composite::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_CompositeWithVtable(this: *mut Self, object: *const CompositeWithVtable) {
        TraceTraitBase_CompositeWithVtable::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn cppgc_Trace_Inner_Inner_ref_172_4e959(this: *mut Self, object: *const InlinedObject_Large_Inner) {
        internal_TraceTraitBase_Inner_c3c83::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_InlinedObject_Large(this: *mut Self, object: *const InlinedObject_Large) {
        TraceTraitBase_InlinedObject_Large::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn cppgc_Trace_Inner_Inner_ref_172_3880b(this: *mut Self, object: *const InlinedObject_Small_Inner) {
        internal_TraceTraitBase_Inner_a0f52::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_InlinedObject_Small(this: *mut Self, object: *const InlinedObject_Small) {
        TraceTraitBase_InlinedObject_Small::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_InlinedObject(this: *mut Self, object: *const InlinedObject) {
        TraceTraitBase_InlinedObject::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_WeakTable(this: *mut Self, object: *const WeakTable) {
        TraceTraitBase_WeakTable::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_TracedReference_Context(this: *mut Self, object: *const TracedReference_Context) {
        TraceTrait_TracedReference_Context::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_TracedReference_CppHeapExternal(
        this: *mut Self,
        object: *const TracedReference_CppHeapExternal,
    ) {
        TraceTrait_TracedReference_CppHeapExternal::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn Trace_TracedReference_Private(this: *mut Self, object: *const TracedReference_Private) {
        TraceTrait_TracedReference_Private::Trace(this, object as *const rt::c_void);
    }

    #[inline]
    pub unsafe fn TraceMultiple_Composite(this: *mut Self, start: *const Composite, len: usize) {
        for i in 0..len {
            let object: *const Composite = start.add(i);
            TraceTraitBase_Composite::Trace(this, object as *const rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn TraceMultiple_CompositeWithVtable(this: *mut Self, start: *const CompositeWithVtable, len: usize) {
        for i in 0..len {
            let object: *const CompositeWithVtable = start.add(i);
            // The object's vtable may be uninitialized in which case the object is
            // not traced.
            if *(object as *const usize) == 0 {
                continue;
            }
            TraceTraitBase_CompositeWithVtable::Trace(this, object as *const rt::c_void);
        }
    }

    // *
    // Registers a weak callback method on the object of type T. See
    // LivenessBroker for an usage example.
    //
    // \param object of type T specifying a weak callback method.
    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_2c3f(this: *mut Self, object: *const EphemeronPair_GCed_GCed) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_2e80),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_019c(this: *mut Self, object: *const EphemeronPair_KeyWithCallback_GCed) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_cf99),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_facf(this: *mut Self, object: *const EphemeronPair_Mixin_Mixin) {
        ((**(this as *const *const Visitor_vtable)).RegisterWeakCallback)(
            this,
            Some(Self::WeakCallbackMethodDelegate_ec18),
            object as *const rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn RegisterWeakCallbackMethod_660c(
        this: *mut Self,
        object: *const EphemeronPair_SimpleObject_SimpleObject,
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
        object: *const EphemeronPair_EphemeronKey_EphemeronValue,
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

    // *
    // Trace method for EphemeronPair.
    //
    // \param ephemeron_pair EphemeronPair reference weakly retaining a key object
    // and strongly retaining a value object in case the key object is alive.
    #[inline]
    pub unsafe fn Trace_GCed_GCed(this: *mut Self, ephemeron_pair: *const EphemeronPair_GCed_GCed) {
        Self::TraceEphemeron_GCed_GCed(this, &raw const (*ephemeron_pair).key, &raw const (*ephemeron_pair).value);
        Self::RegisterWeakCallbackMethod_2c3f(this, ephemeron_pair);
    }

    #[inline]
    pub unsafe fn Trace_KeyWithCallback_GCed(
        this: *mut Self,
        ephemeron_pair: *const EphemeronPair_KeyWithCallback_GCed,
    ) {
        Self::TraceEphemeron_KeyWithCallback_GCed(
            this,
            &raw const (*ephemeron_pair).key,
            &raw const (*ephemeron_pair).value,
        );
        Self::RegisterWeakCallbackMethod_019c(this, ephemeron_pair);
    }

    #[inline]
    pub unsafe fn Trace_Mixin_Mixin(this: *mut Self, ephemeron_pair: *const EphemeronPair_Mixin_Mixin) {
        Self::TraceEphemeron_Mixin_Mixin(this, &raw const (*ephemeron_pair).key, &raw const (*ephemeron_pair).value);
        Self::RegisterWeakCallbackMethod_facf(this, ephemeron_pair);
    }

    #[inline]
    pub unsafe fn Trace_SimpleObject_SimpleObject(
        this: *mut Self,
        ephemeron_pair: *const EphemeronPair_SimpleObject_SimpleObject,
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
        ephemeron_pair: *const EphemeronPair_EphemeronKey_EphemeronValue,
    ) {
        Self::TraceEphemeron_EphemeronKey_EphemeronValue(
            this,
            &raw const (*ephemeron_pair).key,
            &raw const (*ephemeron_pair).value,
        );
        Self::RegisterWeakCallbackMethod_c071(this, ephemeron_pair);
    }

    // *
    // Trace method for a single ephemeron. Used for tracing a raw ephemeron in
    // which the `key` and `value` are kept separately.
    //
    // \param weak_member_key WeakMember reference weakly retaining a key object.
    // \param member_value Member reference with ephemeron semantics.
    #[inline]
    pub unsafe fn TraceEphemeron_GCed_GCed(
        this: *mut Self,
        weak_member_key: *const BasicMember_GCed_673e,
        member_value: *const BasicMember_GCed_78d7,
    ) {
        let key = BasicMember_GCed_673e::GetAtomic(weak_member_key);
        if key.is_null() {
            return;
        }
        let value = BasicMember_GCed_78d7::GetAtomic(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = internal_TraceTraitBase_GCed_99582::GetTraceDescriptor(value as *const rt::c_void);
        let key_base_object_payload =
            internal_TraceTraitBase_GCed_99582::GetTraceDescriptor(key as *const rt::c_void).base_object_payload;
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
        let key = BasicMember_KeyWithCallback_cbc6::GetAtomic(weak_member_key);
        if key.is_null() {
            return;
        }
        let value = BasicMember_GCed_78d7::GetAtomic(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = internal_TraceTraitBase_GCed_99582::GetTraceDescriptor(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase_KeyWithCallback::GetTraceDescriptor(key as *const rt::c_void).base_object_payload;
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
        let key = BasicMember_Mixin_e394::GetAtomic(weak_member_key);
        if key.is_null() {
            return;
        }
        let value = BasicMember_Mixin_c8b2::GetAtomic(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = internal_TraceTraitBase_Mixin_cca97::GetTraceDescriptor(value as *const rt::c_void);
        let key_base_object_payload =
            internal_TraceTraitBase_Mixin_cca97::GetTraceDescriptor(key as *const rt::c_void).base_object_payload;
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
        let key = BasicMember_SimpleObject_aa68::GetAtomic(weak_member_key);
        if key.is_null() {
            return;
        }
        let value = BasicMember_SimpleObject_8bcc::GetAtomic(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = TraceTraitBase_SimpleObject::GetTraceDescriptor(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase_SimpleObject::GetTraceDescriptor(key as *const rt::c_void).base_object_payload;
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
        let key = BasicMember_EphemeronKey_9bf4::GetAtomic(weak_member_key);
        if key.is_null() {
            return;
        }
        let value = BasicMember_EphemeronValue_a9bb::GetAtomic(member_value);
        if value.is_null() {
            return;
        }
        // KeyType and ValueType may refer to GarbageCollectedMixin.
        let value_desc = TraceTraitBase_EphemeronValue::GetTraceDescriptor(value as *const rt::c_void);
        let key_base_object_payload =
            TraceTraitBase_EphemeronKey::GetTraceDescriptor(key as *const rt::c_void).base_object_payload;
        ((**(this as *const *const Visitor_vtable)).VisitEphemeron)(
            this,
            key_base_object_payload,
            value as *const rt::c_void,
            value_desc,
        );
    }

    // *
    // Trace method that strongifies a WeakMember.
    //
    // \param weak_member WeakMember reference retaining an object.
    #[inline]
    pub unsafe fn TraceStrongly_GCed_BasicMember_GCed_5bc5_ref(
        this: *mut Self,
        weak_member: *const BasicMember_GCed_5bc5,
    ) {
        let value = BasicMember_GCed_5bc5::GetAtomic(weak_member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_cf5bc(this, value);
    }

    #[inline]
    pub unsafe fn TraceStrongly_GCed(this: *mut Self, weak_member: *const BasicMember_GCed_06c3) {
        let value = BasicMember_GCed_06c3::GetAtomic(weak_member);
        Self::cppgc_TraceImpl_GCed_GCed_ptr_443_40bcb(this, value);
    }

    #[inline]
    pub unsafe fn TraceStrongly_SimpleObject(this: *mut Self, weak_member: *const BasicMember_SimpleObject_aa68) {
        let value = BasicMember_SimpleObject_aa68::GetAtomic(weak_member);
        Self::TraceImpl_SimpleObject(this, value);
    }

    #[inline]
    pub unsafe fn TraceStrongly_EphemeronKey(this: *mut Self, weak_member: *const BasicMember_EphemeronKey_9bf4) {
        let value = BasicMember_EphemeronKey_9bf4::GetAtomic(weak_member);
        Self::TraceImpl_EphemeronKey(this, value);
    }

    // *
    // Trace method for retaining containers weakly. Note that weak containers
    // should emit write barriers.
    //
    // \param object reference to the container.
    // \param callback to be invoked.
    // \param callback_data custom data that is passed to the callback.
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
            TraceTraitBase_NonTraceableGCed::GetTraceDescriptor(object as *const rt::c_void),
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
            TraceTraitBase_TraceableGCed::GetTraceDescriptor(object as *const rt::c_void),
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
            TraceTraitBase_WeakTableBacking::GetTraceDescriptor(object as *const rt::c_void),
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

    // *
    // Registers a slot containing a reference to an object allocated on a
    // compactable space. Such references maybe be arbitrarily moved by the GC.
    //
    // \param slot location of reference to object that might be moved by the GC.
    // The slot must contain an uncompressed pointer.
    #[inline]
    pub unsafe fn RegisterMovableReference_MovableSampledGCed(this: *mut Self, slot: *mut *const MovableSampledGCed) {
        ((**(this as *const *const Visitor_vtable)).HandleMovableReference)(this, slot as *mut *const rt::c_void);
    }

    #[inline]
    pub unsafe fn cppgc_RegisterMovableReference_CompactableGCed_CompactableGCed_ptr_ptr_340_ecdf8(
        this: *mut Self,
        slot: *mut *const CompactableGCed,
    ) {
        ((**(this as *const *const Visitor_vtable)).HandleMovableReference)(this, slot as *mut *const rt::c_void);
    }

    #[inline]
    pub unsafe fn cppgc_RegisterMovableReference_CompactableGCed_CompactableGCed_ptr_ptr_340_e3cbf(
        this: *mut Self,
        slot: *mut *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
    ) {
        ((**(this as *const *const Visitor_vtable)).HandleMovableReference)(this, slot as *mut *const rt::c_void);
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_2e80(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair_GCed_GCed::ClearKeyAndValueIfKeyIsDead(self_ as *mut EphemeronPair_GCed_GCed, info);
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_cf99(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair_KeyWithCallback_GCed::ClearKeyAndValueIfKeyIsDead(
            self_ as *mut EphemeronPair_KeyWithCallback_GCed,
            info,
        );
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_ec18(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair_Mixin_Mixin::ClearKeyAndValueIfKeyIsDead(self_ as *mut EphemeronPair_Mixin_Mixin, info);
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_2bcd(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair_SimpleObject_SimpleObject::ClearKeyAndValueIfKeyIsDead(
            self_ as *mut EphemeronPair_SimpleObject_SimpleObject,
            info,
        );
    }

    #[inline]
    pub unsafe fn WeakCallbackMethodDelegate_3dba(info: *const LivenessBroker, self_: *const rt::c_void) {
        // Callback is registered through a potential const Trace method but needs
        // to be able to modify fields. See HandleWeak.
        EphemeronPair_EphemeronKey_EphemeronValue::ClearKeyAndValueIfKeyIsDead(
            self_ as *mut EphemeronPair_EphemeronKey_EphemeronValue,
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
        if !LivenessBroker::IsHeapObjectAlive_GCedWithMembers(info, BasicMember_24a8::GetFromGC(weak)) {
            BasicMember_24a8::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_6c94(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_5bc5;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_4849d(
            info,
            BasicMember_GCed_5bc5::GetFromGC(weak),
        ) {
            BasicMember_GCed_5bc5::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_93ca(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_f324;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_e707d(
            info,
            BasicMember_GCed_f324::GetFromGC(weak),
        ) {
            BasicMember_GCed_f324::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9f12(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_adc7;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_e04f7(
            info,
            BasicMember_GCed_adc7::GetFromGC(weak),
        ) {
            BasicMember_GCed_adc7::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_f5e2(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_53e2;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_3a8cb(
            info,
            BasicMember_GCed_53e2::GetFromGC(weak),
        ) {
            BasicMember_GCed_53e2::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_e6a0(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCedMixin_b234;
        if !LivenessBroker::IsHeapObjectAlive_GCedMixin(info, BasicMember_GCedMixin_b234::GetFromGC(weak)) {
            BasicMember_GCedMixin_b234::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_2dec(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_3dfe;
        if !LivenessBroker::IsHeapObjectAlive_GCedWithInConstructionCallback(info, BasicMember_3dfe::GetFromGC(weak)) {
            BasicMember_3dfe::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_10d1(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCedWithMembers_3a38;
        if !LivenessBroker::IsHeapObjectAlive_GCedWithMembers(info, BasicMember_GCedWithMembers_3a38::GetFromGC(weak)) {
            BasicMember_GCedWithMembers_3a38::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_4b73(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_Mixin_4200;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_Mixin_Mixin_ptr_const_47_1e42e(
            info,
            BasicMember_Mixin_4200::GetFromGC(weak),
        ) {
            BasicMember_Mixin_4200::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_e35f(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_b5a8;
        if !LivenessBroker::IsHeapObjectAlive_MixinWithInConstructionCallback(info, BasicMember_b5a8::GetFromGC(weak)) {
            BasicMember_b5a8::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_15a5(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_SuperClass_223c;
        if !LivenessBroker::IsHeapObjectAlive_SuperClass(info, BasicMember_SuperClass_223c::GetFromGC(weak)) {
            BasicMember_SuperClass_223c::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_61be(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicMember_GCed_4522;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_b16a1(
            info,
            BasicMember_GCed_4522::GetFromGC(weak),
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
            TraceTraitBase_MovableSampledGCed::GetTraceDescriptor(t as *const rt::c_void),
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
            internal_TraceTraitBase_CompactableGCed_10322::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_ConcurrentlyTraceable::GetTraceDescriptor(t as *const rt::c_void),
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
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_GCed_a780a::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_38a18(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_GCed_86cb8::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_f20f7(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_GCed_702b3::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_970e2(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_GCed_ad03b::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_40bcb(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_GCed_ec9ce::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_GCed_GCed_ptr_443_cf5bc(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_GCed_c362d::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedMixin(this: *mut Self, t: *const GCedMixin) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_GCedMixin::GetTraceDescriptor(t as *const rt::c_void),
        );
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
            internal_TraceTraitBase_GCedWithCallback_f704c::GetTraceDescriptor(t as *const rt::c_void),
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
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_GCedWithCallback_3f163::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedWithCallbackAndChild(this: *mut Self, t: *const GCedWithCallbackAndChild) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_GCedWithCallbackAndChild::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_GCedWithComposite::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_GCedWithCompositeWithVtable::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_GCedWithFinalizer::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_GCedWithInConstructionCallback::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_GCedWithMembers::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_GCedWithMultipleComposite::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_2744::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_3213(this: *mut Self, t: *const GCedWithMultipleMember_Member_GCedWithComposite) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_e5b6::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_a36e(this: *mut Self, t: *const GCedWithMultipleMember_d124) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_afee::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_LinkedNode::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_Mixin_Mixin_ptr_443_42c08(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_Mixin_00262::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_Mixin_Mixin_ptr_443_4d71c(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_Mixin_393b7::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_Mixin_Mixin_ptr_443_bbc24(
        this: *mut Self,
        t: *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::Mixin,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_Mixin_6d475::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_MixinWithInConstructionCallback(
        this: *mut Self,
        t: *const MixinWithInConstructionCallback,
    ) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_MixinWithInConstructionCallback::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_979d::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_NotConcurrentlyTraceable::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_PointsBack::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_Large(this: *mut Self, t: *const Large) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_Large::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_Small(this: *mut Self, t: *const Small) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_Small::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_SimpleGCedBase::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_SimpleObject::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_SubData::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_BaseWithoutName::GetTraceDescriptor(t as *const rt::c_void),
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
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            internal_TraceTraitBase_CompactableGCed_cafbe::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_EphemeronKey(this: *mut Self, t: *const EphemeronKey) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_EphemeronKey::GetTraceDescriptor(t as *const rt::c_void),
        );
    }
}

impl RootVisitor {
    #[inline]
    pub unsafe fn Trace_a482(this: *mut Self, p: *const BasicCrossThreadPersistent_const_GCed_4fa2) {
        let object = Self::Extract_dd57(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_const_GCed::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_const_GCed_e847(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_a42c(this: *mut Self, p: *const BasicCrossThreadPersistent_Child_5888) {
        let object = Self::Extract_a96a(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_Child_1a82d::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_Child_8790(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_26a1(this: *mut Self, p: *const BasicCrossThreadPersistent_cf97) {
        let object = Self::Extract_dbb7(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Cloner_CrossThreadPersistent::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_398e(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_c955(this: *mut Self, p: *const BasicCrossThreadPersistent_DerivedGCed_74c2) {
        let object = Self::Extract_de65(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_DerivedGCed_ab124::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_DerivedGCed_6c1e(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_2a6b(this: *mut Self, p: *const BasicCrossThreadPersistent_GCed_9b4e) {
        let object = Self::Extract_8ba6(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_d5067::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_GCed_bc10(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_8e30(this: *mut Self, p: *const BasicCrossThreadPersistent_GCed_69a7) {
        let object = Self::Extract_ab85(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_944e3::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_GCed_f411(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_a4e4(this: *mut Self, p: *const BasicCrossThreadPersistent_GCed_1_85ff) {
        let object = Self::Extract_9a2d(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_1_e7452::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_GCed_1_282a(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1fa7(this: *mut Self, p: *const BasicCrossThreadPersistent_Parent_a029) {
        let object = Self::Extract_7643(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Parent::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_Parent_7fec(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_87cd(this: *mut Self, p: *const BasicCrossThreadPersistent_GCed_74bc) {
        let object = Self::Extract_8a0f(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_ef84c::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_GCed_21f6(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_c6e0(this: *mut Self, p: *const BasicPersistent_const_GCed_989e) {
        let object = Self::Extract_f941(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_const_GCed::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_656b(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_fc29(this: *mut Self, p: *const BasicPersistent_91fa) {
        let object = Self::Extract_d37e(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_MovableSampledHolder::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_a5bb(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_95b0(this: *mut Self, p: *const BasicPersistent_Child_StrongPersistentPolicy) {
        let object = Self::Extract_93ac(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_Child_1a82d::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_a414(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_878b(this: *mut Self, p: *const BasicPersistent_a45b) {
        let object = Self::Extract_d505(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Cloner_Persistent::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_6689(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_72d3(this: *mut Self, p: *const BasicPersistent_3db1) {
        let object = Self::Extract_586d(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Cloner_WeakPersistent::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_d9f6(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9f1d(this: *mut Self, p: *const BasicPersistent_446d) {
        let object = Self::Extract_63be(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Cloner_CrossThreadPersistent::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_850e(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_73c1(this: *mut Self, p: *const BasicPersistent_f589) {
        let object = Self::Extract_e3e0(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Cloner_WeakCrossThreadPersistent::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_fb26(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_8a30(this: *mut Self, p: *const BasicPersistent_3820) {
        let object = Self::Extract_2653(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_CompactableHolder_10::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_6fb2(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_e7ae(this: *mut Self, p: *const BasicPersistent_7c3f) {
        let object = Self::Extract_3c46(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_CompactableHolder_1::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_7848(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7e96(this: *mut Self, p: *const BasicPersistent_73b6) {
        let object = Self::Extract_24e5(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_CompactableHolder_3::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_e06d(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_3565(this: *mut Self, p: *const BasicPersistent_DerivedGCed_56c6) {
        let object = Self::Extract_f15a(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_DerivedGCed_999cf::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_5e68(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_8aae(this: *mut Self, p: *const BasicPersistent_DerivedGCed_4903) {
        let object = Self::Extract_8525(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_DerivedGCed_ab124::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_455a(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1a0b(this: *mut Self, p: *const BasicPersistent_e4eb) {
        let object = Self::Extract_9b5f(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_DestructionCounter::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_0540(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_8a20(this: *mut Self, p: *const BasicPersistent_2344) {
        let object = Self::Extract_858e(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_DynamicallySizedObject::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_5fc6(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_20b9(this: *mut Self, p: *const BasicPersistent_EphemeronHolder_4d65) {
        let object = Self::Extract_0482(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_EphemeronHolder::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_6630(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_4d0c(this: *mut Self, p: *const BasicPersistent_b2ac) {
        let object = Self::Extract_6b3a(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_f3f3::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_0f84(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_78e0(this: *mut Self, p: *const BasicPersistent_b494) {
        let object = Self::Extract_f8c0(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_EphemeronHolderWithMixins::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_b2fb(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_4454(this: *mut Self, p: *const BasicPersistent_Foo_StrongPersistentPolicy) {
        let object = Self::Extract_5105(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Foo::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_9960(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_4a12(this: *mut Self, p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4) {
        let object = Self::Extract_cd4e(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_944e3::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_b13a(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_64ec(this: *mut Self, p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_28026) {
        let object = Self::Extract_7227(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_702b3::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_fd2b(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_3206(this: *mut Self, p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb) {
        let object = Self::Extract_c5d3(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_c362d::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_c2a9(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9932(this: *mut Self, p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a) {
        let object = Self::Extract_d94c(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_d5067::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_b4a5(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_89a9(this: *mut Self, p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_68501) {
        let object = Self::Extract_1fcd(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_ad03b::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_52c4(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_44e3(this: *mut Self, p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_57466) {
        let object = Self::Extract_81b0(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_8a879::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_17d1(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_94b6(this: *mut Self, p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b) {
        let object = Self::Extract_759d(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_7dc0e::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_6fc7(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_e241(this: *mut Self, p: *const BasicPersistent_GCed_131072_161b) {
        let object = Self::Extract_e96c(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_131072_034b5::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_e2a1(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_fc4f(this: *mut Self, p: *const BasicPersistent_GCed_1_StrongPersistentPolicy) {
        let object = Self::Extract_c368(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_1_c34aa::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_02bb(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_bc8f(this: *mut Self, p: *const BasicPersistent_GCed_240_StrongPersistentPolicy) {
        let object = Self::Extract_df7c(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCed_240::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_167f(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_74d9(this: *mut Self, p: *const BasicPersistent_GCed_256_StrongPersistentPolicy) {
        let object = Self::Extract_4639(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCed_256::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_b380(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_29a5(this: *mut Self, p: *const BasicPersistent_GCed_8_StrongPersistentPolicy) {
        let object = Self::Extract_ccd0(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_8_76064::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_81ab(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_19df(this: *mut Self, p: *const BasicPersistent_9da4) {
        let object = Self::Extract_757f(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedHolder_ConcurrentlyTraceable::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_f359(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0796(this: *mut Self, p: *const BasicPersistent_GCedHolder_GCed_7fe2) {
        let object = Self::Extract_2b6e(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedHolder_GCed::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_14e3(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_a955(this: *mut Self, p: *const BasicPersistent_1e16) {
        let object = Self::Extract_433b(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedHolder_GCedWithCallback::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_c359(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_f44b(this: *mut Self, p: *const BasicPersistent_GCedHolder_Mixin_1b77) {
        let object = Self::Extract_1d74(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedHolder_Mixin::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_55f6(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_e37e(this: *mut Self, p: *const BasicPersistent_7b03) {
        let object = Self::Extract_6079(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_6700::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_cee4(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5d92(this: *mut Self, p: *const BasicPersistent_84ec) {
        let object = Self::Extract_afcf(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithConstWeakMember::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_10b0(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_fa48(this: *mut Self, p: *const BasicPersistent_7fe2) {
        let object = Self::Extract_2a9d(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCedWithCustomWeakCallback_6ffd1::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_debc(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_02bf(this: *mut Self, p: *const BasicPersistent_fa03) {
        let object = Self::Extract_8ced(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithInConstructionCallback::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_8530(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_88c3(this: *mut Self, p: *const BasicPersistent_f07d) {
        let object = Self::Extract_c74b(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithInlinedArray_Large::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_23a9(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_de86(this: *mut Self, p: *const BasicPersistent_b189) {
        let object = Self::Extract_c939(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithInlinedArray_Small::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_1fe3(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7762(this: *mut Self, p: *const BasicPersistent_GCedWithMembers_6f83) {
        let object = Self::Extract_aca0(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithMembers::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_83d4(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_727c(this: *mut Self, p: *const BasicPersistent_GCedWithMixin_729c) {
        let object = Self::Extract_cf63(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCedWithMixin_bebf8::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_f3d7(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0594(this: *mut Self, p: *const BasicPersistent_Holder_StrongPersistentPolicy) {
        let object = Self::Extract_02c9(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_Holder_ffba5::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_2e41(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9d94(this: *mut Self, p: *const BasicPersistent_39aa) {
        let object = Self::Extract_aa59(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Holder_GCedWithCallbackAndChild::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_3aaf(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_8900(this: *mut Self, p: *const BasicPersistent_3387) {
        let object = Self::Extract_d2b8(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_InConstructionWithYoungRef_1::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_76cb(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7337(this: *mut Self, p: *const BasicPersistent_aa38) {
        let object = Self::Extract_d605(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_InConstructionWithYoungRef_0::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_2809(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_17e5(this: *mut Self, p: *const BasicPersistent_d534) {
        let object = Self::Extract_cc61(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_LargeSampledObject::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_c271(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_b89a(this: *mut Self, p: *const BasicPersistent_LinkedNode_5302) {
        let object = Self::Extract_db06(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_LinkedNode::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_9485(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_e9ae(this: *mut Self, p: *const BasicPersistent_Mixin_StrongPersistentPolicy) {
        let object = Self::Extract_9972(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_Mixin_393b7::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_cc9d(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_84ff(this: *mut Self, p: *const BasicPersistent_a65b) {
        let object = Self::Extract_58ce(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_MixinWithInConstructionCallback::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_e582(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_76cb(this: *mut Self, p: *const BasicPersistent_462b) {
        let object = Self::Extract_d3ee(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_979d::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_af95(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_82f7(this: *mut Self, p: *const BasicPersistent_bc18) {
        let object = Self::Extract_4c39(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_ObjectWithEphemeronPair::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_0e71(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0db7(this: *mut Self, p: *const BasicPersistent_Parent_StrongPersistentPolicy) {
        let object = Self::Extract_a3ca(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Parent::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_90be(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7c56(this: *mut Self, p: *const BasicPersistent_PointsBack_6ce3) {
        let object = Self::Extract_5b30(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_PointsBack::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_7d1d(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_32d3(this: *mut Self, p: *const BasicPersistent_Large_StrongPersistentPolicy) {
        let object = Self::Extract_c073(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Large::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_5c9c(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9335(this: *mut Self, p: *const BasicPersistent_SimpleGCed_16_0d75) {
        let object = Self::Extract_57a9(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_SimpleGCed_16::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_e947(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5cfe(this: *mut Self, p: *const BasicPersistent_Small_StrongPersistentPolicy) {
        let object = Self::Extract_ee85(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Small::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_c089(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5a39(this: *mut Self, p: *const BasicPersistent_SubClass_StrongPersistentPolicy) {
        let object = Self::Extract_3bad(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_SubClass::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_a924(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_2102(this: *mut Self, p: *const BasicPersistent_SuperClass_5a92) {
        let object = Self::Extract_d7fd(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_SuperClass::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_d10b(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_3f4e(this: *mut Self, p: *const BasicPersistent_TraceCounter_4fe7) {
        let object = Self::Extract_cdf9(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_TraceCounter::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_a9f5(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0cca(this: *mut Self, p: *const BasicPersistent_WeakTableHolder_6fd6) {
        let object = Self::Extract_1453(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_WeakTableHolder::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_8977(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_c707(this: *mut Self, p: *const BasicPersistent_BaseWithoutName_a2f0) {
        let object = Self::Extract_ab08(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_BaseWithoutName::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_6309(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_253e(this: *mut Self, p: *const BasicPersistent_9dcb) {
        let object = Self::Extract_1f42(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_ExternalDataWithJSRef::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_7e44(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_90bc(this: *mut Self, p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139) {
        let object = Self::Extract_c83c(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_69dcd::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_241d(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_abdb(this: *mut Self, p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d) {
        let object = Self::Extract_310a(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_ef84c::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_9153(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7e7f(this: *mut Self, p: *const BasicPersistent_0f8f) {
        let object = Self::Extract_f768(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithCppHeapExternalJSRef::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_79bc(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5a0e(this: *mut Self, p: *const BasicPersistent_4efd) {
        let object = Self::Extract_269d(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithDynamicName::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_4de7(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_404b(this: *mut Self, p: *const BasicPersistent_GCedWithHeapRef_721a) {
        let object = Self::Extract_a89c(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithHeapRef::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_0998(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_bd66(this: *mut Self, p: *const BasicPersistent_GCedWithJSRef_5612) {
        let object = Self::Extract_2ce8(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithJSRef::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_f78f(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_f27f(
        this: *mut Self,
        p: *const internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a,
    ) {
        let object = Self::Extract_b05c(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_Wrappable_d334f::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_8f07(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_aebb(
        this: *mut Self,
        p: *const internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da,
    ) {
        let object = Self::Extract_3804(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_Wrappable_09aaf::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_4c3b(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_2002(this: *mut Self, p: *const BasicPersistent_WrappedContext_97fb) {
        let object = Self::Extract_f0b6(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_WrappedContext::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_3043(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_5707(this: *mut Self, p: *const BasicPersistent_WrappedData_b8a8) {
        let object = Self::Extract_0a49(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_WrappedData::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_2324(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_d1b7(this: *mut Self, p: *const BasicPersistent_CompactableGCed_4370) {
        let object = Self::Extract_ee82(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            internal_TraceTraitBase_CompactableGCed_cafbe::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_3c0d(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_3140(this: *mut Self, p: *const BasicPersistent_397c) {
        let object = Self::Extract_5ffa(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_CompactableHolder::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_a481(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_6e7c(this: *mut Self, p: *const BasicPersistent_60cd) {
        let object = Self::Extract_1b16(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_EphemeronContainer::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_bdbb(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9aa1(this: *mut Self, p: *const BasicPersistent_EphemeronKey_9f7d) {
        let object = Self::Extract_2f94(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_EphemeronKey::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_8d99(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0a38(this: *mut Self, p: *const BasicPersistent_9d2d) {
        let object = Self::Extract_a516(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithWeakMember::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_d1a2(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1cd1(this: *mut Self, p: *const BasicCrossThreadPersistent_const_GCed_1d10) {
        let object = Self::Extract_fb57(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_const_GCed::GetTraceDescriptor(object),
            Some(Self::HandleWeak_5685),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_const_GCed_9861(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_6e8b(this: *mut Self, p: *const BasicCrossThreadPersistent_Child_e950) {
        let object = Self::Extract_7958(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_Child_1a82d::GetTraceDescriptor(object),
            Some(Self::HandleWeak_9d8a),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_Child_c916(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_7ed1(this: *mut Self, p: *const BasicCrossThreadPersistent_3b10) {
        let object = Self::Extract_4593(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_Cloner_WeakCrossThreadPersistent::GetTraceDescriptor(object),
            Some(Self::HandleWeak_526b),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_6306(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_6d0f(this: *mut Self, p: *const BasicCrossThreadPersistent_DerivedGCed_7de3) {
        let object = Self::Extract_a029(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_DerivedGCed_ab124::GetTraceDescriptor(object),
            Some(Self::HandleWeak_9b2e),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_DerivedGCed_149c(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0ad9(this: *mut Self, p: *const BasicCrossThreadPersistent_GCed_e4e9) {
        let object = Self::Extract_8f7e(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_944e3::GetTraceDescriptor(object),
            Some(Self::HandleWeak_48dd),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_GCed_84f5(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_69cb(this: *mut Self, p: *const BasicCrossThreadPersistent_GCed_7daa) {
        let object = Self::Extract_408c(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_d5067::GetTraceDescriptor(object),
            Some(Self::HandleWeak_83d1),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_GCed_f6cd(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1595(this: *mut Self, p: *const BasicCrossThreadPersistent_GCed_1_1c30) {
        let object = Self::Extract_f71c(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_1_e7452::GetTraceDescriptor(object),
            Some(Self::HandleWeak_6bbb),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_GCed_1_5b6c(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_bab6(this: *mut Self, p: *const BasicCrossThreadPersistent_Parent_05db) {
        let object = Self::Extract_0f85(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_Parent::GetTraceDescriptor(object),
            Some(Self::HandleWeak_8c5b),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_Parent_ddc4(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_49f2(this: *mut Self, p: *const BasicPersistent_const_GCed_WeakPersistentPolicy) {
        let object = Self::Extract_087f(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_const_GCed::GetTraceDescriptor(object),
            Some(Self::HandleWeak_9177),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_55d4(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_95b2(this: *mut Self, p: *const BasicPersistent_e05b) {
        let object = Self::Extract_de41(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_const_GCedWithMembers::GetTraceDescriptor(object),
            Some(Self::HandleWeak_8585),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_a8bf(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_0be5(this: *mut Self, p: *const BasicPersistent_Child_WeakPersistentPolicy) {
        let object = Self::Extract_f050(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_Child_1a82d::GetTraceDescriptor(object),
            Some(Self::HandleWeak_8bf8),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_c2d2(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_d8e1(this: *mut Self, p: *const BasicPersistent_35e6) {
        let object = Self::Extract_b138(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_Cloner_WeakPersistent::GetTraceDescriptor(object),
            Some(Self::HandleWeak_05f6),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_c8a1(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_6135(
        this: *mut Self,
        p: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    ) {
        let object = Self::Extract_e9a9(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_DerivedGCed_999cf::GetTraceDescriptor(object),
            Some(Self::HandleWeak_0746),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_d220(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_4775(
        this: *mut Self,
        p: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3,
    ) {
        let object = Self::Extract_628d(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_DerivedGCed_ab124::GetTraceDescriptor(object),
            Some(Self::HandleWeak_6a54),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_b544(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_6a25(this: *mut Self, p: *const BasicPersistent_6970) {
        let object = Self::Extract_67a8(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_DestructionCounter::GetTraceDescriptor(object),
            Some(Self::HandleWeak_54c9),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_8e69(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1e5e(this: *mut Self, p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8) {
        let object = Self::Extract_0d94(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_8a879::GetTraceDescriptor(object),
            Some(Self::HandleWeak_af64),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_81b7(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_02b8(this: *mut Self, p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3) {
        let object = Self::Extract_c0e5(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_702b3::GetTraceDescriptor(object),
            Some(Self::HandleWeak_c8d3),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_7127(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_2267(this: *mut Self, p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba) {
        let object = Self::Extract_44ca(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_c362d::GetTraceDescriptor(object),
            Some(Self::HandleWeak_9b02),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_6bf1(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_ddef(this: *mut Self, p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9) {
        let object = Self::Extract_5a90(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_944e3::GetTraceDescriptor(object),
            Some(Self::HandleWeak_7217),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_5c6e(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_ca77(this: *mut Self, p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878) {
        let object = Self::Extract_2177(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_GCed_9554e::GetTraceDescriptor(object),
            Some(Self::HandleWeak_3765),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_8b74(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_80fb(this: *mut Self, p: *const BasicPersistent_Mixin_WeakPersistentPolicy) {
        let object = Self::Extract_3912(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_Mixin_393b7::GetTraceDescriptor(object),
            Some(Self::HandleWeak_df6e),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_aae2(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_9799(this: *mut Self, p: *const BasicPersistent_Parent_WeakPersistentPolicy) {
        let object = Self::Extract_421f(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_Parent::GetTraceDescriptor(object),
            Some(Self::HandleWeak_d04a),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_516d(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_1a17(this: *mut Self, p: *const BasicPersistent_TraceCounter_c6bd) {
        let object = Self::Extract_640c(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_TraceCounter::GetTraceDescriptor(object),
            Some(Self::HandleWeak_7e6b),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_def0(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_ea3e(this: *mut Self, p: *const BasicPersistent_Wrappable_WeakPersistentPolicy) {
        let object = Self::Extract_7437(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            internal_TraceTraitBase_Wrappable_d334f::GetTraceDescriptor(object),
            Some(Self::HandleWeak_3423),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_14c2(p)),
        );
    }

    #[inline]
    pub unsafe fn Extract_dd57(p: *const BasicCrossThreadPersistent_const_GCed_4fa2) -> *const rt::c_void {
        BasicCrossThreadPersistent_const_GCed_4fa2::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_fb57(p: *const BasicCrossThreadPersistent_const_GCed_1d10) -> *const rt::c_void {
        BasicCrossThreadPersistent_const_GCed_1d10::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_a96a(p: *const BasicCrossThreadPersistent_Child_5888) -> *const rt::c_void {
        BasicCrossThreadPersistent_Child_5888::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_7958(p: *const BasicCrossThreadPersistent_Child_e950) -> *const rt::c_void {
        BasicCrossThreadPersistent_Child_e950::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_dbb7(p: *const BasicCrossThreadPersistent_cf97) -> *const rt::c_void {
        BasicCrossThreadPersistent_cf97::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_4593(p: *const BasicCrossThreadPersistent_3b10) -> *const rt::c_void {
        BasicCrossThreadPersistent_3b10::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_de65(p: *const BasicCrossThreadPersistent_DerivedGCed_74c2) -> *const rt::c_void {
        BasicCrossThreadPersistent_DerivedGCed_74c2::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_a029(p: *const BasicCrossThreadPersistent_DerivedGCed_7de3) -> *const rt::c_void {
        BasicCrossThreadPersistent_DerivedGCed_7de3::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_8ba6(p: *const BasicCrossThreadPersistent_GCed_9b4e) -> *const rt::c_void {
        BasicCrossThreadPersistent_GCed_9b4e::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_ab85(p: *const BasicCrossThreadPersistent_GCed_69a7) -> *const rt::c_void {
        BasicCrossThreadPersistent_GCed_69a7::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_8f7e(p: *const BasicCrossThreadPersistent_GCed_e4e9) -> *const rt::c_void {
        BasicCrossThreadPersistent_GCed_e4e9::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_408c(p: *const BasicCrossThreadPersistent_GCed_7daa) -> *const rt::c_void {
        BasicCrossThreadPersistent_GCed_7daa::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_9a2d(p: *const BasicCrossThreadPersistent_GCed_1_85ff) -> *const rt::c_void {
        BasicCrossThreadPersistent_GCed_1_85ff::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_f71c(p: *const BasicCrossThreadPersistent_GCed_1_1c30) -> *const rt::c_void {
        BasicCrossThreadPersistent_GCed_1_1c30::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_7643(p: *const BasicCrossThreadPersistent_Parent_a029) -> *const rt::c_void {
        BasicCrossThreadPersistent_Parent_a029::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_0f85(p: *const BasicCrossThreadPersistent_Parent_05db) -> *const rt::c_void {
        BasicCrossThreadPersistent_Parent_05db::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_8a0f(p: *const BasicCrossThreadPersistent_GCed_74bc) -> *const rt::c_void {
        BasicCrossThreadPersistent_GCed_74bc::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_f941(p: *const BasicPersistent_const_GCed_989e) -> *const rt::c_void {
        BasicPersistent_const_GCed_989e::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_087f(p: *const BasicPersistent_const_GCed_WeakPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_const_GCed_WeakPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_de41(p: *const BasicPersistent_e05b) -> *const rt::c_void {
        BasicPersistent_e05b::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_d37e(p: *const BasicPersistent_91fa) -> *const rt::c_void {
        BasicPersistent_91fa::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_93ac(p: *const BasicPersistent_Child_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Child_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_f050(p: *const BasicPersistent_Child_WeakPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Child_WeakPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_d505(p: *const BasicPersistent_a45b) -> *const rt::c_void {
        BasicPersistent_a45b::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_586d(p: *const BasicPersistent_3db1) -> *const rt::c_void {
        BasicPersistent_3db1::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_b138(p: *const BasicPersistent_35e6) -> *const rt::c_void {
        BasicPersistent_35e6::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_63be(p: *const BasicPersistent_446d) -> *const rt::c_void {
        BasicPersistent_446d::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_e3e0(p: *const BasicPersistent_f589) -> *const rt::c_void {
        BasicPersistent_f589::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_2653(p: *const BasicPersistent_3820) -> *const rt::c_void {
        BasicPersistent_3820::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_3c46(p: *const BasicPersistent_7c3f) -> *const rt::c_void {
        BasicPersistent_7c3f::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_24e5(p: *const BasicPersistent_73b6) -> *const rt::c_void {
        BasicPersistent_73b6::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_f15a(p: *const BasicPersistent_DerivedGCed_56c6) -> *const rt::c_void {
        BasicPersistent_DerivedGCed_56c6::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_8525(p: *const BasicPersistent_DerivedGCed_4903) -> *const rt::c_void {
        BasicPersistent_DerivedGCed_4903::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_e9a9(
        p: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    ) -> *const rt::c_void {
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_628d(
        p: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3,
    ) -> *const rt::c_void {
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_9b5f(p: *const BasicPersistent_e4eb) -> *const rt::c_void {
        BasicPersistent_e4eb::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_67a8(p: *const BasicPersistent_6970) -> *const rt::c_void {
        BasicPersistent_6970::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_858e(p: *const BasicPersistent_2344) -> *const rt::c_void {
        BasicPersistent_2344::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_0482(p: *const BasicPersistent_EphemeronHolder_4d65) -> *const rt::c_void {
        BasicPersistent_EphemeronHolder_4d65::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_6b3a(p: *const BasicPersistent_b2ac) -> *const rt::c_void {
        BasicPersistent_b2ac::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_f8c0(p: *const BasicPersistent_b494) -> *const rt::c_void {
        BasicPersistent_b494::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_5105(p: *const BasicPersistent_Foo_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Foo_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_cd4e(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_7227(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_28026,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_28026::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_c5d3(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_d94c(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_1fcd(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_68501,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_68501::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_81b0(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_759d(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_0d94(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_c0e5(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_44ca(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_5a90(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_2177(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_e96c(p: *const BasicPersistent_GCed_131072_161b) -> *const rt::c_void {
        BasicPersistent_GCed_131072_161b::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_c368(p: *const BasicPersistent_GCed_1_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_GCed_1_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_df7c(p: *const BasicPersistent_GCed_240_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_GCed_240_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_4639(p: *const BasicPersistent_GCed_256_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_GCed_256_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_ccd0(p: *const BasicPersistent_GCed_8_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_GCed_8_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_757f(p: *const BasicPersistent_9da4) -> *const rt::c_void {
        BasicPersistent_9da4::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_2b6e(p: *const BasicPersistent_GCedHolder_GCed_7fe2) -> *const rt::c_void {
        BasicPersistent_GCedHolder_GCed_7fe2::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_433b(p: *const BasicPersistent_1e16) -> *const rt::c_void {
        BasicPersistent_1e16::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_1d74(p: *const BasicPersistent_GCedHolder_Mixin_1b77) -> *const rt::c_void {
        BasicPersistent_GCedHolder_Mixin_1b77::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_6079(p: *const BasicPersistent_7b03) -> *const rt::c_void {
        BasicPersistent_7b03::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_afcf(p: *const BasicPersistent_84ec) -> *const rt::c_void {
        BasicPersistent_84ec::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_2a9d(p: *const BasicPersistent_7fe2) -> *const rt::c_void {
        BasicPersistent_7fe2::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_8ced(p: *const BasicPersistent_fa03) -> *const rt::c_void {
        BasicPersistent_fa03::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_c74b(p: *const BasicPersistent_f07d) -> *const rt::c_void {
        BasicPersistent_f07d::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_c939(p: *const BasicPersistent_b189) -> *const rt::c_void {
        BasicPersistent_b189::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_aca0(p: *const BasicPersistent_GCedWithMembers_6f83) -> *const rt::c_void {
        BasicPersistent_GCedWithMembers_6f83::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_cf63(p: *const BasicPersistent_GCedWithMixin_729c) -> *const rt::c_void {
        BasicPersistent_GCedWithMixin_729c::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_02c9(p: *const BasicPersistent_Holder_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Holder_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_aa59(p: *const BasicPersistent_39aa) -> *const rt::c_void {
        BasicPersistent_39aa::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_d2b8(p: *const BasicPersistent_3387) -> *const rt::c_void {
        BasicPersistent_3387::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_d605(p: *const BasicPersistent_aa38) -> *const rt::c_void {
        BasicPersistent_aa38::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_cc61(p: *const BasicPersistent_d534) -> *const rt::c_void {
        BasicPersistent_d534::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_db06(p: *const BasicPersistent_LinkedNode_5302) -> *const rt::c_void {
        BasicPersistent_LinkedNode_5302::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_9972(p: *const BasicPersistent_Mixin_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Mixin_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_3912(p: *const BasicPersistent_Mixin_WeakPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Mixin_WeakPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_58ce(p: *const BasicPersistent_a65b) -> *const rt::c_void {
        BasicPersistent_a65b::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_d3ee(p: *const BasicPersistent_462b) -> *const rt::c_void {
        BasicPersistent_462b::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_4c39(p: *const BasicPersistent_bc18) -> *const rt::c_void {
        BasicPersistent_bc18::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_a3ca(p: *const BasicPersistent_Parent_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Parent_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_421f(p: *const BasicPersistent_Parent_WeakPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Parent_WeakPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_5b30(p: *const BasicPersistent_PointsBack_6ce3) -> *const rt::c_void {
        BasicPersistent_PointsBack_6ce3::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_c073(p: *const BasicPersistent_Large_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Large_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_57a9(p: *const BasicPersistent_SimpleGCed_16_0d75) -> *const rt::c_void {
        BasicPersistent_SimpleGCed_16_0d75::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_ee85(p: *const BasicPersistent_Small_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Small_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_3bad(p: *const BasicPersistent_SubClass_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_SubClass_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_d7fd(p: *const BasicPersistent_SuperClass_5a92) -> *const rt::c_void {
        BasicPersistent_SuperClass_5a92::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_cdf9(p: *const BasicPersistent_TraceCounter_4fe7) -> *const rt::c_void {
        BasicPersistent_TraceCounter_4fe7::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_640c(p: *const BasicPersistent_TraceCounter_c6bd) -> *const rt::c_void {
        BasicPersistent_TraceCounter_c6bd::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_1453(p: *const BasicPersistent_WeakTableHolder_6fd6) -> *const rt::c_void {
        BasicPersistent_WeakTableHolder_6fd6::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_ab08(p: *const BasicPersistent_BaseWithoutName_a2f0) -> *const rt::c_void {
        BasicPersistent_BaseWithoutName_a2f0::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_1f42(p: *const BasicPersistent_9dcb) -> *const rt::c_void {
        BasicPersistent_9dcb::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_c83c(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_310a(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d,
    ) -> *const rt::c_void {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_f768(p: *const BasicPersistent_0f8f) -> *const rt::c_void {
        BasicPersistent_0f8f::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_269d(p: *const BasicPersistent_4efd) -> *const rt::c_void {
        BasicPersistent_4efd::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_a89c(p: *const BasicPersistent_GCedWithHeapRef_721a) -> *const rt::c_void {
        BasicPersistent_GCedWithHeapRef_721a::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_2ce8(p: *const BasicPersistent_GCedWithJSRef_5612) -> *const rt::c_void {
        BasicPersistent_GCedWithJSRef_5612::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_b05c(
        p: *const internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a,
    ) -> *const rt::c_void {
        internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_3804(
        p: *const internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da,
    ) -> *const rt::c_void {
        internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_7437(p: *const BasicPersistent_Wrappable_WeakPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Wrappable_WeakPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_f0b6(p: *const BasicPersistent_WrappedContext_97fb) -> *const rt::c_void {
        BasicPersistent_WrappedContext_97fb::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_0a49(p: *const BasicPersistent_WrappedData_b8a8) -> *const rt::c_void {
        BasicPersistent_WrappedData_b8a8::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_ee82(p: *const BasicPersistent_CompactableGCed_4370) -> *const rt::c_void {
        BasicPersistent_CompactableGCed_4370::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_5ffa(p: *const BasicPersistent_397c) -> *const rt::c_void {
        BasicPersistent_397c::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_1b16(p: *const BasicPersistent_60cd) -> *const rt::c_void {
        BasicPersistent_60cd::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_2f94(p: *const BasicPersistent_EphemeronKey_9f7d) -> *const rt::c_void {
        BasicPersistent_EphemeronKey_9f7d::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_a516(p: *const BasicPersistent_9d2d) -> *const rt::c_void {
        BasicPersistent_9d2d::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn ExtractLocation_656b(p: *const BasicPersistent_const_GCed_989e) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_55d4(p: *const BasicPersistent_const_GCed_WeakPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_a8bf(p: *const BasicPersistent_e05b) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_a5bb(p: *const BasicPersistent_91fa) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_a414(p: *const BasicPersistent_Child_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_c2d2(p: *const BasicPersistent_Child_WeakPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_6689(p: *const BasicPersistent_a45b) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_d9f6(p: *const BasicPersistent_3db1) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_c8a1(p: *const BasicPersistent_35e6) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_850e(p: *const BasicPersistent_446d) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_fb26(p: *const BasicPersistent_f589) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_6fb2(p: *const BasicPersistent_3820) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_7848(p: *const BasicPersistent_7c3f) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_e06d(p: *const BasicPersistent_73b6) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_5e68(p: *const BasicPersistent_DerivedGCed_56c6) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_455a(p: *const BasicPersistent_DerivedGCed_4903) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_d220(
        p: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_b544(
        p: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_0540(p: *const BasicPersistent_e4eb) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_8e69(p: *const BasicPersistent_6970) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_5fc6(p: *const BasicPersistent_2344) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_6630(p: *const BasicPersistent_EphemeronHolder_4d65) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_0f84(p: *const BasicPersistent_b2ac) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_b2fb(p: *const BasicPersistent_b494) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_9960(p: *const BasicPersistent_Foo_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_b13a(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_fd2b(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_28026,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_c2a9(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_b4a5(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_52c4(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_68501,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_17d1(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_6fc7(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_81b7(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_7127(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_6bf1(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_5c6e(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_8b74(
        p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_e2a1(p: *const BasicPersistent_GCed_131072_161b) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_02bb(p: *const BasicPersistent_GCed_1_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_167f(p: *const BasicPersistent_GCed_240_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_b380(p: *const BasicPersistent_GCed_256_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_81ab(p: *const BasicPersistent_GCed_8_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_f359(p: *const BasicPersistent_9da4) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_14e3(p: *const BasicPersistent_GCedHolder_GCed_7fe2) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_c359(p: *const BasicPersistent_1e16) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_55f6(p: *const BasicPersistent_GCedHolder_Mixin_1b77) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_cee4(p: *const BasicPersistent_7b03) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_10b0(p: *const BasicPersistent_84ec) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_debc(p: *const BasicPersistent_7fe2) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_8530(p: *const BasicPersistent_fa03) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_23a9(p: *const BasicPersistent_f07d) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_1fe3(p: *const BasicPersistent_b189) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_83d4(p: *const BasicPersistent_GCedWithMembers_6f83) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_f3d7(p: *const BasicPersistent_GCedWithMixin_729c) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_2e41(p: *const BasicPersistent_Holder_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_3aaf(p: *const BasicPersistent_39aa) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_76cb(p: *const BasicPersistent_3387) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_2809(p: *const BasicPersistent_aa38) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_c271(p: *const BasicPersistent_d534) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_9485(p: *const BasicPersistent_LinkedNode_5302) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_cc9d(p: *const BasicPersistent_Mixin_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_aae2(p: *const BasicPersistent_Mixin_WeakPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_e582(p: *const BasicPersistent_a65b) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_af95(p: *const BasicPersistent_462b) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_0e71(p: *const BasicPersistent_bc18) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_90be(p: *const BasicPersistent_Parent_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_516d(p: *const BasicPersistent_Parent_WeakPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_7d1d(p: *const BasicPersistent_PointsBack_6ce3) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_5c9c(p: *const BasicPersistent_Large_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_e947(p: *const BasicPersistent_SimpleGCed_16_0d75) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_c089(p: *const BasicPersistent_Small_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_a924(p: *const BasicPersistent_SubClass_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_d10b(p: *const BasicPersistent_SuperClass_5a92) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_a9f5(p: *const BasicPersistent_TraceCounter_4fe7) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_def0(p: *const BasicPersistent_TraceCounter_c6bd) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_8977(p: *const BasicPersistent_WeakTableHolder_6fd6) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_6309(p: *const BasicPersistent_BaseWithoutName_a2f0) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_7e44(p: *const BasicPersistent_9dcb) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_241d(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_9153(
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_79bc(p: *const BasicPersistent_0f8f) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_4de7(p: *const BasicPersistent_4efd) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_0998(p: *const BasicPersistent_GCedWithHeapRef_721a) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_f78f(p: *const BasicPersistent_GCedWithJSRef_5612) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_8f07(
        p: *const internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_4c3b(
        p: *const internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da,
    ) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_14c2(p: *const BasicPersistent_Wrappable_WeakPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_3043(p: *const BasicPersistent_WrappedContext_97fb) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_2324(p: *const BasicPersistent_WrappedData_b8a8) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_3c0d(p: *const BasicPersistent_CompactableGCed_4370) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_a481(p: *const BasicPersistent_397c) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_bdbb(p: *const BasicPersistent_60cd) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_8d99(p: *const BasicPersistent_EphemeronKey_9f7d) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_d1a2(p: *const BasicPersistent_9d2d) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_const_GCed_e847(
        p: *const BasicCrossThreadPersistent_const_GCed_4fa2,
    ) -> SourceLocation {
        BasicCrossThreadPersistent_const_GCed_4fa2::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_const_GCed_9861(
        p: *const BasicCrossThreadPersistent_const_GCed_1d10,
    ) -> SourceLocation {
        BasicCrossThreadPersistent_const_GCed_1d10::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_Child_8790(p: *const BasicCrossThreadPersistent_Child_5888) -> SourceLocation {
        BasicCrossThreadPersistent_Child_5888::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_Child_c916(p: *const BasicCrossThreadPersistent_Child_e950) -> SourceLocation {
        BasicCrossThreadPersistent_Child_e950::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_398e(p: *const BasicCrossThreadPersistent_cf97) -> SourceLocation {
        BasicCrossThreadPersistent_cf97::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_6306(p: *const BasicCrossThreadPersistent_3b10) -> SourceLocation {
        BasicCrossThreadPersistent_3b10::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_DerivedGCed_6c1e(
        p: *const BasicCrossThreadPersistent_DerivedGCed_74c2,
    ) -> SourceLocation {
        BasicCrossThreadPersistent_DerivedGCed_74c2::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_DerivedGCed_149c(
        p: *const BasicCrossThreadPersistent_DerivedGCed_7de3,
    ) -> SourceLocation {
        BasicCrossThreadPersistent_DerivedGCed_7de3::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_GCed_bc10(p: *const BasicCrossThreadPersistent_GCed_9b4e) -> SourceLocation {
        BasicCrossThreadPersistent_GCed_9b4e::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_GCed_f411(p: *const BasicCrossThreadPersistent_GCed_69a7) -> SourceLocation {
        BasicCrossThreadPersistent_GCed_69a7::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_GCed_84f5(p: *const BasicCrossThreadPersistent_GCed_e4e9) -> SourceLocation {
        BasicCrossThreadPersistent_GCed_e4e9::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_GCed_f6cd(p: *const BasicCrossThreadPersistent_GCed_7daa) -> SourceLocation {
        BasicCrossThreadPersistent_GCed_7daa::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_GCed_1_282a(p: *const BasicCrossThreadPersistent_GCed_1_85ff) -> SourceLocation {
        BasicCrossThreadPersistent_GCed_1_85ff::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_GCed_1_5b6c(p: *const BasicCrossThreadPersistent_GCed_1_1c30) -> SourceLocation {
        BasicCrossThreadPersistent_GCed_1_1c30::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_Parent_7fec(p: *const BasicCrossThreadPersistent_Parent_a029) -> SourceLocation {
        BasicCrossThreadPersistent_Parent_a029::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_Parent_ddc4(p: *const BasicCrossThreadPersistent_Parent_05db) -> SourceLocation {
        BasicCrossThreadPersistent_Parent_05db::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn ExtractLocation_GCed_21f6(p: *const BasicCrossThreadPersistent_GCed_74bc) -> SourceLocation {
        BasicCrossThreadPersistent_GCed_74bc::LocationFromGC(p)
    }

    #[inline]
    pub unsafe fn HandleWeak_5685(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent_const_GCed_1d10;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ac7db(
            info,
            BasicCrossThreadPersistent_const_GCed_1d10::GetFromGC(weak),
        ) {
            BasicCrossThreadPersistent_const_GCed_1d10::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9d8a(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent_Child_e950;
        if !LivenessBroker::IsHeapObjectAlive_Child(info, BasicCrossThreadPersistent_Child_e950::GetFromGC(weak)) {
            BasicCrossThreadPersistent_Child_e950::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_526b(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent_3b10;
        if !LivenessBroker::IsHeapObjectAlive_Cloner_WeakCrossThreadPersistent(
            info,
            BasicCrossThreadPersistent_3b10::GetFromGC(weak),
        ) {
            BasicCrossThreadPersistent_3b10::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9b2e(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent_DerivedGCed_7de3;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_DerivedGCed_DerivedGCed_ptr_const_47_3ce23(
            info,
            BasicCrossThreadPersistent_DerivedGCed_7de3::GetFromGC(weak),
        ) {
            BasicCrossThreadPersistent_DerivedGCed_7de3::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_48dd(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent_GCed_e4e9;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ac7db(
            info,
            BasicCrossThreadPersistent_GCed_e4e9::GetFromGC(weak),
        ) {
            BasicCrossThreadPersistent_GCed_e4e9::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_83d1(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent_GCed_7daa;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ccaf5(
            info,
            BasicCrossThreadPersistent_GCed_7daa::GetFromGC(weak),
        ) {
            BasicCrossThreadPersistent_GCed_7daa::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_6bbb(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent_GCed_1_1c30;
        if !LivenessBroker::IsHeapObjectAlive_GCed_1(info, BasicCrossThreadPersistent_GCed_1_1c30::GetFromGC(weak)) {
            BasicCrossThreadPersistent_GCed_1_1c30::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_8c5b(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicCrossThreadPersistent_Parent_05db;
        if !LivenessBroker::IsHeapObjectAlive_Parent(info, BasicCrossThreadPersistent_Parent_05db::GetFromGC(weak)) {
            BasicCrossThreadPersistent_Parent_05db::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9177(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_const_GCed_WeakPersistentPolicy;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ac7db(
            info,
            BasicPersistent_const_GCed_WeakPersistentPolicy::GetFromGC(weak),
        ) {
            BasicPersistent_const_GCed_WeakPersistentPolicy::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_8585(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_e05b;
        if !LivenessBroker::IsHeapObjectAlive_GCedWithMembers(info, BasicPersistent_e05b::GetFromGC(weak)) {
            BasicPersistent_e05b::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_8bf8(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_Child_WeakPersistentPolicy;
        if !LivenessBroker::IsHeapObjectAlive_Child(info, BasicPersistent_Child_WeakPersistentPolicy::GetFromGC(weak)) {
            BasicPersistent_Child_WeakPersistentPolicy::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_05f6(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_35e6;
        if !LivenessBroker::IsHeapObjectAlive_Cloner_WeakPersistent(info, BasicPersistent_35e6::GetFromGC(weak)) {
            BasicPersistent_35e6::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_0746(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_DerivedGCed_DerivedGCed_ptr_const_47_c8a0f(
            info,
            internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::GetFromGC(weak),
        ) {
            internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_6a54(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_DerivedGCed_DerivedGCed_ptr_const_47_3ce23(
            info,
            internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3::GetFromGC(weak),
        ) {
            internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_54c9(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_6970;
        if !LivenessBroker::IsHeapObjectAlive_DestructionCounter(info, BasicPersistent_6970::GetFromGC(weak)) {
            BasicPersistent_6970::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_af64(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_3d0f9(
            info,
            internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::GetFromGC(weak),
        ) {
            internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_c8d3(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_e707d(
            info,
            internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3::GetFromGC(weak),
        ) {
            internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_9b02(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_4849d(
            info,
            internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba::GetFromGC(weak),
        ) {
            internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_7217(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ac7db(
            info,
            internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::GetFromGC(weak),
        ) {
            internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_3765(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_d1552(
            info,
            internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878::GetFromGC(weak),
        ) {
            internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_df6e(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_Mixin_WeakPersistentPolicy;
        if !LivenessBroker::cppgc_IsHeapObjectAlive_Mixin_Mixin_ptr_const_47_1e42e(
            info,
            BasicPersistent_Mixin_WeakPersistentPolicy::GetFromGC(weak),
        ) {
            BasicPersistent_Mixin_WeakPersistentPolicy::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_d04a(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_Parent_WeakPersistentPolicy;
        if !LivenessBroker::IsHeapObjectAlive_Parent(info, BasicPersistent_Parent_WeakPersistentPolicy::GetFromGC(weak))
        {
            BasicPersistent_Parent_WeakPersistentPolicy::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_7e6b(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_TraceCounter_c6bd;
        if !LivenessBroker::IsHeapObjectAlive_TraceCounter(info, BasicPersistent_TraceCounter_c6bd::GetFromGC(weak)) {
            BasicPersistent_TraceCounter_c6bd::ClearFromGC(weak);
        }
    }

    #[inline]
    pub unsafe fn HandleWeak_3423(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_Wrappable_WeakPersistentPolicy;
        if !LivenessBroker::IsHeapObjectAlive_Wrappable(
            info,
            BasicPersistent_Wrappable_WeakPersistentPolicy::GetFromGC(weak),
        ) {
            BasicPersistent_Wrappable_WeakPersistentPolicy::ClearFromGC(weak);
        }
    }
}
