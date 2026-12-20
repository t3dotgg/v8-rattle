// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/gc-info.h

use crate::include::cppgc::internal::gc_info::{
    GCInfo, GCInfoTableSection, GCInfoTrait, GCInfoTrait_CompactableHolder_10, GCInfoTrait_CompactableHolder_3,
    GCInfoTrait_GCedWithInlinedArray_Large, GCInfoTrait_GCedWithInlinedArray_Small, gc_info_section,
};
use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::test_::unittests::execution::thread_termination_unittest::ConsoleImpl;
use crate::test_::unittests::heap::cppgc::allocation_unittest::{
    AlignedCustomPadding_16, CallbackInCtor,
    CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject,
    CustomPadding_16, DoubleWordAligned, HeapAllocatedArray, LargeDoubleWordAligned,
    LargeObjectCheckingPayloadForZeroMemory, LargeSampledObject, MovableSampledGCed, MovableSampledHolder,
    SampledObject,
};
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable, WeakTableBacking,
    WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{Finalizable, NonFinalizable};
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CompactableGCed, CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2, CustomGCedWithDoubleWordAlignment,
    DefaultCompactableGCed, NotCompactableGCed, RegularGCed,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins, GCedWithMixin, KeyWithCallback,
};
use crate::test_::unittests::heap::cppgc::explicit_management_unittest::DynamicallySized;
use crate::test_::unittests::heap::cppgc::garbage_collected_unittest::{
    CheckGCedWithMixinInConstructionBeforeInitializerList, CheckObjectInConstructionBeforeInitializerList,
    GCedWithMixinWithPostConstructionCallback, GCedWithPostConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{
    BaseWithVirtualDestructor, BasicType, ChildOfBaseWithVirtualDestructor, OtherBasicType,
};
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed;
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner, ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer, LargeObjectGCDuringCtor,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::{ObjectWithEphemeronPair, SimpleObject};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::{
    GCedWithCallbackAndChild, Holder_GCedWithCallbackAndChild,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallback, GCedWithInConstructionCallbackWithMember,
    GCedWithMixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithCustomWeakCallback, InConstructionWithYoungRef, NestedInConstructionWithYoungRef_0, SimpleGCed,
};
use crate::test_::unittests::heap::cppgc::name_trait_unittest::{ClassWithName, NoName, OtherNoName};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    GCedInherited, GCedWithMixins, LinkedNode, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{AllocatingFinalizer, GCInDestructor, Holder};
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCedMixinApplication, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithMultipleComposite,
    GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember, MixinInstanceWithoutTrace,
};
use crate::test_::unittests::heap::cppgc::weak_container_unittest::{NonTraceableGCed, TraceableGCed};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    DynamicallySizedObject, PointsBack, SubClass, SubData, SuperClass,
};
use crate::test_::unittests::heap::cppgc::write_barrier_unittest::{GCedWithInlinedArray, ParentWithMixinPointer};
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainer, EphemeronContainerBacking, EphemeronKey, EphemeronValue, ExternalData,
    ExternalDataWithJSRef, GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithTracedReference,
    GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{
    GCedWithHeapRef, InConstructionObjectReferringToGlobalHandle, ResetReferenceInDestructorObject, Wrappable,
    WrappedData, WrappedWithConservativeGCInCtor,
};
use crate::test_::unittests::snapshot::serialize_unittest::DummyWrappable;

impl GCInfoTrait<CppgcAllocationTest_AllocationSamplerObjectLargerThanSampleInterval_Test_TestBody_LargeNormalObject> {
    #[inline(always)]
    pub unsafe fn internal_Index_0e5f7() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeNormalObject_gc_info.p()) }
}

impl GCInfoTrait<MovableSampledGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_e1a48() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_MovableSampledGCed_gc_info.p())
    }
}

impl GCInfoTrait<MovableSampledHolder> {
    #[inline(always)]
    pub unsafe fn internal_Index_d7182() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_MovableSampledHolder_gc_info.p())
    }
}

impl GCInfoTrait<AlignedCustomPadding_16> {
    #[inline(always)]
    pub unsafe fn internal_Index_8232e() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_AlignedCustomPadding_16_gc_info.p())
    }
}

impl GCInfoTrait<AllocatingFinalizer> {
    #[inline(always)]
    pub unsafe fn internal_Index_c280d() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_AllocatingFinalizer_gc_info.p())
    }
}

impl GCInfoTrait<BaseWithVirtualDestructor> {
    #[inline(always)]
    pub unsafe fn internal_Index_e4990() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_BaseWithVirtualDestructor_gc_info.p())
    }
}

impl GCInfoTrait<BasicType> {
    #[inline(always)]
    pub unsafe fn internal_Index_2ecce() -> u16 { GCInfoTableSection::Index(GCInfoTrait_BasicType_gc_info.p()) }
}

impl GCInfoTrait<CallbackInCtor> {
    #[inline(always)]
    pub unsafe fn internal_Index_114bf() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CallbackInCtor_gc_info.p()) }
}

impl GCInfoTrait<CheckGCedWithMixinInConstructionBeforeInitializerList> {
    #[inline(always)]
    pub unsafe fn internal_Index_14bd3() -> u16 { GCInfoTableSection::Index(GCInfoTrait_88e8_gc_info.p()) }
}

impl GCInfoTrait<CheckObjectInConstructionBeforeInitializerList> {
    #[inline(always)]
    pub unsafe fn internal_Index_3d424() -> u16 { GCInfoTableSection::Index(GCInfoTrait_023f_gc_info.p()) }
}

impl GCInfoTrait<Child> {
    #[inline(always)]
    pub unsafe fn internal_Index_195eb() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_Child_gc_info_5e903.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::write_barrier_unittest::Child> {
    #[inline(always)]
    pub unsafe fn internal_Index_6b7ec() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_Child_gc_info_9308f.p())
    }
}

impl GCInfoTrait<ChildOfBaseWithVirtualDestructor> {
    #[inline(always)]
    pub unsafe fn internal_Index_80e10() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ChildOfBaseWithVirtualDestructor_gc_info.p())
    }
}

impl GCInfoTrait<ClassWithName> {
    #[inline(always)]
    pub unsafe fn internal_Index_410ec() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ClassWithName_gc_info.p()) }
}

impl GCInfoTrait<Cloner> {
    #[inline(always)]
    pub unsafe fn internal_Index_8fd30() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Cloner_Persistent_gc_info.p()) }

    #[inline(always)]
    pub unsafe fn internal_Index_73eb6() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_Cloner_WeakPersistent_gc_info.p())
    }

    #[inline(always)]
    pub unsafe fn internal_Index_db644() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_Cloner_CrossThreadPersistent_gc_info.p())
    }

    #[inline(always)]
    pub unsafe fn internal_Index_33f25() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_Cloner_WeakCrossThreadPersistent_gc_info.p())
    }
}

impl GCInfoTrait<CompactableGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_63d32() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_CompactableGCed_gc_info_e19a4.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_8b846() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_CompactableGCed_gc_info_fb5b3.p())
    }
}

impl GCInfoTrait_CompactableHolder_10 {
    #[inline(always)]
    pub unsafe fn internal_Index_10228() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_CompactableHolder_10_gc_info.p())
    }
}

impl GCInfoTrait<CompactableHolder<1>> {
    #[inline(always)]
    pub unsafe fn internal_Index_8dfdd() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_CompactableHolder_1_gc_info.p())
    }
}

impl GCInfoTrait_CompactableHolder_3 {
    #[inline(always)]
    pub unsafe fn internal_Index_11c1c() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_CompactableHolder_3_gc_info.p())
    }
}

impl GCInfoTrait<ConcurrentlyTraceable> {
    #[inline(always)]
    pub unsafe fn internal_Index_8dea2() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ConcurrentlyTraceable_gc_info.p())
    }
}

impl GCInfoTrait<CustomGCed1> {
    #[inline(always)]
    pub unsafe fn internal_Index_ac1b3() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomGCed1_gc_info.p()) }
}

impl GCInfoTrait<CustomGCed2> {
    #[inline(always)]
    pub unsafe fn internal_Index_aaf96() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomGCed2_gc_info.p()) }
}

impl GCInfoTrait<CustomGCedFinal1> {
    #[inline(always)]
    pub unsafe fn internal_Index_4a92c() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomGCedFinal1_gc_info.p()) }
}

impl GCInfoTrait<CustomGCedFinal2> {
    #[inline(always)]
    pub unsafe fn internal_Index_46121() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomGCedFinal2_gc_info.p()) }
}

impl GCInfoTrait<CustomGCedWithDoubleWordAlignment> {
    #[inline(always)]
    pub unsafe fn internal_Index_9f7e1() -> u16 { GCInfoTableSection::Index(GCInfoTrait_f626_gc_info.p()) }
}

impl GCInfoTrait<CustomPadding_16> {
    #[inline(always)]
    pub unsafe fn internal_Index_a49cc() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CustomPadding_16_gc_info.p()) }
}

impl GCInfoTrait<DefaultCompactableGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_e3db3() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_DefaultCompactableGCed_gc_info.p())
    }
}

impl GCInfoTrait<DerivedGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_85705() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_DerivedGCed_gc_info_d38d7.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::member_unittest::DerivedGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_c3677() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_DerivedGCed_gc_info_e64c3.p())
    }
}

impl GCInfoTrait<DestructionCounter> {
    #[inline(always)]
    pub unsafe fn internal_Index_82fb9() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_DestructionCounter_gc_info.p())
    }
}

impl GCInfoTrait<DoubleWordAligned> {
    #[inline(always)]
    pub unsafe fn internal_Index_f6b87() -> u16 { GCInfoTableSection::Index(GCInfoTrait_DoubleWordAligned_gc_info.p()) }
}

impl GCInfoTrait<DynamicallySized> {
    #[inline(always)]
    pub unsafe fn internal_Index_a7502() -> u16 { GCInfoTableSection::Index(GCInfoTrait_DynamicallySized_gc_info.p()) }
}

impl GCInfoTrait<DynamicallySizedObject> {
    #[inline(always)]
    pub unsafe fn internal_Index_1cb12() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_DynamicallySizedObject_gc_info.p())
    }
}

impl GCInfoTrait<EphemeronHolder> {
    #[inline(always)]
    pub unsafe fn internal_Index_f906b() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EphemeronHolder_gc_info.p()) }
}

impl GCInfoTrait<EphemeronHolderForKeyWithCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_34363() -> u16 { GCInfoTableSection::Index(GCInfoTrait_e78c_gc_info.p()) }
}

impl GCInfoTrait<EphemeronHolderWithMixins> {
    #[inline(always)]
    pub unsafe fn internal_Index_6cc8b() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_EphemeronHolderWithMixins_gc_info.p())
    }
}

impl GCInfoTrait<ExpectAtomicPause> {
    #[inline(always)]
    pub unsafe fn internal_Index_f1862() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ExpectAtomicPause_gc_info.p()) }
}

impl GCInfoTrait<Finalizable<131072>> {
    #[inline(always)]
    pub unsafe fn internal_Index_e0635() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LargeFinalizable_gc_info.p()) }
}

impl GCInfoTrait<Finalizable<32>> {
    #[inline(always)]
    pub unsafe fn internal_Index_78aa8() -> u16 { GCInfoTableSection::Index(GCInfoTrait_NormalFinalizable_gc_info.p()) }
}

impl GCInfoTrait<Foo> {
    #[inline(always)]
    pub unsafe fn internal_Index_261b5() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Foo_gc_info.p()) }
}

impl GCInfoTrait<GCInDestructor> {
    #[inline(always)]
    pub unsafe fn internal_Index_169fc() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCInDestructor_gc_info.p()) }
}

impl GCInfoTrait<GCed<128>> {
    #[inline(always)]
    pub unsafe fn internal_Index_57435() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_128_gc_info_75587.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<128>> {
    #[inline(always)]
    pub unsafe fn internal_Index_fa015() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_128_gc_info_af496.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<128>> {
    #[inline(always)]
    pub unsafe fn internal_Index_5d649() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_128_gc_info_07445.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<131072>> {
    #[inline(always)]
    pub unsafe fn internal_Index_7a9ed() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_131072_gc_info_fb4ab.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<131072>> {
    #[inline(always)]
    pub unsafe fn internal_Index_0d1f7() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_131072_gc_info_20c6d.p())
    }
}

impl GCInfoTrait<GCed<131072>> {
    #[inline(always)]
    pub unsafe fn internal_Index_14345() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_131072_gc_info_ae238.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>> {
    #[inline(always)]
    pub unsafe fn internal_Index_b6f19() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_1_gc_info_30ca0.p())
    }
}

impl GCInfoTrait<GCed<1>> {
    #[inline(always)]
    pub unsafe fn internal_Index_9c75a() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_1_gc_info_65fb8.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<1>> {
    #[inline(always)]
    pub unsafe fn internal_Index_8a03a() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_1_gc_info_e5d50.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<1>> {
    #[inline(always)]
    pub unsafe fn internal_Index_679c2() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_1_gc_info_dcbaa.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>> {
    #[inline(always)]
    pub unsafe fn internal_Index_2dafe() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCed_240_gc_info.p()) }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>> {
    #[inline(always)]
    pub unsafe fn internal_Index_520bf() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCed_256_gc_info.p()) }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<32>> {
    #[inline(always)]
    pub unsafe fn internal_Index_1fcef() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_32_gc_info_e9b7a.p())
    }
}

impl GCInfoTrait<GCed<32>> {
    #[inline(always)]
    pub unsafe fn internal_Index_05d32() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_32_gc_info_0ad5d.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<32>> {
    #[inline(always)]
    pub unsafe fn internal_Index_4da57() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_32_gc_info_22af9.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<64>> {
    #[inline(always)]
    pub unsafe fn internal_Index_0a7ec() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_64_gc_info_be098.p())
    }
}

impl GCInfoTrait<GCed<64>> {
    #[inline(always)]
    pub unsafe fn internal_Index_f982d() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_64_gc_info_adac4.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::heap_unittest::GCed<64>> {
    #[inline(always)]
    pub unsafe fn internal_Index_53b7c() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_64_gc_info_231d9.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<65536>> {
    #[inline(always)]
    pub unsafe fn internal_Index_10fbc() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCed_65536_gc_info.p()) }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<8>> {
    #[inline(always)]
    pub unsafe fn internal_Index_6cb2d() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_8_gc_info_0e322.p())
    }
}

impl GCInfoTrait<GCed<8>> {
    #[inline(always)]
    pub unsafe fn internal_Index_8850b() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_8_gc_info_5d827.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_4aac4() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_7062a.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_343d0() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_c044e.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_1515e() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_25cf8.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_108e0() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_edce3.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_5914b() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_b9147.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_9b79d() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_5a5a1.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_1eb92() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_cc129.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_8cf4b() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_540b1.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_f0f84() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_6b625.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_b743e() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_dabb3.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::marker_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_e057c() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_2fad9.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::member_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_71804() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_d78a4.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_5c2bb() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_43590.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::allocation_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_dfa89() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_15ed8.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_b9eff() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_4f1b0.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::heap_registry_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_6a038() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_0219a.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::testing_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_d22ae() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_9a604.p())
    }
}

impl GCInfoTrait<GCedExpectSweepingOnOwningThread> {
    #[inline(always)]
    pub unsafe fn internal_Index_b3b8a() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedExpectSweepingOnOwningThread_gc_info.p())
    }
}

impl GCInfoTrait<GCedHolder<ConcurrentlyTraceable>> {
    #[inline(always)]
    pub unsafe fn internal_Index_75ffa() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedHolder_ConcurrentlyTraceable_gc_info.p())
    }
}

impl GCInfoTrait<GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>> {
    #[inline(always)]
    pub unsafe fn internal_Index_25d33() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedHolder_GCed_gc_info.p()) }
}

impl GCInfoTrait<GCedHolder<GCedWithCallback>> {
    #[inline(always)]
    pub unsafe fn internal_Index_93172() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedHolder_GCedWithCallback_gc_info.p())
    }
}

impl GCInfoTrait<GCedHolder<Mixin>> {
    #[inline(always)]
    pub unsafe fn internal_Index_9d9a7() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedHolder_Mixin_gc_info.p()) }
}

impl GCInfoTrait<GCedHolder<NotConcurrentlyTraceable>> {
    #[inline(always)]
    pub unsafe fn internal_Index_0dff1() -> u16 { GCInfoTableSection::Index(GCInfoTrait_bdf1_gc_info.p()) }
}

impl GCInfoTrait<GCedMixinApplication> {
    #[inline(always)]
    pub unsafe fn internal_Index_12d06() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedMixinApplication_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_dfaeb() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCallback_gc_info_9d3c4.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::marker_unittest::GCedWithCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_b9b23() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCallback_gc_info_d1f23.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_980c3() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCallback_gc_info_b56d2.p())
    }
}

impl GCInfoTrait<GCedWithCallbackAndChild> {
    #[inline(always)]
    pub unsafe fn internal_Index_9d955() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithCallbackAndChild_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithComposite> {
    #[inline(always)]
    pub unsafe fn internal_Index_7a37e() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithComposite_gc_info.p()) }
}

impl GCInfoTrait<GCedWithCompositeWithVtable> {
    #[inline(always)]
    pub unsafe fn internal_Index_33235() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithCompositeWithVtable_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithConstWeakMember> {
    #[inline(always)]
    pub unsafe fn internal_Index_949a3() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithConstWeakMember_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithCustomWeakCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_3573f() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCustomWeakCallback_gc_info_7b2fa.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::visitor_unittest::GCedWithCustomWeakCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_c2911() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithCustomWeakCallback_gc_info_1214c.p())
    }
}

impl GCInfoTrait<GCedWithDestructor> {
    #[inline(always)]
    pub unsafe fn internal_Index_50f0c() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithDestructor_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithFinalizer> {
    #[inline(always)]
    pub unsafe fn internal_Index_57e38() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithFinalizer_gc_info.p()) }
}

impl GCInfoTrait<GCedWithInConstructionCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_16f61() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithInConstructionCallback_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithInConstructionCallbackWithMember> {
    #[inline(always)]
    pub unsafe fn internal_Index_932ef() -> u16 { GCInfoTableSection::Index(GCInfoTrait_235a_gc_info.p()) }
}

impl GCInfoTrait_GCedWithInlinedArray_Large {
    #[inline(always)]
    pub unsafe fn internal_Index_de880() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithInlinedArray_Large_gc_info.p())
    }
}

impl GCInfoTrait_GCedWithInlinedArray_Small {
    #[inline(always)]
    pub unsafe fn internal_Index_73d5e() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithInlinedArray_Small_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithInlinedArray> {
    #[inline(always)]
    pub unsafe fn internal_Index_cd6dd() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithInlinedArray_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithMembers> {
    #[inline(always)]
    pub unsafe fn internal_Index_11a3b() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithMembers_gc_info.p()) }
}

impl GCInfoTrait<GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn internal_Index_c632b() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_25518.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn internal_Index_c36b0() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_f1400.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::garbage_collected_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn internal_Index_0902b() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_d500a.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn internal_Index_c2728() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_6bde4.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::object_size_trait_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn internal_Index_9e576() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_5f1e9.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCedWithMixin> {
    #[inline(always)]
    pub unsafe fn internal_Index_e85ee() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCedWithMixin_gc_info_ca4a7.p())
    }
}

impl GCInfoTrait<GCedWithMixinWithInConstructionCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_d2cdc() -> u16 { GCInfoTableSection::Index(GCInfoTrait_e6c5_gc_info.p()) }
}

impl GCInfoTrait<GCedWithMixinWithPostConstructionCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_3a951() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ca54_gc_info.p()) }
}

impl GCInfoTrait<GCedWithMixins> {
    #[inline(always)]
    pub unsafe fn internal_Index_fa7b9() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithMixins_gc_info.p()) }
}

impl GCInfoTrait<GCedWithMultipleComposite> {
    #[inline(always)]
    pub unsafe fn internal_Index_dfc52() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithMultipleComposite_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithMultipleCompositeUninitializedVtable> {
    #[inline(always)]
    pub unsafe fn internal_Index_4fe84() -> u16 { GCInfoTableSection::Index(GCInfoTrait_723b_gc_info.p()) }
}

impl GCInfoTrait<GCedWithMultipleMember<CompressedPointer>> {
    #[inline(always)]
    pub unsafe fn internal_Index_eb581() -> u16 { GCInfoTableSection::Index(GCInfoTrait_77e9_gc_info.p()) }
}

impl GCInfoTrait<GCedWithMultipleMember<RawPointer>> {
    #[inline(always)]
    pub unsafe fn internal_Index_424b7() -> u16 { GCInfoTableSection::Index(GCInfoTrait_0415_gc_info.p()) }
}

impl GCInfoTrait<GCedWithPostConstructionCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_8836c() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithPostConstructionCallback_gc_info.p())
    }
}

impl GCInfoTrait<HeapAllocatedArray> {
    #[inline(always)]
    pub unsafe fn internal_Index_628cf() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_HeapAllocatedArray_gc_info.p())
    }
}

impl GCInfoTrait<Holder_GCedWithCallbackAndChild> {
    #[inline(always)]
    pub unsafe fn internal_Index_5d2e8() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_Holder_GCedWithCallbackAndChild_gc_info.p())
    }
}

impl GCInfoTrait<Holder> {
    #[inline(always)]
    pub unsafe fn internal_Index_418ef() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_Holder_gc_info_da710.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc::marker_unittest::Holder> {
    #[inline(always)]
    pub unsafe fn internal_Index_1c38e() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_Holder_gc_info_bdc17.p())
    }
}

impl GCInfoTrait<InConstructionWithYoungRef<1>> {
    #[inline(always)]
    pub unsafe fn internal_Index_5a292() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_InConstructionWithYoungRef_1_gc_info.p())
    }
}

impl GCInfoTrait<InConstructionWithYoungRef<0>> {
    #[inline(always)]
    pub unsafe fn internal_Index_4992e() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_InConstructionWithYoungRef_0_gc_info.p())
    }
}

impl GCInfoTrait<KeyWithCallback> {
    #[inline(always)]
    pub unsafe fn internal_Index_00edb() -> u16 { GCInfoTableSection::Index(GCInfoTrait_KeyWithCallback_gc_info.p()) }
}

impl GCInfoTrait<LargeDoubleWordAligned> {
    #[inline(always)]
    pub unsafe fn internal_Index_299bb() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_LargeDoubleWordAligned_gc_info.p())
    }
}

impl GCInfoTrait<LargeObjectCheckingPayloadForZeroMemory> {
    #[inline(always)]
    pub unsafe fn internal_Index_ebf41() -> u16 { GCInfoTableSection::Index(GCInfoTrait_a54a_gc_info.p()) }
}

impl GCInfoTrait<LargeObjectGCDuringCtor> {
    #[inline(always)]
    pub unsafe fn internal_Index_e6463() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_LargeObjectGCDuringCtor_gc_info.p())
    }
}

impl GCInfoTrait<LargeSampledObject> {
    #[inline(always)]
    pub unsafe fn internal_Index_32ebc() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_LargeSampledObject_gc_info.p())
    }
}

impl GCInfoTrait<LinkedNode> {
    #[inline(always)]
    pub unsafe fn internal_Index_3e33b() -> u16 { GCInfoTableSection::Index(GCInfoTrait_LinkedNode_gc_info.p()) }
}

impl GCInfoTrait<MixinInstanceWithoutTrace> {
    #[inline(always)]
    pub unsafe fn internal_Index_25837() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_MixinInstanceWithoutTrace_gc_info.p())
    }
}

impl GCInfoTrait<MutatingPrefinalizer> {
    #[inline(always)]
    pub unsafe fn internal_Index_48b6c() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_MutatingPrefinalizer_gc_info.p())
    }
}

impl GCInfoTrait<NestedInConstructionWithYoungRef_0> {
    #[inline(always)]
    pub unsafe fn internal_Index_56c9d() -> u16 { GCInfoTableSection::Index(GCInfoTrait_43bb_gc_info.p()) }
}

impl GCInfoTrait<NoName> {
    #[inline(always)]
    pub unsafe fn internal_Index_4562a() -> u16 { GCInfoTableSection::Index(GCInfoTrait_NoName_gc_info.p()) }
}

impl GCInfoTrait<NonFinalizable<131072>> {
    #[inline(always)]
    pub unsafe fn internal_Index_23e8d() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_LargeNonFinalizable_gc_info.p())
    }
}

impl GCInfoTrait<NonFinalizable<32>> {
    #[inline(always)]
    pub unsafe fn internal_Index_a73e4() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_NormalNonFinalizable_gc_info.p())
    }
}

impl GCInfoTrait<NonTraceableGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_76696() -> u16 { GCInfoTableSection::Index(GCInfoTrait_NonTraceableGCed_gc_info.p()) }
}

impl GCInfoTrait<NotCompactableGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_0bd20() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_NotCompactableGCed_gc_info.p())
    }
}

impl GCInfoTrait<NotConcurrentlyTraceable> {
    #[inline(always)]
    pub unsafe fn internal_Index_ac166() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_NotConcurrentlyTraceable_gc_info.p())
    }
}

impl GCInfoTrait<ObjectWithEphemeronPair> {
    #[inline(always)]
    pub unsafe fn internal_Index_aea33() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ObjectWithEphemeronPair_gc_info.p())
    }
}

impl GCInfoTrait<OtherBasicType> {
    #[inline(always)]
    pub unsafe fn internal_Index_d107b() -> u16 { GCInfoTableSection::Index(GCInfoTrait_OtherBasicType_gc_info.p()) }
}

impl GCInfoTrait<OtherNoName> {
    #[inline(always)]
    pub unsafe fn internal_Index_8dab6() -> u16 { GCInfoTableSection::Index(GCInfoTrait_OtherNoName_gc_info.p()) }
}

impl GCInfoTrait<ParentWithMixinPointer> {
    #[inline(always)]
    pub unsafe fn internal_Index_f21fe() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ParentWithMixinPointer_gc_info.p())
    }
}

impl GCInfoTrait<PointsBack> {
    #[inline(always)]
    pub unsafe fn internal_Index_41e8f() -> u16 { GCInfoTableSection::Index(GCInfoTrait_PointsBack_gc_info.p()) }
}

impl GCInfoTrait<RegularGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_9442b() -> u16 { GCInfoTableSection::Index(GCInfoTrait_RegularGCed_gc_info.p()) }
}

impl GCInfoTrait<SampledObject> {
    #[inline(always)]
    pub unsafe fn internal_Index_fdee4() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SampledObject_gc_info.p()) }
}

impl GCInfoTrait<SimpleGCed<131072>> {
    #[inline(always)]
    pub unsafe fn internal_Index_c74ef() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Large_gc_info.p()) }
}

impl GCInfoTrait<SimpleGCed<16>> {
    #[inline(always)]
    pub unsafe fn internal_Index_a5ac0() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SimpleGCed_16_gc_info.p()) }
}

impl GCInfoTrait<SimpleGCed<64>> {
    #[inline(always)]
    pub unsafe fn internal_Index_bf38d() -> u16 { GCInfoTableSection::Index(GCInfoTrait_Small_gc_info.p()) }
}

impl GCInfoTrait<SimpleObject> {
    #[inline(always)]
    pub unsafe fn internal_Index_21d37() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SimpleObject_gc_info.p()) }
}

impl GCInfoTrait<SubClass> {
    #[inline(always)]
    pub unsafe fn internal_Index_8e224() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SubClass_gc_info.p()) }
}

impl GCInfoTrait<SubData> {
    #[inline(always)]
    pub unsafe fn internal_Index_ce521() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SubData_gc_info.p()) }
}

impl GCInfoTrait<SuperClass> {
    #[inline(always)]
    pub unsafe fn internal_Index_37097() -> u16 { GCInfoTableSection::Index(GCInfoTrait_SuperClass_gc_info.p()) }
}

impl GCInfoTrait<TraceCounter> {
    #[inline(always)]
    pub unsafe fn internal_Index_9bec2() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TraceCounter_gc_info.p()) }
}

impl GCInfoTrait<TraceableGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_31778() -> u16 { GCInfoTableSection::Index(GCInfoTrait_TraceableGCed_gc_info.p()) }
}

impl GCInfoTrait<WeakTableBacking> {
    #[inline(always)]
    pub unsafe fn internal_Index_3f903() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WeakTableBacking_gc_info.p()) }
}

impl GCInfoTrait<WeakTableHolder> {
    #[inline(always)]
    pub unsafe fn internal_Index_3dae8() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WeakTableHolder_gc_info.p()) }
}

impl GCInfoTrait<GCedInherited> {
    #[inline(always)]
    pub unsafe fn internal_Index_f2a25() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedInherited_gc_info.p()) }
}

impl GCInfoTrait<ConsoleImpl> {
    #[inline(always)]
    pub unsafe fn internal_Index_4a68e() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ConsoleImpl_gc_info.p()) }
}

impl GCInfoTrait<BaseWithoutName> {
    #[inline(always)]
    pub unsafe fn internal_Index_e25da() -> u16 { GCInfoTableSection::Index(GCInfoTrait_BaseWithoutName_gc_info.p()) }
}

impl GCInfoTrait<ExternalData> {
    #[inline(always)]
    pub unsafe fn internal_Index_183e5() -> u16 { GCInfoTableSection::Index(GCInfoTrait_ExternalData_gc_info.p()) }
}

impl GCInfoTrait<ExternalDataWithJSRef> {
    #[inline(always)]
    pub unsafe fn internal_Index_ac7a3() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ExternalDataWithJSRef_gc_info.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_294a4() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_7f655.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_3be16() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_GCed_gc_info_00892.p())
    }
}

impl GCInfoTrait<GCedWithCppHeapExternalJSRef> {
    #[inline(always)]
    pub unsafe fn internal_Index_4435d() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithCppHeapExternalJSRef_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithDynamicName> {
    #[inline(always)]
    pub unsafe fn internal_Index_2cc9a() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithDynamicName_gc_info.p())
    }
}

impl GCInfoTrait<GCedWithHeapRef> {
    #[inline(always)]
    pub unsafe fn internal_Index_9d38d() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithHeapRef_gc_info.p()) }
}

impl GCInfoTrait<GCedWithJSRef> {
    #[inline(always)]
    pub unsafe fn internal_Index_ed857() -> u16 { GCInfoTableSection::Index(GCInfoTrait_GCedWithJSRef_gc_info.p()) }
}

impl GCInfoTrait<GCedWithTracedReference> {
    #[inline(always)]
    pub unsafe fn internal_Index_d0f06() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithTracedReference_gc_info.p())
    }
}

impl GCInfoTrait<InConstructionObjectReferringToGlobalHandle> {
    #[inline(always)]
    pub unsafe fn internal_Index_bec3a() -> u16 { GCInfoTableSection::Index(GCInfoTrait_950c_gc_info.p()) }
}

impl GCInfoTrait<ResetReferenceInDestructorObject> {
    #[inline(always)]
    pub unsafe fn internal_Index_e9e3d() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ResetReferenceInDestructorObject_gc_info.p())
    }
}

impl GCInfoTrait<ResettingPreFinalizer> {
    #[inline(always)]
    pub unsafe fn internal_Index_48b16() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_ResettingPreFinalizer_gc_info.p())
    }
}

impl GCInfoTrait<Wrappable> {
    #[inline(always)]
    pub unsafe fn internal_Index_e1970() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_Wrappable_gc_info_f8373.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable> {
    #[inline(always)]
    pub unsafe fn internal_Index_61ad6() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_Wrappable_gc_info_9471f.p())
    }
}

impl GCInfoTrait<WrappedContext> {
    #[inline(always)]
    pub unsafe fn internal_Index_b4512() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WrappedContext_gc_info.p()) }
}

impl GCInfoTrait<WrappedData> {
    #[inline(always)]
    pub unsafe fn internal_Index_f0da3() -> u16 { GCInfoTableSection::Index(GCInfoTrait_WrappedData_gc_info.p()) }
}

impl GCInfoTrait<WrappedWithConservativeGCInCtor> {
    #[inline(always)]
    pub unsafe fn internal_Index_8b22d() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_WrappedWithConservativeGCInCtor_gc_info.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed> {
    #[inline(always)]
    pub unsafe fn internal_Index_1aa98() -> u16 {
        GCInfoTableSection::Index(internal_GCInfoTrait_CompactableGCed_gc_info_22317.p())
    }
}

impl GCInfoTrait<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableHolder> {
    #[inline(always)]
    pub unsafe fn internal_Index_86952() -> u16 { GCInfoTableSection::Index(GCInfoTrait_CompactableHolder_gc_info.p()) }
}

impl GCInfoTrait<EphemeronContainer> {
    #[inline(always)]
    pub unsafe fn internal_Index_47e12() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_EphemeronContainer_gc_info.p())
    }
}

impl GCInfoTrait<EphemeronContainerBacking> {
    #[inline(always)]
    pub unsafe fn internal_Index_b3d53() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_EphemeronContainerBacking_gc_info.p())
    }
}

impl GCInfoTrait<EphemeronKey> {
    #[inline(always)]
    pub unsafe fn internal_Index_bcc26() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EphemeronKey_gc_info.p()) }
}

impl GCInfoTrait<EphemeronValue> {
    #[inline(always)]
    pub unsafe fn internal_Index_5752f() -> u16 { GCInfoTableSection::Index(GCInfoTrait_EphemeronValue_gc_info.p()) }
}

impl GCInfoTrait<GCedWithWeakMember> {
    #[inline(always)]
    pub unsafe fn internal_Index_bb4fb() -> u16 {
        GCInfoTableSection::Index(GCInfoTrait_GCedWithWeakMember_gc_info.p())
    }
}

impl GCInfoTrait<DummyWrappable> {
    #[inline(always)]
    pub unsafe fn internal_Index_dbebf() -> u16 { GCInfoTableSection::Index(GCInfoTrait_DummyWrappable_gc_info.p()) }
}

pub static GCInfoTrait_LargeNormalObject_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 4);

pub static GCInfoTrait_MovableSampledGCed_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 8);

pub static GCInfoTrait_MovableSampledHolder_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 9);

pub static GCInfoTrait_AlignedCustomPadding_16_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 10);

pub static GCInfoTrait_AllocatingFinalizer_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 11);

pub static GCInfoTrait_BaseWithVirtualDestructor_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 12);

pub static GCInfoTrait_BasicType_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 13);

pub static GCInfoTrait_CallbackInCtor_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 14);

pub static GCInfoTrait_88e8_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 15);

pub static GCInfoTrait_023f_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 16);

pub static internal_GCInfoTrait_Child_gc_info_5e903: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 17);

pub static internal_GCInfoTrait_Child_gc_info_9308f: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 18);

pub static GCInfoTrait_ChildOfBaseWithVirtualDestructor_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 19);

pub static GCInfoTrait_ClassWithName_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 20);

pub static GCInfoTrait_Cloner_Persistent_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 21);

pub static GCInfoTrait_Cloner_WeakPersistent_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 22);

pub static GCInfoTrait_Cloner_CrossThreadPersistent_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 23);

pub static GCInfoTrait_Cloner_WeakCrossThreadPersistent_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 24);

pub static internal_GCInfoTrait_CompactableGCed_gc_info_e19a4: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 25);

pub static internal_GCInfoTrait_CompactableGCed_gc_info_fb5b3: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 26);

pub static GCInfoTrait_CompactableHolder_10_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 27);

pub static GCInfoTrait_CompactableHolder_1_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 28);

pub static GCInfoTrait_CompactableHolder_3_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 29);

pub static GCInfoTrait_ConcurrentlyTraceable_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 30);

pub static GCInfoTrait_CustomGCed1_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 31);

pub static GCInfoTrait_CustomGCed2_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 32);

pub static GCInfoTrait_CustomGCedFinal1_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 33);

pub static GCInfoTrait_CustomGCedFinal2_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 34);

pub static GCInfoTrait_f626_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 35);

pub static GCInfoTrait_CustomPadding_16_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 36);

pub static GCInfoTrait_DefaultCompactableGCed_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 37);

pub static internal_GCInfoTrait_DerivedGCed_gc_info_d38d7: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 38);

pub static internal_GCInfoTrait_DerivedGCed_gc_info_e64c3: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 39);

pub static GCInfoTrait_DestructionCounter_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 40);

pub static GCInfoTrait_DoubleWordAligned_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 41);

pub static GCInfoTrait_DynamicallySized_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 42);

pub static GCInfoTrait_DynamicallySizedObject_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 43);

pub static GCInfoTrait_EphemeronHolder_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 44);

pub static GCInfoTrait_e78c_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 45);

pub static GCInfoTrait_EphemeronHolderWithMixins_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 46);

pub static GCInfoTrait_ExpectAtomicPause_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 47);

pub static GCInfoTrait_LargeFinalizable_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 48);

pub static GCInfoTrait_NormalFinalizable_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 49);

pub static GCInfoTrait_Foo_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 50);

pub static GCInfoTrait_GCInDestructor_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 51);

pub static internal_GCInfoTrait_GCed_128_gc_info_75587: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 53);

pub static internal_GCInfoTrait_GCed_128_gc_info_af496: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 54);

pub static internal_GCInfoTrait_GCed_128_gc_info_07445: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 52);

pub static internal_GCInfoTrait_GCed_131072_gc_info_fb4ab: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 57);

pub static internal_GCInfoTrait_GCed_131072_gc_info_20c6d: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 55);

pub static internal_GCInfoTrait_GCed_131072_gc_info_ae238: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 56);

pub static internal_GCInfoTrait_GCed_1_gc_info_30ca0: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 59);

pub static internal_GCInfoTrait_GCed_1_gc_info_65fb8: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 60);

pub static internal_GCInfoTrait_GCed_1_gc_info_e5d50: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 58);

pub static internal_GCInfoTrait_GCed_1_gc_info_dcbaa: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 61);

pub static GCInfoTrait_GCed_240_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 62);

pub static GCInfoTrait_GCed_256_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 63);

pub static internal_GCInfoTrait_GCed_32_gc_info_e9b7a: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 64);

pub static internal_GCInfoTrait_GCed_32_gc_info_0ad5d: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 65);

pub static internal_GCInfoTrait_GCed_32_gc_info_22af9: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 66);

pub static internal_GCInfoTrait_GCed_64_gc_info_be098: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 69);

pub static internal_GCInfoTrait_GCed_64_gc_info_adac4: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 67);

pub static internal_GCInfoTrait_GCed_64_gc_info_231d9: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 68);

pub static GCInfoTrait_GCed_65536_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 70);

pub static internal_GCInfoTrait_GCed_8_gc_info_0e322: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 72);

pub static internal_GCInfoTrait_GCed_8_gc_info_5d827: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 71);

pub static internal_GCInfoTrait_GCed_gc_info_7062a: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 89);

pub static internal_GCInfoTrait_GCed_gc_info_c044e: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 73);

pub static internal_GCInfoTrait_GCed_gc_info_25cf8: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 81);

pub static internal_GCInfoTrait_GCed_gc_info_edce3: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 80);

pub static internal_GCInfoTrait_GCed_gc_info_b9147: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 74);

pub static internal_GCInfoTrait_GCed_gc_info_5a5a1: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 78);

pub static internal_GCInfoTrait_GCed_gc_info_cc129: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 85);

pub static internal_GCInfoTrait_GCed_gc_info_540b1: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 82);

pub static internal_GCInfoTrait_GCed_gc_info_6b625: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 79);

pub static internal_GCInfoTrait_GCed_gc_info_dabb3: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 87);

pub static internal_GCInfoTrait_GCed_gc_info_2fad9: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 76);

pub static internal_GCInfoTrait_GCed_gc_info_d78a4: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 77);

pub static internal_GCInfoTrait_GCed_gc_info_43590: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 83);

pub static internal_GCInfoTrait_GCed_gc_info_15ed8: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 84);

pub static internal_GCInfoTrait_GCed_gc_info_4f1b0: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 88);

pub static internal_GCInfoTrait_GCed_gc_info_0219a: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 75);

pub static internal_GCInfoTrait_GCed_gc_info_9a604: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 86);

pub static GCInfoTrait_GCedExpectSweepingOnOwningThread_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 90);

pub static GCInfoTrait_GCedHolder_ConcurrentlyTraceable_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 91);

pub static GCInfoTrait_GCedHolder_GCed_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 92);

pub static GCInfoTrait_GCedHolder_GCedWithCallback_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 93);

pub static GCInfoTrait_GCedHolder_Mixin_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 94);

pub static GCInfoTrait_bdf1_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 95);

pub static GCInfoTrait_GCedMixinApplication_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 96);

pub static internal_GCInfoTrait_GCedWithCallback_gc_info_9d3c4: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 98);

pub static internal_GCInfoTrait_GCedWithCallback_gc_info_d1f23: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 97);

pub static internal_GCInfoTrait_GCedWithCallback_gc_info_b56d2: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 99);

pub static GCInfoTrait_GCedWithCallbackAndChild_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 100);

pub static GCInfoTrait_GCedWithComposite_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 101);

pub static GCInfoTrait_GCedWithCompositeWithVtable_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 102);

pub static GCInfoTrait_GCedWithConstWeakMember_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 103);

pub static internal_GCInfoTrait_GCedWithCustomWeakCallback_gc_info_7b2fa: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 104);

pub static internal_GCInfoTrait_GCedWithCustomWeakCallback_gc_info_1214c: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 105);

pub static GCInfoTrait_GCedWithDestructor_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 106);

pub static GCInfoTrait_GCedWithFinalizer_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 107);

pub static GCInfoTrait_GCedWithInConstructionCallback_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 108);

pub static GCInfoTrait_235a_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 109);

pub static GCInfoTrait_GCedWithInlinedArray_Large_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 110);

pub static GCInfoTrait_GCedWithInlinedArray_Small_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 111);

pub static GCInfoTrait_GCedWithInlinedArray_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 112);

pub static GCInfoTrait_GCedWithMembers_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 113);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_25518: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 114);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_f1400: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 116);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_d500a: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 119);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_6bde4: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 117);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_5f1e9: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 118);

pub static internal_GCInfoTrait_GCedWithMixin_gc_info_ca4a7: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 115);

pub static GCInfoTrait_e6c5_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 121);

pub static GCInfoTrait_ca54_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 122);

pub static GCInfoTrait_GCedWithMixins_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 123);

pub static GCInfoTrait_GCedWithMultipleComposite_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 124);

pub static GCInfoTrait_723b_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 125);

pub static GCInfoTrait_77e9_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 126);

pub static GCInfoTrait_0415_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 127);

pub static GCInfoTrait_GCedWithPostConstructionCallback_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 128);

pub static GCInfoTrait_HeapAllocatedArray_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 129);

pub static GCInfoTrait_Holder_GCedWithCallbackAndChild_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 130);

pub static internal_GCInfoTrait_Holder_gc_info_da710: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 133);

pub static internal_GCInfoTrait_Holder_gc_info_bdc17: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 131);

pub static GCInfoTrait_InConstructionWithYoungRef_1_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 134);

pub static GCInfoTrait_InConstructionWithYoungRef_0_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 135);

pub static GCInfoTrait_KeyWithCallback_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 136);

pub static GCInfoTrait_LargeDoubleWordAligned_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 137);

pub static GCInfoTrait_a54a_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 139);

pub static GCInfoTrait_LargeObjectGCDuringCtor_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 140);

pub static GCInfoTrait_LargeSampledObject_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 141);

pub static GCInfoTrait_LinkedNode_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 142);

pub static GCInfoTrait_MixinInstanceWithoutTrace_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 143);

pub static GCInfoTrait_MutatingPrefinalizer_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 144);

pub static GCInfoTrait_43bb_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 145);

pub static GCInfoTrait_NoName_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 146);

pub static GCInfoTrait_LargeNonFinalizable_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 147);

pub static GCInfoTrait_NormalNonFinalizable_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 148);

pub static GCInfoTrait_NonTraceableGCed_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 149);

pub static GCInfoTrait_NotCompactableGCed_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 150);

pub static GCInfoTrait_NotConcurrentlyTraceable_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 151);

pub static GCInfoTrait_ObjectWithEphemeronPair_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 152);

pub static GCInfoTrait_OtherBasicType_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 153);

pub static GCInfoTrait_OtherNoName_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 154);

pub static GCInfoTrait_ParentWithMixinPointer_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 155);

pub static GCInfoTrait_PointsBack_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 156);

pub static GCInfoTrait_RegularGCed_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 157);

pub static GCInfoTrait_SampledObject_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 158);

pub static GCInfoTrait_Large_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 159);

pub static GCInfoTrait_SimpleGCed_16_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 160);

pub static GCInfoTrait_Small_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 161);

pub static GCInfoTrait_SimpleObject_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 162);

pub static GCInfoTrait_SubClass_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 163);

pub static GCInfoTrait_SubData_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 164);

pub static GCInfoTrait_SuperClass_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 165);

pub static GCInfoTrait_TraceCounter_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 167);

pub static GCInfoTrait_TraceableGCed_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 168);

pub static GCInfoTrait_WeakTableBacking_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 169);

pub static GCInfoTrait_WeakTableHolder_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 170);

pub static GCInfoTrait_GCedInherited_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 171);

pub static GCInfoTrait_ConsoleImpl_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 172);

pub static GCInfoTrait_BaseWithoutName_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 174);

pub static GCInfoTrait_ExternalData_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 175);

pub static GCInfoTrait_ExternalDataWithJSRef_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 176);

pub static internal_GCInfoTrait_GCed_gc_info_7f655: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 178);

pub static internal_GCInfoTrait_GCed_gc_info_00892: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 177);

pub static GCInfoTrait_GCedWithCppHeapExternalJSRef_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 180);

pub static GCInfoTrait_GCedWithDynamicName_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 181);

pub static GCInfoTrait_GCedWithHeapRef_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 182);

pub static GCInfoTrait_GCedWithJSRef_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 183);

pub static GCInfoTrait_GCedWithTracedReference_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 184);

pub static GCInfoTrait_950c_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 185);

pub static GCInfoTrait_ResetReferenceInDestructorObject_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 186);

pub static GCInfoTrait_ResettingPreFinalizer_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 187);

pub static internal_GCInfoTrait_Wrappable_gc_info_f8373: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 188);

pub static internal_GCInfoTrait_Wrappable_gc_info_9471f: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 189);

pub static GCInfoTrait_WrappedContext_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 190);

pub static GCInfoTrait_WrappedData_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 191);

pub static GCInfoTrait_WrappedWithConservativeGCInCtor_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 192);

pub static internal_GCInfoTrait_CompactableGCed_gc_info_22317: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 193);

pub static GCInfoTrait_CompactableHolder_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 194);

pub static GCInfoTrait_EphemeronContainer_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 198);

pub static GCInfoTrait_EphemeronContainerBacking_gc_info: rt::InSection<GCInfo> =
    rt::InSection::new(gc_info_section.p(), 199);

pub static GCInfoTrait_EphemeronKey_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 200);

pub static GCInfoTrait_EphemeronValue_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 201);

pub static GCInfoTrait_GCedWithWeakMember_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 203);

pub static GCInfoTrait_DummyWrappable_gc_info: rt::InSection<GCInfo> = rt::InSection::new(gc_info_section.p(), 205);
